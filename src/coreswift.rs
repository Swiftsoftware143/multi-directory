//! CoreSwift integration — push business claims and newsletter signups
//! to CoreSwift CRM via its internal API (x-internal-key auth).
//!
//! Architecture:
//!   - One CoreSwift tenant per network (or per standalone directory)
//!   - Auto-provisioned: tenant + 3 default lists + city-prefixed tag groups on first use
//!   - Data pushed via internal endpoints (bypasses JWT)
//!   - Database is always source of truth; CoreSwift push is secondary

use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use uuid::Uuid;

/// CoreSwift URL — read from CORESWIFT_URL env var at runtime, fallback localhost:8084
pub fn coreswift_url() -> String {
    std::env::var("CORESWIFT_URL").unwrap_or_else(|_| "http://localhost:8084".to_string())
}

/// Internal key for CoreSwift API — served from CORESWIFT_INTERNAL_KEY.
///
/// NEVER panics. This crate is built with `panic = "abort"`, so a missing or blank env var
/// used to take the whole server down from inside a best-effort CoreSwift call — measured
/// 2026-11-11 on a clean install: creating the first city aborted the process, because
/// directory provisioning asked for the key (sellable-test failure, item 17).
/// Not configured now yields an empty string: CoreSwift fails closed on a blank credential
/// (401), which is the graceful outcome. Callers that must not even attempt the call should
/// test `internal_key_opt()` first.
pub fn internal_key() -> String {
    internal_key_opt().unwrap_or_default()
}

/// Non-panicking variant. This crate is built with `panic = "abort"`, so a fire-and-forget
/// caller must never reach for the panicking accessor: a missing/blank env var would otherwise
/// take the whole server down over a best-effort push. `None` means "not configured" — callers
/// must skip the push rather than send an empty credential (CoreSwift fails closed on blank).
pub fn internal_key_opt() -> Option<String> {
    match std::env::var("CORESWIFT_INTERNAL_KEY") {
        Ok(k) if !k.trim().is_empty() => Some(k),
        _ => None,
    }
}

/// The shared HMAC secret CoreSwift signs its outbound webhook deliveries with
/// (`X-CoreSwift-Signature: t=…,v1=…`). `None` means "not configured" — the inbound
/// `job.status_changed` receiver then stays public (no signature check).
pub fn webhook_secret_opt() -> Option<String> {
    match std::env::var("CORESWIFT_WEBHOOK_SECRET") {
        Ok(k) if !k.trim().is_empty() => Some(k),
        _ => None,
    }
}

lazy_static::lazy_static! {
    static ref HTTP: reqwest::Client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .expect("Failed to build reqwest client");
}

fn truncate(s: &str, n: usize) -> String {
    if s.len() <= n {
        s.to_string()
    } else {
        format!("{}…", &s[..n])
    }
}

/// Validate a soft `core_booking_id` reference against CoreSwift's booking engine.
///
/// `ad_bookings.core_booking_id` is a NULLABLE soft reference to CoreSwift's `booking_bookings`
/// (a separate Postgres database, so a real FK is impossible). The only read surface CoreSwift
/// exposes for that table is the MCP door's `coreswift_list_bookings`, so this calls that tool
/// with the `csk_` key the ad_fulfillment writer already holds and checks whether the id appears.
///
/// `Ok(true)`  = the id resolves.
/// `Ok(false)` = CoreSwift answered and the id is NOT among its bookings.
/// `Err(_)`    = the check itself could not be made (no key, unreachable, malformed reply) — the
///               caller must treat this as unverifiable and fail closed rather than write a
///               persisted-but-unchecked reference.
pub async fn core_booking_resolves(core_booking_id: Uuid) -> Result<bool, String> {
    let Some(key) = crate::ad_fulfillment::fulfillment_key() else {
        return Err("no CoreSwift key configured — cannot verify core_booking_id".to_string());
    };
    let url = format!("{}/api/mcp", coreswift_url());
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": "coreswift_list_bookings",
            "arguments": { "limit": 200 }
        }
    });

    let resp = HTTP
        .post(&url)
        .bearer_auth(&key)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("CoreSwift MCP unreachable: {e}"))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!(
            "CoreSwift MCP list_bookings {status}: {}",
            truncate(&text, 200)
        ));
    }
    let v: Value =
        serde_json::from_str(&text).map_err(|e| format!("CoreSwift MCP bad reply: {e}"))?;

    // A tool-level failure (`isError: true`) means the read did not run; that is unverifiable,
    // not "the id is absent".
    if v.pointer("/result/isError").and_then(|b| b.as_bool()) == Some(true) {
        return Err(format!(
            "CoreSwift MCP list_bookings error: {}",
            truncate(&text, 200)
        ));
    }

    let target = core_booking_id.to_string();
    let found = v
        .pointer("/result/structuredContent/items")
        .and_then(|i| i.as_array())
        .map(|items| {
            items.iter().any(|it| {
                it.get("id")
                    .and_then(|x| x.as_str())
                    .map(|s| s.eq_ignore_ascii_case(&target))
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false);

    Ok(found)
}

/// Resolve CoreSwift config for a directory.
/// Returns (tenant_id, claimed_list_id, newsletter_list_id, sponsors_list_id).
/// Checks directory-level first, then falls back to parent network.
pub async fn resolve_config(
    db: &PgPool,
    directory_id: Uuid,
) -> Result<(Uuid, Uuid, Uuid, Uuid), String> {
    let row = sqlx::query_as::<_, (Option<Uuid>, Option<Uuid>, Option<Uuid>, Option<Uuid>, Option<Uuid>, Option<Uuid>)>(
        r#"SELECT d.coreswift_tenant_id, d.network_id, d.coreswift_list_id_claimed, d.coreswift_list_id_newsletter, d.coreswift_list_id_sponsors,
                  n.coreswift_tenant_id AS net_tenant_id
           FROM directories d
           LEFT JOIN networks n ON n.id = d.network_id
           WHERE d.id = $1"#
    )
    .bind(directory_id)
    .fetch_optional(db)
    .await
    .map_err(|e| format!("DB error: {e}"))?
    .ok_or_else(|| format!("Directory {directory_id} not found"))?;

    let (dir_tid, network_id, dir_lc, dir_ln, dir_ls, net_tid) = row;

    if let (Some(tid), Some(lc), Some(ln), Some(ls)) = (dir_tid, dir_lc, dir_ln, dir_ls) {
        return Ok((tid, lc, ln, ls));
    }

    if let Some(tid) = net_tid {
        if let Some(nid) = network_id {
            let (lc, ln, ls) = sqlx::query_as::<_, (Option<Uuid>, Option<Uuid>, Option<Uuid>)>(
                "SELECT coreswift_list_id_claimed, coreswift_list_id_newsletter, coreswift_list_id_sponsors FROM networks WHERE id = $1"
            )
            .bind(nid)
            .fetch_optional(db)
            .await
            .map_err(|e| format!("DB error: {e}"))?
            .ok_or_else(|| format!("Network {nid} not found"))?;

            if let (Some(lc), Some(ln), Some(ls)) = (lc, ln, ls) {
                return Ok((tid, lc, ln, ls));
            }
        }
    }

    Err(format!(
        "No CoreSwift tenant provisioned for directory {directory_id}"
    ))
}

/// Provision a CoreSwift tenant for a new entity (network or standalone directory).
/// Creates: tenant account, 3 lists (claimed, newsletter, sponsors), and city-prefixed tag groups.
/// Stores the tenant + list IDs back in the database.
///
/// `probe_harness` is the fleet probe-attribution marker (`X-Swift-Harness`, see
/// [`crate::probe_harness`]) when an AUTOMATED HARNESS drove the product route that got here.
///
/// It is forwarded onto the cross-app register call on purpose (kanban t_8bea040a): the row that
/// marks the residue is the CORE SWIFT WORKSPACE, and that row is minted by CoreSwift from THIS
/// request. A marker carried only on the harness's own call into Multi-Directory never reaches the
/// app that writes the row, so a sweep could not tell the harness workspace from a customer's.
/// `None` = an ordinary operator/customer request, byte-identical to what this call sent before
/// the parameter existed.
pub async fn provision_tenant(
    db: &PgPool,
    entity_id: Uuid,
    name: &str,
    slug: &str,
    is_network: bool,
    probe_harness: Option<&str>,
) -> Result<(), String> {
    let email = format!("md-{slug}@local.coreswift");
    let pass = Uuid::new_v4().to_string();
    let base = coreswift_url();

    let mut register = HTTP.post(format!("{base}/api/auth/register")).json(&json!({
        "name": format!("Multi-Directory: {name}"),
        "email": email,
        "password": pass,
        "account_name": name,
        "account_slug": slug,
    }));
    if let Some(marker) = probe_harness {
        register = register.header(crate::probe_harness::PROBE_HARNESS_HEADER, marker);
        // The deploy proof greps the release artifact for this line (kanban t_8bea040a): a binary
        // that carries it is a binary whose register call is tagged. Debug level — no log noise.
        tracing::debug!("[coreswift] register call tagged harness={marker}");
    }

    let resp = register
        .send()
        .await
        .map_err(|e| format!("CoreSwift register failed: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("CoreSwift register returned {status}: {body}"));
    }

    let body: Value = resp
        .json()
        .await
        .map_err(|e| format!("CoreSwift register parse failed: {e}"))?;

    let tenant_id = body["account"]["id"]
        .as_str()
        .ok_or_else(|| format!("Missing account.id in register response: {body}"))?;
    let token = body["access_token"]
        .as_str()
        .ok_or_else(|| format!("Missing access_token in register response: {body}"))?;

    let tid = Uuid::parse_str(tenant_id).map_err(|e| format!("Bad tenant UUID: {e}"))?;

    // Create the 4 base lists
    let claimed_list = create_list(token, name, "Claimed Businesses").await?;
    let newsletter_list = create_list(token, name, "Newsletter Subscribers").await?;
    let sponsors_list = create_list(token, name, "Sponsors").await?;
    let community_list = create_list(token, name, "Community Members").await?;

    if is_network {
        sqlx::query(
            "UPDATE networks SET coreswift_tenant_id = $1, coreswift_list_id_claimed = $2, coreswift_list_id_newsletter = $3, coreswift_list_id_sponsors = $4, coreswift_list_id_community = $5 WHERE id = $6"
        )
        .bind(tid)
        .bind(claimed_list)
        .bind(newsletter_list)
        .bind(sponsors_list)
        .bind(community_list)
        .bind(entity_id)
        .execute(db)
        .await
        .map_err(|e| format!("DB update failed: {e}"))?;
    } else {
        sqlx::query(
            "UPDATE directories SET coreswift_tenant_id = $1, coreswift_list_id_claimed = $2, coreswift_list_id_newsletter = $3, coreswift_list_id_sponsors = $4, coreswift_list_id_community = $5 WHERE id = $6"
        )
        .bind(tid)
        .bind(claimed_list)
        .bind(newsletter_list)
        .bind(sponsors_list)
        .bind(community_list)
        .bind(entity_id)
        .execute(db)
        .await
        .map_err(|e| format!("DB update failed: {e}"))?;
    }

    tracing::info!("[coreswift] Provisioned tenant {tenant_id} for {name} ({slug})");
    Ok(())
}

// ─────────────────────────────────────────────────────────────────────────────────────────────
// Deprovision — the other half of `provision_tenant`
// ─────────────────────────────────────────────────────────────────────────────────────────────

/// The header CoreSwift's fleet door reads (`require_internal_key`).
const INTERNAL_KEY_HEADER: &str = "x-internal-key";

/// What became of the CoreSwift workspace behind a directory or network that has just been deleted.
///
/// Provisioning used to be one-way: MD minted `md-<slug>@local.coreswift`, a tenant, 3 lists and
/// the city tag groups, and deleting the product row left ALL of it behind for ever — a live
/// workspace with a real email address, still counted by every CoreSwift read and still costing
/// money (kanban t_d4b8aad7). `deprovision_tenant` is the missing half.
///
/// It NEVER fails the delete it belongs to: the MD row is already gone by the time it runs, so a
/// 5xx here would tell the operator "the delete failed" when it did not. Every outcome is a value
/// the answer carries and the panel says out loud.
#[derive(Debug, Clone)]
pub enum WorkspaceDeprovision {
    /// The row carried no `coreswift_tenant_id`: provisioning never landed (CoreSwift was down at
    /// create time, or the row predates the integration). There is nothing to remove.
    NotProvisioned,
    /// CoreSwift confirmed the workspace and everything hanging off it is gone.
    Deprovisioned {
        tenant_id: Uuid,
        users_removed: i64,
        contacts_removed: i64,
        lists_removed: i64,
    },
    /// CoreSwift answered 404 — already gone (a re-run, or an earlier partial purge). Also clean.
    AlreadyGone { tenant_id: Uuid },
    /// CoreSwift REFUSED or was unreachable. The orphan is real, and must never be silent.
    StillLive { tenant_id: Uuid, reason: String },
}

impl WorkspaceDeprovision {
    /// True when nothing of this entity's workspace is left anywhere — the only thing a caller may
    /// report as a clean sweep.
    pub fn is_clean(&self) -> bool {
        !matches!(self, WorkspaceDeprovision::StillLive { .. })
    }

    /// The `coreswift_workspace` object the delete handlers return (and the panel reads).
    pub fn to_json(&self) -> Value {
        match self {
            WorkspaceDeprovision::NotProvisioned => json!({
                "status": "not_provisioned",
                "clean": true,
                "detail": "It never had a CoreSwift account, so there was nothing to remove there.",
            }),
            WorkspaceDeprovision::Deprovisioned {
                tenant_id,
                users_removed,
                contacts_removed,
                lists_removed,
            } => json!({
                "status": "deprovisioned",
                "clean": true,
                "tenant_id": tenant_id.to_string(),
                "users_removed": users_removed,
                "contacts_removed": contacts_removed,
                "lists_removed": lists_removed,
                "detail": "Its CoreSwift account was removed with it.",
            }),
            WorkspaceDeprovision::AlreadyGone { tenant_id } => json!({
                "status": "already_gone",
                "clean": true,
                "tenant_id": tenant_id.to_string(),
                "detail": "Its CoreSwift account was already gone, so nothing was left behind.",
            }),
            WorkspaceDeprovision::StillLive { tenant_id, reason } => json!({
                "status": "still_live",
                "clean": false,
                "tenant_id": tenant_id.to_string(),
                "detail": format!(
                    "The records here are deleted, but the CoreSwift account behind this one was \
                     NOT removed — CoreSwift said: {reason}. It is still live under that id and \
                     needs removing at CoreSwift. Nothing in Multi-Directory was affected."
                ),
            }),
        }
    }
}

/// Deprovision the CoreSwift workspace behind a directory or network that has just been deleted.
///
/// Call it AFTER the product transaction commits, passing the `coreswift_tenant_id` and the row's
/// OWN slug read from that row BEFORE it was deleted (it does not exist by now). CoreSwift's door
/// requires the caller to name the workspace it means (`?slug=`), so a stale or wrong id can never
/// destroy a different tenant — a slug mismatch is a 409 refusal, never a delete.
///
/// `is_network` is expressed by WHICH caller reads the id: a network's workspace lives in
/// `networks.coreswift_tenant_id`, a standalone directory's in `directories.coreswift_tenant_id`.
/// A CITY inside a network has no workspace of its own (it inherits the network's), so deleting a
/// city must never reach this function — the network's workspace keeps every other city's lists.
pub async fn deprovision_tenant(tenant_id: Uuid, slug: &str) -> WorkspaceDeprovision {
    let Some(key) = internal_key_opt() else {
        tracing::error!(
            "[coreswift] cannot deprovision workspace {tenant_id} ({slug}): CORESWIFT_INTERNAL_KEY is not set"
        );
        return WorkspaceDeprovision::StillLive {
            tenant_id,
            reason:
                "this app has no CoreSwift internal key configured, so the call could not be made"
                    .to_string(),
        };
    };

    let url = format!("{}/api/internal/tenants/{}", coreswift_url(), tenant_id);
    let sent = HTTP
        .delete(&url)
        .query(&[("slug", slug)])
        .header(INTERNAL_KEY_HEADER, key)
        .send()
        .await;

    let resp = match sent {
        Ok(r) => r,
        Err(e) => {
            let reason = format!("CoreSwift could not be reached ({e})");
            tracing::error!("[coreswift] deprovision {tenant_id} ({slug}) failed: {reason}");
            return WorkspaceDeprovision::StillLive { tenant_id, reason };
        }
    };

    let status = resp.status();
    let body: Value = resp.json().await.unwrap_or(Value::Null);

    if status.is_success() {
        let n = |k: &str| body[k].as_i64().unwrap_or(0);
        tracing::info!("[coreswift] Deprovisioned workspace {tenant_id} ({slug}): {body}");
        return WorkspaceDeprovision::Deprovisioned {
            tenant_id,
            users_removed: n("users_removed"),
            contacts_removed: n("contacts_removed"),
            lists_removed: n("lists_removed"),
        };
    }

    if status == reqwest::StatusCode::NOT_FOUND {
        tracing::info!("[coreswift] workspace {tenant_id} ({slug}) was already gone");
        return WorkspaceDeprovision::AlreadyGone { tenant_id };
    }

    // CoreSwift's own words, never a paraphrase: the operator has to be able to act on them
    // (a 409 means a real human signs in to that workspace, so a person must decide).
    let reason = body["message"]
        .as_str()
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("CoreSwift answered HTTP {}", status.as_u16()));
    tracing::error!("[coreswift] deprovision {tenant_id} ({slug}) refused: {reason}");
    WorkspaceDeprovision::StillLive { tenant_id, reason }
}

/// Create a static list in CoreSwift, return its UUID.
async fn create_list(token: &str, _name: &str, list_name: &str) -> Result<Uuid, String> {
    let base = coreswift_url();
    let resp = HTTP
        .post(format!("{base}/api/lists"))
        .header("Authorization", format!("Bearer {token}"))
        .json(&json!({
            "name": list_name,
            "list_type": "static",
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift create list '{list_name}' failed: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("CoreSwift list create returned {status}: {body}"));
    }

    let body: Value = resp
        .json()
        .await
        .map_err(|e| format!("CoreSwift create list '{list_name}' response parse: {e}"))?;

    body["id"]
        .as_str()
        .or_else(|| body["list"]["id"].as_str())
        .ok_or_else(|| format!("Missing list id: {body}"))
        .and_then(|s| Uuid::parse_str(s).map_err(|e| format!("Bad list UUID: {e}")))
}

/// Create or find a tag in CoreSwift, return its UUID.
/// Tags follow the convention: {prefix}-{name} (e.g. "pb-featured", "pc-sponsors").
/// Uses the internal API (x-internal-key) to bypass JWT.
/// If the tag already exists, returns the existing ID (idempotent).
pub async fn create_tag_internal(
    tenant_id: Uuid,
    tag_name: &str,
    color: &str,
) -> Result<Uuid, String> {
    let base = coreswift_url();
    let key = internal_key();
    let resp = HTTP
        .post(format!("{base}/api/internal/tags"))
        .header("x-internal-key", &key)
        .json(&json!({
            "tenant_id": tenant_id.to_string(),
            "name": tag_name,
            "color": color,
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift create tag '{tag_name}' failed: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("CoreSwift tag create returned {status}: {body}"));
    }

    let body: Value = resp
        .json()
        .await
        .map_err(|e| format!("CoreSwift create tag '{tag_name}' response parse: {e}"))?;

    body["id"]
        .as_str()
        .ok_or_else(|| format!("Missing tag id: {body}"))
        .and_then(|s| Uuid::parse_str(s).map_err(|e| format!("Bad tag UUID: {e}")))
}

/// Look up a tag by name on a specific CoreSwift tenant via the internal API.
/// Uses POST /api/internal/tags/list which returns all tags for a tenant.
pub async fn find_tag_by_name(tenant_id: Uuid, tag_name: &str) -> Result<Option<Uuid>, String> {
    let base = coreswift_url();
    let key = internal_key();
    let resp = HTTP
        .post(format!("{base}/api/internal/tags/list"))
        .header("x-internal-key", &key)
        .json(&json!({
            "tenant_id": tenant_id.to_string(),
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift list tags failed: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("CoreSwift list tags returned {status}: {body}"));
    }

    let body: Value = resp
        .json()
        .await
        .map_err(|e| format!("CoreSwift list tags response parse: {e}"))?;

    if let Some(tags) = body["tags"].as_array() {
        for tag in tags {
            if let Some(name) = tag["name"].as_str() {
                if name == tag_name {
                    if let Some(id_str) = tag["id"].as_str() {
                        if let Ok(id) = Uuid::parse_str(id_str) {
                            return Ok(Some(id));
                        }
                    }
                }
            }
        }
    }

    Ok(None)
}

/// Look up a CoreSwift tenant by slug via the internal API.
/// Uses POST /api/internal/tenants/lookup which returns tenant id/name/slug.
pub async fn find_tenant_by_slug(slug: &str) -> Result<Option<Uuid>, String> {
    let base = coreswift_url();
    let key = internal_key();
    let resp = HTTP
        .post(format!("{base}/api/internal/tenants/lookup"))
        .header("x-internal-key", &key)
        .json(&json!({
            "slug": slug,
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift tenant lookup failed: {e}"))?;

    let status = resp.status();
    if status.as_u16() == 404 {
        return Ok(None);
    }
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("CoreSwift tenant lookup returned {status}: {body}"));
    }

    let body: Value = resp
        .json()
        .await
        .map_err(|e| format!("CoreSwift tenant lookup response parse: {e}"))?;

    Ok(body["id"].as_str().and_then(|s| Uuid::parse_str(s).ok()))
}

/// Push a business owner to the CRM — creates a contact and adds to "Claimed Businesses" list.
pub async fn push_claimed_business(
    db: &PgPool,
    business_id: Uuid,
    owner_email: &str,
    owner_name: Option<&str>,
    owner_phone: Option<&str>,
) -> Result<(), String> {
    // t_959ee844: directory_id is NULLABLE (14 live NULLs) and T was not Option, so a NULL row
    // failed the decode and 500d the push. A business with no directory has no directory config
    // to push to: read-side only, the row is "not found" (no migration, no backfill).
    let dir_id = sqlx::query_scalar::<_, Uuid>(
        "SELECT directory_id FROM businesses WHERE id = $1 AND directory_id IS NOT NULL",
    )
    .bind(business_id)
    .fetch_optional(db)
    .await
    .map_err(|e| format!("DB error: {e}"))?
    .ok_or_else(|| format!("Business {business_id} not found"))?;

    let (tenant_id, claimed_list_id, _, _) = resolve_config(db, dir_id).await?;
    let base = coreswift_url();
    let key = internal_key();

    // Create contact
    let resp = HTTP
        .post(format!("{base}/api/internal/contacts"))
        .header("x-internal-key", &key)
        .json(&json!({
            "tenant_id": tenant_id.to_string(),
            "first_name": owner_name.unwrap_or("Business"),
            "last_name": "Owner",
            "email": owner_email,
            "phone": owner_phone,
            "notes": format!("Claimed business {business_id}")
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift contact create failed: {e}"))?;

    let c_status = resp.status();
    if !c_status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!(
            "CoreSwift contact create returned {c_status}: {body}"
        ));
    }

    let contact_body: Value = resp
        .json()
        .await
        .map_err(|e| format!("CoreSwift contact response parse: {e}"))?;

    let contact_id_str = contact_body["id"]
        .as_str()
        .ok_or_else(|| format!("Missing contact id: {contact_body}"))?;

    // Add to claimed businesses list
    let resp = HTTP
        .post(format!(
            "{base}/api/internal/lists/{claimed_list_id}/members"
        ))
        .header("x-internal-key", &key)
        .json(&json!({
            "tenant_id": tenant_id.to_string(),
            "contact_id": contact_id_str,
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift list add failed: {e}"))?;

    let ls = resp.status();
    if !ls.is_success() {
        let body = resp.text().await.unwrap_or_default();
        tracing::warn!("[coreswift] List add returned {ls}: {body}");
    }

    // Assign biz-zaarhub-interested tag on the ZaarHub parent tenant
    let dir_slug: String =
        sqlx::query_scalar::<_, Option<String>>("SELECT slug FROM directories WHERE id = $1")
            .bind(dir_id)
            .fetch_optional(db)
            .await
            .unwrap_or(None)
            .flatten()
            .unwrap_or_default();

    if !dir_slug.is_empty() {
        // Derive short prefix (palm-bay → pb)
        let prefix: String = dir_slug
            .split('-')
            .filter_map(|w| w.chars().next())
            .collect::<String>()
            .to_lowercase();
        // Card line 97: the tag is admin-configurable (directories.coreswift_tag_claimed) and
        // falls back to the slug-derived name only when no tag is configured. The read is a
        // compile-time literal and best-effort — a failed read never blocks the claim push.
        let configured_tag: Option<String> = sqlx::query_scalar::<_, Option<String>>(
            "SELECT coreswift_tag_claimed FROM directories WHERE id = $1",
        )
        .bind(dir_id)
        .fetch_optional(db)
        .await
        .ok()
        .flatten()
        .flatten()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty());
        let interested_tag_name =
            configured_tag.unwrap_or_else(|| format!("{}-biz-zh-interested", prefix));

        // Find the tag on the ZaarHub parent tenant
        // Uses CoreSwift API; the tenants table is in the coreswift database, not multidirectory
        let zaarhub_tenant_id: Option<Uuid> = find_tenant_by_slug("zaarhub").await.unwrap_or(None);

        if let Some(zh_tid) = zaarhub_tenant_id {
            // Look up the tag via CoreSwift API (not SQL — tags are in coreswift DB)
            match find_tag_by_name(zh_tid, &interested_tag_name).await {
                Ok(Some(tag_id)) => {
                    if let Ok(contact_uuid) = Uuid::parse_str(contact_id_str) {
                        let _ = assign_contact_tag(zh_tid, contact_uuid, tag_id).await;
                        tracing::info!("[coreswift] Assigned '{interested_tag_name}' tag to claimed business contact");
                    }
                }
                Ok(None) => {
                    tracing::warn!("[coreswift] Tag '{interested_tag_name}' not found on ZaarHub parent tenant — creating it");
                    // Create it on the fly so assignment still works
                    if let Ok(tag_id) =
                        create_tag_internal(zh_tid, &interested_tag_name, "#3b82f6").await
                    {
                        if let Ok(contact_uuid) = Uuid::parse_str(contact_id_str) {
                            let _ = assign_contact_tag(zh_tid, contact_uuid, tag_id).await;
                            tracing::info!("[coreswift] Created + assigned '{interested_tag_name}' tag to claimed business contact");
                        }
                    }
                }
                Err(e) => {
                    tracing::warn!(
                        "[coreswift] Failed to look up tag '{interested_tag_name}': {e}"
                    );
                }
            }
        }
    }

    tracing::info!("[coreswift] Pushed claimed business {business_id} (owner: {owner_email})");
    Ok(())
}

/// Push a business that upgraded to a SPONSORED listing to the CRM — creates a contact, adds it to
/// the directory's "Sponsors" list (list 3 of 3, `coreswift_list_id_sponsors`) and tags it with the
/// city's `{prefix}-sponsors` tag.
///
/// kanban t_63ffc2de: the Sponsors list was provisioned and its id stored, but NOTHING ever added a
/// member to it, so the spec's "they upgrade to sponsor → moves to Sponsors → sponsor nurture
/// starts" was dead. This is the missing membership push, modelled on `push_claimed_business`.
///
/// Unlike the claimed-business push (which warns and carries on when the list-add fails), a failed
/// list-add here is returned as an error: the Sponsors membership IS the point of this call, and the
/// caller records `sponsored_listings.crm_pushed_at` only on success.
///
/// `amount_cents` is what the buyer paid for the sponsorship (kanban t_07dbd043). `purchase_id`
/// is the idempotency key — per-listing so repeated sponsorships of the same business each land.
pub async fn push_sponsor_business(
    db: &PgPool,
    business_id: Uuid,
    amount_cents: Option<i64>,
    purchase_id: &str,
) -> Result<(), String> {
    // Same guard as push_claimed_business: directory_id is NULLABLE and a business with no directory
    // has no directory config to push to. Read-side only — the row is "not found".
    let dir_id = sqlx::query_scalar::<_, Uuid>(
        "SELECT directory_id FROM businesses WHERE id = $1 AND directory_id IS NOT NULL",
    )
    .bind(business_id)
    .fetch_optional(db)
    .await
    .map_err(|e| format!("DB error: {e}"))?
    .ok_or_else(|| format!("Business {business_id} not found"))?;

    let (tenant_id, _, _, sponsors_list_id) = resolve_config(db, dir_id).await?;

    let (biz_name, biz_email, biz_phone): (String, Option<String>, Option<String>) =
        sqlx::query_as("SELECT name, email, phone FROM businesses WHERE id = $1")
            .bind(business_id)
            .fetch_one(db)
            .await
            .map_err(|e| format!("DB error: {e}"))?;

    // A CRM contact needs an address. Never fabricate one: report the gap so the caller can log it.
    let email = biz_email
        .as_deref()
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .ok_or_else(|| {
            format!("Business {business_id} has no email on file — cannot push sponsor to CRM")
        })?
        .to_string();

    let base = coreswift_url();
    let key = internal_key();

    // 1. Contact
    let resp = HTTP
        .post(format!("{base}/api/internal/contacts"))
        .header("x-internal-key", &key)
        .json(&json!({
            "tenant_id": tenant_id.to_string(),
            "first_name": biz_name,
            "last_name": "Sponsor",
            "email": email,
            "phone": biz_phone,
            "notes": format!("Sponsored listing — business {business_id}")
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift contact create failed: {e}"))?;

    let c_status = resp.status();
    if !c_status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!(
            "CoreSwift contact create returned {c_status}: {body}"
        ));
    }

    let contact_body: Value = resp
        .json()
        .await
        .map_err(|e| format!("CoreSwift contact response parse: {e}"))?;

    let contact_id_str = contact_body["id"]
        .as_str()
        .ok_or_else(|| format!("Missing contact id: {contact_body}"))?
        .to_string();

    // 2. THE SPONSORS LIST — the membership that was never pushed.
    let resp = HTTP
        .post(format!(
            "{base}/api/internal/lists/{sponsors_list_id}/members"
        ))
        .header("x-internal-key", &key)
        .json(&json!({
            "tenant_id": tenant_id.to_string(),
            "contact_id": contact_id_str,
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift sponsors list add failed: {e}"))?;

    let ls = resp.status();
    if !ls.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("CoreSwift sponsors list add returned {ls}: {body}"));
    }

    // 3. Canonical tags + purchase record (kanban t_11e521b5). The old `{prefix}-sponsors` tag
    //    collided (palm-bay and pompano-beach both slug-derived to "pb"); the canonical sponsor
    //    tag is `<XX> - Sponsor` (from directories.city_code), stamped alongside the approved
    //    family tag `ZaarHub - Sponsored Listing`, then a purchase record. Best-effort — a tag or
    //    purchase failure never blocks the Sponsors-list membership this call exists to write.
    push_business_monetization(
        db,
        business_id,
        "ZaarHub - Sponsored Listing",
        true,
        &[],
        purchase_id,
        sku::SPONSORED_LISTING,
        purchase_interval::ONE_OFF,
        amount_cents,
    )
    .await;

    tracing::info!(
        "[coreswift] Pushed sponsor business {business_id} to sponsors list {sponsors_list_id} ({email})"
    );
    Ok(())
}

/// Push a newsletter signup to the CRM — creates a contact and adds to "Newsletter Subscribers" list.
/// Returns the CoreSwift contact ID so callers can assign tags.
pub async fn push_newsletter_signup(
    db: &PgPool,
    directory_id: Uuid,
    email: &str,
    name: Option<&str>,
) -> Result<Uuid, String> {
    let (tenant_id, _, newsletter_list_id, _) = resolve_config(db, directory_id).await?;
    let base = coreswift_url();
    let key = internal_key();

    let resp = HTTP
        .post(format!("{base}/api/internal/contacts"))
        .header("x-internal-key", &key)
        .json(&json!({
            "tenant_id": tenant_id.to_string(),
            "first_name": name.unwrap_or("Newsletter"),
            "last_name": "Subscriber",
            "email": email,
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift contact create failed: {e}"))?;

    let c_status = resp.status();
    if !c_status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!(
            "CoreSwift contact create returned {c_status}: {body}"
        ));
    }

    let contact_body: Value = resp
        .json()
        .await
        .map_err(|e| format!("CoreSwift contact response parse: {e}"))?;

    let contact_id_str = contact_body["id"]
        .as_str()
        .ok_or_else(|| format!("Missing contact id: {contact_body}"))?;

    let contact_id =
        Uuid::parse_str(contact_id_str).map_err(|e| format!("Bad contact UUID: {e}"))?;

    let resp = HTTP
        .post(format!(
            "{base}/api/internal/lists/{newsletter_list_id}/members"
        ))
        .header("x-internal-key", &key)
        .json(&json!({
            "tenant_id": tenant_id.to_string(),
            "contact_id": contact_id_str,
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift list add failed: {e}"))?;

    let ls = resp.status();
    if !ls.is_success() {
        let body = resp.text().await.unwrap_or_default();
        tracing::warn!("[coreswift] List add returned {ls}: {body}");
    }

    // If there's a city tag, assign it
    if let Ok(Some((tag_id,))) = sqlx::query_as::<_, (Uuid,)>(
        "SELECT tag_id FROM _city_tags WHERE directory_id = $1 LIMIT 1",
    )
    .bind(directory_id)
    .fetch_optional(db)
    .await
    {
        let _ = assign_contact_tag_for_subscriber(tenant_id, contact_id, tag_id).await;
    }

    tracing::info!("[coreswift] Pushed newsletter signup ({email})");
    Ok(contact_id)
}

/// Resolve the directory's "Community Members" list id (directory → network fallback).
pub async fn resolve_community_list(db: &PgPool, directory_id: Uuid) -> Result<Uuid, String> {
    let row = sqlx::query_as::<_, (Option<Uuid>, Option<Uuid>, Option<Uuid>)>(
        r#"SELECT d.coreswift_list_id_community, d.network_id, n.coreswift_list_id_community
           FROM directories d LEFT JOIN networks n ON n.id = d.network_id WHERE d.id = $1"#,
    )
    .bind(directory_id)
    .fetch_optional(db)
    .await
    .map_err(|e| format!("DB error: {e}"))?
    .ok_or_else(|| format!("Directory {directory_id} not found"))?;

    let (dir_comm, _network_id, net_comm) = row;
    dir_comm
        .or(net_comm)
        .ok_or_else(|| format!("No CoreSwift community list for directory {directory_id}"))
}

/// Add an existing CoreSwift contact to the directory's "Community Members" list. Community
/// members sign up for the DIRECTORY, not the newsletter, so they land on this list (David,
/// 2026-12-28) — the newsletter list stays newsletter-only.
pub async fn add_contact_to_community_list(
    db: &PgPool,
    directory_id: Uuid,
    contact_id: Uuid,
) -> Result<(), String> {
    let community_list_id = resolve_community_list(db, directory_id).await?;
    let (tenant_id, _, _, _) = resolve_config(db, directory_id).await?;
    let base = coreswift_url();
    let key = internal_key();

    let resp = HTTP
        .post(format!(
            "{base}/api/internal/lists/{community_list_id}/members"
        ))
        .header("x-internal-key", &key)
        .json(&json!({
            "tenant_id": tenant_id.to_string(),
            "contact_id": contact_id.to_string(),
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift community list add failed: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        tracing::warn!("[coreswift] community list add returned {status}: {body}");
    }

    tracing::info!("[coreswift] Added contact {contact_id} to community list {community_list_id}");
    Ok(())
}

/// Assign a city newsletter tag to a CoreSwift contact.
async fn assign_contact_tag_for_subscriber(
    tenant_id: Uuid,
    contact_id: Uuid,
    tag_id: Uuid,
) -> Result<(), String> {
    let base = coreswift_url();
    let key = internal_key();

    let resp = HTTP
        .post(format!("{base}/api/internal/tags/assign"))
        .header("x-internal-key", &key)
        .json(&json!({
            "tenant_id": tenant_id.to_string(),
            "entity_id": contact_id.to_string(),
            "entity_type": "contact",
            "tag_id": tag_id.to_string(),
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift tag assign failed: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("CoreSwift tag assign returned {status}: {body}"));
    }

    tracing::info!("[coreswift] Assigned tag {tag_id} to contact {contact_id}");
    Ok(())
}

/// Assign a tag to a contact in CoreSwift by contact and tag ID.
/// Uses the internal API (x-internal-key).
pub async fn assign_contact_tag(
    tenant_id: Uuid,
    contact_id: Uuid,
    tag_id: Uuid,
) -> Result<(), String> {
    let base = coreswift_url();
    let key = internal_key();

    let resp = HTTP
        .post(format!("{base}/api/internal/tags/assign"))
        .header("x-internal-key", &key)
        .json(&json!({
            "tenant_id": tenant_id.to_string(),
            "entity_id": contact_id.to_string(),
            "entity_type": "contact",
            "tag_id": tag_id.to_string(),
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift tag assign failed: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("CoreSwift tag assign returned {status}: {body}"));
    }

    Ok(())
}

/// Directory paid-product SKU catalog (kanban t_07dbd043) — the ONE place the directory's own
/// product codes are defined. These strings are pushed as `sku` on the CoreSwift purchase
/// webhook and are the key the CoreSwift workspace admin maps to one of their own CoreSwift
/// products. Nothing here is a CoreSwift product id or a hardcoded mapping — only the directory's
/// stable, lowercase, space-free product code.
///
/// Plan subscriptions are the deliberate exception: their SKU is the plan's own
/// `plan_tiers.slug` (e.g. `zaarhub-featured`, `zaarhub-premium`) — the directory's per-plan code
/// — so no constant can enumerate them here.
pub mod sku {
    pub const SPONSORED_LISTING: &str = "sponsored_listing";
    /// Ad-zone placement prefix. The wire SKU is the composite `ad_zone:<directory-slug>:<zone-key>`
    /// (built by `handlers::monetization::ad_zone_sku`), so CoreSwift maps each of its 66
    /// per-placement products individually; this constant is only the bare prefix / fallback.
    pub const AD_ZONE: &str = "ad_zone";
    pub const GAME_SPONSOR: &str = "game_sponsor";
    pub const BLOG_ARTICLE: &str = "blog_article";
}

/// Billing-interval values the CoreSwift purchase door accepts.
pub mod purchase_interval {
    pub const ONE_OFF: &str = "one_off";
    pub const MONTHLY: &str = "monthly";
    pub const QUARTERLY: &str = "quarterly";
    pub const YEARLY: &str = "yearly";
}

/// Convert a decimal price (numeric(10,2)) to integer cents for `amount_cents`.
pub fn decimal_to_cents(d: &rust_decimal::Decimal) -> i64 {
    let f: f64 = (*d).try_into().unwrap_or(0.0);
    (f * 100.0).round() as i64
}

// ── Sponsored-monetization → CoreSwift tagging (kanban t_11e521b5) ───────────
//
// The approved SKU→tag map (bus seq 10217) is pushed through TWO CoreSwift doors:
//   * `POST /api/v1/webhooks/cross-app/tag-sync` — UPSERTs the buyer contact by email and
//     applies `tags` / removes `removed_tags`. This is the door that can MOVE a tag on upgrade.
//   * `POST /api/v1/webhooks/purchase`        — records the purchase (the CoreSwift side maps
//     product → ledger row; kanban t_c3f1344f / t_64f09d1f).
// Both are best-effort and idempotent: CoreSwift down never blocks the directory sale.

/// Two-letter city code for a directory (`directories.city_code`). The canonical sponsor tag is
/// `<XX> - Sponsor`. `None` = the city has no code yet — the sponsor tag is then skipped rather
/// than guessed from the slug (which collides: palm-bay and pompano-beach both slug-derive to
/// "pb", but their codes are PB and PP).
async fn city_code(db: &PgPool, directory_id: Uuid) -> Option<String> {
    sqlx::query_scalar::<_, Option<String>>("SELECT city_code FROM directories WHERE id = $1")
        .bind(directory_id)
        .fetch_optional(db)
        .await
        .ok()
        .flatten()
        .flatten()
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
}

/// Upsert a CoreSwift contact by email and apply `add_tags` while removing `remove_tags`, through
/// the cross-app tag-sync door. Idempotent: the door no-ops tags already applied / already removed.
pub async fn sync_contact_tags(
    tenant_id: Uuid,
    source_app: &str,
    email: &str,
    name: &str,
    company: Option<&str>,
    add_tags: &[String],
    remove_tags: &[String],
    triggered_by: &str,
) -> Result<(), String> {
    let key = internal_key();
    if key.is_empty() {
        return Err("CORESWIFT_INTERNAL_KEY not set".to_string());
    }
    let base = coreswift_url();
    let resp = HTTP
        .post(format!("{base}/api/v1/webhooks/cross-app/tag-sync"))
        .header("x-internal-key", &key)
        .json(&json!({
            "source_app": source_app,
            "tenant_id": tenant_id.to_string(),
            "lead": {
                "id": email,
                "name": name,
                "email": email,
                "company": company.unwrap_or(""),
            },
            "tags": add_tags,
            "added_tags": add_tags,
            "removed_tags": remove_tags,
            "triggered_by": triggered_by,
        }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift tag-sync failed: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("CoreSwift tag-sync returned {status}: {body}"));
    }
    Ok(())
}

/// Record a directory purchase through the CoreSwift purchase webhook door (kanban t_c3f1344f /
/// t_07dbd043). `purchase_id` is the idempotency key — a replay writes nothing (CoreSwift dedupes
/// on tenant + source + external_ref). Best-effort by contract.
///
/// `sku` is the directory's OWN product code (see [`sku`]); `product` is the seller label
/// CoreSwift shows while the SKU is unmapped; `interval` is one of [`purchase_interval`].
/// `amount_cents` is what the buyer actually paid. Nothing here moves money in CoreSwift — it
/// records a sale that already happened on the directory side.
///
/// `tag` is the approved family tag, sent verbatim so CoreSwift stamps it on the buyer's card even
/// when no tag-sync runs on this path (checkout). `None` on the monetization path, which syncs the
/// tag itself.
#[allow(clippy::too_many_arguments)]
pub async fn push_directory_purchase(
    tenant_id: Uuid,
    source_app: &str,
    product: &str,
    tag: Option<&str>,
    sku: &str,
    purchase_id: &str,
    interval: &str,
    amount_cents: Option<i64>,
    occurred_at: &str,
    email: &str,
    name: &str,
    company: Option<&str>,
    metadata: Option<Value>,
) -> Result<(), String> {
    let key = internal_key();
    if key.is_empty() {
        return Err("CORESWIFT_INTERNAL_KEY not set".to_string());
    }
    let base = coreswift_url();
    let mut body = json!({
        "source_app": source_app,
        "tenant_id": tenant_id.to_string(),
        "product": product,
        "sku": sku,
        "purchase_id": purchase_id,
        "interval": interval,
        "occurred_at": occurred_at,
        "buyer": {
            "email": email,
            "name": name,
            "company": company.unwrap_or(""),
        },
    });
    if let Some(cents) = amount_cents {
        body["amount_cents"] = json!(cents);
    }
    if let Some(md) = metadata {
        body["metadata"] = md;
    }
    // The approved family tag must land on the buyer's card even when no tag-sync runs on this
    // path (checkout) — CoreSwift stamps `tag` verbatim (kanban t_3cfa6a61).
    if let Some(tag) = tag {
        if !tag.trim().is_empty() {
            body["tag"] = json!(tag);
        }
    }
    let resp = HTTP
        .post(format!("{base}/api/v1/webhooks/purchase"))
        .header("x-internal-key", &key)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("CoreSwift purchase push failed: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("CoreSwift purchase returned {status}: {body}"));
    }
    Ok(())
}

/// The whole sponsored-monetization push for a business: stamp the approved family tag (plus
/// `<XX> - Sponsor` when `sponsor`), move tags on upgrade via `remove_tags`, and record the
/// purchase. Logs only — never blocks the sale.
///
/// `sku` / `interval` / `amount_cents` describe the SALE being recorded (kanban t_07dbd043).
/// A tag-only move (downgrade/cancel) passes an empty `sku`, which records no purchase.
#[allow(clippy::too_many_arguments)]
pub async fn push_business_monetization(
    db: &PgPool,
    business_id: Uuid,
    family_tag: &str,
    sponsor: bool,
    remove_tags: &[String],
    purchase_id: &str,
    sku: &str,
    interval: &str,
    amount_cents: Option<i64>,
) {
    let outcome = push_business_monetization_inner(
        db,
        business_id,
        family_tag,
        sponsor,
        remove_tags,
        purchase_id,
        sku,
        interval,
        amount_cents,
    )
    .await;
    match outcome {
        Ok(()) => {
            tracing::info!(
                "[coreswift] monetization push ok for business {business_id} ({family_tag})"
            )
        }
        Err(e) => {
            tracing::warn!("[coreswift] monetization push failed for business {business_id} ({family_tag}): {e}")
        }
    }
}

/// The buyer identity + CoreSwift tenant resolved for a business's directory. Shared by the
/// monetization tag pipeline and the checkout purchase push.
struct BusinessIdentity {
    dir_id: Uuid,
    tenant_id: Uuid,
    name: String,
    email: String,
    dir_slug: String,
}

/// Resolve the directory, CoreSwift tenant, buyer identity and directory slug for a business.
async fn resolve_business_identity(
    db: &PgPool,
    business_id: Uuid,
) -> Result<BusinessIdentity, String> {
    let row: Option<(Option<Uuid>, String, Option<String>)> =
        sqlx::query_as("SELECT directory_id, name, email FROM businesses WHERE id = $1")
            .bind(business_id)
            .fetch_optional(db)
            .await
            .map_err(|e| format!("DB error: {e}"))?;

    let (dir_id, name, email) = row.ok_or_else(|| format!("Business {business_id} not found"))?;
    let dir_id = dir_id.ok_or_else(|| format!("Business {business_id} has no directory"))?;
    let email = email.unwrap_or_default().trim().to_string();
    if email.is_empty() {
        return Err(format!("Business {business_id} has no email on file"));
    }

    let (tenant_id, _, _, _) = resolve_config(db, dir_id).await?;
    let dir_slug: String =
        sqlx::query_scalar::<_, String>("SELECT slug FROM directories WHERE id = $1")
            .bind(dir_id)
            .fetch_optional(db)
            .await
            .ok()
            .flatten()
            .unwrap_or_default();

    Ok(BusinessIdentity {
        dir_id,
        tenant_id,
        name,
        email,
        dir_slug,
    })
}

/// Push the lapsed-sponsor marker to CoreSwift when a sponsorship expires: add
/// `<XX> - Inactive` and remove `<XX> - Sponsor`, so the win-back campaign (triggered on the
/// `- Inactive` tag) enrols the lapsed sponsor. The family tags (`ZaarHub - Sponsored Listing`,
/// etc.) record what was bought and are left alone — only the sponsor-state tag flips.
/// Best-effort: returns `Err` so the caller logs and moves on. Skips quietly (returns `Ok`)
/// when the directory has no `city_code` — the marker cannot be formed without it — and lets
/// `resolve_business_identity` surface a missing email as `Err` (also logged, never fatal).
pub async fn push_lapsed_sponsor(
    db: &PgPool,
    business_id: Uuid,
    directory_id: Uuid,
) -> Result<(), String> {
    let id = resolve_business_identity(db, business_id).await?;

    let Some(code) = city_code(db, directory_id).await else {
        tracing::warn!(
            "[coreswift] business {business_id}: no city_code for directory {directory_id} — lapse tag skipped"
        );
        return Ok(());
    };

    let add_tags = vec![format!("{code} - Inactive")];
    let remove_tags = vec![format!("{code} - Sponsor")];

    sync_contact_tags(
        id.tenant_id,
        "multidirectory",
        &id.email,
        &id.name,
        None,
        &add_tags,
        &remove_tags,
        "lapsed",
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn push_business_monetization_inner(
    db: &PgPool,
    business_id: Uuid,
    family_tag: &str,
    sponsor: bool,
    remove_tags: &[String],
    purchase_id: &str,
    sku: &str,
    interval: &str,
    amount_cents: Option<i64>,
) -> Result<(), String> {
    let id = resolve_business_identity(db, business_id).await?;

    let mut add_tags: Vec<String> = Vec::new();
    if !family_tag.is_empty() {
        add_tags.push(family_tag.to_string());
    }
    if sponsor {
        if let Some(code) = city_code(db, id.dir_id).await {
            add_tags.push(format!("{code} - Sponsor"));
        } else {
            tracing::warn!(
                "[coreswift] business {business_id}: no city_code for directory {} — sponsor tag skipped",
                id.dir_id
            );
        }
    }

    let triggered_by = if remove_tags.is_empty() {
        "purchase"
    } else {
        "plan_upgrade"
    };

    sync_contact_tags(
        id.tenant_id,
        "multidirectory",
        &id.email,
        &id.name,
        None,
        &add_tags,
        remove_tags,
        triggered_by,
    )
    .await?;

    if !sku.is_empty() {
        // Seller label: the family tag when there is one, else the SKU itself (an unmapped paid
        // plan with no family tag still records a purchase with a sane label).
        let product_label = if family_tag.is_empty() {
            sku
        } else {
            family_tag
        };
        let occurred_at = chrono::Utc::now().to_rfc3339();
        push_directory_purchase(
            id.tenant_id,
            "multidirectory",
            product_label,
            None,
            sku,
            purchase_id,
            interval,
            amount_cents,
            &occurred_at,
            &id.email,
            &id.name,
            None,
            Some(json!({
                "directory": id.dir_slug,
                "order_ref": purchase_id,
            })),
        )
        .await?;
    }

    Ok(())
}

/// Spawn the fire-and-forget monetization push on the service pool (no request scope behind it).
#[allow(clippy::too_many_arguments)]
pub fn spawn_monetization_push(
    db: sqlx::PgPool,
    business_id: Uuid,
    family_tag: String,
    sponsor: bool,
    remove_tags: Vec<String>,
    purchase_id: String,
    sku: String,
    interval: String,
    amount_cents: Option<i64>,
) {
    tokio::spawn(async move {
        push_business_monetization(
            &db,
            business_id,
            &family_tag,
            sponsor,
            &remove_tags,
            &purchase_id,
            &sku,
            &interval,
            amount_cents,
        )
        .await;
    });
}

/// Fire-and-forget purchase push for a sale recorded by the CHECKOUT webhook (the real-money
/// path). Purchase-only — no tag sync runs on this path, so the approved family tag is sent as the
/// explicit `tag` field (`product` is the family tag when present, else the bare tier name).
/// Idempotent on `purchase_id` (the provider session id). Best-effort: never blocks the checkout.
#[allow(clippy::too_many_arguments)]
pub fn spawn_directory_purchase(
    db: sqlx::PgPool,
    business_id: Uuid,
    sku: String,
    product: String,
    tag: Option<String>,
    interval: String,
    amount_cents: Option<i64>,
    purchase_id: String,
) {
    tokio::spawn(async move {
        let occurred_at = chrono::Utc::now().to_rfc3339();
        let result = async {
            let id = resolve_business_identity(&db, business_id).await?;
            push_directory_purchase(
                id.tenant_id,
                "multidirectory",
                &product,
                tag.as_deref(),
                &sku,
                &purchase_id,
                &interval,
                amount_cents,
                &occurred_at,
                &id.email,
                &id.name,
                None,
                Some(json!({
                    "directory": id.dir_slug,
                    "order_ref": purchase_id,
                })),
            )
            .await
        }
        .await;
        if let Err(e) = result {
            tracing::warn!(
                "[coreswift] purchase push failed for business {business_id} ({sku}): {e}"
            );
        }
    });
}

// ── Full directory provisioning (all-in-one) ────────────────────────────────

/// Provision ALL CoreSwift resources for a newly created directory city.
///
/// This is the single entry point called from `create_directory`.
/// It handles:
/// 1. Setting the city prefix as `booking_calendar_slug`
/// 2. Creating the booking calendar + default slot in CoreSwift
/// 3. Creating city-prefixed tags (featured, sponsors, premium)
///
/// Returns the city prefix (e.g. "pb-" for "palm-bay") on success.
pub async fn provision_directory_resources(
    db: &PgPool,
    directory_id: Uuid,
    directory_slug: &str,
) -> Result<String, String> {
    // Derive city prefix: first two letters of each word, joined with "-"
    // "palm-bay" → "pb-", "st-petersburg" → "sp-"
    let prefix: String = directory_slug
        .split('-')
        .filter_map(|w| w.chars().next())
        .collect::<String>()
        .to_lowercase();
    let prefix = format!("{}-", prefix);

    // Step 1: Set booking_calendar_slug
    sqlx::query("UPDATE directories SET booking_calendar_slug = $1 WHERE id = $2")
        .bind(&prefix)
        .bind(directory_id)
        .execute(db)
        .await
        .map_err(|e| format!("Failed to set booking_calendar_slug: {e}"))?;

    tracing::info!("[provision] Set booking_calendar_slug='{prefix}' for directory {directory_id}");

    // A city must never fail to exist because CoreSwift is not configured. With no internal
    // key (every clean install, and any buyer who does not use CoreSwift) the calendar/tag
    // provisioning below is skipped instead of attempting a call that cannot authenticate.
    if internal_key_opt().is_none() {
        tracing::info!(
            "[provision] CORESWIFT_INTERNAL_KEY not configured - skipping CoreSwift calendar/tag provisioning for {directory_slug}"
        );
        return Ok(prefix);
    }

    // Step 2: Resolve tenant ID - could be on directory or its parent network
    let tenant_id = sqlx::query_scalar::<_, Option<Uuid>>(
        r#"SELECT COALESCE(d.coreswift_tenant_id, n.coreswift_tenant_id)
           FROM directories d
           LEFT JOIN networks n ON n.id = d.network_id
           WHERE d.id = $1"#,
    )
    .bind(directory_id)
    .fetch_optional(db)
    .await
    .map_err(|e| format!("Failed to resolve tenant ID: {e}"))?
    .flatten();

    if let Some(tenant_id) = tenant_id {
        // Step 2a: Create booking calendar + default slot in CoreSwift
        let base = coreswift_url();
        let key = internal_key();

        // Derive city name for display
        let city_name = directory_slug
            .replace('-', " ")
            .split(' ')
            .map(|w| {
                let mut c = w.chars();
                match c.next() {
                    None => String::new(),
                    Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ");

        // Create calendar (idempotent — duplicate key returns existing)
        let _ = HTTP
            .post(format!("{}/api/internal/bookings/calendars", base))
            .header("x-internal-key", &key)
            .json(&json!({
                "name": format!("{} Directory Bookings", city_name),
                "slug": &prefix,
                "description": format!("Appointment bookings for {} directory", city_name),
                "calendar_type": "city",
                "metadata": {
                    "tenant_id": tenant_id.to_string(),
                    "city_slug": directory_slug,
                }
            }))
            .send()
            .await;

        // Create default slot (idempotent)
        let _ = HTTP
            .post(format!("{}/api/internal/bookings/slots/default", base))
            .header("x-internal-key", &key)
            .json(&json!({
                "tenant_id": tenant_id.to_string(),
                "calendar_slug": &prefix,
                "slot_name": "Appointment Booking",
                "total_slots": -1,
                "default_duration_days": 1,
            }))
            .send()
            .await;

        tracing::info!(
            "[provision] Booking calendar '{prefix}' + default slot ready for tenant {tenant_id}"
        );

        // Step 2b: Create city-prefixed tags on the directory's tenant
        // Listing tags — these define the business tiers available in the directory
        let listing_tags: Vec<(&str, &str)> = vec![
            ("featured", "#f59e0b"),
            ("listed", "#6b7280"),
            ("premium", "#8b5cf6"),
            ("sponsors", "#10b981"),
        ];

        let tenant_id_str = tenant_id.to_string();
        let city_name_used = city_name.clone();

        for (tag_type, color) in &listing_tags {
            let full_name = format!(
                "{}-{}",
                city_name_used.to_lowercase().replace(' ', "-"),
                tag_type
            );
            let _ = HTTP
                .post(format!("{}/api/internal/tags", base))
                .header("x-internal-key", &key)
                .json(&json!({
                    "tenant_id": tenant_id_str.as_str(),
                    "name": &full_name,
                    "color": color,
                }))
                .send()
                .await;
        }

        // Step 2c: Create ZaarHub tracking tags on the parent tenant
        // Uses CoreSwift API; the tenants table is in the coreswift database, not multidirectory
        let zaarhub_tenant_id: Option<Uuid> = find_tenant_by_slug("zaarhub").await.unwrap_or(None);

        if let Some(zh_tid) = zaarhub_tenant_id {
            let zh_tid_str = zh_tid.to_string();
            let zh_prefix = prefix.trim_end_matches('-').to_string();
            let zh_tags: Vec<(&str, &str)> = vec![
                ("fb-zh", "#3b82f6"),
                ("biz-zh-interested", "#3b82f6"),
                ("biz-zh-qualified", "#22c55e"),
                ("nl-zh", "#ec4899"),
                ("outofarea-zh", "#ef4444"),
                ("sponsor-zh", "#157D97"),
                ("unsub-zh", "#6b7280"),
            ];

            for (suffix, color) in &zh_tags {
                let full_name = format!("{}-{}", zh_prefix, suffix);
                let _ = HTTP
                    .post(format!("{}/api/internal/tags", base))
                    .header("x-internal-key", &key)
                    .json(&json!({
                        "tenant_id": zh_tid_str.as_str(),
                        "name": &full_name,
                        "color": color,
                    }))
                    .send()
                    .await;
            }

            tracing::info!(
                "[provision] ZaarHub tracking tags created for '{prefix}' on parent tenant"
            );
        }

        tracing::info!("[provision] All city tags created for '{prefix}'");
    } else {
        tracing::warn!("[provision] No CoreSwift tenant found for directory {directory_id} — skipping booking/tags");
    }

    Ok(prefix)
}
// ─────────────────────────────────────────────────────────────────────────────
// ─────────────────────────────────────────────────────────────────────────────
// ─────────────────────────────────────────────────────────────────────────────
// Loyalty / Directory → CoreSwift drill-down (Phase 2a)
//
// David's model:
//   - Directory = STANDALONE or part of a NETWORK (ZaarHub = network of directories).
//   - 3 participant types per directory, each flowing into its OWN CoreSwift list:
//       users/customers, businesses, suppliers  (CoreSwift = backend comms hub).
//   - Surveys/quizzes from IQS, Loyalty, or the directory itself assign TAGS,
//     which must propagate into CoreSwift against the same contact.
//
// All pushes go through CoreSwift's EXTERNAL personal-key API (/api/external/contacts)
// which supports: free-text `company`+`title`, email upsert, `list_id` membrship,
// `tags[]` (auto-create + idempotent assign), and `fields{}` auto-provisioning.
// ─────────────────────────────────────────────────────────────────────────────

/// Typed CoreSwift connection resolved for a directory (with network fallback).
#[derive(Clone)]
pub struct CoreSwiftConn {
    pub tenant_id: Uuid,
    pub api_key: String,
    pub base_url: String,
    pub users_list_id: Option<Uuid>,
    pub businesses_list_id: Option<Uuid>,
    pub suppliers_list_id: Option<Uuid>,
}

/// Resolve the per-directory CoreSwift connection + typed lists.
/// Directory-level wins; falls back to parent network (shared tenant networks).
pub async fn resolve_cs_conn(db: &PgPool, directory_id: Uuid) -> Result<CoreSwiftConn, String> {
    let row = sqlx::query_as::<_, (
        Option<Uuid>,          // dir tenant
        Option<Uuid>,          // network_id
        Option<Vec<u8>>,       // dir key
        Option<String>,        // dir base_url
        Option<Uuid>,          // dir users list
        Option<Uuid>,          // dir businesses list
        Option<Uuid>,          // dir suppliers list
        Option<Uuid>,          // net tenant
        Option<Vec<u8>>,       // net key
        Option<String>,        // net base_url
        Option<Uuid>,          // net users list
        Option<Uuid>,          // net businesses list
        Option<Uuid>,          // net suppliers list
    )>(
        r#"SELECT d.coreswift_tenant_id, d.network_id,
                  d.coreswift_personal_key_encrypted, d.coreswift_base_url,
                  d.coreswift_list_id_users, d.coreswift_list_id_businesses, d.coreswift_list_id_suppliers,
                  n.coreswift_tenant_id,
                  n.coreswift_personal_key_encrypted, n.coreswift_base_url,
                  n.coreswift_list_id_users, n.coreswift_list_id_businesses, n.coreswift_list_id_suppliers
           FROM directories d
           LEFT JOIN networks n ON n.id = d.network_id
           WHERE d.id = $1"#
    )
    .bind(directory_id)
    .fetch_optional(db)
    .await
    .map_err(|e| format!("DB error resolving CoreSwift conn: {e}"))?
    .ok_or_else(|| format!("Directory {directory_id} not found"))?;

    let (
        dir_tid,
        _net,
        dir_key,
        dir_base,
        dir_ul,
        dir_bl,
        dir_sl,
        net_tid,
        net_key,
        net_base,
        net_ul,
        net_bl,
        net_sl,
    ) = row;

    // Tenant: dir first, then net
    let tenant_id = dir_tid
        .or(net_tid)
        .ok_or_else(|| format!("No CoreSwift tenant provisioned for directory {directory_id}"))?;

    // Key: dir first, then net. A missing personal key is NOT an error any more — the
    // tenant + list link alone drives the internal-API push (the same mechanism the claim
    // and newsletter pushes already use). The `csk_` personal key is only needed for the
    // field-mapping path (`/api/external/contacts`), so a directory can connect, receive
    // its signups and carry the identity BEFORE anyone pastes a key.
    let (enc_key, base_url) = match (&dir_key, &dir_base) {
        (Some(k), b) => (
            Some(k.clone()),
            b.clone()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(coreswift_url),
        ),
        (None, _) => (
            net_key.clone(),
            net_base
                .clone()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(coreswift_url),
        ),
    };

    // Decrypt the stored personal key with the app's enc:v1 helper (the same path every
    // other BYOK credential uses). A row we cannot decrypt counts as "no key": the
    // ciphertext must never go on the wire.
    let api_key = match enc_key {
        Some(bytes) if !bytes.is_empty() => {
            let stored = String::from_utf8_lossy(&bytes).to_string();
            crate::security::provider_key_crypto::decrypt_for_use(db, &stored, "coreswift")
                .await
                .unwrap_or_default()
        }
        _ => String::new(),
    };

    // Lists: dir first, then net fallback
    let users_list_id = dir_ul.or(net_ul);
    let businesses_list_id = dir_bl.or(net_bl);
    let suppliers_list_id = dir_sl.or(net_sl);

    Ok(CoreSwiftConn {
        tenant_id,
        api_key,
        base_url,
        users_list_id,
        businesses_list_id,
        suppliers_list_id,
    })
}

/// Participant classification → target list id.
#[derive(Clone, Copy, PartialEq)]
pub enum ParticipantType {
    User,
    Business,
    Supplier,
}

impl ParticipantType {
    fn list_id(&self, conn: &CoreSwiftConn) -> Option<Uuid> {
        match self {
            ParticipantType::User => conn.users_list_id,
            ParticipantType::Business => conn.businesses_list_id,
            ParticipantType::Supplier => conn.suppliers_list_id,
        }
    }
    fn tag(&self) -> &'static str {
        match self {
            ParticipantType::User => "directory-user",
            ParticipantType::Business => "directory-business",
            ParticipantType::Supplier => "directory-supplier",
        }
    }
}

/// POST to CoreSwift /api/external/contacts using the personal key.
/// Returns the hub's contact id (201 body `{ id, ... }`).
async fn push_external_contact(
    conn: &CoreSwiftConn,
    body: serde_json::Value,
) -> Result<Uuid, String> {
    if conn.api_key.is_empty() {
        return Err(
            "no CoreSwift personal key is stored for this connection — the external ".to_string()
                + "field-mapping path needs a csk_ key from CoreSwift's Integration Center",
        );
    }
    let resp = HTTP
        .post(format!("{}/api/external/contacts", conn.base_url))
        .header("Authorization", format!("Bearer {}", conn.api_key))
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("CoreSwift external contact push failed: {e}"))?;

    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!(
            "CoreSwift external contact returned {status}: {text}"
        ));
    }
    let id = serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|v| v.get("id").and_then(|i| i.as_str()).map(str::to_string))
        .and_then(|s| Uuid::parse_str(&s).ok());
    id.ok_or_else(|| format!("CoreSwift external contact returned {status} without an id: {text}"))
}

/// Build the base external-contact body with list + type tag + session tags.
fn build_contact_body(
    conn: &CoreSwiftConn,
    ptype: ParticipantType,
    extra_tags: &[String],
) -> serde_json::Map<String, serde_json::Value> {
    let mut body = serde_json::Map::new();
    if let Some(lid) = ptype.list_id(conn) {
        body.insert("list_id".into(), serde_json::json!(lid.to_string()));
    }
    let mut tags: Vec<String> = vec![ptype.tag().to_string(), "source:multidirectory".to_string()];
    tags.extend(extra_tags.iter().cloned());
    body.insert("tags".into(), serde_json::json!(tags));
    body.insert("source_app".into(), serde_json::json!("multidirectory"));
    body
}

/// Push a loyalty member (consumer visitor) into CoreSwift CRM.
/// classification = User (customers list) + loyalty tags + loyalty state as custom fields.
pub async fn push_loyalty_member(
    db: &PgPool,
    directory_id: Uuid,
    member_id: Uuid,
) -> Result<(), String> {
    let row = sqlx::query_as::<_, (
        String, // visitor name
        String, // email
        Option<String>, // phone
        i32,    // points_balance
        i32,    // lifetime_points
        Option<String>, // tier name
        chrono::DateTime<chrono::Utc>, // member_since
        Option<chrono::DateTime<chrono::Utc>>, // last_checkin_at
        i32,    // total_checkins
        i32,    // current_streak
        Option<String>, // referral_code
        i32,    // total_referrals
        Option<chrono::NaiveDate>, // birthday
        String, // program name
    )>(
        r#"SELECT
             COALESCE(va.name, ''),
             va.email,
             va.phone,
             m.points_balance,
             m.lifetime_points,
             t.name AS tier_name,
             m.member_since,
             m.last_checkin_at,
             (SELECT COUNT(*) FROM loyalty_checkins c WHERE c.member_id = m.id)::int AS total_checkins,
             m.current_streak,
             m.referral_code,
             m.total_referrals,
             m.birthday,
             p.name AS program_name
           FROM loyalty_members m
           JOIN visitor_accounts va ON va.id = m.visitor_account_id
           JOIN loyalty_programs p ON p.id = m.program_id
           LEFT JOIN loyalty_tiers t ON t.id = m.tier_id
           WHERE m.id = $1"#,
    )
    .bind(member_id)
    .fetch_optional(db)
    .await
    .map_err(|e| format!("DB error loading loyalty member: {e}"))?
    .ok_or_else(|| format!("Loyalty member {member_id} not found"))?;

    let (
        name,
        email,
        phone,
        points_balance,
        lifetime_points,
        tier_name,
        member_since,
        last_checkin_at,
        total_checkins,
        current_streak,
        referral_code,
        total_referrals,
        birthday,
        program_name,
    ) = row;
    let (first_name, last_name) = split_name(&name);

    let conn = resolve_cs_conn(db, directory_id).await?;

    let mut fields = serde_json::Map::new();
    fields.insert("points_balance".into(), serde_json::json!(points_balance));
    fields.insert("lifetime_points".into(), serde_json::json!(lifetime_points));
    fields.insert("total_checkins".into(), serde_json::json!(total_checkins));
    fields.insert("current_streak".into(), serde_json::json!(current_streak));
    fields.insert("total_referrals".into(), serde_json::json!(total_referrals));
    fields.insert(
        "member_since".into(),
        serde_json::json!(member_since.format("%Y-%m-%d").to_string()),
    );
    if let Some(t) = &tier_name {
        fields.insert("tier".into(), serde_json::json!(t));
    }
    if let Some(lc) = &last_checkin_at {
        fields.insert(
            "last_checkin_at".into(),
            serde_json::json!(lc.format("%Y-%m-%d").to_string()),
        );
    }
    if let Some(rc) = &referral_code {
        fields.insert("referral_code".into(), serde_json::json!(rc));
    }
    if let Some(bd) = &birthday {
        fields.insert(
            "birthday".into(),
            serde_json::json!(bd.format("%Y-%m-%d").to_string()),
        );
    }
    fields.insert("loyalty_program".into(), serde_json::json!(program_name));

    let mut body = build_contact_body(
        &conn,
        ParticipantType::User,
        &["loyalty-member".to_string()],
    );
    body.insert("first_name".into(), serde_json::json!(first_name));
    body.insert("last_name".into(), serde_json::json!(last_name));
    body.insert("email".into(), serde_json::json!(email));
    body.insert("phone".into(), serde_json::json!(phone));
    body.insert("fields".into(), serde_json::json!(fields));

    push_external_contact(&conn, serde_json::Value::Object(body)).await?;
    tracing::info!("[coreswift] Pushed loyalty member {member_id} ({name}) to CoreSwift");
    Ok(())
}

/// Split a full name into (first_name, last_name).
fn split_name(full: &str) -> (String, String) {
    let trimmed = full.trim();
    if trimmed.is_empty() {
        return ("Loyalty".to_string(), "Member".to_string());
    }
    let mut parts = trimmed.split_whitespace();
    let first = parts.next().unwrap_or("").to_string();
    let last = parts.collect::<Vec<_>>().join(" ");
    (first, last)
}

// ─────────────────────────────────────────────────────────────────────────────
// Inbound lead push — fleet standard R2: data flows DOWNWARD into CoreSwift
// ─────────────────────────────────────────────────────────────────────────────
//
// MultiDirectory is CAPTURE software: a directory enquiry, a visitor booking
// request or an enrichment-created lead IS a lead. CoreSwift is the hub and the
// single home for every lead, so the real capture events push their lead into the
// tenant's CoreSwift account through the hub's external API
// (`POST /api/external/contacts`, `Authorization: Bearer csk_…`).
//
// This reuses THIS module's connection + HTTP layer ([`push_external_contact`]) —
// there is deliberately no second CoreSwift client in the app.
//
// Connection resolution (tenant BYOK first, never env-only):
//   1. `provider_keys` row for provider `coreswift` belonging to the tenant that
//      owns the capture (the row the Integration Center writes): explicit tenant
//      → directory owner → parent-network owner → MultiDirectory platform tenant.
//   2. the pre-existing directory/network-level key
//      (`directories.coreswift_personal_key_encrypted` via [`resolve_cs_conn`]) so
//      loyalty / claim / newsletter pushes keep working unchanged.
//   3. nothing → the capture SUCCEEDS locally and the push is skipped quietly
//      (log lines only, never a user-visible error).
//
// Base-URL resolution order (fleet standard, never hardcode-only):
//   provider_keys.base_url → integration_provider_presets.base_url → CORESWIFT_URL → default.

/// A lead captured by MultiDirectory, on its way to the CoreSwift hub.
#[derive(Debug, Clone, Default)]
pub struct LeadPayload {
    pub email: Option<String>,
    pub phone: Option<String>,
    /// Full name — split into first/last when those are not given.
    pub name: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub company: Option<String>,
    pub title: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub address_line1: Option<String>,
    pub notes: Option<String>,
    /// Hub list to put the contact in (optional).
    pub list_id: Option<Uuid>,
    /// Hub tags (idempotent; auto-created on the hub side).
    pub tags: Vec<String>,
    /// Extra key/values — the hub auto-provisions them as per-tenant custom fields.
    pub fields: serde_json::Map<String, Value>,
}

impl LeadPayload {
    /// The hub rejects a body with none of first_name / email / phone, so a lead
    /// with no way to be identified is skipped rather than sent to fail.
    fn has_identity(&self) -> bool {
        fn nonempty(v: &Option<String>) -> bool {
            v.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false)
        }
        nonempty(&self.email) || nonempty(&self.phone) || nonempty(&self.name)
    }
}

/// Step 2 of the base-URL resolution order.
async fn preset_base_url(db: &PgPool, provider: &str) -> Option<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT base_url FROM integration_provider_presets \
         WHERE key = $1 AND is_active = true AND base_url <> '' LIMIT 1",
    )
    .bind(provider)
    .fetch_optional(db)
    .await
    .ok()
    .flatten()
}

/// The typed CoreSwift lists already recorded for a directory (informational).
async fn directory_lists(
    db: &PgPool,
    directory_id: Option<Uuid>,
) -> (Option<Uuid>, Option<Uuid>, Option<Uuid>, Option<Uuid>) {
    let Some(dir) = directory_id else {
        return (None, None, None, None);
    };
    sqlx::query_as::<_, (Option<Uuid>, Option<Uuid>, Option<Uuid>, Option<Uuid>)>(
        "SELECT coreswift_list_id_users, coreswift_list_id_businesses, \
                coreswift_list_id_suppliers, coreswift_tenant_id \
         FROM directories WHERE id = $1",
    )
    .bind(dir)
    .fetch_optional(db)
    .await
    .ok()
    .flatten()
    .unwrap_or((None, None, None, None))
}

/// Tenant candidates for a capture, in priority order.
async fn lead_tenant_candidates(
    db: &PgPool,
    tenant_id: Option<Uuid>,
    directory_id: Option<Uuid>,
) -> Vec<Uuid> {
    let mut out: Vec<Uuid> = Vec::new();
    fn add(cand: Option<Uuid>, out: &mut Vec<Uuid>) {
        if let Some(c) = cand {
            if !out.contains(&c) {
                out.push(c);
            }
        }
    }

    add(tenant_id, &mut out);

    if let Some(dir) = directory_id {
        let row = sqlx::query_as::<_, (Option<Uuid>, Option<Uuid>)>(
            r#"SELECT u.tenant_id, nu.tenant_id
               FROM directories d
               LEFT JOIN users u ON u.id = d.owner_id
               LEFT JOIN networks n ON n.id = d.network_id
               LEFT JOIN users nu ON nu.id = n.owner_id
               WHERE d.id = $1"#,
        )
        .bind(dir)
        .fetch_optional(db)
        .await
        .ok()
        .flatten();
        if let Some((owner_tid, net_tid)) = row {
            add(owner_tid, &mut out);
            add(net_tid, &mut out);
        }
    }

    // MultiDirectory is platform-operated: the Admin Panel Integration Center
    // writes provider_keys under the platform tenant (the same place the
    // google_places / mailgun rows live), so it is a real tenant candidate.
    add(Some(crate::system_tenant::system_tenant_uuid()), &mut out);
    add(Some(Uuid::nil()), &mut out);
    out
}

/// Resolve the CoreSwift hub connection a capture event must push through.
/// `Ok(None)` = the tenant has not connected CoreSwift → capture proceeds locally.
///
/// Order: the NATIVE per-directory / per-network link first (David's model — the linking
/// unit is a network or a standalone directory), then the platform-level BYOK key held for
/// the caller's MD tenant.
pub async fn resolve_lead_conn(
    db: &PgPool,
    tenant_id: Option<Uuid>,
    directory_id: Option<Uuid>,
) -> Result<Option<CoreSwiftConn>, String> {
    if let Some(dir) = directory_id {
        if let Ok(conn) = resolve_cs_conn(db, dir).await {
            return Ok(Some(conn));
        }
    }

    for cand in lead_tenant_candidates(db, tenant_id, directory_id).await {
        let row = sqlx::query_as::<_, (String, Option<String>)>(
            r#"SELECT api_key, base_url
               FROM provider_keys
               WHERE tenant_id = $1 AND provider = 'coreswift' AND is_active = true
               ORDER BY is_default DESC, updated_at DESC
               LIMIT 1"#,
        )
        .bind(cand)
        .fetch_optional(db)
        .await
        .map_err(|e| format!("DB error resolving CoreSwift key: {e}"))?;

        if let Some((stored_key, base_url)) = row {
            // The credential is enc:v1 ciphertext at rest — decrypt with the env-only master key
            // before it goes on the wire. A row we cannot decrypt is treated as not connected
            // (never push ciphertext to the hub) and the next candidate is tried.
            let Some(api_key) =
                crate::security::provider_key_crypto::decrypt_for_use(db, &stored_key, "coreswift")
                    .await
            else {
                continue;
            };
            let base = base_url
                .filter(|s| !s.trim().is_empty())
                .or(preset_base_url(db, "coreswift").await)
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(coreswift_url);
            let (ul, bl, sl, hub_tenant) = directory_lists(db, directory_id).await;
            return Ok(Some(CoreSwiftConn {
                tenant_id: hub_tenant.unwrap_or(cand),
                api_key,
                base_url: base,
                users_list_id: ul,
                businesses_list_id: bl,
                suppliers_list_id: sl,
            }));
        }
    }

    // Legacy path: directory/network-level key already on the directories row.
    if let Some(dir) = directory_id {
        if let Ok(conn) = resolve_cs_conn(db, dir).await {
            return Ok(Some(conn));
        }
    }

    Ok(None)
}

/// `GET {hub}/api/external/lists` — the tenant's CoreSwift lists (picker proxy).
pub async fn hub_lists(conn: &CoreSwiftConn) -> Result<Value, String> {
    if conn.api_key.is_empty() {
        return Err(
            "this connection has no personal key — the list picker needs a csk_ key from \
             CoreSwift's Integration Center"
                .to_string(),
        );
    }
    let resp = HTTP
        .get(format!("{}/api/external/lists", conn.base_url))
        .header("Authorization", format!("Bearer {}", conn.api_key))
        .send()
        .await
        .map_err(|e| format!("CoreSwift lists request failed: {e}"))?;

    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("CoreSwift lists returned {status}: {text}"));
    }
    serde_json::from_str::<Value>(&text).map_err(|e| format!("CoreSwift lists: bad JSON: {e}"))
}

// ─────────────────────────────────────────────────────────────────────────────
// Dispatch doors — the directory side of the CoreSwift dispatch contract.
//
// CoreSwift exposes a SEPARATE dispatch surface at `{base}/api/v1`:
//   * GET  /api/v1/contractors — the subcontractor list (answers EMPTY while OFF)
//   * POST /api/v1/jobs         — create a job from a booking (idempotent per booking id)
//   * GET  /api/v1/jobs/:id     — one job's status
// While the account's dispatch is switched OFF the job doors answer
// 503 "Dispatch is not switched on for this account yet." and the contractor list
// answers empty. These helpers keep that OFF state DISTINCT from a failure, so the
// admin tab can say "not switched on yet" instead of a generic error.
// ─────────────────────────────────────────────────────────────────────────────

/// Why a dispatch door call did not hand back data.
#[derive(Debug, Clone)]
pub enum DispatchOutcome {
    /// CoreSwift answered and returned data (the parsed JSON).
    Data(Value),
    /// CoreSwift's dispatch doors are switched OFF for this account (503, the off
    /// body, or an empty contractor list) — a state to surface, not an error.
    Off,
    /// CoreSwift answered 404 — the id asked about does not exist in this workspace
    /// (an id in another workspace is hidden the same way, so it cannot be probed).
    NotFound,
    /// The call could not be made or returned something unexpected.
    Error(String),
}

/// The literal CoreSwift's OFF body carries. Matching on it (case-insensitive) keeps
/// an OFF surface distinct even when it answers with a non-503 status.
const DISPATCH_OFF_MARKER: &str = "not switched on";

fn dispatch_url(conn: &CoreSwiftConn, path: &str) -> String {
    format!("{}{}", conn.base_url.trim_end_matches('/'), path)
}

async fn dispatch_get(conn: &CoreSwiftConn, path: &str) -> DispatchOutcome {
    let resp = match HTTP
        .get(dispatch_url(conn, path))
        .header("Authorization", format!("Bearer {}", conn.api_key))
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => return DispatchOutcome::Error(format!("CoreSwift dispatch unreachable: {e}")),
    };
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if status.as_u16() == 503 || text.to_ascii_lowercase().contains(DISPATCH_OFF_MARKER) {
        return DispatchOutcome::Off;
    }
    if status.as_u16() == 404 {
        return DispatchOutcome::NotFound;
    }
    if !status.is_success() {
        return DispatchOutcome::Error(format!(
            "CoreSwift dispatch {path} returned {status}: {}",
            truncate(&text, 200)
        ));
    }
    serde_json::from_str::<Value>(&text)
        .map(DispatchOutcome::Data)
        .unwrap_or_else(|e| {
            DispatchOutcome::Error(format!("CoreSwift dispatch {path}: bad JSON: {e}"))
        })
}

/// `GET /api/v1/contractors` — the subcontractor list. Empty (or 503) = OFF.
pub async fn list_contractors(conn: &CoreSwiftConn) -> DispatchOutcome {
    match dispatch_get(conn, "/api/v1/contractors").await {
        DispatchOutcome::Data(v) => {
            // CoreSwift answers `{ contractors: [...], count, dispatch_enabled }` — a
            // wrapped object, never a bare array. Empty (or dispatch_enabled:false) = OFF.
            let contractors = v
                .get("contractors")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let off = v.get("dispatch_enabled").and_then(Value::as_bool) == Some(false);
            // While OFF the contractor list answers EMPTY, not an error — surface it
            // as Off so the tab says "not switched on yet" rather than "0 contractors".
            if contractors.is_empty() || off {
                DispatchOutcome::Off
            } else {
                DispatchOutcome::Data(Value::Array(contractors))
            }
        }
        other => other,
    }
}

/// `POST /api/v1/jobs` — create a job from a booking (idempotent per booking id).
pub async fn create_job(conn: &CoreSwiftConn, body: &Value) -> DispatchOutcome {
    let resp = match HTTP
        .post(dispatch_url(conn, "/api/v1/jobs"))
        .header("Authorization", format!("Bearer {}", conn.api_key))
        .json(body)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => return DispatchOutcome::Error(format!("CoreSwift dispatch unreachable: {e}")),
    };
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if status.as_u16() == 503 || text.to_ascii_lowercase().contains(DISPATCH_OFF_MARKER) {
        return DispatchOutcome::Off;
    }
    if !status.is_success() {
        return DispatchOutcome::Error(format!(
            "CoreSwift dispatch POST /api/v1/jobs returned {status}: {}",
            truncate(&text, 200)
        ));
    }
    serde_json::from_str::<Value>(&text)
        .map(DispatchOutcome::Data)
        .unwrap_or_else(|e| {
            DispatchOutcome::Error(format!(
                "CoreSwift dispatch POST /api/v1/jobs: bad JSON: {e}"
            ))
        })
}

/// `GET /api/v1/jobs/:id` — one job's status.
pub async fn get_job(conn: &CoreSwiftConn, job_id: &str) -> DispatchOutcome {
    dispatch_get(conn, &format!("/api/v1/jobs/{job_id}")).await
}

/// `GET /api/v1/contractors/:id` — one subcontractor with their work numbers (jobs
/// given / finished, and the mean rating — null until somebody rates them, never 0).
pub async fn get_contractor(conn: &CoreSwiftConn, contractor_id: &str) -> DispatchOutcome {
    dispatch_get(conn, &format!("/api/v1/contractors/{contractor_id}")).await
}

/// `GET /api/v1/contractors/:id/jobs?limit=` — that subcontractor's jobs, newest
/// first, in the same shape as the job screen (same derived flags).
pub async fn get_contractor_jobs(
    conn: &CoreSwiftConn,
    contractor_id: &str,
    limit: Option<u32>,
) -> DispatchOutcome {
    let path = match limit {
        Some(n) => format!("/api/v1/contractors/{contractor_id}/jobs?limit={n}"),
        None => format!("/api/v1/contractors/{contractor_id}/jobs"),
    };
    dispatch_get(conn, &path).await
}

/// Build the hub contact body from a captured lead.
fn lead_body(conn: &CoreSwiftConn, lead: &LeadPayload) -> Value {
    let mut body = serde_json::Map::new();

    let explicit_first = lead
        .first_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let (first, last) = match explicit_first {
        Some(f) => (
            f,
            lead.last_name
                .clone()
                .unwrap_or_default()
                .trim()
                .to_string(),
        ),
        None => match lead
            .name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(full) => split_name(full),
            None => ("Lead".to_string(), String::new()),
        },
    };
    body.insert("first_name".into(), json!(first));
    body.insert("last_name".into(), json!(last));

    let mut put = |k: &str, v: &Option<String>| {
        if let Some(val) = v.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            body.insert(k.to_string(), json!(val));
        }
    };
    put("email", &lead.email);
    put("phone", &lead.phone);
    put("company", &lead.company);
    put("title", &lead.title);
    put("city", &lead.city);
    put("state", &lead.state);
    put("postal_code", &lead.postal_code);
    put("address_line1", &lead.address_line1);
    put("notes", &lead.notes);

    // Card B68: a mapped answer whose field name is one of the hub's BUILT-IN contact columns
    // is hoisted to the top level so it lands in the real column (not a look-alike custom
    // field). Anything else inside `fields` stays a per-tenant custom data point.
    const BUILTIN_CONTACT_KEYS: [&str; 16] = [
        "email",
        "phone",
        "first_name",
        "last_name",
        "company",
        "title",
        "job_title",
        "gender",
        "city",
        "state",
        "country",
        "postal_code",
        "address_line1",
        "address_line2",
        "notes",
        "source",
    ];
    let mut extra_fields = serde_json::Map::new();
    for (k, v) in &lead.fields {
        let key = k.to_ascii_lowercase();
        let sval = match v {
            Value::Null => None,
            Value::String(s) if s.trim().is_empty() => None,
            Value::String(s) => Some(s.clone()),
            other => Some(other.to_string()),
        };
        let Some(sval) = sval else { continue };
        if BUILTIN_CONTACT_KEYS.contains(&key.as_str()) {
            if !body.contains_key(&key) {
                body.insert(key, json!(sval));
            }
        } else {
            extra_fields.insert(k.clone(), json!(sval));
        }
    }

    if let Some(lid) = lead.list_id.or(conn.users_list_id) {
        body.insert("list_id".into(), json!(lid.to_string()));
    }

    let mut tags: Vec<String> = vec!["source:multidirectory".to_string()];
    for t in &lead.tags {
        if !t.trim().is_empty() && !tags.contains(t) {
            tags.push(t.trim().to_string());
        }
    }
    body.insert("tags".into(), json!(tags));
    body.insert("source_app".into(), json!("multidirectory"));
    if !extra_fields.is_empty() {
        body.insert("fields".into(), Value::Object(extra_fields));
    }

    Value::Object(body)
}

/// THE INBOUND PATH — push one captured lead into the tenant's CoreSwift account.
///
/// Two transports, one contract (the contact always lands in the linked tenant):
///   * a connection carrying a `csk_` personal key  → `POST /api/external/contacts`
///     (Bearer key; the hub stores `fields` as per-tenant data points — the field-mapping path
///     card B68 builds on);
///   * a connection with only the tenant + lists linked (no personal key yet) →
///     `POST /api/internal/contacts` + list membership, the same internal transport the
///     claim and newsletter pushes already use.
///
/// `Ok(Some(contact_id))` = pushed (a contact row exists on the hub)
/// `Ok(None)`             = nothing to push / no CoreSwift link for this capture
///                          (quiet skip — the capture already succeeded locally)
/// `Err(_)`               = a real hub/gateway failure worth surfacing in another layer
pub async fn push_lead_to_coreswift(
    db: &PgPool,
    tenant_id: Option<Uuid>,
    directory_id: Option<Uuid>,
    lead: LeadPayload,
) -> Result<Option<Uuid>, String> {
    if !lead.has_identity() {
        tracing::debug!("[coreswift] lead push skipped: no email/phone/name to identify it");
        return Ok(None);
    }

    // Same predicate as the claim path (t_f57a3ef3), applied at the SOURCE so every lead
    // fan-out (bookings, submissions, onboarding survey, entity sync) is covered and a new
    // caller cannot leak by accident. A reserved/fixture address is fleet machinery, never a
    // customer: no contact in the operator's CRM. The signup handlers classify with the
    // `X-Swift-Harness` marker too; here the address is the only signal available.
    if let Some(email) = lead.email.as_deref() {
        let origin = crate::probe_harness::classify_claim(None, email);
        if !origin.is_customer() {
            tracing::info!(
                "[lead] CoreSwift lead suppressed for {}: origin={}",
                email,
                origin.log_class()
            );
            return Ok(None);
        }
    }

    let Some(conn) = resolve_lead_conn(db, tenant_id, directory_id).await? else {
        tracing::debug!(
            "[coreswift] lead push skipped: CoreSwift not connected (tenant {:?}, directory {:?})",
            tenant_id,
            directory_id
        );
        return Ok(None);
    };

    let contact_id = if conn.api_key.is_empty() {
        // No personal key on this link: carry the identity across with the internal
        // transport so the contact still lands in the right tenant and list.
        let id = push_contact_internal(&conn, &lead).await?;
        tracing::info!(
            "[coreswift] lead pushed via the internal transport (tenant {}, list {:?})",
            conn.tenant_id,
            lead.list_id.or(conn.users_list_id)
        );
        id
    } else {
        let body = lead_body(&conn, &lead);
        push_external_contact(&conn, body).await?
    };

    tracing::info!(
        "[coreswift] lead pushed to CoreSwift hub ({}) for tenant {:?} / directory {:?} as contact {}",
        conn.base_url,
        tenant_id,
        directory_id,
        contact_id
    );
    Ok(Some(contact_id))
}

/// Internal transport: create the contact (tenant from the LINK, never from the caller) and
/// put it in the target list, then apply the tags. Returns the hub contact id.
///
/// The internal contacts endpoint stores no custom fields, so the answer set travels in
/// `notes` for now — an interim mapping until the questionnaire→data-point mapping (card B68)
/// writes real contact fields through the external API.
async fn push_contact_internal(conn: &CoreSwiftConn, lead: &LeadPayload) -> Result<Uuid, String> {
    let base = coreswift_url();
    let key = internal_key();

    let explicit_first = lead
        .first_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let (first, last) = match explicit_first {
        Some(f) => (
            f,
            lead.last_name
                .clone()
                .unwrap_or_default()
                .trim()
                .to_string(),
        ),
        None => match lead
            .name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(full) => split_name(full),
            None => ("Lead".to_string(), String::new()),
        },
    };

    let mut notes = lead.notes.clone().unwrap_or_default();
    if !lead.fields.is_empty() {
        let mut pairs: Vec<String> = lead
            .fields
            .iter()
            .filter_map(|(k, v)| match v {
                Value::Null => None,
                Value::String(s) if s.trim().is_empty() => None,
                Value::String(s) => Some(format!("{k}={s}")),
                other => Some(format!("{k}={other}")),
            })
            .collect();
        pairs.sort();
        if !pairs.is_empty() {
            if !notes.is_empty() {
                notes.push_str(" | ");
            }
            notes.push_str(&pairs.join("; "));
        }
    }

    let mut body = json!({
        "tenant_id": conn.tenant_id.to_string(),
        "first_name": first,
        "last_name": last,
        "notes": notes,
    });
    if let Some(email) = lead.email.as_deref().filter(|s| !s.trim().is_empty()) {
        body["email"] = json!(email);
    }
    if let Some(phone) = lead.phone.as_deref().filter(|s| !s.trim().is_empty()) {
        body["phone"] = json!(phone);
    }

    let resp = HTTP
        .post(format!("{base}/api/internal/contacts"))
        .header("x-internal-key", &key)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("CoreSwift internal contact create failed: {e}"))?;

    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!(
            "CoreSwift internal contact returned {status}: {text}"
        ));
    }
    let contact_id = serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|v| v.get("id").and_then(|i| i.as_str()).map(str::to_string))
        .and_then(|s| Uuid::parse_str(&s).ok())
        .ok_or_else(|| {
            format!("CoreSwift internal contact returned {status} without an id: {text}")
        })?;

    if let Some(list_id) = lead.list_id.or(conn.users_list_id) {
        let resp = HTTP
            .post(format!("{base}/api/internal/lists/{list_id}/members"))
            .header("x-internal-key", &key)
            .json(&json!({
                "tenant_id": conn.tenant_id.to_string(),
                "contact_id": contact_id.to_string(),
            }))
            .send()
            .await
            .map_err(|e| format!("CoreSwift list add failed: {e}"))?;
        let ls = resp.status();
        if !ls.is_success() {
            let b = resp.text().await.unwrap_or_default();
            tracing::warn!("[coreswift] list {list_id} add returned {ls}: {b}");
        }
    }

    // Tags: find-or-create on the hub, then assign. Bounded so one lead cannot fan out into
    // an unbounded number of round trips.
    for tag in lead.tags.iter().take(8) {
        let name = tag.trim();
        if name.is_empty() {
            continue;
        }
        let tag_id = match find_tag_by_name(conn.tenant_id, name).await {
            Ok(Some(id)) => Some(id),
            Ok(None) => create_tag_internal(conn.tenant_id, name, "#0ea5e9")
                .await
                .ok(),
            Err(e) => {
                tracing::warn!("[coreswift] tag lookup '{name}' failed: {e}");
                None
            }
        };
        if let Some(id) = tag_id {
            if let Err(e) = assign_contact_tag(conn.tenant_id, contact_id, id).await {
                tracing::warn!("[coreswift] tag assign '{name}' failed: {e}");
            }
        }
    }

    Ok(contact_id)
}

// ─────────────────────────────────────────────────────────────────────────────
// NATIVE LINK — the Admin Panel's connect / test / status / disconnect surface.
//
// David's model: the linking unit is a NETWORK or a STANDALONE DIRECTORY. A directory in a
// connected network inherits that network's account and carries its own per-city lists; a
// directory running on its own gets its own account. The link lives in the row itself —
// tenant id, base URL, an OPTIONAL personal key (encrypted at rest with the app's enc:v1
// helper) and the six typed list ids. Nothing is server-wide, nothing is hardcoded, and an
// unconfigured link is a quiet skip: never a panic, never a fake success.
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LinkScope {
    Network,
    Directory,
}

impl LinkScope {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "network" | "networks" => Some(Self::Network),
            "directory" | "directories" => Some(Self::Directory),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::Directory => "directory",
        }
    }

    /// The CALLER's own row in this scope. Named so every statement stays a compile-time literal
    /// (gate rule 5d) instead of splicing `table()` into a `format!`.
    fn read_link_sql(&self) -> &'static str {
        match self {
            Self::Network => READ_LINK_NETWORK,
            Self::Directory => READ_LINK_DIRECTORY,
        }
    }

    fn save_link_sql(&self) -> &'static str {
        match self {
            Self::Network => SAVE_LINK_NETWORK,
            Self::Directory => SAVE_LINK_DIRECTORY,
        }
    }

    fn clear_link_sql(&self) -> &'static str {
        match self {
            Self::Network => CLEAR_LINK_NETWORK,
            Self::Directory => CLEAR_LINK_DIRECTORY,
        }
    }
}

/// The six list columns plus the tenant/base/key state, selected identically from both tables.
/// Published as a MACRO, not a `const`, because `concat!` needs a LITERAL: that is what lets the
/// statements below be assembled entirely at compile time (gate rule 5d — no statement text is
/// built at run time). MUST stay byte-identical to the literal it replaced.
macro_rules! link_columns {
    () => {
        "coreswift_tenant_id, coreswift_base_url, coreswift_key_prefix, \
     (coreswift_personal_key_encrypted IS NOT NULL \
      AND length(coreswift_personal_key_encrypted) > 0) AS key_configured, \
     coreswift_list_id_users, coreswift_list_id_businesses, coreswift_list_id_suppliers, \
     coreswift_list_id_sponsors, coreswift_list_id_claimed, coreswift_list_id_newsletter"
    };
}

/// One COMPLETE compile-time statement per side of `LinkScope` — the table name is chosen by a
/// literal match, never spliced into a `format!` at run time.
const READ_LINK_NETWORK: &str = concat!(
    "SELECT name, ",
    link_columns!(),
    " FROM networks WHERE id = $1"
);
const READ_LINK_DIRECTORY: &str = concat!(
    "SELECT name, ",
    link_columns!(),
    " FROM directories WHERE id = $1"
);

const SAVE_LINK_NETWORK: &str = "UPDATE networks SET \
           coreswift_tenant_id = $2, \
           coreswift_base_url = COALESCE($3, coreswift_base_url), \
           coreswift_personal_key_encrypted = COALESCE($4::bytea, coreswift_personal_key_encrypted), \
           coreswift_key_prefix = COALESCE($5, coreswift_key_prefix), \
           coreswift_list_id_users = COALESCE($6::uuid, coreswift_list_id_users), \
           coreswift_list_id_businesses = COALESCE($7::uuid, coreswift_list_id_businesses), \
           coreswift_list_id_suppliers = COALESCE($8::uuid, coreswift_list_id_suppliers), \
           coreswift_list_id_sponsors = COALESCE($9::uuid, coreswift_list_id_sponsors), \
           coreswift_list_id_claimed = COALESCE($10::uuid, coreswift_list_id_claimed), \
           coreswift_list_id_newsletter = COALESCE($11::uuid, coreswift_list_id_newsletter) \
         WHERE id = $1";
const SAVE_LINK_DIRECTORY: &str = "UPDATE directories SET \
           coreswift_tenant_id = $2, \
           coreswift_base_url = COALESCE($3, coreswift_base_url), \
           coreswift_personal_key_encrypted = COALESCE($4::bytea, coreswift_personal_key_encrypted), \
           coreswift_key_prefix = COALESCE($5, coreswift_key_prefix), \
           coreswift_list_id_users = COALESCE($6::uuid, coreswift_list_id_users), \
           coreswift_list_id_businesses = COALESCE($7::uuid, coreswift_list_id_businesses), \
           coreswift_list_id_suppliers = COALESCE($8::uuid, coreswift_list_id_suppliers), \
           coreswift_list_id_sponsors = COALESCE($9::uuid, coreswift_list_id_sponsors), \
           coreswift_list_id_claimed = COALESCE($10::uuid, coreswift_list_id_claimed), \
           coreswift_list_id_newsletter = COALESCE($11::uuid, coreswift_list_id_newsletter) \
         WHERE id = $1";

const CLEAR_LINK_NETWORK: &str = "UPDATE networks SET \
           coreswift_tenant_id = NULL, coreswift_base_url = NULL, \
           coreswift_personal_key_encrypted = NULL, coreswift_key_prefix = NULL, \
           coreswift_list_id_users = NULL, coreswift_list_id_businesses = NULL, \
           coreswift_list_id_suppliers = NULL, coreswift_list_id_sponsors = NULL, \
           coreswift_list_id_claimed = NULL, coreswift_list_id_newsletter = NULL, \
           coreswift_tag_claimed = NULL \
         WHERE id = $1";
const CLEAR_LINK_DIRECTORY: &str = "UPDATE directories SET \
           coreswift_tenant_id = NULL, coreswift_base_url = NULL, \
           coreswift_personal_key_encrypted = NULL, coreswift_key_prefix = NULL, \
           coreswift_list_id_users = NULL, coreswift_list_id_businesses = NULL, \
           coreswift_list_id_suppliers = NULL, coreswift_list_id_sponsors = NULL, \
           coreswift_list_id_claimed = NULL, coreswift_list_id_newsletter = NULL, \
           coreswift_tag_claimed = NULL \
         WHERE id = $1";

// Card line 97 — the claimed-business TAG is its own column, updated separately from the
// six list ids above (the tag is a text name, not a uuid). Compile-time literals (gate 5d).
const SAVE_TAG_NETWORK: &str = "UPDATE networks SET coreswift_tag_claimed = $1 WHERE id = $2";
const SAVE_TAG_DIRECTORY: &str = "UPDATE directories SET coreswift_tag_claimed = $1 WHERE id = $2";
const READ_TAG_NETWORK: &str = "SELECT coreswift_tag_claimed FROM networks WHERE id = $1";
const READ_TAG_DIRECTORY: &str = "SELECT coreswift_tag_claimed FROM directories WHERE id = $1";

type LinkRow = (
    Option<Uuid>,
    Option<String>,
    Option<String>,
    bool,
    Option<Uuid>,
    Option<Uuid>,
    Option<Uuid>,
    Option<Uuid>,
    Option<Uuid>,
    Option<Uuid>,
);

fn uuid_of(v: &Value, key: &str) -> Option<Uuid> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|s| Uuid::parse_str(s).ok())
}

fn link_json(scope: LinkScope, id: Uuid, name: &str, row: &LinkRow) -> Value {
    json!({
        "scope": scope.as_str(),
        "id": id,
        "name": name,
        "linked_here": row.0.is_some(),
        "tenant_id": row.0,
        "base_url": row.1,
        "key_prefix": row.2,
        "key_configured": row.3,
        "lists": {
            "users": row.4,
            "businesses": row.5,
            "suppliers": row.6,
            "sponsors": row.7,
            "claimed": row.8,
            "newsletter": row.9,
        },
    })
}

async fn read_link_row(
    db: &PgPool,
    scope: LinkScope,
    id: Uuid,
) -> Result<Option<(String, LinkRow)>, String> {
    let row = sqlx::query(scope.read_link_sql())
        .bind(id)
        .fetch_optional(db)
        .await
        .map_err(|e| format!("DB error reading the CoreSwift link: {e}"))?;

    // Read by column NAME: the link row is wider than sqlx's tuple Decode set.
    let Some(row) = row else { return Ok(None) };
    let name: String = row
        .try_get("name")
        .map_err(|e| format!("DB error reading name: {e}"))?;
    let base_url: Option<String> = row
        .try_get("coreswift_base_url")
        .map_err(|e| format!("DB error reading coreswift_base_url: {e}"))?;
    let key_prefix: Option<String> = row
        .try_get("coreswift_key_prefix")
        .map_err(|e| format!("DB error reading coreswift_key_prefix: {e}"))?;
    let key_configured: bool = row
        .try_get("key_configured")
        .map_err(|e| format!("DB error reading key_configured: {e}"))?;
    let uuid_col = |name: &str| -> Result<Option<Uuid>, String> {
        row.try_get::<Option<Uuid>, _>(name)
            .map_err(|e| format!("DB error reading {name}: {e}"))
    };

    Ok(Some((
        name,
        (
            uuid_col("coreswift_tenant_id")?,
            base_url,
            key_prefix,
            key_configured,
            uuid_col("coreswift_list_id_users")?,
            uuid_col("coreswift_list_id_businesses")?,
            uuid_col("coreswift_list_id_suppliers")?,
            uuid_col("coreswift_list_id_sponsors")?,
            uuid_col("coreswift_list_id_claimed")?,
            uuid_col("coreswift_list_id_newsletter")?,
        ),
    )))
}

async fn parent_network_id(db: &PgPool, directory_id: Uuid) -> Option<Uuid> {
    sqlx::query_scalar::<_, Option<Uuid>>("SELECT network_id FROM directories WHERE id = $1")
        .bind(directory_id)
        .fetch_optional(db)
        .await
        .ok()
        .flatten()
        .flatten()
}

/// Read the configured claimed-business tag for one link (card line 97). `None` = no row or no
/// tag set (the claim push then falls back to the slug-derived name).
async fn read_claim_tag(db: &PgPool, scope: LinkScope, id: Uuid) -> Option<String> {
    let sql = match scope {
        LinkScope::Network => READ_TAG_NETWORK,
        LinkScope::Directory => READ_TAG_DIRECTORY,
    };
    sqlx::query_scalar::<_, Option<String>>(sql)
        .bind(id)
        .fetch_optional(db)
        .await
        .ok()
        .flatten()
        .flatten()
}

/// Read the connection state of one network or directory (what the Admin Panel's card shows).
/// `Ok(None)` = no such row. A directory reports both its own link and the network it inherits.
pub async fn link_status(db: &PgPool, scope: LinkScope, id: Uuid) -> Result<Option<Value>, String> {
    let Some((name, row)) = read_link_row(db, scope, id).await? else {
        return Ok(None);
    };
    let mut out = link_json(scope, id, &name, &row);
    if let Some(tag) = read_claim_tag(db, scope, id).await {
        out["claimed_tag"] = json!(tag);
    }

    if scope == LinkScope::Directory {
        if let Some(nid) = parent_network_id(db, id).await {
            if let Some((net_name, net_row)) = read_link_row(db, LinkScope::Network, nid).await? {
                out["effective_tenant_id"] = match row.0 {
                    Some(t) => json!(t),
                    None => json!(net_row.0),
                };
                let mut net_json = link_json(LinkScope::Network, nid, &net_name, &net_row);
                if let Some(t) = read_claim_tag(db, LinkScope::Network, nid).await {
                    net_json["claimed_tag"] = json!(t);
                }
                out["inherits_from"] = net_json;
                return Ok(Some(out));
            }
        }
        out["effective_tenant_id"] = json!(row.0);
    } else {
        out["effective_tenant_id"] = json!(row.0);
    }
    Ok(Some(out))
}

/// Connect (or update) a link. Lists that are not supplied keep their stored value, so the
/// panel can save the tenant first and pick lists afterwards. `Ok(None)` = no such row.
pub async fn save_link(
    db: &PgPool,
    scope: LinkScope,
    id: Uuid,
    tenant_id: Uuid,
    base_url: Option<String>,
    personal_key: Option<String>,
    lists: &Value,
    claimed_tag: Option<String>,
) -> Result<Option<Value>, String> {
    let plain_key = personal_key
        .as_deref()
        .map(str::trim)
        .filter(|k| !k.is_empty());

    let stored_key: Option<Vec<u8>> = match plain_key {
        Some(k) => Some(
            crate::security::provider_key_crypto::encrypt_for_storage(db, k)
                .await
                .map_err(|e| format!("could not encrypt the CoreSwift key: {e}"))?
                .into_bytes(),
        ),
        None => None,
    };
    let prefix: Option<String> = plain_key.map(|k| k.chars().take(12).collect());

    let res = sqlx::query(scope.save_link_sql())
        .bind(id)
        .bind(tenant_id)
        .bind(base_url.as_deref().map(str::trim).filter(|s| !s.is_empty()))
        .bind(&stored_key)
        .bind(&prefix)
        .bind(uuid_of(lists, "users"))
        .bind(uuid_of(lists, "businesses"))
        .bind(uuid_of(lists, "suppliers"))
        .bind(uuid_of(lists, "sponsors"))
        .bind(uuid_of(lists, "claimed"))
        .bind(uuid_of(lists, "newsletter"))
        .execute(db)
        .await
        .map_err(|e| format!("DB error saving the CoreSwift link: {e}"))?;

    if res.rows_affected() == 0 {
        return Ok(None);
    }

    // Card line 97 — persist the claimed-business TAG (text) when the panel supplied it. Empty
    // clears it back to the slug-derived fallback; absent leaves the stored value untouched.
    if let Some(tag) = claimed_tag.as_ref() {
        let trimmed = tag.trim();
        let value: Option<&str> = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        };
        let sql = match scope {
            LinkScope::Network => SAVE_TAG_NETWORK,
            LinkScope::Directory => SAVE_TAG_DIRECTORY,
        };
        sqlx::query(sql)
            .bind(value)
            .bind(id)
            .execute(db)
            .await
            .map_err(|e| format!("DB error saving the CoreSwift claim tag: {e}"))?;
    }

    tracing::info!(
        "[coreswift] link saved for {} {id} (tenant {tenant_id}, key {})",
        scope.as_str(),
        if stored_key.is_some() {
            "set"
        } else {
            "unchanged"
        }
    );
    link_status(db, scope, id).await
}

/// Disconnect: clear every link column on this row. A directory inside a connected network
/// falls back to inheriting the network again — that is the documented behaviour.
pub async fn clear_link(db: &PgPool, scope: LinkScope, id: Uuid) -> Result<bool, String> {
    let res = sqlx::query(scope.clear_link_sql())
        .bind(id)
        .execute(db)
        .await
        .map_err(|e| format!("DB error clearing the CoreSwift link: {e}"))?;
    tracing::info!("[coreswift] link cleared for {} {id}", scope.as_str());
    Ok(res.rows_affected() > 0)
}

/// The effective connection of one link, network-level included.
pub async fn conn_for_link(
    db: &PgPool,
    scope: LinkScope,
    id: Uuid,
) -> Result<Option<CoreSwiftConn>, String> {
    match scope {
        LinkScope::Directory => Ok(resolve_cs_conn(db, id).await.ok()),
        LinkScope::Network => {
            let row = sqlx::query_as::<
                _,
                (
                    Option<Uuid>,
                    Option<String>,
                    Option<Vec<u8>>,
                    Option<Uuid>,
                    Option<Uuid>,
                    Option<Uuid>,
                ),
            >(
                "SELECT coreswift_tenant_id, coreswift_base_url, \
                        coreswift_personal_key_encrypted, coreswift_list_id_users, \
                        coreswift_list_id_businesses, coreswift_list_id_suppliers \
                 FROM networks WHERE id = $1",
            )
            .bind(id)
            .fetch_optional(db)
            .await
            .map_err(|e| format!("DB error reading the CoreSwift connection: {e}"))?;

            let Some((tenant, base, key, ul, bl, sl)) = row else {
                return Ok(None);
            };
            let Some(tenant_id) = tenant else {
                return Ok(None);
            };
            let api_key = match key {
                Some(bytes) if !bytes.is_empty() => {
                    let stored = String::from_utf8_lossy(&bytes).to_string();
                    crate::security::provider_key_crypto::decrypt_for_use(db, &stored, "coreswift")
                        .await
                        .unwrap_or_default()
                }
                _ => String::new(),
            };
            let base_url = match base.filter(|s| !s.is_empty()) {
                Some(b) => b,
                None => match preset_base_url(db, "coreswift").await {
                    Some(b) => b,
                    None => coreswift_url(),
                },
            };
            Ok(Some(CoreSwiftConn {
                tenant_id,
                api_key,
                base_url,
                users_list_id: ul,
                businesses_list_id: bl,
                suppliers_list_id: sl,
            }))
        }
    }
}

/// A REAL probe: personal-key connections list their lists through the external API; a
/// tenant-only link proves reachability + that the tenant exists through the internal API
/// (the same one every push uses). Never reports `ok: true` for an unreachable hub.
pub async fn probe_conn(conn: &CoreSwiftConn) -> Result<Value, String> {
    let base = conn.base_url.clone();
    if !conn.api_key.is_empty() {
        return Ok(match hub_lists(conn).await {
            Ok(lists) => json!({
                "ok": true,
                "transport": "personal-key",
                "tenant_verified": true,
                "base_url": base,
                "lists": lists.get("lists").and_then(|l| l.as_array()).map(|a| a.len()).unwrap_or(0),
                "detail": "CoreSwift accepted the personal key — the tenant was verified.",
            }),
            Err(e) => json!({
                "ok": false,
                "transport": "personal-key",
                "tenant_verified": false,
                "base_url": base,
                "detail": e,
            }),
        });
    }

    let resp = HTTP
        .post(format!("{}/api/internal/tags/list", coreswift_url()))
        .header("x-internal-key", internal_key())
        .json(&json!({ "tenant_id": conn.tenant_id.to_string() }))
        .send()
        .await
        .map_err(|e| format!("CoreSwift probe failed: {e}"))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    // The internal endpoint validates the FLEET KEY, not the tenant: it answers `{"tags":[]}` for
    // ANY well-formed tenant_id (measured 2026-10-08 — three random uuids all returned 200). So a 2xx
    // here proves the hub is reachable and the key is accepted, and NOTHING about the tenant. Say so,
    // rather than reporting a connection the CRM would reject on the next push.
    Ok(json!({
        "ok": status.is_success(),
        "transport": "internal",
        "tenant_verified": false,
        "base_url": base,
        "status": status.as_u16(),
        "detail": if status.is_success() {
            "CoreSwift hub reachable and the fleet internal key is accepted; the tenant id was NOT verified (only a personal csk_ key verifies a tenant).".to_string()
        } else {
            text.chars().take(300).collect::<String>()
        },
    }))
}

/// The CoreSwift tenant a directory is linked to — its own, or its network's.
pub async fn resolve_directory_tenant(
    db: &PgPool,
    directory_id: Option<Uuid>,
    directory_slug: Option<&str>,
) -> Option<Uuid> {
    let row = sqlx::query_as::<_, (Option<Uuid>,)>(
        r#"SELECT COALESCE(d.coreswift_tenant_id, n.coreswift_tenant_id)
           FROM directories d
           LEFT JOIN networks n ON n.id = d.network_id
           WHERE d.id = $1 OR d.slug = $2
           ORDER BY (d.id = $1) DESC
           LIMIT 1"#,
    )
    .bind(directory_id)
    .bind(directory_slug)
    .fetch_optional(db)
    .await
    .ok()
    .flatten();
    row.and_then(|(t,)| t)
}

/// The platform's one connected network — the fallback for captures that carry no directory
/// (a B2B supplier registering on the community site, for example). Deliberately refuses to
/// guess once more than one network is connected: two accounts means the caller must say
/// which directory the capture belongs to.
pub async fn default_network_tenant(db: &PgPool) -> Option<Uuid> {
    let rows: Vec<Option<Uuid>> = sqlx::query_scalar::<_, Option<Uuid>>(
        "SELECT coreswift_tenant_id FROM networks WHERE coreswift_tenant_id IS NOT NULL LIMIT 2",
    )
    .fetch_all(db)
    .await
    .unwrap_or_default();
    let found: Vec<Uuid> = rows.into_iter().flatten().collect();
    match found.len() {
        1 => found.first().copied(),
        0 => None,
        _ => {
            tracing::warn!(
                "[coreswift] {} networks are connected — refusing to guess which account a \
                 directory-less capture belongs to",
                found.len()
            );
            None
        }
    }
}

/// The tenant a capture event pushes into: the directory's link, else the one connected
/// network. `None` = nothing is linked → the caller skips the push quietly.
pub async fn capture_tenant(
    db: &PgPool,
    directory_id: Option<Uuid>,
    directory_slug: Option<&str>,
) -> Option<Uuid> {
    match resolve_directory_tenant(db, directory_id, directory_slug).await {
        Some(t) => Some(t),
        None => default_network_tenant(db).await,
    }
}

/// The list a captured audience belongs in, resolved from the LINK (directory, else its
/// network, else the one connected network) — never from a hardcoded id.
pub async fn audience_list(
    db: &PgPool,
    directory_slug: Option<&str>,
    list_type: Option<&str>,
) -> Option<Uuid> {
    let kind = list_type
        .unwrap_or("subscribers")
        .trim()
        .to_ascii_lowercase();

    let row: Option<(
        Option<Uuid>,
        Option<Uuid>,
        Option<Uuid>,
        Option<Uuid>,
        Option<Uuid>,
        Option<Uuid>,
    )> = match directory_slug.map(str::trim).filter(|s| !s.is_empty()) {
        Some(slug) => sqlx::query_as(
            r#"SELECT COALESCE(d.coreswift_list_id_users, n.coreswift_list_id_users),
                      COALESCE(d.coreswift_list_id_businesses, n.coreswift_list_id_businesses),
                      COALESCE(d.coreswift_list_id_suppliers, n.coreswift_list_id_suppliers),
                      COALESCE(d.coreswift_list_id_newsletter, n.coreswift_list_id_newsletter),
                      COALESCE(d.coreswift_list_id_claimed, n.coreswift_list_id_claimed),
                      COALESCE(d.coreswift_list_id_sponsors, n.coreswift_list_id_sponsors)
               FROM directories d
               LEFT JOIN networks n ON n.id = d.network_id
               WHERE d.slug = $1
               LIMIT 1"#,
        )
        .bind(slug)
        .fetch_optional(db)
        .await
        .ok()
        .flatten(),
        None => {
            let rows: Vec<(
                Option<Uuid>,
                Option<Uuid>,
                Option<Uuid>,
                Option<Uuid>,
                Option<Uuid>,
                Option<Uuid>,
            )> = sqlx::query_as(
                "SELECT coreswift_list_id_users, coreswift_list_id_businesses, \
                            coreswift_list_id_suppliers, coreswift_list_id_newsletter, \
                            coreswift_list_id_claimed, coreswift_list_id_sponsors \
                     FROM networks WHERE coreswift_tenant_id IS NOT NULL LIMIT 2",
            )
            .fetch_all(db)
            .await
            .unwrap_or_default();
            if rows.len() == 1 {
                rows.into_iter().next()
            } else {
                None
            }
        }
    };

    let (users, businesses, suppliers, newsletter, claimed, sponsors) = row?;
    match kind.as_str() {
        "businesses" | "business" => businesses.or(claimed),
        "suppliers" | "supplier" => suppliers,
        "sponsors" | "sponsor" => sponsors,
        "subscribers" | "subscriber" | "newsletter" => newsletter.or(users),
        _ => users,
    }
}
