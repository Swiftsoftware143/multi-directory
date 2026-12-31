//! Payment provider management & checkout session creation.
//!
//! Endpoints:
//! - GET    /api/v1/payment-providers          (list configured providers, keys masked)
//! - POST   /api/v1/payment-providers          (create/update — super admin only)
//! - DELETE /api/v1/payment-providers/{type}   (remove — super admin only)
//! - POST   /api/v1/checkout/create            (create a Stripe/PayPal checkout session)
//! - GET    /api/v1/checkout/sessions          (list checkout sessions for this tenant)
//! - POST   /api/v1/webhooks/stripe            (Stripe webhook receiver — no auth)
//! - POST   /api/v1/webhooks/paypal            (PayPal webhook receiver — no auth)

use axum::{
    extract::{Json, Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Extension,
};
use base64::{engine::general_purpose, Engine as _};
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

use crate::auth::middleware::{is_admin, is_super_admin};
use crate::auth::models::Claims;
use crate::error::{ApiResult, AppError};
use crate::security::provider_key_crypto as keycrypto;
use crate::AppState;

// ──────────────────────────────────────────────
// Admin: Payment Provider CRUD
// ──────────────────────────────────────────────

/// True when a stored (encrypted) credential column holds a value; `NULL` and `''` both mean
/// "not configured".
fn stored_column_has_value(v: &Option<String>) -> bool {
    v.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false)
}

/// Stripe and PayPal are the two gateways whose receivers verify a signature before an event may
/// complete a checkout, so each one needs a value stored before it may be armed:
///   * stripe — the endpoint's signing secret (`whsec_…`), used for the HMAC check
///   * paypal — the Webhook ID from the PayPal dashboard. PayPal verifies server-side through
///     `POST /v1/notifications/verify-webhook-signature`, which needs the Webhook ID plus the
///     client credentials; PayPal issues no HMAC secret, so the "webhook secret" field holds the id.
///
/// Activating either without that value used to be allowed, and the receiver then ACCEPTED
/// unverified events — a forged `checkout.session.completed` naming a pending
/// `provider_session_id` would have completed that session and fired fulfillment. The receivers now
/// fail closed; this guard stops the misconfiguration at the source so an operator cannot quietly
/// arm an unverified receiver.
fn require_webhook_config_for_activation(
    provider_type: &str,
    is_active: bool,
    api_key_present: bool,
    webhook_value_present: bool,
) -> Result<(), AppError> {
    // Gateways with no receiver implemented cannot be armed: there is nothing to verify an event
    // against, so an "active" one would be a fake promising payments it can never take. They stay
    // selectable and storable (the operator can record which gateway they intend to use), but
    // activation is refused until the receiver is built.
    if is_active && !matches!(provider_type, "stripe" | "paypal") {
        return Err(AppError::BadRequest(format!(
            "'{provider_type}' has no payment receiver built yet, so it cannot be activated. \
                 Save its details if you wish, but leave it disabled until its receiver exists."
        )));
    }

    if !is_active {
        return Ok(());
    }

    if !webhook_value_present {
        return Err(AppError::BadRequest(
            match provider_type {
                "stripe" => {
                    "Stripe cannot be activated without its webhook signing secret (whsec_…): \
                     without it /api/v1/webhooks/stripe cannot verify anything. Copy the signing \
                     secret from the webhook endpoint in the Stripe dashboard and save it in the \
                     same form."
                }
                _ => {
                    "PayPal cannot be activated without its Webhook ID: without it \
                     /api/v1/webhooks/paypal cannot verify anything. Copy the Webhook ID from the \
                     webhook in the PayPal dashboard and save it in the same form."
                }
            }
            .to_string(),
        ));
    }

    if provider_type == "paypal" && !api_key_present {
        return Err(AppError::BadRequest(
            "PayPal cannot be activated without its client_id:secret — PayPal verifies webhooks \
             server-side with those credentials."
                .into(),
        ));
    }

    Ok(())
}

/// GET /api/v1/payment-providers
/// List all configured payment providers (credentials never returned — status only)
pub async fn list_payment_providers(State(state): State<AppState>) -> ApiResult<impl IntoResponse> {
    let rows = sqlx::query(
        r#"SELECT id, provider_type, label, is_active,
                  CASE WHEN api_key_encrypted IS NOT NULL AND api_key_encrypted != '' THEN 'configured' ELSE 'not_configured' END as key_status,
                  CASE WHEN webhook_secret_encrypted IS NOT NULL AND webhook_secret_encrypted != '' THEN 'configured' ELSE 'not_configured' END as webhook_secret_status,
                  COALESCE(publishable_key, '') as publishable_key,
                  is_test_mode, config, created_at, updated_at
           FROM payment_providers
           ORDER BY provider_type ASC"#,
    )
    .fetch_all(&state.db)
    .await?;

    let providers: Vec<serde_json::Value> = rows
        .iter()
        .map(|r| {
            json!({
                "id": r.try_get::<Uuid,_>("id").map(|u| u.to_string()).unwrap_or_default(),
                "provider_type": r.try_get::<&str,_>("provider_type").unwrap_or(""),
                "label": r.try_get::<&str,_>("label").unwrap_or(""),
                "is_active": r.try_get::<bool,_>("is_active").unwrap_or(false),
                "key_status": r.try_get::<&str,_>("key_status").unwrap_or("not_configured"),
                "webhook_secret_status": r.try_get::<&str,_>("webhook_secret_status").unwrap_or("not_configured"),
                "publishable_key": r.try_get::<&str,_>("publishable_key").unwrap_or(""),
                // The public receiver URL for this provider, so the admin panel can show the
                // operator exactly what to register in the gateway dashboard. Empty for the
                // provider types that have no receiver implemented.
                "webhook_url": match r.try_get::<&str,_>("provider_type").unwrap_or("") {
                    "stripe" => "/api/v1/webhooks/stripe",
                    "paypal" => "/api/v1/webhooks/paypal",
                    _ => "",
                },
                // True only for the gateways whose receiver verifies a signature today (stripe,
                // paypal). The Integration Center reads this to label the rest "no receiver yet"
                // rather than hardcoding the set in the SPA.
                "has_receiver": matches!(
                    r.try_get::<&str,_>("provider_type").unwrap_or(""),
                    "stripe" | "paypal"
                ),
                "is_test_mode": r.try_get::<bool,_>("is_test_mode").unwrap_or(true),
                "config": r.try_get::<serde_json::Value,_>("config").unwrap_or(json!({})),
                "created_at": r.try_get::<chrono::DateTime<chrono::Utc>,_>("created_at")
                    .map(|t| t.to_rfc3339()).unwrap_or_default(),
                "updated_at": r.try_get::<chrono::DateTime<chrono::Utc>,_>("updated_at")
                    .map(|t| t.to_rfc3339()).unwrap_or_default(),
            })
        })
        .collect();

    Ok(Json(json!({"providers": providers})))
}

/// POST /api/v1/payment-providers
/// Create or update a payment provider configuration
pub async fn upsert_payment_provider(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    // Super admin only
    if !is_super_admin(&claims) {
        return Err(AppError::Forbidden(
            "Only super admins can manage payment providers".into(),
        ));
    }

    let provider_type = req
        .get("provider_type")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            AppError::BadRequest(
                "provider_type is required (stripe, paypal, square, paddle, nmi, epd)".into(),
            )
        })?;

    // The full set the Integration Center offers. Only stripe and paypal have a receiver that
    // verifies a signature (`has_payment_receiver`); the rest are selectable so the operator can
    // record the gateway they intend to use, and the panel labels them "no receiver yet".
    // `razorpay` is deliberately NOT offered — David's MD STRUCTURE rule (2026-10-10) skips it
    // (India-only); a US directory can never use it (migration 167 drops it from the DB check).
    if !["stripe", "paypal", "square", "paddle", "nmi", "epd"].contains(&provider_type) {
        return Err(AppError::BadRequest(
            "Invalid provider_type. Must be stripe, paypal, square, paddle, nmi, or epd".into(),
        ));
    }

    let label = req.get("label").and_then(|v| v.as_str()).unwrap_or("");
    let is_active = req
        .get("is_active")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let is_test_mode = req
        .get("is_test_mode")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let publishable_key = req
        .get("publishable_key")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let config = req.get("config").cloned().unwrap_or(json!({}));
    let api_key = req.get("api_key").and_then(|v| v.as_str()).unwrap_or("");
    let webhook_secret = req
        .get("webhook_secret")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    // Payment credentials are CUSTOMER-supplied secrets (a gateway secret key can move money, a
    // webhook secret authenticates payment events). Encrypt them BEFORE they reach the database
    // through the single choke point in src/security/provider_key_crypto.rs: enc:v1 + AES-256
    // under PROVIDER_KEY_ENC_SECRET, which lives only in the process environment. Fail-closed — a
    // missing master key errors here instead of storing the value the admin typed, and migration
    // 096's CHECK constraints refuse a plaintext write at the database. An empty value on the
    // update path means "keep the stored credential", so it is never re-encrypted.
    let stored_api_key = keycrypto::encrypt_for_storage(&state.db, api_key).await?;
    let stored_webhook_secret = keycrypto::encrypt_for_storage(&state.db, webhook_secret).await?;

    // Check if provider already exists. The stored credential columns come back too, so the
    // activation guard below sees the EFFECTIVE configuration — a blank field on an update means
    // "keep the stored credential", not "this provider has none".
    let existing = sqlx::query_as::<_, (Uuid, Option<String>, Option<String>)>(
        "SELECT id, api_key_encrypted, webhook_secret_encrypted FROM payment_providers \
         WHERE provider_type = $1",
    )
    .bind(provider_type)
    .fetch_optional(&state.db)
    .await?;

    if let Some((provider_id, stored_api_key_col, stored_webhook_secret_col)) = existing {
        // Refuse to ARM a receiver that has nothing to verify with — see
        // `require_webhook_config_for_activation` and the two webhook handlers below.
        require_webhook_config_for_activation(
            provider_type,
            is_active,
            !api_key.is_empty() || stored_column_has_value(&stored_api_key_col),
            !webhook_secret.is_empty() || stored_column_has_value(&stored_webhook_secret_col),
        )?;
        // Update — only overwrite api_key/webhook_secret if provided
        // `sqlx::QueryBuilder` owns the `$N` numbering, so no statement text is assembled here
        // (gate rule 5d) and the running-index bookkeeping is gone. Bind ORDER is unchanged:
        // label, is_active, is_test_mode, publishable_key, config, [api_key], [webhook secret],
        // and the id last.
        let mut qb =
            sqlx::QueryBuilder::<sqlx::Postgres>::new("UPDATE payment_providers SET label = ");
        qb.push_bind(label)
            .push(", is_active = ")
            .push_bind(is_active)
            .push(", is_test_mode = ")
            .push_bind(is_test_mode)
            .push(", publishable_key = ")
            .push_bind(publishable_key)
            .push(", config = ")
            .push_bind(&config)
            .push(", updated_at = NOW()");

        if !api_key.is_empty() {
            qb.push(", api_key_encrypted = ").push_bind(&stored_api_key);
        }
        if !webhook_secret.is_empty() {
            qb.push(", webhook_secret_encrypted = ")
                .push_bind(&stored_webhook_secret);
        }
        qb.push(" WHERE id = ").push_bind(provider_id);

        qb.build().execute(&state.db).await?;

        Ok(Json(json!({
            "status": "updated",
            "provider_type": provider_type,
            "message": "Payment provider updated"
        })))
    } else {
        // Insert
        if api_key.is_empty() {
            return Err(AppError::BadRequest(
                "api_key is required when creating a new provider".into(),
            ));
        }

        // Same guard as the update path: a receiver may not be armed without its verification value.
        require_webhook_config_for_activation(
            provider_type,
            is_active,
            !api_key.is_empty(),
            !webhook_secret.is_empty(),
        )?;

        sqlx::query(
            r#"INSERT INTO payment_providers
               (provider_type, label, is_active, api_key_encrypted, webhook_secret_encrypted,
                publishable_key, config, is_test_mode)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"#,
        )
        .bind(provider_type)
        .bind(label)
        .bind(is_active)
        .bind(&stored_api_key)
        .bind(&stored_webhook_secret)
        .bind(publishable_key)
        .bind(&config)
        .bind(is_test_mode)
        .execute(&state.db)
        .await?;

        Ok(Json(json!({
            "status": "created",
            "provider_type": provider_type,
            "message": "Payment provider created"
        })))
    }
}

/// DELETE /api/v1/payment-providers/{provider_type}
/// Remove a payment provider configuration
pub async fn delete_payment_provider(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(provider_type): Path<String>,
) -> ApiResult<impl IntoResponse> {
    if !is_super_admin(&claims) {
        return Err(AppError::Forbidden(
            "Only super admins can manage payment providers".into(),
        ));
    }

    let result = sqlx::query("DELETE FROM payment_providers WHERE provider_type = $1")
        .bind(&provider_type)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!(
            "Payment provider '{}' not found",
            provider_type
        )));
    }

    Ok(Json(
        json!({"status": "deleted", "provider_type": provider_type}),
    ))
}

// ──────────────────────────────────────────────
// Checkout Session Creation
// ──────────────────────────────────────────────

/// Decrypted credentials of the active provider for one payment type.
///
/// Payment credentials are stored as `enc:v1:` ciphertext under the env-only master key (see
/// [`crate::security::provider_key_crypto`]). This struct is the ONLY shape in which they leave the
/// database, and it is deliberately not `Serialize`: this lookup used to return a
/// `serde_json::Value` that carried the raw stored column under the key `"api_key"`, so any caller
/// that echoed that value into a response would have handed the credential (or its ciphertext) to a
/// client. No field here holds the stored value.
struct ActiveProvider {
    /// Decrypted, for use. Never log directly — use [`ActiveProvider::api_key_mask`].
    api_key: String,
    /// Decrypted, for use (Stripe/PayPal webhook signature verification). For PayPal this holds the
    /// operator's PayPal Webhook ID — see `verify_paypal_webhook`.
    webhook_secret: String,
    /// PayPal runs a sandbox and a live environment on different hosts, and a webhook signature made
    /// in one is not valid in the other: the receiver must verify against the host the provider is
    /// configured for.
    is_test_mode: bool,
}

impl ActiveProvider {
    /// A `sk-l...2345` mask derived from the DECRYPTED key — safe for logs and diagnostics.
    fn api_key_mask(&self) -> String {
        super::provider_keys_handler::mask_key(&self.api_key)
    }
}

/// Get active payment provider configuration, credentials DECRYPTED for use.
async fn get_active_provider(
    db: &sqlx::PgPool,
    provider_type: &str,
) -> Result<Option<ActiveProvider>, AppError> {
    let row = sqlx::query(
        r#"SELECT api_key_encrypted, webhook_secret_encrypted, is_test_mode
           FROM payment_providers
           WHERE provider_type = $1 AND is_active = true
           LIMIT 1"#,
    )
    .bind(provider_type)
    .fetch_optional(db)
    .await?;

    let Some(r) = row else {
        return Ok(None);
    };

    // Read-for-USE: the columns hold ciphertext, so decrypt here — once — and never hand the
    // stored value to a caller. A value that cannot be decrypted (missing/rotated master key)
    // degrades to "no usable credential" (log + skip) instead of putting ciphertext on the wire to
    // Stripe/PayPal as if it were a credential.
    let stored_api_key: Option<String> = r.try_get("api_key_encrypted")?;
    let stored_webhook_secret: Option<String> = r.try_get("webhook_secret_encrypted")?;

    let api_key = match stored_api_key.filter(|v| !v.is_empty()) {
        Some(stored) => keycrypto::decrypt_for_use(db, &stored, provider_type)
            .await
            .unwrap_or_default(),
        None => String::new(),
    };
    let webhook_secret = match stored_webhook_secret.filter(|v| !v.is_empty()) {
        Some(stored) => keycrypto::decrypt_for_use(db, &stored, provider_type)
            .await
            .unwrap_or_default(),
        None => String::new(),
    };

    Ok(Some(ActiveProvider {
        api_key,
        webhook_secret,
        // An unknown value must not silently mean "sandbox": default to the live host.
        is_test_mode: r.try_get::<bool, _>("is_test_mode").unwrap_or(false),
    }))
}

/// POST /api/v1/checkout/create
/// Create a Stripe/PayPal checkout session
pub async fn create_checkout_session(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let tenant_id = Uuid::parse_str(&claims.tid).map_err(|_| AppError::Unauthorized)?;
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

    let provider_type = req
        .get("provider_type")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::BadRequest("provider_type is required (stripe, paypal)".into()))?;

    let purchasable_type = req
        .get("purchasable_type")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::BadRequest("purchasable_type is required".into()))?;

    let amount = req
        .get("amount")
        .and_then(|v| v.as_f64())
        .ok_or_else(|| AppError::BadRequest("amount is required".into()))?;

    let currency = req
        .get("currency")
        .and_then(|v| v.as_str())
        .unwrap_or("USD");
    let purchasable_id = req
        .get("purchasable_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok());

    let success_url = req
        .get("success_url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::BadRequest("success_url is required".into()))?;

    let cancel_url = req
        .get("cancel_url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::BadRequest("cancel_url is required".into()))?;

    let metadata = req.get("metadata").cloned().unwrap_or(json!({}));

    // Get the active provider config
    let provider = get_active_provider(&state.db, provider_type)
        .await?
        .ok_or_else(|| {
            AppError::BadRequest(format!("No active {} provider configured", provider_type))
        })?;

    let api_key = provider.api_key.clone();
    if api_key.is_empty() {
        return Err(AppError::BadRequest(format!(
            "{} API key not configured",
            provider_type
        )));
    }

    // Log the posture from the DECRYPTED value's mask — the mask is what is safe to keep, the
    // credential itself never reaches a log line.
    tracing::info!(
        provider = provider_type,
        api_key = %provider.api_key_mask(),
        "creating checkout session with the decrypted gateway credential"
    );

    // Create checkout session with the provider
    let provider_session = match provider_type {
        "stripe" => {
            create_stripe_session(
                &api_key,
                amount,
                currency,
                purchasable_type,
                success_url,
                cancel_url,
                &metadata,
            )
            .await?
        }
        "paypal" => {
            create_paypal_session(
                &api_key,
                paypal_api_base(provider.is_test_mode),
                amount,
                currency,
                purchasable_type,
                success_url,
                cancel_url,
                &metadata,
            )
            .await?
        }
        _ => {
            return Err(AppError::BadRequest(format!(
                "Checkout not supported for provider type: {}",
                provider_type
            )))
        }
    };

    let provider_session_id = provider_session["id"].as_str().unwrap_or("");
    let checkout_url = provider_session["url"].as_str().unwrap_or("");

    // Store the checkout session in our database.
    //
    // checkout_sessions keys a session to the BUYING BUSINESS (business_id is NOT NULL and a
    // FK to businesses) plus its directory. The original code bound account_id/user_id —
    // neither column exists — so every checkout creation 500'd (kanban t_5356f3fb).
    let session_id = Uuid::new_v4();
    let (business_id, business_directory_id) =
        resolve_checkout_business(&state.db, user_id, tenant_id).await?;
    sqlx::query(
        r#"INSERT INTO checkout_sessions
           (id, business_id, directory_id, provider_type, provider_session_id,
            purchasable_type, purchasable_id, amount, currency, status, metadata)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'pending', $10)"#,
    )
    .bind(session_id)
    .bind(business_id)
    .bind(business_directory_id)
    .bind(provider_type)
    .bind(provider_session_id)
    .bind(purchasable_type)
    .bind(purchasable_id)
    .bind(amount)
    .bind(currency)
    .bind(&metadata)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({
        "session_id": session_id.to_string(),
        "provider_session_id": provider_session_id,
        "checkout_url": checkout_url,
        "provider_type": provider_type,
    })))
}

/// Create a Stripe checkout session via Stripe API
async fn create_stripe_session(
    api_key: &str,
    amount: f64,
    currency: &str,
    purchasable_type: &str,
    success_url: &str,
    cancel_url: &str,
    metadata: &serde_json::Value,
) -> Result<serde_json::Value, AppError> {
    let client = reqwest::Client::new();

    // Stripe expects amount in cents
    let amount_cents = (amount * 100.0).round() as u64;

    // Build the line item
    let mut line_item = serde_json::json!({
        "price_data": {
            "currency": currency.to_lowercase(),
            "product_data": {
                "name": format!("{} purchase", purchasable_type.replace('_', " ")),
            },
            "unit_amount": amount_cents,
        },
        "quantity": 1,
    });

    // Add description from metadata if present
    if let Some(desc) = metadata.get("description").and_then(|v| v.as_str()) {
        line_item["price_data"]["product_data"]["description"] = json!(desc);
    }

    let mut body = serde_json::json!({
        "mode": "payment",
        "success_url": success_url,
        "cancel_url": cancel_url,
        "line_items": [line_item],
        "metadata": metadata.clone(),
    });

    // Map metadata to Stripe's flat format — all values must be strings
    if let Some(obj) = body["metadata"].as_object_mut() {
        for (_k, v) in obj.iter_mut() {
            if !v.is_string() {
                *v = json!(v.to_string());
            }
        }
    }

    let resp = client
        .post("https://api.stripe.com/v1/checkout/sessions")
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .form(&to_stripe_form_data(&body))
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Stripe API error: {}", e)))?;

    let status = resp.status();
    let response_body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to parse Stripe response: {}", e)))?;

    if !status.is_success() {
        let error_msg = response_body["error"]["message"]
            .as_str()
            .unwrap_or("Unknown Stripe error");
        return Err(AppError::Internal(format!("Stripe error: {}", error_msg)));
    }

    Ok(json!({
        "id": response_body["id"].as_str().unwrap_or(""),
        "url": response_body["url"].as_str().unwrap_or(""),
    }))
}

/// Create a PayPal order via PayPal REST API
async fn create_paypal_session(
    api_key: &str,
    api_base: &str,
    amount: f64,
    currency: &str,
    _purchasable_type: &str,
    success_url: &str,
    cancel_url: &str,
    _metadata: &serde_json::Value,
) -> Result<serde_json::Value, AppError> {
    let client = reqwest::Client::new();

    // PayPal requires an access token first
    let token_resp = client
        .post(format!("{}/v1/oauth2/token", api_base))
        .header(
            "Authorization",
            format!("Basic {}", base64_encode_auth(api_key)),
        )
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body("grant_type=client_credentials")
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("PayPal auth error: {}", e)))?;

    let token_body: serde_json::Value = token_resp
        .json()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to parse PayPal auth response: {}", e)))?;

    let access_token = token_body["access_token"]
        .as_str()
        .ok_or_else(|| AppError::Internal("Failed to get PayPal access token".into()))?;

    // Create the order
    let order_body = serde_json::json!({
        "intent": "CAPTURE",
        "purchase_units": [{
            "amount": {
                "currency_code": currency.to_uppercase(),
                "value": format!("{:.2}", amount),
            }
        }],
        "payment_source": {
            "paypal": {
                "experience_context": {
                    "payment_method_preference": "IMMEDIATE_PAYMENT_REQUIRED",
                    "landing_page": "LOGIN",
                    "user_action": "PAY_NOW",
                    "return_url": success_url,
                    "cancel_url": cancel_url,
                }
            }
        }
    });

    let order_resp = client
        .post(format!("{}/v2/checkout/orders", api_base))
        .header("Authorization", format!("Bearer {}", access_token))
        .header("Content-Type", "application/json")
        .header("PayPal-Request-Id", format!("order-{}", Uuid::new_v4()))
        .json(&order_body)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("PayPal order error: {}", e)))?;

    let order_status = order_resp.status();
    let order_body: serde_json::Value = order_resp
        .json()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to parse PayPal order response: {}", e)))?;

    if !order_status.is_success() {
        let error_msg = order_body["message"]
            .as_str()
            .or_else(|| order_body["error_description"].as_str())
            .unwrap_or("Unknown PayPal error");
        return Err(AppError::Internal(format!("PayPal error: {}", error_msg)));
    }

    // Get the approval URL from the links
    let approval_url = order_body["links"]
        .as_array()
        .and_then(|links| {
            links
                .iter()
                .find(|l| l["rel"].as_str() == Some("approve"))
                .and_then(|l| l["href"].as_str())
        })
        .unwrap_or("");

    Ok(json!({
        "id": order_body["id"].as_str().unwrap_or(""),
        "url": approval_url,
    }))
}

// ──────────────────────────────────────────────
// Webhook Handlers (public — no auth)
// ──────────────────────────────────────────────

/// POST /api/v1/webhooks/stripe
/// Handle incoming Stripe webhook events.
///
/// Fail CLOSED and LOUD (kanban t_10d3ad0c — multi-directory's half of the class t_40b77d6a closed
/// in WorkflowSwift).
///
/// CLOSED: this receiver used to answer "accept" whenever no webhook_secret was stored, so an
/// anonymous POST could complete a pending checkout session for any gateway configured without one
/// (t_3f82bba8 closed that). Nothing that is not a verified signature now reaches
/// `handle_checkout_completed`: no active provider, no stored secret, no signature header, a wrong
/// signature, or a signature outside the timestamp tolerance (replay) all REFUSE.
///
/// LOUD: every one of those refusals used to be answered `200 {"status":"ignored"}`. Stripe reads
/// any 2xx as "delivered" and NEVER retries it, so a delivery that arrived while no signing secret
/// was stored — or that failed verification for a transient reason — was lost for good, with only
/// the `payment_webhook_events` row as evidence. That is a lost payment event, which is not a lost
/// login. Per-arm contract, mirroring the receiver WorkflowSwift now uses (t_40b77d6a, `c537471`):
///
/// - no active `stripe` row in `payment_providers`, or one with no signing secret stored -> 503
///   `stripe_not_configured`, audit row `not_configured`. The receiver cannot accept events at all
///   and that is an operator-fixable panel state (Admin > Payment gateways); Stripe retries non-2xx
///   with backoff for up to 3 days, so an event that arrives BEFORE the endpoint's `whsec_…` is
///   pasted is delivered again afterwards instead of being lost.
/// - a signing secret IS stored and `Stripe-Signature` is absent -> 503 `stripe_signature_missing`,
///   audit row `signature_failed`. Nothing was presented to verify.
/// - a signing secret IS stored and the signature does not verify -> 503
///   `stripe_signature_verification_failed`, audit row `signature_failed`. The `t=` replay
///   tolerance lives inside `verify_stripe_signature` and lands here too: the pair verified as an
///   HMAC but is no longer fresh, and `verify_stripe_signature` logs the measured skew when it
///   refuses one.
///
///   Why 503 here and not the 401 a PayPal receiver answers for the same-sounding arm: PayPal
///   computes its own verdict, so a failed verification there is an authoritative third-party
///   statement that the delivery is not a genuine PayPal event and no retry can change that.
///   Stripe's verdict is computed HERE, as an HMAC over a secret this deployment stores, so a
///   mismatch is at least as likely to be OUR misconfiguration — a wrong or stale secret, a
///   rotation the panel has not applied yet — as a forged body, and the two are indistinguishable
///   from the bytes we are handed. Stripe re-signs every retry attempt, so 503 is the only answer
///   that lets a repaired secret recover an already-lost receipt; a permanently bad body costs a
///   bounded number of retries (Stripe's own backoff, capped at 3 days) and is loud in three
///   places: the ERROR line below, the audit row, and Stripe's dashboard, which flags the endpoint
///   as failing and tells the account owner. 200 would make all of it silent.
/// - a body that is not JSON -> 400 `Invalid JSON`, parsed BEFORE verification: a malformed body
///   cannot be a Stripe event whatever the signature says, so 400 names the real problem (a proxy
///   or a caller mangling the payload) instead of sending the operator to the signing secret. This
///   arm writes no audit row — there is no event id and no structured body to store — so its record
///   is the ERROR log line plus Stripe's dashboard.
/// - verified -> 200 `processed`, unchanged.
///
/// NOTE (2026-10-02): `paypal_webhook` in this same file USED to answer 200 for its own refusal
/// arms — the same silent-loss shape on the PayPal side. It no longer does: it answers 503/401 per
/// arm under its own contract (kanban t_89975eff), documented on that function. The two receivers
/// are deliberately NOT identical (PayPal's verdict is computed by PayPal, Stripe's here), and both
/// doc comments say why.
pub async fn stripe_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> ApiResult<impl IntoResponse> {
    // Parsed BEFORE verification, and deliberately kept 400: a body that is not JSON cannot be a
    // Stripe event whatever the signature says. No audit row — no event id, no structured body.
    let event_body: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|e| AppError::BadRequest(format!("Invalid JSON: {}", e)))?;

    let event_type = event_body["type"].as_str().unwrap_or("unknown");
    let event_id = event_body["id"].as_str().unwrap_or("");

    // Read per event, never cached: pasting the endpoint's signing secret in Admin > Payment
    // gateways makes the very next delivery verify, which is what makes the 503 arm recoverable
    // instead of permanent.
    let provider = get_active_provider(&state.db, "stripe").await?;

    // Extract the signature header for verification
    let signature = headers
        .get("stripe-signature")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    // FAIL CLOSED. This receiver used to answer "accept" whenever no webhook_secret was stored, so
    // an anonymous POST could complete a pending checkout session for any gateway configured
    // without one. Every path that is not a verified signature now REJECTS.
    //
    // A refusal carries three things: the response `reason`, the audit row's `status` (so an
    // operator can tell "nothing is configured" apart from "the signature did not verify"), and the
    // HTTP status Stripe is answered with — none of them 2xx, because Stripe treats any 2xx as
    // delivered and never retries it. The contract, arm by arm, is in this function's doc comment.
    let rejection: Option<(&'static str, &'static str, StatusCode)> = match provider.as_ref() {
        None => Some((
            "stripe_not_configured",
            "not_configured",
            StatusCode::SERVICE_UNAVAILABLE,
        )),
        Some(prov) if prov.webhook_secret.is_empty() => Some((
            "stripe_not_configured",
            "not_configured",
            StatusCode::SERVICE_UNAVAILABLE,
        )),
        Some(_) if signature.is_empty() => Some((
            "stripe_signature_missing",
            "signature_failed",
            StatusCode::SERVICE_UNAVAILABLE,
        )),
        Some(prov) if !verify_stripe_signature(&body, signature, &prov.webhook_secret) => Some((
            "stripe_signature_verification_failed",
            "signature_failed",
            StatusCode::SERVICE_UNAVAILABLE,
        )),
        Some(_) => None,
    };

    if let Some((reason, _, _)) = rejection {
        match reason {
            // A misconfiguration the operator can fix from the panel: say so loudly, with the fix.
            "stripe_not_configured" => tracing::error!(
                provider = "stripe",
                event_id,
                "Stripe webhook receiver is NOT CONFIGURED — no active 'stripe' row in \
                 payment_providers, or that row carries no signing secret, so no event can be \
                 verified. Answering 503 so Stripe retries (up to 3 days); paste the endpoint's \
                 whsec_… in Admin > Payment gateways and the retries verify."
            ),
            // Everything else is a delivery that was refused. ERROR, not warn: a refusal that Stripe
            // answers 2xx to is invisible, and this line plus the audit row plus Stripe's dashboard
            // are the only three places it can show up.
            _ => tracing::error!(
                provider = "stripe",
                event_id,
                reason,
                "Stripe webhook REJECTED — answering 503 so Stripe retries: if the stored signing \
                 secret is wrong, stale or mid-rotation, the retry is the only way this receipt is \
                 recovered; a forged body just gets retried and refused. Stripe marks the endpoint \
                 failing after repeated non-2xx."
            ),
        }
    }

    // Log the event either way — a refusal is evidence and belongs in payment_webhook_events. The
    // audit `status` separates "the receiver is not configured" from "the signature did not verify"
    // (migration 109 widens the CHECK to admit both), and `error_message` carries the reason.
    let db_status = match rejection {
        None => "received",
        Some((_, audit_status, _)) => audit_status,
    };
    sqlx::query(
        r#"INSERT INTO payment_webhook_events
           (provider_type, event_type, event_id, raw_body, headers, status, error_message)
           VALUES ('stripe', $1, $2, $3, $4, $5, $6)"#,
    )
    .bind(event_type)
    .bind(event_id)
    .bind(&event_body)
    .bind(json!({"stripe-signature": signature}))
    .bind(db_status)
    .bind(rejection.map(|(reason, _, _)| reason))
    .execute(&state.db)
    .await?;

    if let Some((reason, _, status)) = rejection {
        return Ok((
            status,
            Json(json!({"status": "rejected", "reason": reason})),
        ));
    }

    // Handle the event
    match event_type {
        "checkout.session.completed" => {
            handle_checkout_completed(&state.db, &state.service_db, &event_body, "stripe").await?;
        }
        "checkout.session.expired" => {
            if let Some(session) = event_body.get("data").and_then(|d| d.get("object")) {
                let provider_session_id = session["id"].as_str().unwrap_or("");
                mark_session_expired(&state.db, "stripe", provider_session_id).await?;
            }
        }
        _ => {
            sqlx::query("UPDATE payment_webhook_events SET status = 'ignored' WHERE event_id = $1")
                .bind(event_id)
                .execute(&state.db)
                .await?;
        }
    }

    Ok((StatusCode::OK, Json(json!({"status": "processed"}))))
}

/// Why a PayPal verification call produced no verdict. The two arms are answered DIFFERENTLY
/// (401 vs 503) and carry different log detail, so they cannot collapse into one string: an honest
/// answer has to say whether PayPal answered at all (kanban t_89975eff).
enum PaypalVerifyError {
    /// PayPal answered the call — the OAuth token request or the verification request — non-2xx.
    ApiError(String),
    /// The call could not complete: DNS, TLS, connect, timeout.
    Unreachable(String),
}

impl PaypalVerifyError {
    /// PayPal's own status/body, or the transport error. Diagnostic only — never a credential.
    fn detail(&self) -> &str {
        match self {
            PaypalVerifyError::ApiError(detail) | PaypalVerifyError::Unreachable(detail) => detail,
        }
    }
}

/// A refusal: (the response `reason`, the audit row's `status`, the HTTP status).
type PaypalRefusal = (&'static str, &'static str, StatusCode);

/// The refusal arms that need NO call to PayPal, in the order they are decided; `None` means "keep
/// going" (the receiver is configured AND the delivery carries enough headers to ask PayPal). Pure —
/// no I/O — so every arm is covered by `paypal_contract_tests` without a network.
fn paypal_precheck_refusal(
    provider: Option<&ActiveProvider>,
    headers_present: bool,
) -> Option<PaypalRefusal> {
    match provider {
        None => Some((
            "paypal_not_configured",
            "not_configured",
            StatusCode::SERVICE_UNAVAILABLE,
        )),
        // `webhook_secret` holds the operator's PayPal **Webhook ID** on this provider (see
        // `verify_paypal_webhook`): without it PayPal cannot be asked about THIS endpoint, so no
        // delivery can be verified. A row without a Webhook ID is the same refusal as no row.
        Some(prov) if prov.webhook_secret.is_empty() => Some((
            "paypal_not_configured",
            "not_configured",
            StatusCode::SERVICE_UNAVAILABLE,
        )),
        Some(_) if !headers_present => Some((
            "missing_paypal_signature_headers",
            "signature_failed",
            StatusCode::UNAUTHORIZED,
        )),
        Some(_) => None,
    }
}

/// The refusal arm for the one call to PayPal. Pure, for the same reason.
fn paypal_verdict_refusal(verdict: &Result<bool, PaypalVerifyError>) -> Option<PaypalRefusal> {
    match verdict {
        Ok(true) => None,
        Ok(false) => Some((
            "signature_verification_failed",
            "signature_failed",
            StatusCode::UNAUTHORIZED,
        )),
        Err(PaypalVerifyError::ApiError(_)) => Some((
            "paypal_verification_api_error",
            "signature_failed",
            StatusCode::UNAUTHORIZED,
        )),
        Err(PaypalVerifyError::Unreachable(_)) => Some((
            "paypal_verification_unreachable",
            "signature_failed",
            StatusCode::SERVICE_UNAVAILABLE,
        )),
    }
}

/// POST /api/v1/webhooks/paypal
/// Handle incoming PayPal webhook events.
///
/// FAILS CLOSED — nothing unverified is dispatched (t_3f82bba8) — and answers every refusal with its
/// OWN status (t_89975eff, retargeted from the contract WorkflowSwift's receiver ships under
/// t_5cf44e1b). Before this, every refusal was answered `200 {"status":"ignored"}`: PayPal reads any
/// 2xx as DELIVERED and does not retry it, so a `PAYMENT.CAPTURE.COMPLETED` that arrived while the
/// merchant had not pasted the Webhook ID yet — or whose verification failed for a transient reason
/// — was lost for good, with only a `payment_webhook_events` row as evidence. A lost payment event,
/// not a lost login.
///
/// The arms, in the order they are decided, with the reason each status was chosen:
///
/// - no active `paypal` row in `payment_providers`, OR one whose stored Webhook ID is empty ->
///   503 `paypal_not_configured`. There is nothing to verify against, so PayPal is not called at
///   all, and the status is 503 rather than 401 because nothing about THIS delivery is known to be
///   wrong: the receiver cannot accept events yet. This is the arm a merchant hits before pasting
///   the Webhook ID in Admin > Payment gateways, so it is precisely the one that must be retried to
///   be recoverable.
/// - the row IS configured and any of the five headers PayPal signs with (`paypal-transmission-id`,
///   `paypal-transmission-time`, `paypal-transmission-sig`, `paypal-cert-url`, `paypal-auth-algo`)
///   is absent -> 401 `missing_paypal_signature_headers`. PayPal signs with all five, so a delivery
///   carrying fewer is not a signed PayPal transmission and no verification could accept it. The
///   log names the missing one(s).
/// - PayPal answered our own verification call non-2xx -> 401 `paypal_verification_api_error`
///   (PayPal's status and message are in the log line).
/// - the verification call could not complete (DNS, TLS, connect, timeout) -> 503
///   `paypal_verification_unreachable`.
/// - PayPal answered 2xx and `verification_status != "SUCCESS"` -> 401
///   `signature_verification_failed`.
/// - verified -> 200 `processed`; only then does anything reach `handle_checkout_completed`.
/// - a body that is not JSON -> 400 `Invalid JSON`, parsed BEFORE verification (kept deliberately):
///   a malformed body cannot be a PayPal event whatever the headers say, so 400 names the real
///   problem instead of sending the operator to the Webhook ID. This arm writes no audit row — no
///   event id, no structured body to store — so its record is the ERROR log line alone.
///
/// WHY 401 FOR THE VERDICT ARMS WHERE THE STRIPE ARM ANSWERS 503. PayPal's verdict is computed BY
/// PayPal, from the transmission headers and the Webhook ID it was configured with, and it is
/// authoritative: `verification_status != "SUCCESS"` is a third-party statement that this delivery
/// is not a signed event of this endpoint, and no retry can change it. The same holds for the
/// non-2xx arm: PayPal answered, and its answer is about this request's credentials/webhook id.
/// Stripe's receiver answers 503 for the same-sounding case because there the HMAC is computed HERE
/// over a secret THIS deployment stores, so a mismatch is at least as likely to be our own
/// misconfiguration as a forgery, and Stripe re-signs every retry. There is no local secret to be
/// wrong on the PayPal side. Answering 401 does not lose the event either: PayPal redelivers a
/// delivery whose endpoint did not accept it (any non-2xx), so a repaired configuration recovers
/// it, and every refusal is loud in three places — this ERROR line, the audit row, and PayPal's own
/// webhook event log.
///
/// WHY `paypal_verification_unreachable` IS THE ONE 503 (the deliberate decision for this app; it is
/// the arm WorkflowSwift answers 401 for — DECIDED here, not ported). It is the only case where
/// PayPal said NOTHING: no verdict exists, the delivery may be perfectly genuine, and the cause is
/// on the path between this host and PayPal — DNS, TLS, egress, a stalled connection, or PayPal's
/// own outage. None of those is a statement about the delivery, all of them are transient, and 503
/// ("I could not ask; send it again") is the honest answer AND the only one that turns a refused
/// event into a redelivery, which is exactly how a genuine receipt that arrived while this host
/// could not reach PayPal is recovered. 401 would assert a verdict that was never received; 200
/// (what this receiver used to answer) throws the event away silently. WorkflowSwift can afford 401
/// there because its receiver reads `PAYPAL_API_BASE` per request and its own test legs point it at
/// a stub, so "unreachable" is usually an injected condition; here the host is derived from the
/// merchant's sandbox/live flag, so "we could not reach PayPal" is squarely a receiver-side
/// condition and is reported as one. The operator sees `503` + `paypal_verification_unreachable`,
/// the transport error in the log, and `signature_failed|paypal_verification_unreachable` in the
/// audit row. A PayPal 5xx is still classified as "PayPal answered" (`paypal_verification_api_error`
/// , 401) because the split that matters to the operator is "PayPal answered" vs "PayPal said
/// nothing"; PayPal's own status is in the log line and PayPal redelivers non-2xx regardless.
///
/// Both calls to PayPal are bounded (10 s, see `verify_paypal_webhook`): this receiver used to have
/// no timeout at all, so a stalled PayPal left the webhook request hanging instead of refusing it.
/// A timeout lands in the transport arm, which is a refusal, so the failure direction stays closed.
///
/// Every refusal except the malformed body still records its delivery in `payment_webhook_events`,
/// with a `status` naming WHICH arm fired (`not_configured` vs `signature_failed` — migration 109
/// widened the CHECK and no third value is written) and the reason in `error_message`.
pub async fn paypal_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> ApiResult<impl IntoResponse> {
    let event_body: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|e| AppError::BadRequest(format!("Invalid JSON: {}", e)))?;

    let event_type = event_body["event_type"].as_str().unwrap_or("unknown");
    let event_id = event_body["id"].as_str().unwrap_or("");

    // The five transmission headers PayPal signs with. This receiver used to log ONE of them and
    // act on the body regardless, so any caller could post PAYMENT.CAPTURE.COMPLETED and the
    // checkout session was marked completed. Verification is now the supported server-side check,
    // and anything unverified is refused.
    let hdr = |name: &str| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
    };
    let transmission_id = hdr("paypal-transmission-id");
    let transmission_time = hdr("paypal-transmission-time");
    let cert_url = hdr("paypal-cert-url");
    let auth_algo = hdr("paypal-auth-algo");
    let transmission_sig = hdr("paypal-transmission-sig");
    let headers_present = !(transmission_id.is_empty()
        || transmission_time.is_empty()
        || cert_url.is_empty()
        || auth_algo.is_empty()
        || transmission_sig.is_empty());

    // Read per event, never cached: pasting the Webhook ID in Admin > Payment gateways makes the
    // very next delivery verify — that is what makes the 503 not-configured arm recoverable.
    let provider = get_active_provider(&state.db, "paypal").await?;

    // FAIL CLOSED, and name the arm: the tuple is (response reason, audit `status`, HTTP status).
    // The contract, arm by arm, is in this function's doc comment. The two prechecks are pure
    // (`paypal_precheck_refusal`, unit-tested in `paypal_contract_tests`); only the arm that passes
    // both of them talks to PayPal at all.
    let mut refusal = paypal_precheck_refusal(provider.as_ref(), headers_present);
    let verdict = match (refusal.as_ref(), provider.as_ref()) {
        (None, Some(prov)) => Some(
            verify_paypal_webhook(
                prov,
                &event_body,
                transmission_id,
                transmission_time,
                cert_url,
                auth_algo,
                transmission_sig,
            )
            .await,
        ),
        _ => None,
    };
    if let Some(verdict) = verdict.as_ref() {
        refusal = paypal_verdict_refusal(verdict);
    }

    if let Some((reason, _, _)) = refusal {
        // Diagnostic detail for the log: PayPal's own status/body, or the transport error. Never a
        // credential — `PaypalVerifyError` carries only what PayPal said or failed to say.
        let detail = match verdict.as_ref() {
            Some(Err(e)) => e.detail().to_string(),
            _ => String::new(),
        };
        let missing_headers = [
            ("paypal-transmission-id", transmission_id),
            ("paypal-transmission-time", transmission_time),
            ("paypal-transmission-sig", transmission_sig),
            ("paypal-cert-url", cert_url),
            ("paypal-auth-algo", auth_algo),
        ]
        .iter()
        .filter(|(_, value)| value.is_empty())
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(", ");

        match reason {
            // A misconfiguration the operator can fix from the panel: say so loudly, with the fix.
            "paypal_not_configured" => tracing::error!(
                provider = "paypal",
                event_id,
                "PayPal webhook receiver is NOT CONFIGURED — no active 'paypal' row in \
                 payment_providers, or that row carries no Webhook ID, so no event can be \
                 verified. Answering 503 so PayPal redelivers; paste the Webhook ID in \
                 Admin > Payment gateways and the retries verify."
            ),
            "missing_paypal_signature_headers" => tracing::error!(
                provider = "paypal",
                event_id,
                missing = %missing_headers,
                "PayPal webhook REJECTED — missing_paypal_signature_headers: the receiver IS \
                 configured, but this delivery does not carry all five headers PayPal signs with. \
                 Answering 401 — a delivery that is not a signed PayPal transmission could not be \
                 verified by anyone."
            ),
            "paypal_verification_unreachable" => tracing::error!(
                provider = "paypal",
                event_id,
                detail = %detail,
                "PayPal webhook REJECTED — paypal_verification_unreachable: the call to PayPal's \
                 verify-webhook-signature endpoint could not complete, so NO verdict was reached \
                 and nothing is known to be wrong with this delivery. Answering 503 so PayPal \
                 redelivers — a genuine event that arrived while this host could not reach PayPal \
                 is recovered by exactly that retry."
            ),
            "paypal_verification_api_error" => tracing::error!(
                provider = "paypal",
                event_id,
                detail = %detail,
                "PayPal webhook REJECTED — paypal_verification_api_error: PayPal answered the \
                 verification call non-2xx (its own status is in this line), so no signature \
                 verdict exists. Answering 401; check the client id/secret and the Webhook ID in \
                 Admin > Payment gateways."
            ),
            // Signature verdicts PayPal itself made. ERROR, not warn: a refusal that PayPal was
            // told was delivered would be invisible, and this line plus the audit row plus PayPal's
            // own webhook log are the only three places it can show up.
            _ => tracing::error!(
                provider = "paypal",
                event_id,
                "PayPal webhook REJECTED — signature_verification_failed: PayPal ran the check and \
                 did not return SUCCESS, which is PayPal's own authoritative verdict on this \
                 delivery and no retry can change it. Answering 401."
            ),
        }
    }

    // Log the event either way — a refusal is evidence and belongs in payment_webhook_events. The
    // audit `status` separates "the receiver is not configured" from "the delivery did not verify"
    // (migration 109 widened the CHECK; no third value is written), and `error_message` carries the
    // exact response reason.
    let hdrs = json!({
        "paypal-transmission-id": transmission_id,
        "paypal-transmission-time": transmission_time,
        "paypal-transmission-sig": transmission_sig,
        "paypal-cert-url": cert_url,
        "paypal-auth-algo": auth_algo,
    });
    let db_status = match refusal {
        None => "received",
        Some((_, audit_status, _)) => audit_status,
    };
    sqlx::query(
        r#"INSERT INTO payment_webhook_events
           (provider_type, event_type, event_id, raw_body, headers, status, error_message)
           VALUES ('paypal', $1, $2, $3, $4, $5, $6)"#,
    )
    .bind(event_type)
    .bind(event_id)
    .bind(&event_body)
    .bind(&hdrs)
    .bind(db_status)
    .bind(refusal.map(|(reason, _, _)| reason))
    .execute(&state.db)
    .await?;

    if let Some((reason, _, status)) = refusal {
        return Ok((
            status,
            Json(json!({"status": "rejected", "reason": reason})),
        ));
    }

    match event_type {
        "CHECKOUT.ORDER.APPROVED" | "PAYMENT.CAPTURE.COMPLETED" => {
            handle_checkout_completed(&state.db, &state.service_db, &event_body, "paypal").await?;
        }
        _ => {
            sqlx::query("UPDATE payment_webhook_events SET status = 'ignored' WHERE event_id = $1")
                .bind(event_id)
                .execute(&state.db)
                .await?;
        }
    }

    Ok((StatusCode::OK, Json(json!({"status": "processed"}))))
}

// ──────────────────────────────────────────────
// Internal helpers
// ──────────────────────────────────────────────

/// Handle a completed checkout — update session status and trigger fulfillment
async fn handle_checkout_completed(
    db: &sqlx::PgPool,
    service_db: &sqlx::PgPool,
    event_body: &serde_json::Value,
    provider_type: &str,
) -> Result<(), AppError> {
    let session = match provider_type {
        "stripe" => event_body["data"]["object"].clone(),
        "paypal" => event_body["resource"].clone(),
        _ => return Ok(()),
    };

    let provider_session_id = match provider_type {
        "stripe" => session["id"].as_str().map(|s| s.to_string()),
        "paypal" => session["id"].as_str().map(|s| s.to_string()),
        _ => None,
    };

    let Some(provider_session_id) = provider_session_id else {
        tracing::warn!("Webhook received without provider session ID");
        return Ok(());
    };

    // Update the checkout session status
    let result = sqlx::query(
        r#"UPDATE checkout_sessions
           SET status = 'completed',
               webhook_received_at = NOW(),
               webhook_event_id = $1,
               updated_at = NOW()
           WHERE provider_session_id = $2
             AND provider_type = $3
             AND status = 'pending'"#,
    )
    .bind(event_body["id"].as_str().unwrap_or(""))
    .bind(&provider_session_id)
    .bind(provider_type)
    .execute(db)
    .await?;

    if result.rows_affected() == 0 {
        tracing::warn!(
            "No pending checkout session found for provider session: {}",
            provider_session_id
        );
        return Ok(());
    }

    // Mark the webhook event as processed
    sqlx::query("UPDATE payment_webhook_events SET status = 'processed' WHERE event_id = $1")
        .bind(event_body["id"].as_str().unwrap_or(""))
        .execute(db)
        .await?;

    // B113: a PAID plan is activated ONLY here, from a completed, provider-verified checkout.
    // The upgrade endpoint refuses direct paid activation for a business, so this is the single
    // path that turns money into a plan (and it records the provider session as the payment ref).
    let sub_session = sqlx::query_as::<_, (String, Option<Uuid>, serde_json::Value)>(
        "SELECT purchasable_type, business_id, metadata FROM checkout_sessions \
         WHERE provider_session_id = $1 AND provider_type = $2",
    )
    .bind(&provider_session_id)
    .bind(provider_type)
    .fetch_optional(db)
    .await?;

    if let Some((purchasable_type, Some(business_id), meta)) = sub_session {
        if purchasable_type == "plan_subscription" {
            if let Some(plan_id) = meta
                .get("plan_id")
                .and_then(|v| v.as_str())
                .and_then(|s| Uuid::parse_str(s).ok())
            {
                let cycle = meta
                    .get("billing_cycle")
                    .and_then(|v| v.as_str())
                    .unwrap_or("monthly");
                let price: Option<f64> = sqlx::query_as::<_, (f64,)>(
                    "SELECT (CASE WHEN $2 = 'yearly' THEN price_yearly ELSE price_monthly END)::float8 \
                     FROM plan_tiers WHERE id = $1",
                )
                .bind(plan_id)
                .bind(cycle)
                .fetch_optional(db)
                .await?
                .map(|r| r.0);

                // The plan's SKU is its own `plan_tiers.slug` (kanban t_07dbd043); the name is the
                // seller label CoreSwift shows while the workspace admin maps that SKU. The approved
                // family tag is `plan_tiers.coreswift_tag` — that is what must land on the buyer's
                // card, not the bare tier name (kanban t_3cfa6a61).
                let (sku, plan_name, family_tag): (String, String, Option<String>) =
                    sqlx::query_as(
                        "SELECT slug, name, coreswift_tag FROM plan_tiers WHERE id = $1",
                    )
                    .bind(plan_id)
                    .fetch_optional(db)
                    .await?
                    .unwrap_or_else(|| {
                        (
                            "directory_plan".to_string(),
                            "Directory plan".to_string(),
                            None,
                        )
                    });

                // The checkout path runs no tag-sync, so the family tag is sent as the explicit
                // `tag` field (CoreSwift stamps it verbatim). The product label is the family tag
                // when present, else the bare tier name, so the recorded purchase shows a sane label.
                let product_label = family_tag
                    .clone()
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(|| plan_name.clone());

                let updated = sqlx::query(
                    "UPDATE business_subscriptions SET tier_id = $1, price_paid = $2, \
                     billing_cycle = $3, status = 'active', \
                     start_date = COALESCE(start_date, CURRENT_DATE), auto_renew = true, \
                     external_payment_ref = $4 WHERE business_id = $5",
                )
                .bind(plan_id)
                .bind(price)
                .bind(cycle)
                .bind(&provider_session_id)
                .bind(business_id)
                .execute(db)
                .await?;

                if updated.rows_affected() == 0 {
                    sqlx::query(
                        "INSERT INTO business_subscriptions \
                         (id, business_id, tier_id, price_paid, currency, billing_cycle, status, \
                          start_date, auto_renew, external_payment_ref) \
                         VALUES ($1, $2, $3, $4, 'USD', $5, 'active', CURRENT_DATE, true, $6)",
                    )
                    .bind(Uuid::new_v4())
                    .bind(business_id)
                    .bind(plan_id)
                    .bind(price)
                    .bind(cycle)
                    .bind(&provider_session_id)
                    .execute(db)
                    .await?;
                }

                // Satellite cities: a PAID plan activates from money, so this is the trigger that
                // writes the placements (home + same-region satellites up to the tier cap). Auto by
                // default; the admin console then edits individual cities by exception.
                let _ = crate::entitlements::sync_placements(db, business_id).await;

                // CoreSwift (kanban t_07dbd043): push the purchase so it lands on the buyer's
                // CoreSwift contact (sku + interval + amount). Best-effort — never blocks the
                // checkout, and idempotent on the provider session id (a replay writes no second
                // row).
                let interval = if cycle == "yearly" {
                    crate::coreswift::purchase_interval::YEARLY.to_string()
                } else {
                    crate::coreswift::purchase_interval::MONTHLY.to_string()
                };
                let amount_cents = price.map(|p| (p * 100.0).round() as i64);
                crate::coreswift::spawn_directory_purchase(
                    service_db.clone(),
                    business_id,
                    sku,
                    product_label,
                    family_tag,
                    interval,
                    amount_cents,
                    provider_session_id.clone(),
                );

                tracing::info!(
                    business_id = %business_id,
                    plan_id = %plan_id,
                    cycle = %cycle,
                    "subscription activated from completed checkout"
                );
            }
        }
    }

    tracing::info!(
        "Checkout completed: provider_session={}",
        provider_session_id
    );
    Ok(())
}

/// Mark a checkout session as expired
async fn mark_session_expired(
    db: &sqlx::PgPool,
    provider_type: &str,
    provider_session_id: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE checkout_sessions SET status = 'expired', updated_at = NOW() \
         WHERE provider_session_id = $1 AND provider_type = $2 AND status = 'pending'",
    )
    .bind(provider_session_id)
    .bind(provider_type)
    .execute(db)
    .await?;

    Ok(())
}

// ──────────────────────────────────────────────
// GET /api/v1/checkout/sessions
// List checkout sessions for the authenticated tenant
// ──────────────────────────────────────────────

pub async fn list_checkout_sessions(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> ApiResult<impl IntoResponse> {
    let tenant_id = Uuid::parse_str(&claims.tid).map_err(|_| AppError::Unauthorized)?;
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

    // A session belongs to the buying business. account_id was never a column on
    // checkout_sessions, so this route 500'd for everyone (kanban t_5356f3fb).
    // A platform admin with no claimed business still sees the whole book.
    let scope = match resolve_checkout_business(&state.db, user_id, tenant_id).await {
        Ok((business_id, _dir)) => Some(business_id),
        Err(e) => {
            if is_admin(&claims) {
                None
            } else {
                // An owner whose listing was claimed before they had an account (or a brand-new
                // portal signup with no listing yet) has bought nothing. The purchases panel asks
                // this route on load, so answering 400 put a red console error on the dashboard for
                // every such owner (measured 2026-11-05, the portal review-approval browser proof
                // failed only on `400 /api/v1/checkout/sessions`). A list with nothing in it is an
                // empty list, never an error. The CREATE path keeps its 400 — a checkout with no
                // business genuinely cannot proceed.
                let _ = e;
                return Ok(Json(json!({"sessions": [], "total": 0})));
            }
        }
    };

    let rows = match scope {
        Some(business_id) => {
            sqlx::query(
                r#"SELECT id, business_id, directory_id, provider_type, purchasable_type,
                          purchasable_id::text, amount::text, currency, status,
                          provider_session_id, created_at, updated_at
                   FROM checkout_sessions
                   WHERE business_id = $1
                   ORDER BY created_at DESC
                   LIMIT 50"#,
            )
            .bind(business_id)
            .fetch_all(&state.db)
            .await?
        }
        None => {
            sqlx::query(
                r#"SELECT id, business_id, directory_id, provider_type, purchasable_type,
                          purchasable_id::text, amount::text, currency, status,
                          provider_session_id, created_at, updated_at
                   FROM checkout_sessions
                   ORDER BY created_at DESC
                   LIMIT 50"#,
            )
            .fetch_all(&state.db)
            .await?
        }
    };

    let sessions: Vec<serde_json::Value> = rows
        .iter()
        .map(|r| {
            json!({
                "id": r.try_get::<Uuid, _>("id").map(|u| u.to_string()).unwrap_or_default(),
                "business_id": r.try_get::<Option<Uuid>, _>("business_id").map(|u| u.map(|x| x.to_string())).unwrap_or(None),
                "directory_id": r.try_get::<Option<Uuid>, _>("directory_id").map(|u| u.map(|x| x.to_string())).unwrap_or(None),
                "provider_type": r.try_get::<&str, _>("provider_type").unwrap_or(""),
                "purchasable_type": r.try_get::<&str, _>("purchasable_type").unwrap_or(""),
                "purchasable_id": r.try_get::<Option<&str>, _>("purchasable_id").unwrap_or(None),
                "amount": r.try_get::<&str, _>("amount").unwrap_or("0"),
                "currency": r.try_get::<&str, _>("currency").unwrap_or(""),
                "status": r.try_get::<&str, _>("status").unwrap_or(""),
                "provider_session_id": r.try_get::<Option<&str>, _>("provider_session_id").unwrap_or(None),
                "created_at": r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")
                    .map(|t| t.to_rfc3339()).unwrap_or_default(),
                "updated_at": r.try_get::<chrono::DateTime<chrono::Utc>, _>("updated_at")
                    .map(|t| t.to_rfc3339()).unwrap_or_default(),
            })
        })
        .collect();

    Ok(Json(json!({"sessions": sessions, "total": sessions.len()})))
}

/// Resolve the business a checkout session belongs to, plus its directory.
///
/// Order: the claimed business of the authenticated user (any business type), then — for
/// tokens minted before a claim existed — the tenant id itself being a business id.
/// Returns a clear 400 instead of a 500 when the account owns no business at all.
async fn resolve_checkout_business(
    db: &sqlx::PgPool,
    user_id: Uuid,
    tenant_id: Uuid,
) -> ApiResult<(Uuid, Option<Uuid>)> {
    if let Ok(biz) = crate::handlers::b2b::resolve_buyer_business(db, user_id).await {
        let dir = sqlx::query_scalar::<_, Option<Uuid>>(
            "SELECT directory_id FROM businesses WHERE id = $1",
        )
        .bind(biz)
        .fetch_optional(db)
        .await?
        .flatten();
        return Ok((biz, dir));
    }

    let row = sqlx::query_as::<_, (Uuid, Option<Uuid>)>(
        "SELECT id, directory_id FROM businesses WHERE id = $1",
    )
    .bind(tenant_id)
    .fetch_optional(db)
    .await?;

    row.ok_or_else(|| {
        AppError::BadRequest(
            "No business is linked to this account — claim a business before checking out".into(),
        )
    })
}

/// PayPal runs a sandbox and a live environment on different hosts. A webhook signed by one is not
/// valid in the other, so both the checkout call and the webhook verification use the host the
/// provider row is configured for (`is_test_mode`). Before this, the toggle was stored and shown in
/// the panel but ignored, so a sandbox-configured PayPal always talked to live.
fn paypal_api_base(is_test_mode: bool) -> &'static str {
    if is_test_mode {
        "https://api-m.sandbox.paypal.com"
    } else {
        "https://api-m.paypal.com"
    }
}

/// Verify a PayPal webhook the way PayPal supports it: server-side, by asking PayPal to validate the
/// transmission signature (`POST /v1/notifications/verify-webhook-signature`). There is no HMAC
/// secret to compare locally — `provider.webhook_secret` holds the operator's PayPal **Webhook ID**
/// and `provider.api_key` holds the `client_id:secret` pair the call authenticates with.
///
/// Returns `Ok(true)` only for PayPal's own `verification_status: SUCCESS`. Every other outcome is an
/// `Err`, typed (t_89975eff) so the caller can answer the two of them differently: `ApiError` when
/// PayPal ANSWERED and the answer was a refusal — its status and body are carried for the log, since
/// a bad client id/secret is the operator's cue — and `Unreachable` when the call never completed.
/// The type decides the HTTP STATUS, never the verdict: both are "not verified".
///
/// Both requests are bounded (10 s). This receiver used to have no timeout at all, so a stalled
/// PayPal left the webhook request hanging instead of refusing it. A timeout lands in the
/// `Unreachable` arm, which is a refusal, so the failure direction stays closed. (WorkflowSwift's
/// receiver has carried the same bound since t_5cf44e1b.)
async fn verify_paypal_webhook(
    provider: &ActiveProvider,
    event_body: &serde_json::Value,
    transmission_id: &str,
    transmission_time: &str,
    cert_url: &str,
    auth_algo: &str,
    transmission_sig: &str,
) -> Result<bool, PaypalVerifyError> {
    const PAYPAL_CALL_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

    let client = reqwest::Client::new();
    let api_base = paypal_api_base(provider.is_test_mode);

    let token_resp = client
        .post(format!("{}/v1/oauth2/token", api_base))
        .header(
            "Authorization",
            format!("Basic {}", base64_encode_auth(&provider.api_key)),
        )
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body("grant_type=client_credentials")
        .timeout(PAYPAL_CALL_TIMEOUT)
        .send()
        .await
        .map_err(|e| {
            PaypalVerifyError::Unreachable(format!("PayPal auth call could not complete: {}", e))
        })?;

    let token_status = token_resp.status();
    let token_raw = token_resp.text().await.unwrap_or_default();
    if !token_status.is_success() {
        // PayPal answered. Its status and message are diagnostic — a rejected client id/secret is
        // the common one, and it is the operator's cue — but the message is PayPal's, so it is
        // clipped before it reaches a log line.
        return Err(PaypalVerifyError::ApiError(format!(
            "PayPal auth answered HTTP {}: {}",
            token_status,
            clip_for_log(&token_raw, 300)
        )));
    }

    let token_body: serde_json::Value = serde_json::from_str(&token_raw).unwrap_or_default();
    let access_token = token_body["access_token"].as_str().ok_or_else(|| {
        // 2xx with no token is still PayPal answering — an answer we cannot use, not a silent line.
        PaypalVerifyError::ApiError("PayPal auth answered 2xx without an access_token".to_string())
    })?;

    let payload = json!({
        "transmission_id": transmission_id,
        "transmission_time": transmission_time,
        "cert_url": cert_url,
        "auth_algo": auth_algo,
        "transmission_sig": transmission_sig,
        "webhook_id": provider.webhook_secret,
        "webhook_event": event_body,
    });

    let resp = client
        .post(format!(
            "{}/v1/notifications/verify-webhook-signature",
            api_base
        ))
        .header("Authorization", format!("Bearer {}", access_token))
        .header("Content-Type", "application/json")
        .json(&payload)
        .timeout(PAYPAL_CALL_TIMEOUT)
        .send()
        .await
        .map_err(|e| {
            PaypalVerifyError::Unreachable(format!(
                "PayPal verify-webhook-signature call could not complete: {}",
                e
            ))
        })?;

    let http_status = resp.status();
    let raw = resp.text().await.unwrap_or_default();

    if !http_status.is_success() {
        // PayPal answered 4xx when it could not even run the check (unknown Webhook ID, rejected
        // client credentials) — that is NOT a pass, and it is not a signature verdict either. The
        // body is PayPal's own error message, so it is clipped and carried for the log.
        return Err(PaypalVerifyError::ApiError(format!(
            "PayPal verify-webhook-signature answered HTTP {}: {}",
            http_status,
            clip_for_log(&raw, 300)
        )));
    }

    // A 2xx whose body carries no `SUCCESS` is Ok(false) → "PayPal did not verify this delivery",
    // which is the same arm as an explicit FAILURE verdict.
    let body: serde_json::Value = serde_json::from_str(&raw).unwrap_or_default();
    Ok(body["verification_status"].as_str() == Some("SUCCESS"))
}

/// Clip a third-party response body for a log line: the status is the point, the body is context,
/// and PayPal's error text is not worth a screenful in the log.
fn clip_for_log(value: &str, max_chars: usize) -> String {
    let mut clipped: String = value.chars().take(max_chars).collect();
    if value.chars().count() > max_chars {
        clipped.push('…');
    }
    clipped
}

/// Verify a Stripe webhook signature: HMAC-SHA256 over `"{timestamp}.{body}"`, compared in constant
/// time, with the timestamp inside a replay window.
///
/// - constant time: `ring::hmac::verify` is used instead of comparing two hex strings with `==`
///   (which leaks how much of a guessed signature matched).
/// - replay window: an event whose signed timestamp is more than `TOLERANCE_SECS` away from now is
///   refused, per Stripe's guidance, so a captured signed body cannot be replayed later.
/// - the payload is built from raw bytes, not from a lossy UTF-8 conversion, so a body containing
///   invalid UTF-8 can never be mangled into something that verifies.
pub(crate) fn verify_stripe_signature(body: &[u8], signature: &str, secret: &str) -> bool {
    use ring::hmac;

    /// Stripe's documented default tolerance for the signed timestamp.
    const TOLERANCE_SECS: i64 = 300;

    // Stripe sends signatures in the format: t=timestamp,v1=signature
    let mut timestamp = "";
    let mut expected_sig = "";

    for part in signature.split(',') {
        if let Some(t) = part.strip_prefix("t=") {
            timestamp = t.trim();
        } else if let Some(s) = part.strip_prefix("v1=") {
            if expected_sig.is_empty() {
                expected_sig = s.trim();
            }
        }
    }

    if timestamp.is_empty() || expected_sig.is_empty() {
        return false;
    }

    let Ok(ts) = timestamp.parse::<i64>() else {
        return false;
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    if (now - ts).abs() > TOLERANCE_SECS {
        tracing::warn!(
            skew_secs = now - ts,
            "Stripe webhook signature timestamp is outside the replay tolerance — rejected"
        );
        return false;
    }

    let Ok(expected) = hex::decode(expected_sig) else {
        return false;
    };

    // The payload is `timestamp + "." + body`, byte for byte as Stripe signed it.
    let mut payload = Vec::with_capacity(timestamp.len() + 1 + body.len());
    payload.extend_from_slice(timestamp.as_bytes());
    payload.push(b'.');
    payload.extend_from_slice(body);

    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    hmac::verify(&key, &payload, &expected).is_ok()
}

/// Convert a JSON value to URL-encoded form data for Stripe API
fn to_stripe_form_data(value: &serde_json::Value) -> Vec<(String, String)> {
    let mut pairs = Vec::new();

    fn flatten(prefix: &str, value: &serde_json::Value, pairs: &mut Vec<(String, String)>) {
        match value {
            serde_json::Value::Object(map) => {
                for (k, v) in map {
                    let key = if prefix.is_empty() {
                        k.clone()
                    } else {
                        format!("{}[{}]", prefix, k)
                    };
                    flatten(&key, v, pairs);
                }
            }
            serde_json::Value::Array(arr) => {
                for (i, v) in arr.iter().enumerate() {
                    let key = format!("{}[{}]", prefix, i);
                    flatten(&key, v, pairs);
                }
            }
            serde_json::Value::String(s) => {
                pairs.push((prefix.to_string(), s.clone()));
            }
            serde_json::Value::Number(n) => {
                pairs.push((prefix.to_string(), n.to_string()));
            }
            serde_json::Value::Bool(b) => {
                pairs.push((prefix.to_string(), b.to_string()));
            }
            serde_json::Value::Null => {
                pairs.push((prefix.to_string(), String::new()));
            }
        }
    }

    flatten("", value, &mut pairs);
    pairs
}

/// Base64-encode a client_id:secret pair for PayPal Basic auth
fn base64_encode_auth(credentials: &str) -> String {
    general_purpose::STANDARD.encode(credentials.as_bytes())
}

/// GET /api/v1/checkout/session/:id — public payment-confirmation lookup by session id
/// (accepts either the internal uuid or the provider session id). Round 9: thank-you.html
/// called this and got the SPA HTML fallback, so the confirmation page never showed details.
pub async fn get_checkout_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    #[allow(clippy::type_complexity)]
    let row = sqlx::query_as::<
        _,
        (
            String,
            String,
            String,
            Option<Uuid>,
            Option<Uuid>,
            Option<serde_json::Value>,
            Option<String>,
            Option<String>,
        ),
    >(
        r#"SELECT status, purchasable_type, provider_type, business_id, directory_id,
                  metadata, amount::text, currency
           FROM checkout_sessions
           WHERE id::text = $1 OR provider_session_id = $1
           ORDER BY created_at DESC
           LIMIT 1"#,
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Checkout session not found".to_string()))?;

    let (
        status,
        purchasable_type,
        provider_type,
        business_id,
        directory_id,
        metadata,
        amount,
        currency,
    ) = row;

    let plan_name = metadata
        .as_ref()
        .and_then(|m| m.get("plan_name"))
        .and_then(|v| v.as_str())
        .map(|v| v.to_string())
        .unwrap_or_else(|| purchasable_type.clone());

    Ok(Json(json!({
        "session_id": id,
        "status": status,
        "purchasable_type": purchasable_type,
        "provider_type": provider_type,
        "plan_name": plan_name,
        "business_id": business_id,
        "directory_id": directory_id,
        "amount": amount,
        "currency": currency,
        "login_url": "/admin",
    })))
}

#[cfg(test)]
mod paypal_contract_tests {
    //! The PayPal refusal contract of t_89975eff, arm by arm.
    //!
    //! Four of the six arms are also exercised LIVE against the deployed container by
    //! `/opt/swift/bin/md-t_89975eff-paypal-contract-proof.py` (no row / no Webhook ID, each missing
    //! header, PayPal answering non-2xx, PayPal unreachable). The two arms a live run cannot reach
    //! without real PayPal credentials — `verification_status: "SUCCESS"` and PayPal's own FAILURE
    //! verdict — are covered here, and this module is what keeps the status/audit-status pairing
    //! honest: the mapping is pure, so it cannot be "proved" by a network that happens to answer.
    use super::*;

    fn configured(webhook_id: &str) -> ActiveProvider {
        ActiveProvider {
            api_key: "probe-client:probe-secret".to_string(),
            webhook_secret: webhook_id.to_string(),
            is_test_mode: true,
        }
    }

    #[test]
    fn no_row_and_no_webhook_id_are_one_503_paypal_not_configured_arm() {
        let want = (
            "paypal_not_configured",
            "not_configured",
            StatusCode::SERVICE_UNAVAILABLE,
        );
        // No row at all, and a row whose Webhook ID is empty, collapse to ONE arm (as the Stripe
        // receiver's no-row/no-secret pair does): both mean "nothing here can be verified", and
        // both are answered 503 so PayPal redelivers once the Webhook ID is pasted in.
        assert_eq!(paypal_precheck_refusal(None, true), Some(want));
        assert_eq!(paypal_precheck_refusal(None, false), Some(want));
        assert_eq!(
            paypal_precheck_refusal(Some(&configured("")), true),
            Some(want),
            "a configured row with no Webhook ID is the SAME refusal as no row"
        );
    }

    #[test]
    fn configured_but_a_header_missing_is_401_signature_failed() {
        assert_eq!(
            paypal_precheck_refusal(Some(&configured("WEBHOOKID-PROBE")), false),
            Some((
                "missing_paypal_signature_headers",
                "signature_failed",
                StatusCode::UNAUTHORIZED
            )),
            "a delivery that is not a signed PayPal transmission is refused 401"
        );
    }

    #[test]
    fn a_configured_delivery_carrying_all_five_headers_has_no_precheck_refusal() {
        // `None` = go and ask PayPal. This is the ONLY path that reaches the network.
        assert_eq!(
            paypal_precheck_refusal(Some(&configured("WEBHOOKID-PROBE")), true),
            None
        );
    }

    #[test]
    fn verified_events_are_not_refused() {
        assert_eq!(paypal_verdict_refusal(&Ok(true)), None);
    }

    #[test]
    fn paypals_own_failure_verdict_is_401_signature_verification_failed() {
        // PayPal ran the check and answered a non-SUCCESS verdict: computed BY PayPal, so it is
        // authoritative and no retry can change it.
        assert_eq!(
            paypal_verdict_refusal(&Ok(false)),
            Some((
                "signature_verification_failed",
                "signature_failed",
                StatusCode::UNAUTHORIZED
            ))
        );
    }

    #[test]
    fn paypal_answering_non_2xx_is_401_paypal_verification_api_error() {
        assert_eq!(
            paypal_verdict_refusal(&Err(PaypalVerifyError::ApiError(
                "PayPal auth answered HTTP 401".to_string()
            ))),
            Some((
                "paypal_verification_api_error",
                "signature_failed",
                StatusCode::UNAUTHORIZED
            ))
        );
    }

    #[test]
    fn paypal_unreachable_is_503_not_401() {
        // The deliberate decision for THIS app (t_89975eff, where it differs from WorkflowSwift):
        // no verdict was reached, the cause is on our side of the path, and 503 is the only answer
        // that makes PayPal redeliver — which is how a genuine event is recovered.
        assert_eq!(
            paypal_verdict_refusal(&Err(PaypalVerifyError::Unreachable(
                "connect refused".to_string()
            ))),
            Some((
                "paypal_verification_unreachable",
                "signature_failed",
                StatusCode::SERVICE_UNAVAILABLE
            ))
        );
    }

    #[test]
    fn every_refusal_is_a_non_2xx_with_an_audit_status_migration_109_admits() {
        // migration 109's CHECK admits not_configured | signature_failed; a third value would make
        // the INSERT fail and lose the audit row this contract exists to keep. And no refusal may
        // ever be a 2xx: PayPal reads 2xx as delivered and never retries it.
        let arms = [
            paypal_precheck_refusal(None, true),
            paypal_precheck_refusal(Some(&configured("")), true),
            paypal_precheck_refusal(Some(&configured("WEBHOOKID-PROBE")), false),
            paypal_verdict_refusal(&Ok(false)),
            paypal_verdict_refusal(&Err(PaypalVerifyError::ApiError("HTTP 500".to_string()))),
            paypal_verdict_refusal(&Err(PaypalVerifyError::Unreachable("timeout".to_string()))),
        ];
        for arm in arms {
            let (reason, audit_status, status) = arm.expect("each of these is a refusal arm");
            assert!(
                audit_status == "not_configured" || audit_status == "signature_failed",
                "audit status {} is not in migration 109's CHECK",
                audit_status
            );
            assert!(!status.is_success(), "{} answered a 2xx", reason);
            assert!(
                status.is_client_error() || status.is_server_error(),
                "{} answered neither 4xx nor 5xx",
                reason
            );
        }
    }
}
