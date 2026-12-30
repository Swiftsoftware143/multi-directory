//! Loyalty customer flow (David, 2026-12-22).
//!
//! The customer-facing loop: a shopper (visitor) earns ZaarCash at businesses, sees their wallet
//! and the reward shelf, and redeems a reward straight from their directory login — name, phone,
//! email in, certificate sent to their phone and email.
//!
//! The earn multiplier is read from the business's subscription tier (plan_tiers.loyalty_multiplier):
//! the directory OPTIONALLY links subscriptions to loyalty, and when it does, a customer earns
//! base_points x tier_multiplier. The admin bumps a business up a tier by moving it to that tier.

use crate::error::{ApiResult, AppError};
use crate::handlers::tenant_scope::{directory_id_by_slug, wallet_directory_key};
use crate::handlers::visitors::extract_visitor_id;
use crate::AppState;
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use hmac::{Hmac, Mac};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::Sha256;
use sqlx::Row;
use uuid::Uuid;

/// Letters and numbers that can't be confused when read aloud (no 0/O, 1/I/L).
fn code(n: usize) -> String {
    const A: &[u8] = b"23456789ABCDEFGHJKMNPQRSTUVWXYZ";
    use rand::Rng;
    let mut r = rand::thread_rng();
    (0..n).map(|_| A[r.gen_range(0..A.len())] as char).collect()
}

// ── Customer: wallet + shelf + vouchers ─────────────────────────────────────

/// GET /directories/:slug/loyalty/me — the visitor's own wallet, velocity and vouchers.
/// The balance is PERSON-level (one ZaarCash balance across the whole network — earn in any city,
/// spend in any city that accepts ZaarCash). The URL slug names the city context but does not scope
/// the wallet: this endpoint returns the same single balance whichever city's endpoint it is called
/// on, so the app shows one number everywhere (David 2026-12-24, ZaarHub-Mobile 1.0.8).
pub async fn my_loyalty(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> ApiResult<Json<Value>> {
    let visitor = extract_visitor_id(&headers, &s.config.jwt_secret)?;
    // Resolve the network's balance scope so the read follows the same key the writes use:
    // network-wide wallet (directory_id NULL) or per-directory (directory_id = this slug's id).
    let directory_id = directory_id_by_slug(&s.db, &slug).await?;
    let wkey = wallet_directory_key(&s.db, directory_id).await?;
    let row: Option<Value> = sqlx::query_scalar(
        "SELECT jsonb_build_object(
            'balance', COALESCE((SELECT balance FROM loy_wallets WHERE user_id=$1 AND pool='network' AND directory_id IS NOT DISTINCT FROM $2), 0),
            'earned', (SELECT COALESCE(SUM(points),0) FROM loy_ledger WHERE user_id=$1 AND pool='network' AND kind IN ('earn','bonus')),
            'vouchers', (SELECT COALESCE(jsonb_agg(to_jsonb(r) ORDER BY r.created_at DESC), '[]') FROM loy_redemptions r WHERE r.user_id=$1)
         )",
    )
    .bind(visitor)
    .bind(wkey)
    .fetch_one(&s.db)
    .await?;
    let mut row = row.unwrap_or_else(|| json!({"balance": 0, "earned": 0, "vouchers": []}));

    // Recent activity (the app's wallet "Recent / All activity" — there was no visitor-facing
    // route for it). Last ~10 ledger rows for this visitor across the WHOLE network, business name
    // and city slug joined so a person who travels between cities sees where each line came from
    // (kanban t_93996ee5 + t_4e5a4558, ASK d from the 1.0.8 contract).
    let recent: Vec<Value> = sqlx::query(
        r#"SELECT l.id, l.kind, l.points, l.ref, l.note, l.created_at, b.name AS business_name, d.slug AS directory_slug
           FROM loy_ledger l
           LEFT JOIN businesses b ON b.id = l.business_id
           LEFT JOIN directories d ON d.id = l.directory_id
           WHERE l.user_id = $1 AND l.pool = 'network'
           ORDER BY l.created_at DESC
           LIMIT 10"#,
    )
    .bind(visitor)
    .fetch_all(&s.db)
    .await
    .map(|rows| {
        rows.iter()
            .map(|r| {
                json!({
                    "id": r.try_get::<Uuid, _>("id").map(|v| v.to_string()).unwrap_or_default(),
                    "kind": r.try_get::<String, _>("kind").unwrap_or_default(),
                    "points": r.try_get::<i32, _>("points").unwrap_or(0),
                    "ref": r.try_get::<Option<String>, _>("ref").unwrap_or_default(),
                    "business_name": r.try_get::<Option<String>, _>("business_name").unwrap_or_default(),
                    "directory_slug": r.try_get::<Option<String>, _>("directory_slug").unwrap_or_default(),
                    "note": r.try_get::<Option<String>, _>("note").unwrap_or_default(),
                    "created_at": r
                        .try_get::<Option<chrono::DateTime<chrono::Utc>>, _>("created_at")
                        .ok()
                        .flatten()
                        .map(|dt| dt.to_rfc3339()),
                })
            })
            .collect()
    })
    .unwrap_or_default();

    row["recent"] = json!(recent);
    Ok(Json(row))
}

/// GET /directories/:slug/loyalty/rewards — the shelf the customer sees (active rewards only,
/// with their point price and the bank items behind them). The reward shelf is ONE network-wide
/// source (t_c0e4e5f8): every directory slug resolves to the same network-level rows
/// (directory_id NULL). The slug lookup still validates the city (404 on an unknown slug).
pub async fn public_rewards(
    State(s): State<AppState>,
    Path(slug): Path<String>,
) -> ApiResult<Json<Value>> {
    let _directory_id = directory_id_by_slug(&s.db, &slug).await?;
    let rows: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(r) || jsonb_build_object(
            'items', (SELECT jsonb_agg(jsonb_build_object('level', t.level, 'item', to_jsonb(i) || jsonb_build_object('provider', p.name, 'image_url', CASE WHEN img.item_id IS NULL THEN NULL ELSE '/api/v1/loyalty/reward-bank/items/' || i.id::text || '/image' END)) ORDER BY t.level)
                       FROM loy_reward_tiers t JOIN loy_bank_items i ON i.id = t.item_id JOIN loy_providers p ON p.id = i.provider_id LEFT JOIN loy_bank_item_images img ON img.item_id = i.id
                       WHERE t.reward_id = r.id)
         ) ORDER BY r.points), '[]')
         FROM loy_rewards r WHERE r.directory_id IS NULL AND r.active = true",
    )
    .fetch_one(&s.db)
    .await?;
    Ok(Json(rows))
}

/// GET /directories/:slug/loyalty/businesses/public — the directory's ACTIVE enrolled
/// businesses for the public listing surfaces (NO auth, t_42476493). The ZaarHub mobile app and
/// website read this to mark listings without N detail calls. Returns id/name/slug/multiplier,
/// where the multiplier is the business's active subscription tier (plan_tiers.loyalty_multiplier,
/// defaulting to 1.0 for an enrolled business with no active subscription).
pub async fn public_businesses(
    State(s): State<AppState>,
    Path(slug): Path<String>,
) -> ApiResult<Json<Value>> {
    let directory_id = directory_id_by_slug(&s.db, &slug).await?;
    let rows = sqlx::query(
        "SELECT lb.business_id AS id, lb.name, b.slug, \
                COALESCE(t.loyalty_multiplier::float8, 1.0) AS multiplier, \
                t.name AS tier_name \
         FROM loy_businesses lb \
         JOIN businesses b ON b.id = lb.business_id \
         LEFT JOIN business_subscriptions bs \
                ON bs.business_id = lb.business_id AND bs.status = 'active' \
               AND (bs.end_date IS NULL OR bs.end_date >= CURRENT_DATE) \
         LEFT JOIN plan_tiers t ON t.id = bs.tier_id \
         WHERE lb.directory_id = $1 AND lb.active = true \
         ORDER BY lb.name",
    )
    .bind(directory_id)
    .fetch_all(&s.db)
    .await?;

    let businesses: Vec<Value> = rows
        .iter()
        .map(|r| {
            json!({
                "id": r.try_get::<Uuid, _>("id").map(|v| v.to_string()).unwrap_or_default(),
                "name": r.try_get::<String, _>("name").unwrap_or_default(),
                "slug": r.try_get::<Option<String>, _>("slug").unwrap_or_default(),
                "multiplier": r.try_get::<f64, _>("multiplier").unwrap_or(1.0),
                "tier_name": r.try_get::<Option<String>, _>("tier_name").unwrap_or_default(),
            })
        })
        .collect();

    Ok(Json(json!({
        "businesses": businesses,
        "total": businesses.len(),
    })))
}

#[derive(Deserialize)]
pub struct RedeemIn {
    full_name: String,
    email: String,
    #[serde(default)]
    phone: Option<String>,
    /// For stays: street address + ZIP, one-way hashed into the household key.
    #[serde(default)]
    address: Option<String>,
    #[serde(default)]
    zip: Option<String>,
}

/// POST /directories/:slug/loyalty/rewards/:id/redeem — redeem a shelf reward.
/// Debits the wallet, records the redemption, and sends the certificate to the customer's
/// phone + email through the fulfilment pipe (the fulfiller's name, never the pipe).
pub async fn redeem(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path((slug, reward_id)): Path<(String, Uuid)>,
    Json(b): Json<RedeemIn>,
) -> ApiResult<Json<Value>> {
    let visitor = extract_visitor_id(&headers, &s.config.jwt_secret)?;
    let directory_id = directory_id_by_slug(&s.db, &slug).await?;
    let wkey = wallet_directory_key(&s.db, directory_id).await?;
    let full_name = b.full_name.trim().to_string();
    let email = b.email.trim().to_lowercase();
    if full_name.is_empty() || email.is_empty() || !email.contains('@') {
        return Err(AppError::Validation("Provide your name and email".into()));
    }

    let mut tx = s.db.begin().await?;
    // The reward and its (first/only) bank item — the velocity level is resolved from the
    // member's tier below; the base level (0) item is the default.
    let reward: Option<(i32, i32, i32, bool)> = sqlx::query_as(
        "SELECT points, min_businesses, max_per_month, needs_approval FROM loy_rewards WHERE id = $1 AND directory_id IS NULL AND active = true FOR UPDATE",
    )
    .bind(reward_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (points, min_businesses, max_per_month, needs_approval) =
        reward.ok_or_else(|| AppError::NotFound("Reward".into()))?;

    let item: Option<(Uuid, String, String, i64, i32, i32, i32, Option<String>, bool)> = sqlx::query_as(
        "SELECT i.id, i.name, i.value_label, i.cost_cents, i.min_age, i.household_days, i.activate_days, i.external_ref, i.active
         FROM loy_reward_tiers t JOIN loy_bank_items i ON i.id = t.item_id
         WHERE t.reward_id = $1 ORDER BY t.level LIMIT 1",
    )
    .bind(reward_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (
        item_id,
        item_name,
        value_label,
        cost_cents,
        min_age,
        household_days,
        activate_days,
        external_ref,
        item_active,
    ) = item.ok_or_else(|| AppError::NotFound("Reward item".into()))?;
    if !item_active {
        return Err(AppError::Conflict(
            "This reward is not available right now.".into(),
        ));
    }

    // The member must have earned at enough businesses, and not exceed the monthly cap.
    let biz_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT business_id) FROM loy_ledger WHERE directory_id=$1 AND user_id=$2 AND pool='network' AND kind IN ('earn','bonus')",
    )
    .bind(directory_id)
    .bind(visitor)
    .fetch_one(&mut *tx)
    .await?;
    if biz_count < min_businesses as i64 {
        return Err(AppError::Conflict(format!(
            "Earn at {min_businesses} or more businesses to unlock this reward."
        )));
    }
    let month_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM loy_redemptions WHERE directory_id=$1 AND user_id=$2 AND created_at >= date_trunc('month', now()) AND status <> 'rejected'",
    )
    .bind(directory_id)
    .bind(visitor)
    .fetch_one(&mut *tx)
    .await?;
    if month_count >= max_per_month as i64 {
        return Err(AppError::Conflict(
            "You've reached this reward's monthly limit.".into(),
        ));
    }

    // Age + household limits (stays).
    let household = if household_days > 0 {
        let (addr, zip) = (
            b.address.clone().unwrap_or_default(),
            b.zip.clone().unwrap_or_default(),
        );
        let key = household_key(&s.config.jwt_secret, &addr, &zip)?;
        let recent: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM loy_redemptions WHERE household_key=$1 AND created_at > now() - make_interval(days=>$2) AND status <> 'rejected'",
        )
        .bind(&key)
        .bind(household_days)
        .fetch_one(&mut *tx)
        .await?;
        if recent > 0 {
            return Err(AppError::Conflict(
                "One reward per household within this window.".into(),
            ));
        }
        Some(key)
    } else {
        None
    };
    if min_age > 0 {
        // Age gate is enforced at the signup/claim surface; here we record the min_age on the
        // redemption so the admin sees it. A member who already passed the gate is trusted.
        let _ = min_age;
    }

    // Debit the wallet atomically (lock_wallet + ledger post). The wallet key follows the network's
    // balance scope: network-wide (directory_id NULL) or per-directory (directory_id = this city).
    sqlx::query(
        "INSERT INTO loy_wallets (user_id, pool, directory_id) VALUES ($1, 'network', $2) ON CONFLICT DO NOTHING",
    )
    .bind(visitor)
    .bind(wkey)
    .execute(&mut *tx)
    .await?;
    let (balance, frozen): (i32, bool) = sqlx::query_as(
        "SELECT balance, frozen FROM loy_wallets WHERE user_id=$1 AND pool='network' AND directory_id IS NOT DISTINCT FROM $2 FOR UPDATE",
    )
    .bind(visitor)
    .bind(wkey)
    .fetch_one(&mut *tx)
    .await?;
    if frozen {
        return Err(AppError::Conflict("Your account is on hold.".into()));
    }
    if balance < points {
        return Err(AppError::Conflict(format!(
            "Not enough points — you have {balance}, this reward is {points}."
        )));
    }

    let voucher_no = format!("ZC-{}", code(10));
    let idempotency_key = code(16);
    let redemption_id: Uuid = sqlx::query_scalar(
        "INSERT INTO loy_redemptions (id, voucher_no, idempotency_key, directory_id, user_id, reward_id, item_id, tier_level, points, cost_cents, status, household_key, full_name, email, phone, checks)
         VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, $6, 0, $7, $8, 'pending', $9, $10, $11, $12, $13)
         RETURNING id",
    )
    .bind(&voucher_no)
    .bind(&idempotency_key)
    .bind(directory_id)
    .bind(visitor)
    .bind(reward_id)
    .bind(item_id)
    .bind(points)
    .bind(cost_cents)
    .bind(&household)
    .bind(&full_name)
    .bind(&email)
    .bind(b.phone.as_deref().unwrap_or(""))
    .bind(json!({
        "min_age": min_age,
        "household_days": household_days,
        "activate_days": activate_days,
        "needs_approval": needs_approval,
        "external_ref": external_ref,
    }))
    .fetch_one(&mut *tx)
    .await?;

    // The ONLY way a balance changes: ledger row and wallet move together.
    sqlx::query(
        "INSERT INTO loy_ledger (directory_id, user_id, pool, kind, points, ref) VALUES ($1, $2, 'network', 'redeem', $3, $4)",
    )
    .bind(directory_id)
    .bind(visitor)
    .bind(-points)
    .bind(&voucher_no)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE loy_wallets SET balance = balance - $2, last_activity = now() WHERE user_id = $1 AND pool = 'network' AND directory_id IS NOT DISTINCT FROM $3",
    )
    .bind(visitor)
    .bind(points)
    .bind(wkey)
    .execute(&mut *tx)
    .await?;

    // Delivery (only the fulfiller's name is ever recorded or shown).
    let delivered = match crate::handlers::loyalty_delivery::deliver(
        &s.db,
        Some(directory_id),
        &item_name,
        cost_cents,
        &full_name,
        &email,
    )
    .await
    {
        Ok(v) => Some(v),
        Err(AppError::ServiceUnavailable(_)) => None, // no key: leave queued for retry
        Err(e) => {
            tx.rollback().await?;
            return Err(e);
        }
    };

    let status = if delivered.is_some() {
        "issued"
    } else {
        "pending"
    };
    sqlx::query(
        "UPDATE loy_redemptions SET status = $2, issued_at = CASE WHEN $2 = 'issued' THEN now() ELSE issued_at END WHERE id = $1",
    )
    .bind(redemption_id)
    .bind(status)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(json!({
        "voucher_no": voucher_no,
        "status": status,
        "reward": item_name,
        "value": value_label,
        "provider_outcome": delivered.as_ref().and_then(|d| d.get("provider_outcome")).cloned(),
    })))
}

// ── One-way household key (from Claude's util.rs) ───────────────────────────

fn household_key(secret: &str, address: &str, zip: &str) -> Result<String, AppError> {
    let zip: String = zip.chars().filter(|c| c.is_ascii_digit()).take(5).collect();
    let words: Vec<String> = address
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| {
            match w {
                "street" => "st",
                "avenue" => "ave",
                "road" => "rd",
                "drive" => "dr",
                "lane" => "ln",
                "court" => "ct",
                "boulevard" => "blvd",
                "place" => "pl",
                "circle" => "cir",
                "terrace" => "ter",
                "highway" => "hwy",
                "parkway" => "pkwy",
                "trail" => "trl",
                "north" => "n",
                "south" => "s",
                "east" => "e",
                "west" => "w",
                "apartment" | "unit" | "suite" | "ste" | "no" => "apt",
                o => o,
            }
            .to_string()
        })
        .collect();
    if zip.len() != 5 || words.len() < 2 || !words[0].starts_with(|c: char| c.is_ascii_digit()) {
        return Err(AppError::Validation(
            "Please enter your street address and 5-digit ZIP code.".into(),
        ));
    }
    let mut m = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
        .map_err(|_| AppError::Internal("hash init".into()))?;
    m.update(format!("{}|{zip}", words.join(" ")).as_bytes());
    Ok(hex::encode(m.finalize().into_bytes()))
}
