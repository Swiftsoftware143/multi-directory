//! Phase 4 — API Complete
//! Rate limiting per API key, webhook support for major events

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::{DateTime, Utc};
use rand::Rng;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{ApiResult, AppError};
use crate::AppState;
use sqlx::Row;

// ── API Keys ──────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ApiKey {
    pub id: Uuid,
    pub user_id: Uuid,
    pub tenant_id: Option<Uuid>,
    pub name: String,
    pub key_hash: String,
    pub key_prefix: String,
    pub scopes: Option<Vec<String>>,
    pub rate_limit_per_minute: Option<i32>,
    pub rate_limit_per_hour: Option<i32>,
    pub is_active: Option<bool>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct ApiKeyResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub tenant_id: Option<Uuid>,
    pub name: String,
    pub key_prefix: String,
    pub scopes: Option<Vec<String>>,
    pub rate_limit_per_minute: Option<i32>,
    pub rate_limit_per_hour: Option<i32>,
    pub is_active: Option<bool>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_key: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateApiKeyRequest {
    pub name: String,
    pub scopes: Option<Vec<String>>,
    pub rate_limit_per_minute: Option<i32>,
    pub rate_limit_per_hour: Option<i32>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateApiKeyRequest {
    pub name: Option<String>,
    pub scopes: Option<Vec<String>>,
    pub rate_limit_per_minute: Option<i32>,
    pub rate_limit_per_hour: Option<i32>,
    pub is_active: Option<bool>,
    pub expires_at: Option<DateTime<Utc>>,
}

pub(crate) fn generate_api_key() -> (String, String, String) {
    let prefix: String = rand::thread_rng()
        .sample_iter(&rand::distributions::Alphanumeric)
        .take(8)
        .map(char::from)
        .collect();

    let secret: String = rand::thread_rng()
        .sample_iter(&rand::distributions::Alphanumeric)
        .take(40)
        .map(char::from)
        .collect();

    let raw_key = format!("md_{}_{}", prefix, secret);
    let hash = sha256_hash(&raw_key);

    (raw_key, hash, prefix)
}

fn sha256_hash(input: &str) -> String {
    let hash = ring::digest::digest(&ring::digest::SHA256, input.as_bytes());
    hex::encode(hash.as_ref())
}

/// POST /api/v1/admin/api-keys — create a new API key
pub async fn create_api_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateApiKeyRequest>,
) -> ApiResult<impl IntoResponse> {
    // The key belongs to the authenticated operator. This used to bind Uuid::nil() "to be set by
    // auth middleware" — nothing ever set it, and api_keys.user_id is NOT NULL with an FK to
    // users(id), so EVERY create 500'd (api_keys_user_id_fkey). Found by the new admin API-access
    // UI (card B91) — the back end had never actually been exercised.
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &state.config.jwt_secret)?;
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

    let (raw_key, key_hash, key_prefix) = generate_api_key();

    let api_key = sqlx::query_as::<_, ApiKey>(
        "INSERT INTO api_keys (user_id, name, key_hash, key_prefix, scopes, rate_limit_per_minute, rate_limit_per_hour, expires_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING *"
    )
    .bind(user_id)
    .bind(&req.name)
    .bind(&key_hash)
    .bind(&key_prefix)
    .bind(&req.scopes)
    .bind(req.rate_limit_per_minute)
    .bind(req.rate_limit_per_hour)
    .bind(req.expires_at)
    .fetch_one(&state.db)
    .await?;

    let mut resp: ApiKeyResponse = api_key.into();
    resp.raw_key = Some(raw_key);

    Ok((StatusCode::CREATED, Json(serde_json::json!(resp))))
}

/// GET /api/v1/admin/api-keys — list all API keys
pub async fn list_api_keys(State(state): State<AppState>) -> ApiResult<impl IntoResponse> {
    let keys = sqlx::query_as::<_, ApiKey>("SELECT * FROM api_keys ORDER BY created_at DESC")
        .fetch_all(&state.db)
        .await?;

    let resp: Vec<ApiKeyResponse> = keys.into_iter().map(|k| k.into()).collect();
    Ok(Json(serde_json::json!(resp)))
}

/// GET /api/v1/admin/api-keys/:id — get a single API key
pub async fn get_api_key(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let key = sqlx::query_as::<_, ApiKey>("SELECT * FROM api_keys WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("API key not found".to_string()))?;

    Ok(Json(serde_json::json!(ApiKeyResponse::from(key))))
}

/// PUT /api/v1/admin/api-keys/:id — update API key settings
pub async fn update_api_key(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateApiKeyRequest>,
) -> ApiResult<impl IntoResponse> {
    let key = sqlx::query_as::<_, ApiKey>(
        "UPDATE api_keys SET
            name = COALESCE($1, name),
            scopes = COALESCE($2, scopes),
            rate_limit_per_minute = COALESCE($3, rate_limit_per_minute),
            rate_limit_per_hour = COALESCE($4, rate_limit_per_hour),
            is_active = COALESCE($5, is_active),
            expires_at = COALESCE($6, expires_at),
            updated_at = NOW()
         WHERE id = $7 RETURNING *",
    )
    .bind(&req.name)
    .bind(&req.scopes)
    .bind(req.rate_limit_per_minute)
    .bind(req.rate_limit_per_hour)
    .bind(req.is_active)
    .bind(req.expires_at)
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("API key not found".to_string()))?;

    Ok(Json(serde_json::json!(ApiKeyResponse::from(key))))
}

/// DELETE /api/v1/admin/api-keys/:id — revoke an API key
pub async fn delete_api_key(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let result = sqlx::query("DELETE FROM api_keys WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("API key not found".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}

/// POST /api/v1/admin/api-keys/verify — verify an API key and return its info
pub async fn verify_api_key(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<impl IntoResponse> {
    let auth_header = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized)?;

    let key = auth_header
        .strip_prefix("Bearer ")
        .or_else(|| {
            // Also accept just the raw key without Bearer prefix
            if auth_header.starts_with("md_") {
                Some(auth_header)
            } else {
                None
            }
        })
        .ok_or_else(|| AppError::Unauthorized)?;

    let hash = sha256_hash(key);
    let api_key = sqlx::query_as::<_, ApiKey>(
        // Hash-only: the key is verified by the SHA-256 of the FULL key. Matching on
        // `key_prefix` as an alternative let the 8-char prefix alone (which the admin list
        // displays) verify as if it were the whole secret — a prefix must never authenticate.
        "SELECT * FROM api_keys WHERE key_hash = $1",
    )
    .bind(&hash)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Unauthorized)?;

    let is_active = api_key.is_active.unwrap_or(false);
    if !is_active {
        return Err(AppError::Forbidden("API key is deactivated".to_string()));
    }

    if let Some(expires) = api_key.expires_at {
        if Utc::now() > expires {
            return Err(AppError::Forbidden("API key has expired".to_string()));
        }
    }

    // Update last_used_at
    sqlx::query("UPDATE api_keys SET last_used_at = NOW() WHERE id = $1")
        .bind(api_key.id)
        .execute(&state.db)
        .await?;

    Ok(Json(serde_json::json!({
        "valid": true,
        "key_id": api_key.id,
        "name": api_key.name,
        "scopes": api_key.scopes,
        "rate_limit_per_minute": api_key.rate_limit_per_minute,
        "rate_limit_per_hour": api_key.rate_limit_per_hour,
    })))
}

impl From<ApiKey> for ApiKeyResponse {
    fn from(k: ApiKey) -> Self {
        Self {
            id: k.id,
            user_id: k.user_id,
            tenant_id: k.tenant_id,
            name: k.name,
            key_prefix: k.key_prefix,
            scopes: k.scopes,
            rate_limit_per_minute: k.rate_limit_per_minute,
            rate_limit_per_hour: k.rate_limit_per_hour,
            is_active: k.is_active,
            last_used_at: k.last_used_at,
            expires_at: k.expires_at,
            created_at: k.created_at,
            updated_at: k.updated_at,
            raw_key: None,
        }
    }
}

// ── Webhooks ─────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Webhook {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub tenant_id: Option<Uuid>,
    pub directory_id: Option<Uuid>,
    pub url: String,
    pub events: Vec<String>,
    /// The signing secret is never serialized back to a client — it is a shared secret the
    /// receiver verifies against, and the operator who set it already knows it. Echoing it in
    /// every list/get/update response (as this did) turned each read into a leak surface (logs,
    /// browser devtools, caches). Same discipline as api_keys, whose raw key is shown only once.
    #[serde(skip_serializing)]
    pub secret: Option<String>,
    pub is_active: Option<bool>,
    pub retry_count: Option<i32>,
    pub timeout_seconds: Option<i32>,
    pub last_triggered_at: Option<DateTime<Utc>>,
    pub last_success_at: Option<DateTime<Utc>>,
    pub last_failure_at: Option<DateTime<Utc>>,
    pub failure_count: Option<i32>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct WebhookDelivery {
    pub id: Uuid,
    pub webhook_id: Uuid,
    pub event_type: String,
    pub payload: serde_json::Value,
    pub status: String,
    pub attempt_count: Option<i32>,
    pub max_attempts: Option<i32>,
    pub response_status_code: Option<i32>,
    pub response_body: Option<String>,
    pub error_message: Option<String>,
    pub next_retry_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateWebhookRequest {
    pub url: String,
    pub events: Vec<String>,
    pub directory_id: Option<Uuid>,
    pub secret: Option<String>,
    pub retry_count: Option<i32>,
    pub timeout_seconds: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateWebhookRequest {
    pub url: Option<String>,
    pub events: Option<Vec<String>>,
    pub secret: Option<String>,
    pub is_active: Option<bool>,
    pub retry_count: Option<i32>,
    pub timeout_seconds: Option<i32>,
}

/// The event names a subscriber may pick.
///
/// This used to be a static list of eleven names (`business.created`, `deal.created`,
/// `submission.approved`, …) that NO code path ever emitted, while the events the platform really
/// records (`businesses.created`, `reviews.approved`, `service_booking_created`, …) were rejected
/// with 422. So the screen could only subscribe you to silence.
///
/// Now the allow-list is the platform's own ledger — every event type present in
/// `directory_events` — plus `*` (everything) and the handful of names written by code paths that
/// may not have fired yet on a brand-new install. It cannot drift from reality again: the moment
/// the app records a new event type, that type is subscribable.
async fn valid_webhook_events(db: &sqlx::PgPool) -> Vec<String> {
    // Names written by code paths that may not have produced a row yet on a fresh install.
    const SEEDED: &[&str] = &[
        "service_booking_created",
        "contact.created",
        "businesses.created",
        "businesses.updated",
        "businesses.deleted",
        "directories.created",
        "directories.updated",
        "directories.deleted",
        "directory_categories.created",
        "directory_categories.updated",
        "directory_categories.deleted",
        "reviews.created",
        "reviews.approved",
        "reviews.rejected",
        "*",
    ];

    let mut events: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT event_type FROM directory_events WHERE event_type IS NOT NULL",
    )
    .fetch_all(db)
    .await
    .unwrap_or_default();

    for seed in SEEDED {
        if !events.iter().any(|e| e == seed) {
            events.push((*seed).to_string());
        }
    }
    events.sort();
    events
}

/// POST /api/v1/admin/webhooks — register a webhook
pub async fn create_webhook(
    State(state): State<AppState>,
    Json(req): Json<CreateWebhookRequest>,
) -> ApiResult<impl IntoResponse> {
    let valid_events = valid_webhook_events(&state.db).await;

    for event in &req.events {
        if !valid_events.iter().any(|v| v == event) {
            return Err(AppError::Validation(format!(
                "Invalid event '{}'. Valid events: {:?}",
                event, valid_events
            )));
        }
    }

    let webhook = sqlx::query_as::<_, Webhook>(
        "INSERT INTO webhooks (url, events, directory_id, secret, retry_count, timeout_seconds)
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING *",
    )
    .bind(&req.url)
    .bind(&req.events)
    .bind(req.directory_id)
    .bind(&req.secret)
    .bind(req.retry_count)
    .bind(req.timeout_seconds)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(serde_json::json!(webhook))))
}

/// GET /api/v1/admin/webhooks — list webhooks
pub async fn list_webhooks(State(state): State<AppState>) -> ApiResult<impl IntoResponse> {
    let webhooks = sqlx::query_as::<_, Webhook>("SELECT * FROM webhooks ORDER BY created_at DESC")
        .fetch_all(&state.db)
        .await?;
    Ok(Json(serde_json::json!(webhooks)))
}

/// GET /api/v1/admin/webhooks/:id — get a webhook
pub async fn get_webhook(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let webhook = sqlx::query_as::<_, Webhook>("SELECT * FROM webhooks WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Webhook not found".to_string()))?;
    Ok(Json(serde_json::json!(webhook)))
}

/// PUT /api/v1/admin/webhooks/:id — update a webhook
pub async fn update_webhook(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateWebhookRequest>,
) -> ApiResult<impl IntoResponse> {
    let webhook = sqlx::query_as::<_, Webhook>(
        "UPDATE webhooks SET
            url = COALESCE($1, url),
            events = COALESCE($2, events),
            secret = COALESCE($3, secret),
            is_active = COALESCE($4, is_active),
            -- Resuming a webhook is a deliberate act, so it clears the run-of-failures count
            -- that auto-paused it; without this the next single failure would pause it again
            -- the instant it was resumed.
            failure_count = CASE WHEN $4::boolean IS TRUE THEN 0 ELSE failure_count END,
            retry_count = COALESCE($5, retry_count),
            timeout_seconds = COALESCE($6, timeout_seconds),
            updated_at = NOW()
         WHERE id = $7 RETURNING *",
    )
    .bind(&req.url)
    .bind(&req.events)
    .bind(&req.secret)
    .bind(req.is_active)
    .bind(req.retry_count)
    .bind(req.timeout_seconds)
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Webhook not found".to_string()))?;
    Ok(Json(serde_json::json!(webhook)))
}

/// DELETE /api/v1/admin/webhooks/:id — delete a webhook
pub async fn delete_webhook(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let result = sqlx::query("DELETE FROM webhooks WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Webhook not found".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}

/// GET /api/v1/admin/webhooks/:id/deliveries — list deliveries for a webhook
pub async fn list_webhook_deliveries(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    // A webhook and its delivery log (endpoints + payloads) belong to the tenant that registered
    // it or to the directory it is scoped to.
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &state.config.jwt_secret)?;
    if !crate::handlers::tenant_scope::is_platform_operator(&claims) {
        let dir: Option<Uuid> = sqlx::query_scalar::<_, Option<Uuid>>(
            "SELECT directory_id FROM webhooks WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .flatten();
        let mut ok = match dir {
            Some(d) => crate::handlers::tenant_scope::can_admin_directory(&state.db, &claims, d)
                .await
                .unwrap_or(false),
            None => false,
        };
        if !ok {
            ok = crate::handlers::tenant_scope::assert_user_row_tenant(
                &state.db,
                &claims,
                "webhooks",
                id,
                "Webhook not found",
            )
            .await
            .is_ok();
        }
        if !ok {
            return Err(AppError::NotFound("Webhook not found".to_string()));
        }
    }

    let deliveries = sqlx::query_as::<_, WebhookDelivery>(
        "SELECT * FROM webhook_deliveries WHERE webhook_id = $1 ORDER BY created_at DESC LIMIT 50",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(serde_json::json!(deliveries)))
}

// ── Webhook Dispatcher (internal) ─────────────────────────────────────────────

/// Consecutive failed deliveries after which a webhook is paused automatically.
///
/// Without this a consumer whose endpoint has gone away keeps being called on every single
/// event, forever: measured 2026-11-11, a test endpoint registered in July still received
/// every business write and had logged 213 failed deliveries, all of them retried three
/// times. Pausing is what every webhook provider does (Stripe disables after N consecutive
/// failures) and it makes the failure visible on the Webhooks screen instead of silently
/// burning work on every write.
const WEBHOOK_MAX_CONSECUTIVE_FAILURES: i32 = 20;

/// Call this internally when an event happens to dispatch to matching webhooks.
///
/// `db` rather than `AppState` so the background drain (`webhook_dispatch`) can call it with the
/// pool it already holds. A webhook subscribed to `*` receives every event.
pub async fn dispatch_webhook_event(
    db: &sqlx::PgPool,
    event_type: &str,
    entity_type: &str,
    entity_id: Uuid,
    payload: serde_json::Value,
) {
    let webhooks = sqlx::query_as::<_, Webhook>(
        "SELECT * FROM webhooks
          WHERE ($1 = ANY(events) OR '*' = ANY(events)) AND is_active = true",
    )
    .bind(event_type)
    .fetch_all(db)
    .await;

    let webhooks = match webhooks {
        Ok(w) => w,
        Err(e) => {
            tracing::error!("Failed to fetch webhooks for event {}: {}", event_type, e);
            return;
        }
    };

    if webhooks.is_empty() {
        return;
    }

    let full_payload = serde_json::json!({
        "event": event_type,
        "entity_type": entity_type,
        "entity_id": entity_id,
        "timestamp": Utc::now().to_rfc3339(),
        "data": payload,
    });

    for webhook in &webhooks {
        let delivery_id = Uuid::new_v4();

        // Create delivery record
        let _ = sqlx::query(
            "INSERT INTO webhook_deliveries (id, webhook_id, event_type, payload, status)
             VALUES ($1, $2, $3, $4::jsonb, 'pending')",
        )
        .bind(delivery_id)
        .bind(webhook.id)
        .bind(event_type)
        .bind(&payload)
        .execute(db)
        .await;

        // Fire webhook (fire-and-forget)
        let wh_id = webhook.id;
        let webhook_url = webhook.url.clone();
        let webhook_secret = webhook.secret.clone();
        let timeout_secs = webhook.timeout_seconds.unwrap_or(10) as u64;
        let max_retries = webhook.retry_count.unwrap_or(3);
        let payload = full_payload.clone();
        let db_write = db.clone();

        // Fire-and-forget delivery runs in the SERVICE scope: it updates `webhooks` (an RLS
        // tenant table) after the request has gone, with no tenant behind it (kanban t_dd1da2d2).
        tokio::spawn(crate::db::service_scope(async move {
            let mut last_error: Option<String> = None;
            let mut attempt = 0i32;

            while attempt < max_retries {
                attempt += 1;
                let client = reqwest::Client::builder()
                    .timeout(std::time::Duration::from_secs(timeout_secs))
                    .build();

                let client = match client {
                    Ok(c) => c,
                    Err(e) => {
                        tracing::error!("Failed to build HTTP client for webhook: {}", e);
                        break;
                    }
                };

                let mut req = client
                    .post(&webhook_url)
                    .json(&payload)
                    .header("Content-Type", "application/json")
                    .header("User-Agent", "MultiDirectory-Webhook/1.0");

                if let Some(secret) = &webhook_secret {
                    req = req.header(
                        "X-Webhook-Signature",
                        sha256_hash(&format!(
                            "{}{}",
                            secret,
                            serde_json::to_string(&payload).unwrap_or_default()
                        )),
                    );
                    req = req.header("X-Webhook-Secret", secret.as_str());
                }

                match req.send().await {
                    Ok(resp) => {
                        let status_code = resp.status().as_u16() as i32;
                        let response_body = resp.text().await.unwrap_or_default();

                        let delivery_status = if status_code < 500 {
                            "delivered"
                        } else {
                            "failed"
                        };

                        let _ = sqlx::query(
                            "UPDATE webhook_deliveries SET status = $1, attempt_count = $2, response_status_code = $3, response_body = $4, completed_at = NOW() WHERE id = $5"
                        )
                        .bind(delivery_status)
                        .bind(attempt)
                        .bind(status_code)
                        .bind(&response_body)
                        .bind(delivery_id)
                        .execute(&db_write)
                        .await;

                        // Success resets the CONSECUTIVE-failure counter (the auto-pause below
                        // counts failures in a row, so a consumer that recovers starts clean).
                        // A >=500 answer only stamps the failure time here — the counter is
                        // incremented ONCE after the retry loop, not once per attempt (it used
                        // to be incremented per attempt AND again at the end, so three failed
                        // attempts advanced it by four and the auto-pause would have fired early).
                        let _ = sqlx::query(
                            "UPDATE webhooks SET last_triggered_at = NOW(),
                               last_success_at = CASE WHEN $1 = 'delivered' THEN NOW() ELSE last_success_at END,
                               last_failure_at = CASE WHEN $1 = 'failed' THEN NOW() ELSE last_failure_at END,
                               failure_count = CASE WHEN $1 = 'delivered' THEN 0 ELSE failure_count END
                             WHERE id = $2"
                        )
                        .bind(delivery_status)
                        .bind(wh_id)
                        .execute(&db_write)
                        .await;

                        if status_code < 500 {
                            return; // success
                        }
                        last_error = Some(format!("HTTP {}", status_code));
                    }
                    Err(e) => {
                        last_error = Some(e.to_string());
                        tracing::warn!("Webhook delivery attempt {} failed: {}", attempt, e);
                    }
                }

                if attempt < max_retries {
                    tokio::time::sleep(std::time::Duration::from_secs(2u64.pow(attempt as u32)))
                        .await;
                }
            }

            // Final failure
            let _ = sqlx::query(
                "UPDATE webhook_deliveries SET status = 'failed', attempt_count = $1, error_message = $2, completed_at = NOW() WHERE id = $3"
            )
            .bind(attempt)
            .bind(&last_error)
            .bind(delivery_id)
            .execute(&db_write)
            .await;

            // Final failure: count it ONCE, and pause the webhook after a run of failures so a
            // dead endpoint stops being called on every event (the reason shows on the screen).
            let _ = sqlx::query(
                "UPDATE webhooks SET last_triggered_at = NOW(), last_failure_at = NOW(),
                   failure_count = failure_count + 1,
                   is_active = CASE WHEN failure_count + 1 >= $2 THEN false ELSE is_active END
                 WHERE id = $1",
            )
            .bind(wh_id)
            .bind(WEBHOOK_MAX_CONSECUTIVE_FAILURES)
            .execute(&db_write)
            .await;
        }));
    }

    // Update last_triggered_at
    let _ = sqlx::query(
        "UPDATE webhooks SET last_triggered_at = NOW() WHERE id = ANY($1) AND is_active = true",
    )
    .bind(webhooks.iter().map(|w| w.id).collect::<Vec<_>>())
    .execute(db)
    .await;
}

/// GET /api/v1/admin/api-keys/:id/usage — get usage stats for an API key
pub async fn get_api_key_usage(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    // API-key usage is private to the tenant that owns the key: any signed-in admin could
    // previously read any key's usage by guessing its id.
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &state.config.jwt_secret)?;
    crate::handlers::tenant_scope::assert_user_row_tenant(
        &state.db,
        &claims,
        "api_keys",
        id,
        "API key not found",
    )
    .await?;

    let minute_usage: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM api_key_usage WHERE api_key_id = $1 AND created_at > NOW() - INTERVAL '1 minute'"
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .unwrap_or(0);

    let hour_usage: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM api_key_usage WHERE api_key_id = $1 AND created_at > NOW() - INTERVAL '1 hour'"
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .unwrap_or(0);

    let total_usage: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM api_key_usage WHERE api_key_id = $1")
            .bind(id)
            .fetch_one(&state.db)
            .await
            .unwrap_or(0);

    let recent: Vec<serde_json::Value> = sqlx::query(
        "SELECT endpoint, method, status_code, created_at FROM api_key_usage WHERE api_key_id = $1 ORDER BY created_at DESC LIMIT 20"
    )
    .bind(id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default()
    .iter()
    .map(|r| {
        serde_json::json!({
            "endpoint": r.get::<String, _>("endpoint"),
            "method": r.get::<String, _>("method"),
            "status_code": r.get::<Option<i32>, _>("status_code"),
            "created_at": r.get::<DateTime<Utc>, _>("created_at"),
        })
    })
    .collect();

    Ok(Json(serde_json::json!({
        "minute_usage": minute_usage,
        "hour_usage": hour_usage,
        "total_usage": total_usage,
        "recent_calls": recent,
    })))
}
