//! Loyalty Reward Bank + per-directory shelf (David, 2026-12-22).
//!
//! Two surfaces, deliberately separate:
//!   * The REWARD BANK (global inventory) — `/admin/reward-bank/*`, platform operator only.
//!     `loy_bank_items` / `loy_providers` / `loy_bank_codes` hold WHAT a certificate IS, its
//!     fulfiller, its terms and its stock. Nothing here carries a point price.
//!   * LOYALTY REWARDS (the per-directory shelf) — `/directories/:slug/loyalty/*`. The admin
//!     picks which bank items a directory offers and sets the point price on each. The point
//!     price lives HERE, because the same $25 dining voucher costs different points in different
//!     directories (each directory has its own point economy).
//!
//! The four modes live on `loy_programs.mode`, chosen once and locked (a mode change is a
//! deliberate admin action, not a free toggle).

use crate::auth::models::Claims;
use crate::error::{ApiResult, AppError};
use crate::handlers::tenant_scope::{claims_from_headers, is_platform_operator};
use crate::AppState;
use axum::{
    body::Body,
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::Response,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use uuid::Uuid;

fn claims_of(s: &AppState, headers: &HeaderMap) -> Result<Claims, AppError> {
    claims_from_headers(headers, &s.config.jwt_secret)
}

/// The reward bank is global inventory owned by the platform — the operator alone edits it.
/// (A future per-directory bank would relax this to directory admins; ZaarHub's bank is one.)
fn need_operator(claims: &Claims) -> Result<(), AppError> {
    if is_platform_operator(claims) {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "The reward bank is managed by the platform operator".into(),
        ))
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// REWARD BANK — global inventory
// ─────────────────────────────────────────────────────────────────────────────

/// GET /admin/reward-bank/items — the providers and the inventory, with live stock for
/// code-delivered items and the number already issued per item.
pub async fn list_bank(State(s): State<AppState>, headers: HeaderMap) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    need_operator(&claims)?;
    let v: Value = sqlx::query_scalar(
        "SELECT jsonb_build_object(
            'providers', (SELECT jsonb_agg(p ORDER BY p.id) FROM loy_providers p),
            'items', (SELECT COALESCE(jsonb_agg(to_jsonb(b) || jsonb_build_object(
                'stock', CASE WHEN b.delivery = 'code' THEN
                    (SELECT COUNT(*) FROM loy_bank_codes k WHERE k.item_id = b.id AND k.redemption_id IS NULL) END,
                'given', (SELECT COUNT(*) FROM loy_redemptions r WHERE r.item_id = b.id AND r.status <> 'rejected'),
                'image_url', CASE WHEN img.item_id IS NULL THEN NULL ELSE '/api/v1/loyalty/reward-bank/items/' || b.id::text || '/image' END
            ) ORDER BY b.kind, b.value_label), '[]') FROM loy_bank_items b LEFT JOIN loy_bank_item_images img ON img.item_id = b.id))",
    )
    .fetch_one(&s.service_db)
    .await?;
    Ok(Json(v))
}

#[derive(Deserialize)]
pub struct BankItem {
    #[serde(default)]
    id: Option<Uuid>,
    provider_id: String,
    name: String,
    kind: String,
    value_label: String,
    delivery: String,
    #[serde(default)]
    link: Option<String>,
    #[serde(default)]
    external_ref: Option<String>,
    #[serde(default)]
    cost_cents: i64,
    #[serde(default)]
    fees_note: Option<String>,
    #[serde(default)]
    terms_url: Option<String>,
    #[serde(default)]
    min_age: i32,
    #[serde(default)]
    household_days: i32,
    #[serde(default = "default_activate_days")]
    activate_days: i32,
    #[serde(default)]
    destination_note: Option<String>,
}

fn default_activate_days() -> i32 {
    30
}

/// POST /admin/reward-bank/items — create or edit a bank item. Any edit sends the item back to
/// "not verified", so a changed certificate must be re-checked before it shows to a customer.
pub async fn upsert_bank_item(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(b): Json<BankItem>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    need_operator(&claims)?;

    for u in [&b.link, &b.terms_url].into_iter().flatten() {
        if !u.is_empty() && !u.starts_with("https://") {
            return Err(AppError::Validation(
                "Links must start with https://".into(),
            ));
        }
    }
    // Stays must say "complimentary", never "free", and carry the 21+ / one-per-household limits.
    if matches!(b.kind.as_str(), "hotel_stay" | "resort") {
        let words = format!(
            "{} {} {}",
            b.name,
            b.value_label,
            b.destination_note.as_deref().unwrap_or("")
        )
        .to_lowercase();
        if words
            .split(|c: char| !c.is_alphanumeric())
            .any(|w| w == "free")
        {
            return Err(AppError::Validation(
                "Say \"complimentary\", not \"free\".".into(),
            ));
        }
        if b.fees_note.as_deref().unwrap_or("").trim().is_empty() {
            return Err(AppError::Validation(
                "Stays need a note about the taxes and fees the customer pays.".into(),
            ));
        }
        if b.household_days < 365 || b.min_age < 21 {
            return Err(AppError::Validation(
                "Stays must be 21+ and limited to one per household per year.".into(),
            ));
        }
    }

    let mut tx = s.service_db.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO loy_bank_items (id, provider_id, name, kind, value_label, delivery, link, external_ref, cost_cents, fees_note, terms_url, min_age, household_days, activate_days, destination_note)
         VALUES (COALESCE($1, gen_random_uuid()), $2, $3, $4, $5, $6, NULLIF($7, ''), NULLIF($8, ''), $9, NULLIF($10, ''), NULLIF($11, ''), $12, $13, $14, NULLIF($15, ''))
         ON CONFLICT (id) DO UPDATE SET provider_id = $2, name = $3, kind = $4, value_label = $5, delivery = $6,
           link = NULLIF($7, ''), external_ref = NULLIF($8, ''), cost_cents = $9,
           fees_note = NULLIF($10, ''), terms_url = NULLIF($11, ''), min_age = $12,
           household_days = $13, activate_days = $14, destination_note = NULLIF($15, ''),
           active = false, verified_at = NULL, verified_by = NULL
         RETURNING id",
    )
    .bind(b.id)
    .bind(&b.provider_id)
    .bind(&b.name)
    .bind(&b.kind)
    .bind(&b.value_label)
    .bind(&b.delivery)
    .bind(&b.link)
    .bind(&b.external_ref)
    .bind(b.cost_cents)
    .bind(&b.fees_note)
    .bind(&b.terms_url)
    .bind(b.min_age)
    .bind(b.household_days)
    .bind(b.activate_days)
    .bind(&b.destination_note)
    .fetch_one(&mut *tx)
    .await?;

    let actor = claims.sub.clone();
    sqlx::query("INSERT INTO loy_audit (actor, action, detail) VALUES ($1, 'bank.item_saved', $2)")
        .bind(&actor)
        .bind(json!({"item": id, "value": b.value_label}))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({"id": id})))
}

#[derive(Deserialize)]
pub struct Verify {
    live: bool,
}

/// POST /admin/reward-bank/items/:id/verify — the audit gate: a person confirms this exact
/// certificate exists in the member account, then it may go live.
pub async fn verify_bank_item(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(b): Json<Verify>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    need_operator(&claims)?;

    let mut tx = s.service_db.begin().await?;
    let (delivery, link, ext): (String, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT delivery, link, external_ref FROM loy_bank_items WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Item".into()))?;

    if b.live && delivery == "api" && ext.is_none() {
        return Err(AppError::Validation(
            "Add the certificate ID the delivery API uses first.".into(),
        ));
    }
    if b.live && delivery == "link" && link.is_none() {
        return Err(AppError::Validation(
            "Add the certificate link first.".into(),
        ));
    }

    sqlx::query(
        "UPDATE loy_bank_items SET active = $2, verified_at = CASE WHEN $2 THEN now() ELSE verified_at END, verified_by = CASE WHEN $2 THEN $3 ELSE verified_by END WHERE id = $1",
    )
    .bind(id)
    .bind(b.live)
    .bind(&claims.sub)
    .execute(&mut *tx)
    .await?;

    sqlx::query("INSERT INTO loy_audit (actor, action, detail) VALUES ($1, $2, $3)")
        .bind(&claims.sub)
        .bind(if b.live {
            "bank.item_verified"
        } else {
            "bank.item_paused"
        })
        .bind(json!({"item": id}))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({"ok": true})))
}

#[derive(Deserialize)]
pub struct Codes {
    codes: Vec<String>,
}

/// POST /admin/reward-bank/items/:id/codes — pre-load single-use certificate codes.
pub async fn load_codes(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(b): Json<Codes>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    need_operator(&claims)?;

    let list: Vec<String> = b
        .codes
        .iter()
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
        .collect();
    if list.is_empty() || list.len() > 5000 {
        return Err(AppError::Validation(
            "Paste between 1 and 5,000 certificates.".into(),
        ));
    }

    let mut tx = s.service_db.begin().await?;
    let n = sqlx::query(
        "INSERT INTO loy_bank_codes (item_id, code) SELECT $1, unnest($2::text[]) ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(&list)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    sqlx::query(
        "INSERT INTO loy_audit (actor, action, detail) VALUES ($1, 'bank.codes_loaded', $2)",
    )
    .bind(&claims.sub)
    .bind(json!({"item": id, "added": n}))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(
        json!({"added": n, "duplicates": list.len() as u64 - n}),
    ))
}

#[derive(Deserialize)]
pub struct Prov {
    active: bool,
    #[serde(default)]
    name: Option<String>,
}

/// PUT /admin/reward-bank/providers/:id — provider kill switch. Pausing hides every reward from
/// this provider at once; vouchers already issued are untouched.
pub async fn set_provider(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(b): Json<Prov>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    need_operator(&claims)?;

    let mut tx = s.service_db.begin().await?;
    sqlx::query(
        "INSERT INTO loy_providers (id, name, active) VALUES ($1, COALESCE($2, $1), $3)
         ON CONFLICT (id) DO UPDATE SET active = $3, name = COALESCE($2, loy_providers.name)",
    )
    .bind(&id)
    .bind(&b.name)
    .bind(b.active)
    .execute(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO loy_audit (actor, action, detail) VALUES ($1, 'bank.provider', $2)")
        .bind(&claims.sub)
        .bind(json!({"provider": id, "active": b.active}))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({"ok": true})))
}

// ─────────────────────────────────────────────────────────────────────────────
// REWARD BANK ITEM IMAGES — official product visuals (kanban t_e46b735d)
// ─────────────────────────────────────────────────────────────────────────────

/// Recognise the image content type from the BYTES themselves (magic bytes), never the caller's
/// claimed Content-Type or the filename alone. Stored bytes are served back under the sniffed type.
fn sniff_image_type(bytes: &[u8], fname: &str) -> String {
    if bytes.len() >= 8 && bytes[..8] == *b"\x89PNG\r\n\x1a\n" {
        return "image/png".to_string();
    }
    if bytes.len() >= 3 && bytes[..3] == *b"\xff\xd8\xff" {
        return "image/jpeg".to_string();
    }
    if bytes.len() >= 12 && bytes[..4] == *b"RIFF" && bytes[8..12] == *b"WEBP" {
        return "image/webp".to_string();
    }
    if bytes.len() >= 6 && (bytes[..6] == *b"GIF87a" || bytes[..6] == *b"GIF89a") {
        return "image/gif".to_string();
    }
    let ext = std::path::Path::new(fname)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png".to_string(),
        "jpg" | "jpeg" => "image/jpeg".to_string(),
        "webp" => "image/webp".to_string(),
        "gif" => "image/gif".to_string(),
        _ => "application/octet-stream".to_string(),
    }
}

/// GET /loyalty/reward-bank/items/:item_id/image — serve an item's official visual.
///
/// PUBLIC: a logged-out shopper browsing the reward shelf must be able to load the art, so this
/// route sits on the public allowlist and the handler needs no claims. The row's presence is the
/// flag — no row means 404 (never a redirect or a placeholder), which is how the mobile app knows
/// to fall back to its icon.
pub async fn serve_item_image(
    State(s): State<AppState>,
    Path(item_id): Path<Uuid>,
) -> Result<Response, AppError> {
    let row: Option<(String, Vec<u8>)> =
        sqlx::query_as("SELECT content_type, bytes FROM loy_bank_item_images WHERE item_id = $1")
            .bind(item_id)
            .fetch_optional(&s.db)
            .await?;

    let Some((content_type, bytes)) = row else {
        return Err(AppError::NotFound("Image".into()));
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
        .body(Body::from(bytes))
        .map_err(|e| AppError::Internal(format!("could not build the image response: {e}")))
}

/// POST /admin/reward-bank/items/:item_id/image — replace an item's visual (multipart field
/// `image`). The bytes are stored in the DB; a re-upload replaces the row in place.
pub async fn upload_item_image(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(item_id): Path<Uuid>,
    mut multipart: axum::extract::Multipart,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    need_operator(&claims)?;

    let mut bytes: Option<Vec<u8>> = None;
    let mut fname = String::new();
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name().map(|n| n == "image").unwrap_or(false) {
            fname = field.file_name().unwrap_or("").to_string();
            let data = field.bytes().await.unwrap_or_default();
            if !data.is_empty() {
                bytes = Some(data.to_vec());
            }
        }
    }

    let Some(bytes) = bytes else {
        return Err(AppError::BadRequest("Provide an 'image' field".into()));
    };
    if bytes.len() > 8 * 1024 * 1024 {
        return Err(AppError::Validation("Image must be under 8 MB".into()));
    }

    let content_type = sniff_image_type(&bytes, &fname);

    // Verify the item exists before storing (a clear 404 beats a dangling FK error).
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM loy_bank_items WHERE id = $1)")
            .bind(item_id)
            .fetch_one(&s.service_db)
            .await?;
    if !exists {
        return Err(AppError::NotFound("Item".into()));
    }

    sqlx::query(
        "INSERT INTO loy_bank_item_images (item_id, content_type, bytes) VALUES ($1, $2, $3)
         ON CONFLICT (item_id) DO UPDATE SET content_type = EXCLUDED.content_type, bytes = EXCLUDED.bytes, updated_at = now()",
    )
    .bind(item_id)
    .bind(&content_type)
    .bind(&bytes)
    .execute(&s.service_db)
    .await?;

    sqlx::query(
        "INSERT INTO loy_audit (actor, action, detail) VALUES ($1, 'bank.item_image_uploaded', $2)",
    )
    .bind(&claims.sub)
    .bind(json!({"item": item_id, "content_type": content_type, "bytes": bytes.len()}))
    .execute(&s.service_db)
    .await?;

    Ok(Json(json!({
        "item_id": item_id,
        "image_url": format!("/api/v1/loyalty/reward-bank/items/{item_id}/image")
    })))
}

/// DELETE /admin/reward-bank/items/:item_id/image — remove an item's visual. The public rewards API
/// then emits a NULL image_url for it and the app falls back to its icon.
pub async fn delete_item_image(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(item_id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    need_operator(&claims)?;

    sqlx::query("DELETE FROM loy_bank_item_images WHERE item_id = $1")
        .bind(item_id)
        .execute(&s.service_db)
        .await?;

    sqlx::query(
        "INSERT INTO loy_audit (actor, action, detail) VALUES ($1, 'bank.item_image_removed', $2)",
    )
    .bind(&claims.sub)
    .bind(json!({"item": item_id}))
    .execute(&s.service_db)
    .await?;

    Ok(Json(json!({"ok": true})))
}

// ─────────────────────────────────────────────────────────────────────────────
// LOYALTY REWARDS — the per-directory shelf (point price lives here)
// ─────────────────────────────────────────────────────────────────────────────

/// GET /directories/:slug/loyalty/rewards — the directory's shelf.
pub async fn list_rewards(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    // Authorization only: the shelf is now ONE network-wide source (directory_id NULL), but a
    // directory admin of this slug must still be able to view/edit it. The id is no longer used.
    let _ = crate::handlers::tenant_scope::assert_directory_admin_by_slug(&s.db, &claims, &slug)
        .await?;
    let rows: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(r) || jsonb_build_object(
            'items', (SELECT jsonb_agg(jsonb_build_object('level', t.level, 'item', to_jsonb(i) || jsonb_build_object('provider', p.name, 'provider_id', p.id)) ORDER BY t.level)
                       FROM loy_reward_tiers t JOIN loy_bank_items i ON i.id = t.item_id JOIN loy_providers p ON p.id = i.provider_id
                       WHERE t.reward_id = r.id)
         ) ORDER BY r.shelf), '[]')
         FROM loy_rewards r WHERE r.directory_id IS NULL",
    )
    .fetch_one(&s.db)
    .await?;
    Ok(Json(rows))
}

#[derive(Deserialize)]
pub struct RewardIn {
    #[serde(default)]
    id: Option<Uuid>,
    #[serde(default)]
    shelf: i32,
    name: String,
    #[serde(default)]
    description: String,
    points: i32,
    #[serde(default = "one")]
    min_businesses: i32,
    #[serde(default = "one")]
    max_per_month: i32,
    #[serde(default)]
    needs_approval: bool,
    #[serde(default)]
    active: bool,
    /// The bank item(s) this reward maps to, per velocity level: [{level, item_id}].
    #[serde(default)]
    items: Vec<RewardTierIn>,
}
#[derive(Deserialize)]
pub struct RewardTierIn {
    level: i32,
    item_id: Uuid,
}
fn one() -> i32 {
    1
}

/// POST /directories/:slug/loyalty/rewards — create or edit a shelf reward, and (re)map its
/// bank items per velocity level. The point price lives here, not on the bank item.
pub async fn upsert_reward(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Json(b): Json<RewardIn>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    let directory_id =
        crate::handlers::tenant_scope::assert_directory_admin_by_slug(&s.db, &claims, &slug)
            .await?;
    if b.points <= 0 {
        return Err(AppError::Validation("points must be at least 1".into()));
    }
    if b.items.is_empty() {
        return Err(AppError::Validation(
            "Map at least one bank item to this reward".into(),
        ));
    }

    let mut tx = s.db.begin().await?;
    // The shelf is ONE network-wide source (t_c0e4e5f8): rewards are directory_id NULL, shared by
    // every city. The directory-admin guard still authorizes the edit; the id is kept for the audit.
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO loy_rewards (id, directory_id, shelf, name, description, points, min_businesses, max_per_month, needs_approval, active)
         VALUES (COALESCE($1, gen_random_uuid()), NULL, $2, $3, $4, $5, $6, $7, $8, $9)
         ON CONFLICT (id) DO UPDATE SET shelf = $2, name = $3, description = $4, points = $5,
           min_businesses = $6, max_per_month = $7, needs_approval = $8, active = $9
         RETURNING id",
    )
    .bind(b.id)
    .bind(b.shelf)
    .bind(&b.name)
    .bind(&b.description)
    .bind(b.points)
    .bind(b.min_businesses)
    .bind(b.max_per_month)
    .bind(b.needs_approval)
    .bind(b.active)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query("DELETE FROM loy_reward_tiers WHERE reward_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for t in &b.items {
        sqlx::query("INSERT INTO loy_reward_tiers (reward_id, level, item_id) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(t.level)
            .bind(t.item_id)
            .execute(&mut *tx)
            .await?;
    }

    sqlx::query("INSERT INTO loy_audit (directory_id, actor, action, detail) VALUES ($1, $2, 'loyalty.reward_saved', $3)")
        .bind(directory_id)
        .bind(&claims.sub)
        .bind(json!({"reward": id, "points": b.points}))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({"id": id})))
}

// ─────────────────────────────────────────────────────────────────────────────
// PROGRAM MODE — chosen once, locked
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct ModeIn {
    mode: String,
}

/// POST /directories/:slug/loyalty/mode — set (and lock) the directory's loyalty mode.
/// A mode change is a deliberate admin action: it records the previous mode and an honour
/// window so rewards already earned under the old mode still work.
pub async fn set_mode(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Json(b): Json<ModeIn>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    let directory_id =
        crate::handlers::tenant_scope::assert_directory_admin_by_slug(&s.db, &claims, &slug)
            .await?;
    const MODES: [&str; 5] = [
        "reward_bank",
        "punch_card",
        "directory_funded",
        "clearinghouse",
        "offers_only",
    ];
    if !MODES.contains(&b.mode.as_str()) {
        return Err(AppError::Validation(format!(
            "mode must be one of {}",
            MODES.join(", ")
        )));
    }

    let mut tx = s.db.begin().await?;
    sqlx::query(
        "INSERT INTO loy_programs (directory_id, currency_name, currency_icon, mode)
         VALUES ($1, 'ZaarCash', '💎', $2)
         ON CONFLICT (directory_id) DO UPDATE SET
           prev_mode = loy_programs.mode,
           mode = EXCLUDED.mode,
           honor_until = CASE WHEN loy_programs.mode <> EXCLUDED.mode THEN now() + interval '90 days' ELSE loy_programs.honor_until END,
           updated_at = now()",
    )
    .bind(directory_id)
    .bind(&b.mode)
    .execute(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO loy_audit (directory_id, actor, action, detail) VALUES ($1, $2, 'loyalty.mode_set', $3)")
        .bind(directory_id)
        .bind(&claims.sub)
        .bind(json!({"mode": b.mode}))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({"ok": true, "mode": b.mode})))
}

// ─────────────────────────────────────────────────────────────────────────────
// BALANCE SCOPE — network-wide (one balance per person) or per-directory
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct ScopeIn {
    scope: String,
}

/// GET /directories/:slug/loyalty/balance-scope — the network's wallet scope for this directory.
pub async fn get_balance_scope(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    let directory_id =
        crate::handlers::tenant_scope::assert_directory_admin_by_slug(&s.db, &claims, &slug)
            .await?;
    let scope = crate::handlers::tenant_scope::loyalty_balance_scope(&s.db, directory_id).await?;
    Ok(Json(json!({
        "scope": match scope {
            crate::handlers::tenant_scope::BalanceScope::Network => "network",
            crate::handlers::tenant_scope::BalanceScope::Directory => "directory",
        }
    })))
}

/// PUT /directories/:slug/loyalty/balance-scope — set the network's wallet scope.
/// `network` = one ZaarCash balance per person across all cities (default);
/// `directory` = a separate balance per city. The switch is network-level, so flipping it
/// changes the whole network this directory belongs to.
pub async fn set_balance_scope(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Json(b): Json<ScopeIn>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    let directory_id =
        crate::handlers::tenant_scope::assert_directory_admin_by_slug(&s.db, &claims, &slug)
            .await?;
    if !matches!(b.scope.as_str(), "network" | "directory") {
        return Err(AppError::Validation(
            "scope must be 'network' or 'directory'".into(),
        ));
    }

    // Resolve this directory's network, then set the network-level switch.
    let network_id: Option<Uuid> =
        sqlx::query_scalar("SELECT network_id FROM directories WHERE id = $1")
            .bind(directory_id)
            .fetch_optional(&s.db)
            .await?
            .flatten();
    let Some(network_id) = network_id else {
        return Err(AppError::NotFound("directory has no network".into()));
    };

    sqlx::query("UPDATE networks SET balance_scope = $2, updated_at = now() WHERE id = $1")
        .bind(network_id)
        .bind(&b.scope)
        .execute(&s.db)
        .await?;
    sqlx::query("INSERT INTO loy_audit (directory_id, actor, action, detail) VALUES ($1, $2, 'loyalty.balance_scope_set', $3)")
        .bind(directory_id)
        .bind(&claims.sub)
        .bind(json!({"scope": b.scope, "network_id": network_id}))
        .execute(&s.db)
        .await?;
    Ok(Json(json!({"ok": true, "scope": b.scope})))
}

// ─────────────────────────────────────────────────────────────────────────────
// BUSINESSES + CUSTOMERS — the filterable loyalty admin lists
// ─────────────────────────────────────────────────────────────────────────────

/// GET /directories/:slug/loyalty/businesses?city=&niche=&tier=
pub async fn list_businesses(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    let directory_id =
        crate::handlers::tenant_scope::assert_directory_admin_by_slug(&s.db, &claims, &slug)
            .await?;

    let rows: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(b) || jsonb_build_object(
            'multiplier', COALESCE(t.loyalty_multiplier, 1.0),
            'tier_slug', t.slug,
            'earned', (SELECT COALESCE(SUM(CASE WHEN l.kind = 'earn' THEN l.points ELSE 0 END), 0)
                         FROM loy_ledger l WHERE l.directory_id = b.directory_id AND l.business_id = b.business_id)
         ) ORDER BY b.name), '[]')
         FROM loy_businesses b
         LEFT JOIN business_subscriptions bs ON bs.business_id = b.business_id AND bs.status = 'active'
         LEFT JOIN plan_tiers t ON t.id = bs.tier_id
         WHERE b.directory_id = $1
           AND ($2::text IS NULL OR b.category = $2)
           AND ($3::text IS NULL OR COALESCE(t.slug, 'unsubscribed') = $3)",
    )
    .bind(directory_id)
    .bind(params.get("niche").map(|s| s.as_str()))
    .bind(params.get("tier").map(|s| s.as_str()))
    .fetch_one(&s.db)
    .await?;
    Ok(Json(rows))
}

#[derive(Deserialize)]
pub struct BusinessEnrollIn {
    business_id: Uuid,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    category: Option<String>,
}

/// POST /directories/:slug/loyalty/businesses — enroll (or re-enroll) a directory business in
/// loyalty by writing its `loy_businesses` row. This is the WRITE side the read-side badges key
/// off (search `loyalty` flag, `/businesses/public`, the admin list); before this card nothing
/// wrote the table, so a real business could never flip the badge true.
pub async fn enroll_business(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Json(b): Json<BusinessEnrollIn>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    let directory_id =
        crate::handlers::tenant_scope::assert_directory_admin_by_slug(&s.db, &claims, &slug)
            .await?;

    // The business must be this directory's own; pull its canonical name + category so the
    // denormalized loy_businesses row never drifts from the listing.
    let row: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT b.name, cat.name AS category \
         FROM businesses b \
         LEFT JOIN directory_categories cat ON b.category_id = cat.id \
         WHERE b.id = $1 AND b.directory_id = $2",
    )
    .bind(b.business_id)
    .bind(directory_id)
    .fetch_optional(&s.db)
    .await?;
    let (name, category) = row.ok_or_else(|| AppError::NotFound("Business".into()))?;
    let name = b.name.unwrap_or(name);
    let category = b.category.or(category);

    let mut tx = s.db.begin().await?;
    // loy_businesses references loy_programs; seed the program row (default `offers_only`) if the
    // directory has no mode yet. ON CONFLICT leaves an already-chosen mode untouched.
    sqlx::query(
        "INSERT INTO loy_programs (directory_id) VALUES ($1) ON CONFLICT (directory_id) DO NOTHING",
    )
    .bind(directory_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO loy_businesses (directory_id, business_id, name, category, active)
         VALUES ($1, $2, $3, $4, true)
         ON CONFLICT (directory_id, business_id) DO UPDATE SET
           name = EXCLUDED.name,
           category = EXCLUDED.category,
           active = true",
    )
    .bind(directory_id)
    .bind(b.business_id)
    .bind(&name)
    .bind(category.as_deref())
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO loy_audit (directory_id, actor, action, detail) \
         VALUES ($1, $2, 'loyalty.business_enrolled', $3)",
    )
    .bind(directory_id)
    .bind(&claims.sub)
    .bind(json!({"business_id": b.business_id, "name": name}))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    // Visitor→business referral auto-verify (kanban t_039645e3): enrollment may be the last half
    // of a "claimed AND enrolled" pair. Pay any pending business-referral rows whose business is
    // now both claimed (active) and enrolled. A failure here must not fail the enrollment.
    if let Err(e) =
        crate::handlers::referral::auto_verify_business_referrals(&s.db, b.business_id).await
    {
        tracing::warn!(
            "[loyalty] business referral auto-verify failed for business {}: {e}",
            b.business_id
        );
    }

    Ok(Json(json!({"business_id": b.business_id, "active": true})))
}

/// DELETE /directories/:slug/loyalty/businesses/:business_id — de-enroll (active=false) so the
/// read-side `lb.active = true` filters drop the business and the loyalty badge flips off.
pub async fn deactivate_business(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path((slug, business_id)): Path<(String, Uuid)>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    let directory_id =
        crate::handlers::tenant_scope::assert_directory_admin_by_slug(&s.db, &claims, &slug)
            .await?;

    let mut tx = s.db.begin().await?;
    let n = sqlx::query(
        "UPDATE loy_businesses SET active = false WHERE directory_id = $1 AND business_id = $2",
    )
    .bind(directory_id)
    .bind(business_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound("Business".into()));
    }
    sqlx::query(
        "INSERT INTO loy_audit (directory_id, actor, action, detail) \
         VALUES ($1, $2, 'loyalty.business_deenrolled', $3)",
    )
    .bind(directory_id)
    .bind(&claims.sub)
    .bind(json!({"business_id": business_id}))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(json!({"business_id": business_id, "active": false})))
}

/// GET /directories/:slug/loyalty/businesses/candidates — every badgeable business in the
/// directory with an `enrolled` flag, to populate the enroll picker on the loyalty admin panel.
pub async fn candidate_businesses(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    let directory_id =
        crate::handlers::tenant_scope::assert_directory_admin_by_slug(&s.db, &claims, &slug)
            .await?;

    // Same visibility as the public listing: only businesses that can actually appear in search
    // (and so earn the badge) are offered for enrollment.
    let rows: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(r) ORDER BY r.name), '[]') \
         FROM ( \
           SELECT b.id, b.name, cat.name AS category, \
                  EXISTS (SELECT 1 FROM loy_businesses lb \
                          WHERE lb.directory_id = $1 AND lb.business_id = b.id AND lb.active) AS enrolled \
           FROM businesses b \
           LEFT JOIN directory_categories cat ON b.category_id = cat.id \
           WHERE b.directory_id = $1 \
             AND COALESCE(b.is_active, true) \
             AND COALESCE(b.business_type, 'local') = 'local' \
             AND COALESCE(b.is_franchise, false) = false \
             AND COALESCE(b.status, 'active') NOT IN ('draft', 'prospect') \
         ) r",
    )
    .bind(directory_id)
    .fetch_one(&s.db)
    .await?;
    Ok(Json(rows))
}

/// GET /directories/:slug/loyalty/customers?city=&name=
pub async fn list_customers(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    let directory_id =
        crate::handlers::tenant_scope::assert_directory_admin_by_slug(&s.db, &claims, &slug)
            .await?;
    let wkey = crate::handlers::tenant_scope::wallet_directory_key(&s.db, directory_id).await?;

    // Customers of a directory = visitors with ledger activity in THIS directory. Their balance
    // follows the network's balance scope: network-wide (one number across all cities) or
    // per-directory (this city's wallet only). earned / redeemed / vouchers stay per-directory so
    // the admin's report is scoped to this city (t_4e5a4558 + scope).
    let rows: Value = sqlx::query_scalar(
        r#"SELECT COALESCE(jsonb_agg(to_jsonb(x) ORDER BY x.balance DESC), '[]')
         FROM (
           SELECT u.user_id,
                  COALESCE((SELECT balance FROM loy_wallets WHERE user_id = u.user_id AND pool = 'network' AND directory_id IS NOT DISTINCT FROM $3), 0) AS balance,
                  COALESCE((SELECT SUM(l.points) FROM loy_ledger l WHERE l.directory_id = $1 AND l.user_id = u.user_id AND l.kind = 'earn'), 0) AS earned,
                  COALESCE((SELECT SUM(-l.points) FROM loy_ledger l WHERE l.directory_id = $1 AND l.user_id = u.user_id AND l.kind = 'redeem'), 0) AS redeemed,
                  COALESCE((SELECT COUNT(*) FROM loy_redemptions r WHERE r.directory_id = $1 AND r.user_id = u.user_id AND r.status <> 'rejected'), 0) AS vouchers
           FROM (SELECT DISTINCT user_id FROM loy_ledger WHERE directory_id = $1 AND pool = 'network') u
           WHERE $2::text IS NULL OR u.user_id::text = $2
         ) x"#,
    )
    .bind(directory_id)
    .bind(params.get("user_id").map(|s| s.as_str()))
    .bind(wkey)
    .fetch_one(&s.db)
    .await?;
    Ok(Json(rows))
}

// ─────────────────────────────────────────────────────────────────────────────
// BADGES — per-directory, admin-uploaded (bytes in runtime dir, URL in DB)
// ─────────────────────────────────────────────────────────────────────────────

/// GET /directories/:slug/loyalty/badges — the directory's uploaded badges, keyed by tier slug.
pub async fn list_badges(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    let directory_id =
        crate::handlers::tenant_scope::assert_directory_admin_by_slug(&s.db, &claims, &slug)
            .await?;
    let rows: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_object_agg(tier_slug, badge_url), '{}') FROM loyalty_badges WHERE directory_id = $1",
    )
    .bind(directory_id)
    .fetch_one(&s.db)
    .await?;
    Ok(Json(rows))
}

/// POST /directories/:slug/loyalty/badges — upload a badge for one tier. Multipart fields:
///   `tier_slug` (text) and `badge` (the image file). Bytes go to the runtime uploads dir; only
///   the public URL is stored. An empty slot simply has no row.
pub async fn upload_badge(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    mut multipart: axum::extract::Multipart,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    let directory_id =
        crate::handlers::tenant_scope::assert_directory_admin_by_slug(&s.db, &claims, &slug)
            .await?;

    let mut tier_slug: Option<String> = None;
    let mut bytes: Option<Vec<u8>> = None;
    let mut ext: Option<String> = None;

    while let Ok(Some(field)) = multipart.next_field().await {
        let Some(name) = field.name().map(|n| n.to_string()) else {
            continue;
        };
        match name.as_str() {
            "tier_slug" => {
                tier_slug = Some(field.text().await.unwrap_or_default().trim().to_string());
            }
            "badge" => {
                let fname = field.file_name().unwrap_or("").to_string();
                let data = field.bytes().await.unwrap_or_default();
                if data.is_empty() {
                    continue;
                }
                // Sanitize extension to a safe allowlist.
                let e = std::path::Path::new(&fname)
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_lowercase())
                    .unwrap_or_else(|| "png".to_string());
                ext = Some(match e.as_str() {
                    "png" | "jpg" | "jpeg" | "webp" | "svg" => e,
                    _ => "png".to_string(),
                });
                bytes = Some(data.to_vec());
            }
            _ => continue,
        }
    }

    let (Some(tier_slug), Some(bytes), Some(ext)) = (tier_slug, bytes, ext) else {
        return Err(AppError::BadRequest(
            "Provide 'tier_slug' and 'badge' fields".to_string(),
        ));
    };
    if tier_slug.is_empty() {
        return Err(AppError::Validation("tier_slug is required".to_string()));
    }
    if bytes.len() > 8 * 1024 * 1024 {
        return Err(AppError::Validation(
            "Badge image must be under 8 MB".to_string(),
        ));
    }

    // Write under the runtime uploads root (bind-mounted, survives rebuilds) — never frontend/.
    let root = crate::handlers::audience::uploads_root();
    let dir = format!("{root}/loyalty-badges/{directory_id}");
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to create badge dir: {e}")))?;
    let stored_name = format!("{tier_slug}.{ext}");
    let path = format!("{dir}/{stored_name}");
    tokio::fs::write(&path, &bytes)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to write badge: {e}")))?;

    let public_url = format!("/uploads/loyalty-badges/{directory_id}/{stored_name}");
    sqlx::query(
        "INSERT INTO loyalty_badges (directory_id, tier_slug, badge_url) VALUES ($1, $2, $3)
         ON CONFLICT (directory_id, tier_slug) DO UPDATE SET badge_url = EXCLUDED.badge_url, updated_at = now()",
    )
    .bind(directory_id)
    .bind(&tier_slug)
    .bind(&public_url)
    .execute(&s.db)
    .await?;

    sqlx::query("INSERT INTO loy_audit (directory_id, actor, action, detail) VALUES ($1, $2, 'loyalty.badge_uploaded', $3)")
        .bind(directory_id)
        .bind(&claims.sub)
        .bind(json!({"tier": tier_slug, "url": public_url}))
        .execute(&s.db)
        .await?;

    Ok(Json(
        json!({"tier_slug": tier_slug, "badge_url": public_url}),
    ))
}
