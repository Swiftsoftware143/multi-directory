//! Newsletter queue, subscriber management, SMTP settings, and email sending.
//!
//! All features are per-directory. Each directory owner configures their own SMTP
//! and manages their own subscribers. Admin level is only for David's personal use.

use axum::{
    extract::{Extension, Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse, Json},
    Json as JsonBody,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use lettre::{
    transport::smtp::authentication::Credentials, AsyncSmtpTransport, AsyncTransport, Message,
    Tokio1Executor,
};

use crate::auth::models::Claims;
use crate::error::{ApiResult, AppError};
use crate::handlers::tenant_scope::{assert_directory_admin, assert_directory_admin_by_slug};
use crate::security::provider_key_crypto::{decrypt_for_use, encrypt_for_storage};
use crate::AppState;

// ── Newsletter Queue ──

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Newsletter {
    pub id: Uuid,
    pub directory_id: Uuid,
    pub title: String,
    pub intro_text: Option<String>,
    pub include_blog: Option<bool>,
    pub include_deals: Option<bool>,
    pub manual_sections: Option<serde_json::Value>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub sent_at: Option<DateTime<Utc>>,
    pub status: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateNewsletterRequest {
    pub directory_id: Uuid,
    pub title: String,
    pub intro_text: Option<String>,
    pub include_blog: Option<bool>,
    pub include_deals: Option<bool>,
    pub manual_sections: Option<serde_json::Value>,
    pub scheduled_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateNewsletterRequest {
    pub title: Option<String>,
    pub intro_text: Option<String>,
    pub include_blog: Option<bool>,
    pub include_deals: Option<bool>,
    pub manual_sections: Option<serde_json::Value>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub status: Option<String>,
}

// ── SMTP Settings ──

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct DirectoryEmailSettings {
    pub id: Uuid,
    pub directory_id: Uuid,
    /// Round 6 (U3): the transport the email service must use — `smtp` | `mailgun`
    /// | `sendgrid` | `sendiio`. Added by migration 083; the admin picks it in the panel.
    #[serde(default = "default_transport")]
    pub transport: String,
    pub smtp_host: String,
    pub smtp_port: i32,
    pub smtp_username: String,
    pub smtp_password: String,
    pub smtp_encryption: String,
    pub from_name: String,
    pub from_email: String,
    pub reply_to: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

fn default_transport() -> String {
    "smtp".to_string()
}

/// What the browser gets back instead of a stored secret (write-only field).
const MASKED_SECRET: &str = "********";

/// Mirror of the CHECK constraint on `directory_email_settings.transport`
/// (migration 083). The panel renders the live list from the email service, but the
/// API still refuses anything the database would reject.
const ALLOWED_TRANSPORTS: &[&str] = &["smtp", "mailgun", "sendgrid", "sendiio"];

/// Base URL of the in-house email service (loopback only) — same default as `src/email.rs`.
fn email_service_url() -> String {
    std::env::var("EMAIL_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3456".to_string())
}

#[derive(Debug, Deserialize)]
pub struct UpsertEmailSettingsRequest {
    /// Round 6 (U3) — transport is optional so older callers keep working; `smtp` wins.
    #[serde(default)]
    pub transport: Option<String>,
    #[serde(default)]
    pub smtp_host: String,
    #[serde(default)]
    pub smtp_port: Option<i32>,
    #[serde(default)]
    pub smtp_username: String,
    #[serde(default)]
    pub smtp_password: String,
    #[serde(default)]
    pub smtp_encryption: Option<String>,
    #[serde(default)]
    pub from_name: String,
    #[serde(default)]
    pub from_email: String,
    #[serde(default)]
    pub reply_to: Option<String>,
}

/// Round 6 (U3) — body of `POST /directories/:slug/email-settings/test-send`.
#[derive(Debug, Deserialize)]
pub struct TestSendRequest {
    pub to: String,
}

/// Round 6 (U3) — the transports the email service actually advertises (`/health`).
/// Nothing is hardcoded in the panel: the card renders exactly this list.
pub async fn email_service_status() -> ApiResult<impl IntoResponse> {
    let url = format!("{}/health", email_service_url());
    match reqwest::get(&url).await {
        Ok(resp) => {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let parsed: serde_json::Value = serde_json::from_str(&body)
                .unwrap_or_else(|_| serde_json::json!({ "status": "error", "detail": body }));
            Ok(Json(serde_json::json!({
                "service_url": email_service_url(),
                "ok": status.is_success(),
                "service": parsed,
            })))
        }
        Err(e) => Ok(Json(serde_json::json!({
            "service_url": email_service_url(),
            "ok": false,
            "error": format!("email service unreachable: {e}"),
            "transports": [],
        }))),
    }
}

/// Resolve ?slug → directory id (404 when missing).
async fn directory_id_for_slug(db: &sqlx::PgPool, slug: &str) -> Result<Uuid, AppError> {
    sqlx::query_as::<_, (Uuid,)>("SELECT id FROM directories WHERE slug = $1")
        .bind(slug)
        .fetch_optional(db)
        .await?
        .map(|r| r.0)
        .ok_or_else(|| AppError::NotFound("directory not found".into()))
}

/// David's NETWORK MAIL RULE: one email config serves the WHOLE network. Resolve the directory
/// whose saved Email/SMTP settings should carry mail for `dir_id`:
///   * the directory's OWN row when it has one (a city may still override the network);
///   * otherwise the network's PRIMARY city when it has a row;
///   * otherwise the network's most recently updated configured city;
///   * otherwise `dir_id` itself, so an unconfigured standalone directory still fails honestly
///     instead of silently borrowing a stranger's mailbox.
pub async fn effective_mail_directory(db: &sqlx::PgPool, dir_id: Uuid) -> Result<Uuid, AppError> {
    let own: Option<Uuid> = sqlx::query_scalar(
        "SELECT directory_id FROM directory_email_settings WHERE directory_id = $1",
    )
    .bind(dir_id)
    .fetch_optional(db)
    .await?;
    if let Some(id) = own {
        return Ok(id);
    }

    let network_id: Option<Uuid> =
        sqlx::query_scalar("SELECT network_id FROM directories WHERE id = $1")
            .bind(dir_id)
            .fetch_optional(db)
            .await?
            .flatten();

    if let Some(network_id) = network_id {
        let inherited: Option<Uuid> = sqlx::query_scalar(
            "SELECT des.directory_id FROM directories d \
             JOIN directory_email_settings des ON des.directory_id = d.id \
             WHERE d.network_id = $1 \
             ORDER BY d.is_primary DESC, des.updated_at DESC NULLS LAST \
             LIMIT 1",
        )
        .bind(network_id)
        .fetch_optional(db)
        .await?;
        if let Some(id) = inherited {
            return Ok(id);
        }
    }

    Ok(dir_id)
}

/// Round 6 (U3) — POST /directories/:slug/email-settings/test
/// Proxies the email service's `/verify`: a REAL transport credential check (SMTP
/// login / API credential call). The service's own JSON is returned verbatim so the
/// panel can show the true answer instead of a fabricated "OK".
pub async fn test_email_settings(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(slug): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let dir_id = directory_id_for_slug(&s.db, &slug).await?;
    // Round 13 IDOR audit: credential test targets the directory's own settings.
    assert_directory_admin(&s.db, &claims, dir_id).await?;
    // NETWORK MAIL RULE: verify the config that actually carries this city's mail — its own if it
    // has one, otherwise its network's — so the Verify button agrees with the card above it
    // instead of calling an inheriting city "not configured" (t_*: network email serves all cities).
    let mail_dir = effective_mail_directory(&s.db, dir_id).await?;
    let url = format!("{}/verify", email_service_url());
    let resp = reqwest::Client::new()
        .post(&url)
        .json(&serde_json::json!({ "directory_id": mail_dir }))
        .send()
        .await;
    match resp {
        Ok(r) => {
            let body = r.text().await.unwrap_or_default();
            let parsed: serde_json::Value = serde_json::from_str(&body)
                .unwrap_or_else(|_| serde_json::json!({ "status": "error", "detail": body }));
            Ok(Json(
                serde_json::json!({ "service_url": url, "result": parsed }),
            ))
        }
        Err(e) => Ok(Json(serde_json::json!({
            "service_url": url,
            "result": { "status": "error", "detail": format!("email service unreachable: {e}") }
        }))),
    }
}

/// Round 6 (U3) — POST /directories/:slug/email-settings/test-send {to}
/// Sends a REAL message through the directory's saved transport via the email
/// service and returns its JSON (`sent` | `skipped` | `error`) untouched.
pub async fn send_test_email(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(slug): Path<String>,
    JsonBody(req): JsonBody<TestSendRequest>,
) -> ApiResult<impl IntoResponse> {
    let dir_id = directory_id_for_slug(&s.db, &slug).await?;
    // Round 13 IDOR audit: sending through another tenant's mailbox is a cross-tenant write.
    assert_directory_admin(&s.db, &claims, dir_id).await?;
    if req.to.trim().is_empty() {
        return Err(AppError::BadRequest("to is required".into()));
    }
    // NETWORK MAIL RULE: send through the config that actually carries this city's mail — its own
    // if it has one, otherwise its network's — so a test from any city proves the real transport.
    let mail_dir = effective_mail_directory(&s.db, dir_id).await?;
    let url = format!("{}/send-email", email_service_url());
    let body = serde_json::json!({
        "directory_id": mail_dir,
        "to": req.to.trim(),
        "subject": "Test email — your directory email settings work",
        "html": "<p>This is a test message sent from the Multi-Directory admin panel.</p>\
                 <p>If you are reading it, the transport saved for this directory works.</p>",
        "text": "This is a test message sent from the Multi-Directory admin panel."
    });
    let resp = reqwest::Client::new().post(&url).json(&body).send().await;
    match resp {
        Ok(r) => {
            let raw = r.text().await.unwrap_or_default();
            let parsed: serde_json::Value = serde_json::from_str(&raw)
                .unwrap_or_else(|_| serde_json::json!({ "status": "error", "detail": raw }));
            Ok(Json(
                serde_json::json!({ "service_url": url, "result": parsed }),
            ))
        }
        Err(e) => Ok(Json(serde_json::json!({
            "service_url": url,
            "result": { "status": "error", "detail": format!("email service unreachable: {e}") }
        }))),
    }
}

// ── Subscribers ──

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct NewsletterSubscriber {
    pub id: Uuid,
    pub directory_id: Uuid,
    pub email: String,
    pub name: Option<String>,
    pub status: Option<String>,
    pub subscribed_at: Option<DateTime<Utc>>,
    pub unsubscribed_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct AddSubscriberRequest {
    pub email: String,
    pub name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ImportSubscribersRequest {
    pub subscribers: Vec<AddSubscriberRequest>,
}

#[derive(Debug, Serialize)]
pub struct NewsletterRender {
    pub title: String,
    pub html: String,
    pub text: String,
    pub json_sections: Vec<serde_json::Value>,
    pub generated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct GenerateParams {
    pub format: Option<String>,
}

// ── Newsletter Queue CRUD ──

pub async fn list_newsletters(
    State(s): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> ApiResult<impl IntoResponse> {
    let dir_id = params
        .get("directory_id")
        .ok_or_else(|| AppError::BadRequest("directory_id is required".into()))?;
    let uuid: Uuid = dir_id
        .parse()
        .map_err(|_| AppError::BadRequest("invalid uuid".into()))?;

    let newsletters = sqlx::query_as::<_, Newsletter>(
        "SELECT * FROM newsletter_queue WHERE directory_id = $1 ORDER BY created_at DESC",
    )
    .bind(uuid)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(newsletters))
}

pub async fn get_newsletter(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let n = sqlx::query_as::<_, Newsletter>("SELECT * FROM newsletter_queue WHERE id = $1")
        .bind(id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("newsletter not found".into()))?;

    Ok(Json(n))
}

pub async fn create_newsletter(
    State(s): State<AppState>,
    JsonBody(req): JsonBody<CreateNewsletterRequest>,
) -> ApiResult<impl IntoResponse> {
    let n = sqlx::query_as::<_, Newsletter>(
        r#"INSERT INTO newsletter_queue (directory_id, title, intro_text, include_blog, include_deals, manual_sections, scheduled_at)
           VALUES ($1, $2, $3, $4, $5, $6::jsonb, $7)
           RETURNING *"#
    )
    .bind(req.directory_id)
    .bind(&req.title)
    .bind(req.intro_text)
    .bind(req.include_blog.unwrap_or(true))
    .bind(req.include_deals.unwrap_or(true))
    .bind(req.manual_sections.unwrap_or(serde_json::json!([])))
    .bind(req.scheduled_at)
    .fetch_one(&s.db)
    .await?;

    Ok((StatusCode::CREATED, Json(n)))
}

pub async fn update_newsletter(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    JsonBody(req): JsonBody<UpdateNewsletterRequest>,
) -> ApiResult<impl IntoResponse> {
    let existing = sqlx::query_as::<_, Newsletter>("SELECT * FROM newsletter_queue WHERE id = $1")
        .bind(id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("newsletter not found".into()))?;

    let title = req.title.unwrap_or(existing.title);
    let intro_text = req.intro_text.or(existing.intro_text);
    let include_blog = req.include_blog.or(existing.include_blog);
    let include_deals = req.include_deals.or(existing.include_deals);
    let manual_sections = req.manual_sections.or(existing.manual_sections);
    let scheduled_at = req.scheduled_at.or(existing.scheduled_at);
    let status = req.status.or(existing.status);

    let n = sqlx::query_as::<_, Newsletter>(
        r#"UPDATE newsletter_queue
           SET title = $1, intro_text = $2, include_blog = $3, include_deals = $4,
               manual_sections = $5::jsonb, scheduled_at = $6, status = $7, updated_at = NOW()
           WHERE id = $8
           RETURNING *"#,
    )
    .bind(&title)
    .bind(intro_text)
    .bind(include_blog)
    .bind(include_deals)
    .bind(manual_sections)
    .bind(scheduled_at)
    .bind(status)
    .bind(id)
    .fetch_one(&s.db)
    .await?;

    Ok(Json(n))
}

pub async fn delete_newsletter(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let r = sqlx::query("DELETE FROM newsletter_queue WHERE id = $1")
        .bind(id)
        .execute(&s.db)
        .await?;

    if r.rows_affected() == 0 {
        return Err(AppError::NotFound("newsletter not found".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

// ── SMTP Settings ──

pub async fn get_email_settings(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(slug): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let dir = sqlx::query_as::<_, (Uuid,)>("SELECT id FROM directories WHERE slug = $1")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("directory not found".into()))?;
    // Round 13 IDOR audit: per-directory SMTP credentials are secrets — only the
    // directory's own tenant (or the platform operator) may read them.
    assert_directory_admin(&s.db, &claims, dir.0).await?;

    let settings = sqlx::query_as::<_, DirectoryEmailSettings>(
        "SELECT * FROM directory_email_settings WHERE directory_id = $1",
    )
    .bind(dir.0)
    .fetch_optional(&s.db)
    .await?;

    // Honesty flag (same question the forgot-password flow asks, same function):
    // "can mail actually leave the box with the saved configuration?". A row existing
    // is NOT the same as mail working — e.g. transport=mailgun with no 'mailgun' key
    // saved means every system send is refused. Surface it instead of showing "Saved".
    let mail_ready = crate::email::mail_transport_ready(&s.db).await;
    let mail_ready_ok = mail_ready.is_ok();
    let mail_ready_reason = mail_ready.err();

    match settings {
        Some(s) => {
            let mut resp = serde_json::to_value(&s).unwrap();
            if let Some(obj) = resp.as_object_mut() {
                obj.insert("smtp_password".into(), serde_json::json!("********"));
                // Round 14 (kanban t_6ef75a6a): say "is this directory set up?" out loud, so a
                // caller never has to infer it from which branch answered.
                obj.insert("configured".into(), serde_json::json!(true));
                obj.insert("mail_ready".into(), serde_json::json!(mail_ready_ok));
                obj.insert(
                    "mail_ready_reason".into(),
                    serde_json::json!(mail_ready_reason),
                );
            }
            Ok(Json(resp).into_response())
        }
        // Round 14 (kanban t_6ef75a6a): "no row yet" is the NORMAL state of a fresh directory, not
        // a failure. Answering 404 made the browser log a failed-resource console error on every
        // admin-panel load (the browser logs any non-2xx response regardless of what the JS fetch
        // handler does with it), which trains operators to ignore the console — exactly how a real
        // error gets missed. 200 + {"configured": false} carries the same information, quietly.
        //
        // NETWORK MAIL RULE: before answering "not configured", check whether this city inherits a
        // config from its network (a network is ONE mail identity — David configures it once and
        // every city uses it). If so, return that config, flagged `own:false` +
        // `inherited_from:<primary city slug>` so the panel can say so out loud.
        None => {
            let effective = effective_mail_directory(&s.db, dir.0).await?;
            if effective != dir.0 {
                if let Some(inh) = sqlx::query_as::<_, DirectoryEmailSettings>(
                    "SELECT * FROM directory_email_settings WHERE directory_id = $1",
                )
                .bind(effective)
                .fetch_optional(&s.db)
                .await?
                {
                    let from_slug: Option<String> =
                        sqlx::query_scalar("SELECT slug FROM directories WHERE id = $1")
                            .bind(effective)
                            .fetch_optional(&s.db)
                            .await?;
                    let mut resp = serde_json::to_value(&inh).unwrap();
                    if let Some(obj) = resp.as_object_mut() {
                        obj.insert("smtp_password".into(), serde_json::json!("********"));
                        obj.insert("configured".into(), serde_json::json!(true));
                        obj.insert("own".into(), serde_json::json!(false));
                        obj.insert("mail_ready".into(), serde_json::json!(mail_ready_ok));
                        obj.insert(
                            "mail_ready_reason".into(),
                            serde_json::json!(mail_ready_reason),
                        );
                        obj.insert(
                            "inherited_from".into(),
                            serde_json::json!(from_slug.unwrap_or_default()),
                        );
                    }
                    return Ok(Json(resp).into_response());
                }
            }
            Ok(Json(serde_json::json!({
                "configured": false,
                "own": true,
                "transport": null,
                "smtp_host": null,
                "smtp_port": null,
                "smtp_username": null,
                "smtp_password": null,
                "smtp_encryption": null,
                "from_name": null,
                "from_email": null,
                "reply_to": null,
            }))
            .into_response())
        }
    }
}

pub async fn upsert_email_settings(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(slug): Path<String>,
    JsonBody(req): JsonBody<UpsertEmailSettingsRequest>,
) -> ApiResult<impl IntoResponse> {
    let dir = sqlx::query_as::<_, (Uuid,)>("SELECT id FROM directories WHERE slug = $1")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("directory not found".into()))?;
    // Round 13 IDOR audit: writing another tenant's SMTP settings redirects their
    // outbound mail (or blanks it). Ownership is required.
    assert_directory_admin(&s.db, &claims, dir.0).await?;

    // The transport must be one the DB accepts (mirrors the CHECK constraint on
    // directory_email_settings.transport). Reject anything else with the full list.
    let transport = match req.transport.as_deref().map(str::trim) {
        Some(t) if !t.is_empty() => {
            let t = t.to_lowercase();
            if !ALLOWED_TRANSPORTS.contains(&t.as_str()) {
                return Err(AppError::BadRequest(format!(
                    "unsupported transport '{}' — use one of: {}",
                    t,
                    ALLOWED_TRANSPORTS.join(", ")
                )));
            }
            Some(t)
        }
        _ => None,
    };

    // Write-only password: the panel never receives it back (it reads `********`),
    // so a masked/blank value means "keep the stored secret".
    //
    // A supplied secret is encrypted at rest with the app's enc:v1 helper (the same path every
    // other credential uses), under the process-only PROVIDER_KEY_ENC_SECRET. Fail-closed: if
    // encryption is unconfigured this errors rather than storing the credential in the clear.
    let password = match req.smtp_password.as_str() {
        "" | MASKED_SECRET => None,
        pw => Some(encrypt_for_storage(&s.db, pw).await?),
    };

    // NETWORK MAIL RULE: a network has ONE mail identity ("one setup for all cities"). The card
    // tells the operator exactly that, so a Save made while looking at a city that has no row of
    // its own must write the NETWORK's row — writing a second row here would silently fork the
    // network's mail (this city sending under a different provider/from-address than every other
    // city) while the panel kept saying it was network-wide. A city that already owns a row keeps
    // updating that row.
    let mail_dir = effective_mail_directory(&s.db, dir.0).await?;

    let settings = sqlx::query_as::<_, DirectoryEmailSettings>(
        r#"INSERT INTO directory_email_settings
             (directory_id, transport, smtp_host, smtp_port, smtp_username, smtp_password,
              smtp_encryption, from_name, from_email, reply_to)
           VALUES ($1, COALESCE($2, 'smtp'), $3, $4, $5, COALESCE($6, ''), $7, $8, $9, $10)
           ON CONFLICT (directory_id)
           DO UPDATE SET transport = COALESCE($2, directory_email_settings.transport),
                         smtp_host = $3, smtp_port = $4, smtp_username = $5,
                         smtp_password = COALESCE($6, directory_email_settings.smtp_password),
                         smtp_encryption = $7, from_name = $8, from_email = $9,
                         reply_to = $10, updated_at = NOW()
           RETURNING *"#,
    )
    .bind(mail_dir)
    .bind(transport)
    .bind(&req.smtp_host)
    .bind(req.smtp_port.unwrap_or(587))
    .bind(&req.smtp_username)
    .bind(password)
    .bind(req.smtp_encryption.unwrap_or_else(|| "tls".to_string()))
    .bind(&req.from_name)
    .bind(&req.from_email)
    .bind(req.reply_to)
    .fetch_one(&s.db)
    .await?;

    let mut resp = serde_json::to_value(&settings).unwrap();
    if let Some(obj) = resp.as_object_mut() {
        obj.insert("smtp_password".into(), serde_json::json!(MASKED_SECRET));
        obj.insert("saved".into(), serde_json::json!(true));
    }
    Ok(Json(resp))
}

pub async fn delete_email_settings(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(slug): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let dir = sqlx::query_as::<_, (Uuid,)>("SELECT id FROM directories WHERE slug = $1")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("directory not found".into()))?;
    // Round 13 IDOR audit: deleting another tenant's settings is a cross-tenant write.
    assert_directory_admin(&s.db, &claims, dir.0).await?;

    sqlx::query("DELETE FROM directory_email_settings WHERE directory_id = $1")
        .bind(dir.0)
        .execute(&s.db)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

// ── Subscriber Management ──

pub async fn list_subscribers(
    State(s): State<AppState>,
    Path(slug): Path<String>,
    Extension(claims): Extension<Claims>,
    Query(params): Query<HashMap<String, String>>,
) -> ApiResult<impl IntoResponse> {
    // Tenant isolation: subscriber lists are PII and belong to the directory's admin alone.
    assert_directory_admin_by_slug(&s.db, &claims, &slug).await?;

    let dir = sqlx::query_as::<_, (Uuid,)>("SELECT id FROM directories WHERE slug = $1")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("directory not found".into()))?;

    let status_filter = params.get("status").map(|s| s.as_str()).unwrap_or("active");
    let page: i64 = params.get("page").and_then(|p| p.parse().ok()).unwrap_or(1);
    let per_page: i64 = params
        .get("per_page")
        .and_then(|p| p.parse().ok())
        .unwrap_or(50);
    let offset = (page - 1) * per_page;

    let subscribers = sqlx::query_as::<_, NewsletterSubscriber>(
        "SELECT * FROM newsletter_subscribers WHERE directory_id = $1 AND status = $2 ORDER BY subscribed_at DESC LIMIT $3 OFFSET $4"
    )
    .bind(dir.0)
    .bind(status_filter)
    .bind(per_page)
    .bind(offset)
    .fetch_all(&s.db)
    .await?;

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM newsletter_subscribers WHERE directory_id = $1 AND status = $2",
    )
    .bind(dir.0)
    .bind(status_filter)
    .fetch_one(&s.db)
    .await?;

    Ok(Json(serde_json::json!({
        "subscribers": subscribers,
        "total": total.0,
        "page": page,
        "per_page": per_page,
    })))
}

pub async fn add_subscriber(
    State(s): State<AppState>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    JsonBody(req): JsonBody<AddSubscriberRequest>,
) -> ApiResult<impl IntoResponse> {
    // Lead-capture input contract v1: email judged server-side (422 with the fleet sentence),
    // name optional but length-bounded; both stored normalised (email lower-cased).
    let email = crate::lead_input::validate_email(&req.email).map_err(AppError::Validation)?;
    let name = match req.name.as_deref() {
        Some(n) if !n.trim().is_empty() => {
            Some(crate::lead_input::validate_name(n).map_err(AppError::Validation)?)
        }
        _ => None,
    };

    let dir = sqlx::query_as::<_, (Uuid,)>("SELECT id FROM directories WHERE slug = $1")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("directory not found".into()))?;

    let sub = sqlx::query_as::<_, NewsletterSubscriber>(
        r#"INSERT INTO newsletter_subscribers (directory_id, email, name)
           VALUES ($1, $2, $3)
           ON CONFLICT (directory_id, email)
           DO UPDATE SET status = 'active', name = COALESCE($3, newsletter_subscribers.name), unsubscribed_at = NULL, subscribed_at = NOW()
           RETURNING *"#
    )
    .bind(dir.0)
    .bind(&email)
    .bind(&name)
    .fetch_one(&s.db)
    .await?;

    // One predicate decides whether this signup may fan out at all (t_f57a3ef3) — the same
    // `probe_harness::classify_claim` the claim path uses, never a second list. A reserved
    // fixture domain (or a harness marker) is fleet machinery, not a customer: neither the
    // CoreSwift contact nor the tag-sync list add may run.
    let probe = crate::probe_harness::from_headers(&headers);
    let signup_origin = crate::probe_harness::classify_claim(probe.as_deref(), &email);
    // Push to CoreSwift CRM with city tag (fire-and-forget, log on failure)
    if signup_origin.is_customer() {
        let db = s.service_db.clone();
        let dir_id = dir.0;
        let email = email.clone();
        let name = name.clone();
        tokio::spawn(async move {
            match crate::coreswift::push_newsletter_signup(&db, dir_id, &email, name.as_deref())
                .await
            {
                Ok(contact_id) => {
                    tracing::info!(
                        "[newsletter] CoreSwift push OK for {email}, contact={contact_id}"
                    )
                }
                Err(e) => tracing::warn!("[newsletter] CoreSwift push failed for {email}: {e}"),
            }
        });

        // Fire cross-platform tag sync (fire-and-forget) — Subscriber tag for IncentiveSwift
        let ts_db = s.service_db.clone();
        let ts_email = sub.email.clone();
        let ts_name = sub.name.clone();
        let ts_dir_id = dir.0;
        let ts_dir_slug = slug.clone();
        let ts_probe = probe.clone();
        tokio::spawn(async move {
            // Map directory slug to ZaarHub newsletter tag (e.g., palm-coast → pc-zh-newsletter)
            let newsletter_tag = match ts_dir_slug.as_str() {
                "apopka" => "ap-zh-newsletter",
                "boca-raton" => "br-zh-newsletter",
                "hollywood" => "hw-zh-newsletter",
                "lake-nona" => "ln-zh-newsletter",
                "palm-bay" => "pb-zh-newsletter",
                "palm-coast" => "pc-zh-newsletter",
                "pompano-beach" => "pp-zh-newsletter",
                "st-cloud" => "sc-zh-newsletter",
                "st-petersburg" => "sp-zh-newsletter",
                "winter-garden" => "wg-zh-newsletter",
                _ => &ts_dir_slug,
            }
            .to_string();

            let tags = vec!["Subscriber".to_string(), newsletter_tag];

            // Resolve tenant_id from directory so CoreSwift tag-sync doesn't 422
            let resolved_tenant = crate::coreswift::resolve_config(&ts_db, ts_dir_id)
                .await
                .ok()
                .map(|(tid, _, _, _)| tid.to_string());

            crate::handlers::tag_sync::fire_tag_sync(
                &ts_db,
                ts_email,
                ts_name,
                None,
                None, // phone
                tags,
                None, // city_list
                Some("subscribers".to_string()),
                Some(ts_dir_slug),
                Some("newsletter_signup".to_string()),
                resolved_tenant, // tenant_id (resolved)
                None,            // coreswift_list_id
                ts_probe,
            );
        });
    } else {
        tracing::info!(
            "[signup] CoreSwift tag-sync suppressed for newsletter subscribe (contact mirror too): origin={}",
            signup_origin.log_class()
        );
    }

    Ok((StatusCode::CREATED, Json(sub)))
}

/// POST /api/v1/directories/newsletter
/// Global newsletter signup — no directory slug required.
/// Uses the "global" directory as target and pushes to CoreSwift with a "Global" tag.
pub async fn add_global_subscriber(
    State(s): State<AppState>,
    headers: HeaderMap,
    JsonBody(req): JsonBody<AddSubscriberRequest>,
) -> ApiResult<impl IntoResponse> {
    // Lead-capture input contract v1: same server-side email/name validation as the per-directory
    // signup — the global signup is a lead capture too.
    let email = crate::lead_input::validate_email(&req.email).map_err(AppError::Validation)?;
    let name = match req.name.as_deref() {
        Some(n) if !n.trim().is_empty() => {
            Some(crate::lead_input::validate_name(n).map_err(AppError::Validation)?)
        }
        _ => None,
    };

    // Resolve the "global" directory, or fall back to the first directory
    let dir_id = match sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM directories WHERE slug = 'zaarhub' OR slug = 'global' ORDER BY created_at ASC LIMIT 1"
    )
    .fetch_optional(&s.db)
    .await?
    {
        Some(id) => id,
        None => {
            // Fall back to first directory if no zaarhub/global directory exists
            sqlx::query_scalar::<_, Uuid>(
                "SELECT id FROM directories ORDER BY created_at ASC LIMIT 1"
            )
            .fetch_optional(&s.db)
            .await?
            .unwrap_or(Uuid::nil())
        }
    };

    let sub = sqlx::query_as::<_, NewsletterSubscriber>(
        r#"INSERT INTO newsletter_subscribers (directory_id, email, name)
           VALUES ($1, $2, $3)
           ON CONFLICT (directory_id, email)
           DO UPDATE SET status = 'active', name = COALESCE($3, newsletter_subscribers.name), unsubscribed_at = NULL, subscribed_at = NOW()
           RETURNING *"#
    )
    .bind(dir_id)
    .bind(&email)
    .bind(&name)
    .fetch_one(&s.db)
    .await?;

    // One predicate decides whether this signup may fan out at all (t_f57a3ef3) — the same
    // `probe_harness::classify_claim` the claim path uses. Reserved fixture domain or harness
    // marker => fleet machinery: neither the CoreSwift contact nor the tag-sync list add runs.
    let probe = crate::probe_harness::from_headers(&headers);
    let signup_origin = crate::probe_harness::classify_claim(probe.as_deref(), &email);
    // Push to CoreSwift CRM with "Global" tag (fire-and-forget, log on failure)
    if signup_origin.is_customer() {
        let db = s.service_db.clone();
        let dir_id_clone = dir_id;
        let email = email.clone();
        let name = name.clone();
        tokio::spawn(async move {
            // Try the standard directory-based push first (it'll use whatever list is configured)
            if dir_id_clone != Uuid::nil() {
                match crate::coreswift::push_newsletter_signup(
                    &db,
                    dir_id_clone,
                    &email,
                    name.as_deref(),
                )
                .await
                {
                    Ok(contact_id) => tracing::info!(
                        "[global-newsletter] CoreSwift push OK for {email}, contact={contact_id}"
                    ),
                    Err(e) => {
                        tracing::warn!("[global-newsletter] CoreSwift push failed for {email}: {e}")
                    }
                }
            }
        });

        // Fire cross-platform tag sync (fire-and-forget) — Global Subscriber tag
        let ts_db = s.service_db.clone();
        let ts_email = sub.email.clone();
        let ts_name = sub.name.clone();
        let ts_dir_id = dir_id;
        let ts_probe = probe.clone();
        tokio::spawn(async move {
            let tags = vec!["Subscriber".to_string(), "Global-Newsletter".to_string()];

            let resolved_tenant = crate::coreswift::resolve_config(&ts_db, ts_dir_id)
                .await
                .ok()
                .map(|(tid, _, _, _)| tid.to_string());

            crate::handlers::tag_sync::fire_tag_sync(
                &ts_db,
                ts_email,
                ts_name,
                None,
                None, // phone
                tags,
                None, // city_list
                Some("subscribers".to_string()),
                None, // dir_slug
                Some("global_newsletter_signup".to_string()),
                resolved_tenant,
                None, // coreswift_list_id
                ts_probe,
            );
        });
    } else {
        tracing::info!(
            "[signup] CoreSwift tag-sync suppressed for global newsletter subscribe (contact mirror too): origin={}",
            signup_origin.log_class()
        );
    }

    Ok((StatusCode::CREATED, Json(sub)))
}

pub async fn import_subscribers(
    State(s): State<AppState>,
    Path(slug): Path<String>,
    JsonBody(req): JsonBody<ImportSubscribersRequest>,
) -> ApiResult<impl IntoResponse> {
    let dir = sqlx::query_as::<_, (Uuid,)>("SELECT id FROM directories WHERE slug = $1")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("directory not found".into()))?;

    let mut added = 0u64;

    for sub in &req.subscribers {
        let r = sqlx::query(
            r#"INSERT INTO newsletter_subscribers (directory_id, email, name)
               VALUES ($1, $2, $3)
               ON CONFLICT (directory_id, email)
               DO UPDATE SET status = 'active', name = COALESCE($3, newsletter_subscribers.name), unsubscribed_at = NULL, subscribed_at = NOW()
               WHERE newsletter_subscribers.status = 'unsubscribed'"#
        )
        .bind(dir.0)
        .bind(&sub.email)
        .bind(&sub.name)
        .execute(&s.db)
        .await.map_err(|e| AppError::Internal(e.to_string()))?;

        if r.rows_affected() > 0 {
            added += 1;
        }
    }

    Ok(Json(
        serde_json::json!({"added": added, "total": req.subscribers.len()}),
    ))
}

pub async fn unsubscribe_subscriber(
    State(s): State<AppState>,
    Path((slug, id)): Path<(String, Uuid)>,
) -> ApiResult<impl IntoResponse> {
    let dir = sqlx::query_as::<_, (Uuid,)>("SELECT id FROM directories WHERE slug = $1")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("directory not found".into()))?;

    let r = sqlx::query(
        "UPDATE newsletter_subscribers SET status = 'unsubscribed', unsubscribed_at = NOW() WHERE id = $1 AND directory_id = $2 AND status = 'active'"
    )
    .bind(id)
    .bind(dir.0)
    .execute(&s.db)
    .await?;

    if r.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "subscriber not found or already unsubscribed".into(),
        ));
    }

    Ok(Json(serde_json::json!({"status": "unsubscribed"})))
}

// ── Content Generation & HTML/Text Rendering ──

pub async fn generate_newsletter_content(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Query(params): Query<GenerateParams>,
) -> ApiResult<impl IntoResponse> {
    let n = sqlx::query_as::<_, Newsletter>("SELECT * FROM newsletter_queue WHERE id = $1")
        .bind(id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("newsletter not found".into()))?;

    let (render, _) = build_newsletter_render(&s, &n).await?;

    match params.format.as_deref().unwrap_or("json") {
        "html" => Ok(Html(render.html).into_response()),
        "text" => Ok(render.text.into_response()),
        "both" => Ok(Json(render).into_response()),
        _ => Ok(Json(serde_json::json!({
            "title": render.title,
            "sections": render.json_sections,
            "generated_at": render.generated_at
        }))
        .into_response()),
    }
}

// ── Send Newsletter via SMTP ──

pub async fn send_newsletter(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let n = sqlx::query_as::<_, Newsletter>("SELECT * FROM newsletter_queue WHERE id = $1")
        .bind(id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("newsletter not found".into()))?;

    if n.status.as_deref() == Some("sent") {
        return Err(AppError::BadRequest("newsletter already sent".into()));
    }

    // NETWORK MAIL RULE: the city's own config wins; otherwise its network's carries the send, so a
    // city never needs its own credentials once the network has them. The audience stays the city's.
    let mail_dir = effective_mail_directory(&s.db, n.directory_id).await?;
    let smtp = sqlx::query_as::<_, DirectoryEmailSettings>(
        "SELECT * FROM directory_email_settings WHERE directory_id = $1",
    )
    .bind(mail_dir)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| {
        AppError::BadRequest(
            "no email provider configured for this directory or its network — save one on the Email/SMTP card".into(),
        )
    })?;

    let subscribers = sqlx::query_as::<_, NewsletterSubscriber>(
        "SELECT * FROM newsletter_subscribers WHERE directory_id = $1 AND status = 'active'",
    )
    .bind(n.directory_id)
    .fetch_all(&s.db)
    .await?;

    if subscribers.is_empty() {
        return Err(AppError::BadRequest("no active subscribers".into()));
    }

    let (render, dir_name) = build_newsletter_render(&s, &n).await?;

    // SMTP connection
    let from_name_final = if smtp.from_name.is_empty() {
        dir_name.clone()
    } else {
        smtp.from_name.clone()
    };
    let from_email_final = if smtp.from_email.is_empty() {
        format!("noreply@{}", smtp.smtp_host)
    } else {
        smtp.from_email.clone()
    };
    let from_addr = format!("{} <{}>", from_name_final, from_email_final);

    // The stored password is enc:v1 ciphertext at rest — decrypt it with the env-only master key
    // before it is handed to the SMTP transport. A legacy plaintext row is read through unchanged;
    // a value that cannot be decrypted degrades to an empty credential (the send then fails
    // honestly) rather than putting ciphertext on the wire.
    let smtp_password = decrypt_for_use(&s.db, &smtp.smtp_password, "smtp_email")
        .await
        .unwrap_or_default();
    let creds = Credentials::new(smtp.smtp_username.clone(), smtp_password);

    let mailer = match smtp.smtp_encryption.as_str() {
        "ssl" => AsyncSmtpTransport::<Tokio1Executor>::relay(&smtp.smtp_host)
            .map_err(|e| AppError::Internal(format!("SMTP relay: {}", e)))?
            .port(smtp.smtp_port as u16)
            .credentials(creds)
            .build(),
        "tls" => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&smtp.smtp_host)
            .map_err(|e| AppError::Internal(format!("SMTP relay: {}", e)))?
            .port(smtp.smtp_port as u16)
            .credentials(creds)
            .build(),
        _ => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&smtp.smtp_host)
            .port(smtp.smtp_port as u16)
            .credentials(creds)
            .build(),
    };

    // Fetch dir slug + brand host for the unsubscribe link. The directory's public
    // host is its network's brand domain (`networks.root_domain`) — cities are
    // FOLDERS on that domain (`https://<brand>/<slug>`), never subdomains; the old
    // `https://<slug>.<base_domain>` form is a retired subdomain that no longer
    // resolves (verified: palm-bay.directory.mcontrol.fyi is dead).
    let dir_info: Option<(String, String)> = sqlx::query_as(
        "SELECT d.slug, COALESCE(n.root_domain, '') FROM directories d \
         LEFT JOIN networks n ON n.id = d.network_id WHERE d.id = $1",
    )
    .bind(n.directory_id)
    .fetch_optional(&s.db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .map(|r: (String, String)| r);

    let dir_slug = dir_info
        .as_ref()
        .map(|d| d.0.as_str())
        .unwrap_or("directory");
    let brand_host = dir_info
        .as_ref()
        .map(|d| d.1.trim())
        .filter(|h| !h.is_empty());

    let base_url = match brand_host {
        Some(host) => format!("https://{}/{}", host, dir_slug),
        None => format!("https://{}.{}", dir_slug, s.config.base_domain),
    };

    let mut sent = 0u64;
    let mut failed = 0u64;

    for sub in &subscribers {
        let name = sub.name.as_deref().unwrap_or("Subscriber");
        let personal_html = render.html.replace("{{SUBSCRIBER_NAME}}", name);
        let personal_text = render.text.replace("{{SUBSCRIBER_NAME}}", name);
        let unsub_url = format!("{}/unsubscribe?id={}", base_url, sub.id);
        let final_html = personal_html.replace("{{UNSUBSCRIBE_URL}}", &unsub_url);
        let final_text = personal_text.replace("{{UNSUBSCRIBE_URL}}", &unsub_url);

        let email = match Message::builder()
            .from(
                from_addr
                    .parse()
                    .map_err(|_| AppError::Internal("invalid from address".into()))?,
            )
            .to(sub
                .email
                .parse()
                .map_err(|_| AppError::Internal("invalid to address".into()))?)
            .subject(&n.title)
            .multipart(lettre::message::MultiPart::alternative_plain_html(
                final_text, final_html,
            )) {
            Ok(e) => e,
            Err(_) => {
                failed += 1;
                continue;
            }
        };

        match mailer.send(email).await {
            Ok(_) => sent += 1,
            Err(_) => failed += 1,
        }
    }

    sqlx::query("UPDATE newsletter_queue SET status = 'sent', sent_at = NOW(), updated_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(&s.db)
        .await?;

    Ok(Json(serde_json::json!({
        "status": "sent",
        "sent_count": sent,
        "failed_count": failed,
        "total": subscribers.len()
    })))
}

// ── Internal Render Helper ──

async fn build_newsletter_render(
    s: &AppState,
    n: &Newsletter,
) -> Result<(NewsletterRender, String), AppError> {
    // The directory's public host is its network's brand domain
    // (`networks.root_domain`) — the ONE host that ranks. Cities are FOLDERS on
    // that domain (`https://<brand>/<slug>`), never subdomains; the old
    // `https://<slug>.<base_domain>` form pointed at a retired subdomain.
    let dir_info: Option<(String, String, String)> = sqlx::query_as(
        "SELECT d.name, d.slug, COALESCE(n.root_domain, '') FROM directories d \
         LEFT JOIN networks n ON n.id = d.network_id WHERE d.id = $1",
    )
    .bind(n.directory_id)
    .fetch_optional(&s.db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .map(|r: (String, String, String)| r);

    let dir_name = dir_info
        .as_ref()
        .map(|d| d.0.as_str())
        .unwrap_or("Your Directory")
        .to_string();
    let dir_slug = dir_info
        .as_ref()
        .map(|d| d.1.as_str())
        .unwrap_or("directory");
    let brand_host = dir_info
        .as_ref()
        .map(|d| d.2.trim())
        .filter(|h| !h.is_empty());
    let dir_url = match brand_host {
        Some(host) => format!("https://{}/{}", host, dir_slug),
        None => format!("https://{}.{}", dir_slug, s.config.base_domain),
    };

    let mut sections: Vec<serde_json::Value> = Vec::new();
    let mut html_parts: Vec<String> = Vec::new();
    let mut text_parts: Vec<String> = Vec::new();

    // Header
    html_parts.push(format!(
        r#"<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="background:#0f172a;padding:24px 0">
           <tr><td align="center" style="font-family:Georgia,serif;font-size:28px;font-weight:700;color:#14b8a6">{}</td></tr>
           </table>"#,
        html_escape(&n.title)
    ));
    text_parts.push(format!("=== {} ===\n", n.title));

    // Intro
    if let Some(ref intro) = n.intro_text {
        sections.push(serde_json::json!({"type":"intro","content":intro}));
        html_parts.push(format!(
            r#"<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="padding:20px 24px;font-family:Helvetica,Arial,sans-serif;font-size:16px;line-height:1.6;color:#334155"><tr><td>{}</td></tr></table>"#,
            html_escape(intro)
        ));
        text_parts.push(intro.to_string());
    }

    // Directory bar
    html_parts.push(format!(
        r#"<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="background:#f8fafc;padding:12px 24px;font-family:Helvetica,Arial,sans-serif;font-size:13px;color:#64748b"><tr><td>📍 {} | <a href="{}" style="color:#0d9488">{}</a></td></tr></table>"#,
        html_escape(&dir_name), html_escape(&dir_url), html_escape(&dir_url)
    ));
    text_parts.push(format!("📍 {} | {}", dir_name, dir_url));

    // Blog posts
    let blog_included = n.include_blog.unwrap_or(true);
    if blog_included {
        let posts: Vec<(Uuid, String, String, Option<String>, Option<DateTime<Utc>>)> = sqlx::query_as(
            "SELECT id, title, slug, excerpt, created_at FROM blog_posts WHERE directory_id = $1 AND published = true ORDER BY created_at DESC LIMIT 5"
        )
        .bind(n.directory_id)
        .fetch_all(&s.db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        if !posts.is_empty() {
            let mut blog_items: Vec<serde_json::Value> = Vec::new();
            let mut blog_html = String::from(
                r#"<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="padding:16px 24px"><tr><td>
                   <h2 style="font-family:Helvetica,Arial,sans-serif;font-size:20px;color:#0f172a;margin:0 0 12px 0">📝 Latest Blog Posts</h2>"#,
            );
            text_parts.push("\n📝 LATEST BLOG POSTS\n".to_string());

            for (id, title, slug, excerpt, created) in &posts {
                let post_url = format!("{}/blog/{}", dir_url, slug);
                let date_str = created
                    .map(|d| d.format("%B %d, %Y").to_string())
                    .unwrap_or_default();
                let excerpt_text = excerpt.as_deref().unwrap_or("");

                blog_items.push(serde_json::json!({"id":id,"title":title,"slug":slug,"excerpt":excerpt,"date":created}));
                blog_html.push_str(&format!(
                    r#"<div style="padding:12px 0;border-bottom:1px solid #e2e8f0">
                       <a href="{}" style="font-family:Helvetica,Arial,sans-serif;font-size:16px;font-weight:600;color:#0d9488;text-decoration:none">{}</a>
                       <div style="font-size:12px;color:#94a3b8;margin:2px 0 4px">{}</div>
                       <div style="font-family:Helvetica,Arial,sans-serif;font-size:14px;color:#475569;line-height:1.5">{}</div></div>"#,
                    html_escape(&post_url), html_escape(title), date_str, html_escape(excerpt_text)
                ));
                text_parts.push(format!("\n  📰 {} ({})", title, date_str));
                if !excerpt_text.is_empty() {
                    text_parts.push(format!("     {}", excerpt_text));
                }
                text_parts.push(format!("     Read more: {}", post_url));
            }
            blog_html.push_str("</td></tr></table>");
            html_parts.push(blog_html);
            sections.push(serde_json::json!({"type":"blog_posts","items":blog_items}));
        }
    }

    // Deals
    let deals_included = n.include_deals.unwrap_or(true);
    if deals_included {
        let deals: Vec<(Uuid, String, Option<String>, Option<String>, Option<i32>, String, bool)> = sqlx::query_as(
            "SELECT id, title, description, deal_price, discount_percent, status, featured FROM deals WHERE directory_id = $1 AND status = 'active' AND (start_date IS NULL OR start_date <= NOW()) AND (end_date IS NULL OR end_date >= NOW()) ORDER BY featured DESC, created_at DESC LIMIT 5"
        )
        .bind(n.directory_id)
        .fetch_all(&s.db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        if !deals.is_empty() {
            let mut deal_items: Vec<serde_json::Value> = Vec::new();
            let mut deal_html = String::from(
                r#"<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="padding:16px 24px;background:#f0fdfa"><tr><td>
                   <h2 style="font-family:Helvetica,Arial,sans-serif;font-size:20px;color:#0f172a;margin:0 0 12px 0">🔥 Featured Deals</h2>"#,
            );
            text_parts.push("\n🔥 FEATURED DEALS\n".to_string());

            for (id, title, desc, price, discount, _status, featured) in &deals {
                let badge = if *featured {
                    r#"<span style="background:#f59e0b;color:#fff;font-size:11px;font-weight:700;padding:2px 8px;border-radius:4px;margin-left:8px">FEATURED</span>"#
                } else {
                    ""
                };
                let discount_str = discount.map(|d| format!("{}% OFF", d)).unwrap_or_default();

                deal_items.push(serde_json::json!({"id":id,"title":title,"description":desc,"deal_price":price,"discount_percent":discount,"featured":featured}));
                deal_html.push_str(&format!(
                    r#"<div style="padding:12px 0;border-bottom:1px solid #ccfbf1">
                       <div style="font-family:Helvetica,Arial,sans-serif;font-size:16px;font-weight:600;color:#0f172a">{}{}</div>"#,
                    html_escape(title), badge
                ));
                if let Some(p) = price {
                    deal_html.push_str(&format!(
                        r#"<div style="font-family:Helvetica,Arial,sans-serif;font-size:18px;font-weight:700;color:#0d9488">${}<span style="font-size:13px;font-weight:400;color:#64748b;margin-left:8px">{}</span></div>"#,
                        html_escape(p), discount_str
                    ));
                }
                if let Some(d) = desc {
                    deal_html.push_str(&format!(r#"<div style="font-family:Helvetica,Arial,sans-serif;font-size:14px;color:#475569;line-height:1.5">{}</div>"#, html_escape(d)));
                }
                deal_html.push_str("</div>");
                text_parts.push(format!("\n  💰 {}", title));
                if let Some(p) = price {
                    text_parts.push(format!("     Price: ${}", p));
                }
                if !discount_str.is_empty() {
                    text_parts.push(format!("     Discount: {}", discount_str));
                }
                if let Some(d) = desc {
                    text_parts.push(format!("     {}", d));
                }
                if *featured {
                    text_parts.push("     ⭐ FEATURED".to_string());
                }
            }
            deal_html.push_str("</td></tr></table>");
            html_parts.push(deal_html);
            sections.push(serde_json::json!({"type":"deals","items":deal_items}));
        }
    }

    // Manual sections (paid ad spots)
    if let Some(ref ms) = n.manual_sections {
        if let Some(arr) = ms.as_array() {
            for section in arr {
                sections.push(serde_json::json!({"type":"manual","content":section}));
                let heading = section
                    .get("heading")
                    .and_then(|h| h.as_str())
                    .unwrap_or("Sponsored");
                let body = section.get("body").and_then(|b| b.as_str()).unwrap_or("");
                let link = section.get("link").and_then(|l| l.as_str());

                let mut man_html = format!(
                    r#"<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="padding:16px 24px;background:#fffbeb"><tr><td>
                       <h3 style="font-family:Helvetica,Arial,sans-serif;font-size:15px;color:#92400e;margin:0 0 6px 0">📢 {}</h3>
                       <div style="font-family:Helvetica,Arial,sans-serif;font-size:14px;color:#78350f;line-height:1.5">{}</div>"#,
                    html_escape(heading),
                    html_escape(body)
                );
                if let Some(l) = link {
                    man_html.push_str(&format!(
                        r#"<div style="margin-top:8px"><a href="{}" style="display:inline-block;background:#f59e0b;color:#fff;font-weight:600;padding:8px 16px;border-radius:6px;text-decoration:none;font-size:13px">Learn More →</a></div>"#,
                        html_escape(l)
                    ));
                }
                man_html.push_str("</td></tr></table>");
                html_parts.push(man_html);
                text_parts.push(format!("\n📢 {}: {}", heading, body));
                if let Some(l) = link {
                    text_parts.push(format!("   Learn more: {}", l));
                }
            }
        }
    }

    // Footer with subscriber placeholders
    sections.push(serde_json::json!({"type":"footer","content":"You are receiving this because you subscribed."}));
    html_parts.push(format!(
        r#"<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="background:#f1f5f9;padding:20px 24px"><tr><td align="center" style="font-family:Helvetica,Arial,sans-serif;font-size:12px;color:#94a3b8;line-height:1.6">
           <p style="margin:0">Hi {{SUBSCRIBER_NAME}}, you're receiving this because you subscribed to {}.<br>
           <a href="{{{{UNSUBSCRIBE_URL}}}}" style="color:#0d9488">Unsubscribe</a> at any time.<br>
           © 2026 <a href="{}" style="color:#0d9488">{}</a>. All rights reserved.</p></td></tr></table>"#,
        html_escape(&dir_name), html_escape(&dir_url), html_escape(&dir_name)
    ));
    text_parts.push(format!("\n---\nHi {{SUBSCRIBER_NAME}},\nYou're receiving this because you subscribed to {}.\nUnsubscribe: {{{{UNSUBSCRIBE_URL}}}}\n© 2026 {} — All rights reserved.", dir_name, dir_url));

    let html_body = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1.0">
<style type="text/css">
body{{margin:0;padding:0;background-color:#e2e8f0}}
.container{{max-width:600px;margin:0 auto;background:#ffffff}}
a{{color:#0d9488}}
@media only screen and (max-width:480px){{.container{{width:100%!important}}}}
</style>
</head>
<body style="margin:0;padding:16px 0;background:#e2e8f0">
<div class="container" style="max-width:600px;margin:0 auto;background:#ffffff;border-radius:8px;overflow:hidden">
{}
</div>
</body>
</html>"#,
        html_parts.join("\n")
    );
    let text_body = text_parts.join("\n");

    Ok((
        NewsletterRender {
            title: n.title.clone(),
            html: html_body,
            text: text_body,
            json_sections: sections,
            generated_at: Utc::now(),
        },
        dir_name,
    ))
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
