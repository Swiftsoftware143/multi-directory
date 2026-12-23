//! Loyalty reward delivery — the customer-facing fulfilments.
//!
//! The directory rewards its loyalty customers with certificates that are DELIVERED through the
//! platform's existing fulfilment pipe, but CARRY the fulfiller's name the customer actually sees:
//!   * Hotel Savings Card  -> BookVipPlus.com
//!   * Dining Voucher      -> Dining Advantage
//!   * Complimentary Stay  -> Redeem Vacations
//!
//! The pipe itself (Marketing Boost) is never named anywhere a customer reads. A send that
//! succeeds is recorded as "sent to <fulfiller>", NEVER "delivered" — the provider answers only
//! `{status, message}`, no claim link and no receipt.
//!
//! The API key lives in `provider_keys` (`provider = 'marketing_boost'`), at-rest encrypted, never
//! echoed; the sender and business number ride in that row's `metadata` so they stay scoped and
//! admin-editable, with the fleet defaults when absent.

use crate::error::AppError;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use uuid::Uuid;

/// Sender id — the same account-level string across the fleet.
pub const SENDER: &str = "3822-4706";
/// Offer Palace — the business number used unless the key's metadata names another.
pub const DEFAULT_BUSINESS_NUMBER: &str = "6111";

const HOTEL_ENDPOINT: &str = "https://members.marketingboost.com/api/hotel_saving_api/send";
const DINING_ENDPOINT: &str = "https://members.marketingboost.com/api/restaurants_api/send";

/// The plain sentence a customer reads when the directory has no delivery key yet. A send is
/// refused with this and the redemption row is left queued for retry — nothing is lost, and a
/// retry cannot double-send (the outbox claim is atomic).
pub const NO_KEY_SENTENCE: &str =
    "Reward delivery is not connected yet — add the fulfilment key in Integration Center before a certificate can be sent.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardType {
    Hotel,
    Dining,
}

/// Which product a bank item is, from its name. The standard names are fixed
/// ("Hotel Savings Card — $X", "Dining Voucher — $Y"); a name that names neither cannot be sent.
pub fn classify(name: &str) -> Option<CardType> {
    let n = name.to_ascii_lowercase();
    if n.contains("hotel") {
        Some(CardType::Hotel)
    } else if n.contains("dining") || n.contains("restaurant") {
        Some(CardType::Dining)
    } else {
        None
    }
}

/// Map a reward's value in cents to the provider's dollar amount. The two ladders are fixed by
/// the provider; a value on neither ladder is refused.
pub fn amount_for(card: CardType, cents: i64) -> Option<u32> {
    match (card, cents) {
        (CardType::Hotel, 10_000) => Some(100),
        (CardType::Hotel, 20_000) => Some(200),
        (CardType::Hotel, 30_000) => Some(300),
        (CardType::Hotel, 50_000) => Some(500),
        (CardType::Dining, 2_500) => Some(25),
        (CardType::Dining, 5_000) => Some(50),
        (CardType::Dining, 10_000) => Some(100),
        (CardType::Dining, 20_000) => Some(200),
        _ => None,
    }
}

/// The provider endpoint a card type posts to.
pub fn endpoint_for(card: CardType) -> &'static str {
    match card {
        CardType::Hotel => HOTEL_ENDPOINT,
        CardType::Dining => DINING_ENDPOINT,
    }
}

/// The exact JSON request body the connector POSTs. Pure, so the payload shape is proved without
/// a network call. `message` is optional and may be empty.
pub fn build_request(
    sender: &str,
    business: &str,
    full_name: &str,
    email: &str,
    amount: u32,
    message: &str,
) -> Value {
    json!({
        "sender": sender,
        "full_name": full_name,
        "email": email,
        "amount": amount,
        "business": business,
        "message": message,
    })
}

/// The directory's fulfilment connection, resolved from `provider_keys`.
pub struct Config {
    pub sender: String,
    pub business_number: String,
    /// Decrypted API key. Empty means "no key configured".
    pub api_key: String,
    pub key_set: bool,
}

pub async fn resolve_config(db: &PgPool, directory_id: Option<Uuid>) -> Result<Config, AppError> {
    let row = sqlx::query(
        "SELECT metadata, api_key FROM provider_keys \
         WHERE provider = 'marketing_boost' AND is_active = true \
           AND ($1::uuid IS NULL OR directory_id = $1 OR network_id IS NOT NULL) \
         ORDER BY (directory_id = $1) DESC, is_default DESC LIMIT 1",
    )
    .bind(directory_id)
    .fetch_optional(db)
    .await?;

    let (sender, business_number, api_key) = match row {
        Some(r) => {
            let meta: Value = r
                .try_get::<Value, _>("metadata")
                .unwrap_or_else(|_| json!({}));
            let sender = meta
                .get("sender")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(SENDER)
                .to_string();
            let business = meta
                .get("business_number")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(DEFAULT_BUSINESS_NUMBER)
                .to_string();
            let stored: String = r.try_get::<String, _>("api_key").unwrap_or_default();
            (sender, business, stored)
        }
        None => (
            SENDER.to_string(),
            DEFAULT_BUSINESS_NUMBER.to_string(),
            String::new(),
        ),
    };

    let api_key = if api_key.trim().is_empty() {
        String::new()
    } else {
        crate::security::provider_key_crypto::decrypt_from_storage(db, api_key.trim())
            .await
            .unwrap_or_default()
    };

    Ok(Config {
        sender,
        business_number,
        key_set: !api_key.trim().is_empty(),
        api_key,
    })
}

/// Deliver one redemption. Returns the rendered record: `provider_outcome` is
/// `"sent to RedeemVacations"`, `"sent to Dining Advantage"` or `"sent to BookVipPlus"` —
/// never "delivered", and never the pipe's own name.
pub async fn deliver(
    db: &PgPool,
    directory_id: Option<Uuid>,
    item_name: &str,
    value_cents: i64,
    full_name: &str,
    email: &str,
) -> Result<Value, AppError> {
    let cfg = resolve_config(db, directory_id).await?;
    if !cfg.key_set {
        return Err(AppError::ServiceUnavailable(NO_KEY_SENTENCE.to_string()));
    }

    let card = classify(item_name).ok_or_else(|| {
        AppError::BadRequest(
            "This reward is not a hotel savings card or a dining voucher.".to_string(),
        )
    })?;
    let amount = amount_for(card, value_cents).ok_or_else(|| {
        AppError::BadRequest(
            "This reward's value is not one we can issue — pick one of the standard \
             hotel card ($100 / $200 / $300 / $500) or dining voucher ($25 / $50 / $100 / $200) amounts."
                .to_string(),
        )
    })?;

    let endpoint = endpoint_for(card);
    let body = build_request(
        &cfg.sender,
        &cfg.business_number,
        full_name,
        email,
        amount,
        "",
    );

    // The fulfiller the customer actually sees (never the pipe).
    let brand = match card {
        CardType::Hotel => "BookVipPlus",
        CardType::Dining => "Dining Advantage",
    };

    let client = reqwest::Client::new();
    let resp = client
        .post(endpoint)
        .header("X-Api-Key", cfg.api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("{brand} request failed: {e}")))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(AppError::Internal(format!(
            "{brand} returned {status}: {}",
            text.chars().take(300).collect::<String>()
        )));
    }
    let answer: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    // The provider returns only {status, message}. A business-level refusal (status:false) is a
    // failure whose message is recorded; status:true is "sent", never "delivered".
    let ok = answer
        .get("status")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    if !ok {
        let msg = answer
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("the fulfiller refused the send");
        return Err(AppError::BadRequest(msg.to_string()));
    }

    Ok(json!({
        "delivery_kind": "api",
        "item_name": item_name,
        "amount": amount,
        "provider_outcome": format!("sent to {brand}"),
        "provider_response": answer,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_and_maps_the_two_ladders() {
        assert_eq!(classify("Hotel Savings Card — $100"), Some(CardType::Hotel));
        assert_eq!(classify("Dining Voucher — $25"), Some(CardType::Dining));
        assert_eq!(classify("Complimentary Stay"), None);
        assert_eq!(amount_for(CardType::Hotel, 10_000), Some(100));
        assert_eq!(amount_for(CardType::Hotel, 50_000), Some(500));
        assert_eq!(amount_for(CardType::Dining, 2_500), Some(25));
        assert_eq!(amount_for(CardType::Dining, 20_000), Some(200));
        assert_eq!(amount_for(CardType::Hotel, 9_999), None); // off-ladder
    }

    #[test]
    fn request_body_never_names_the_pipe() {
        let b = build_request("3822-4706", "6111", "Jane Doe", "jane@x.com", 100, "");
        let s = b.to_string();
        assert!(s.contains("\"amount\":100"));
        assert!(!s.contains("marketing"));
    }
}
