//! Monetization handlers — Plan Tiers, Business Subscriptions, and Ad Zones.

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgPool;
use std::collections::HashMap;
use std::time::Duration;
use uuid::Uuid;

use crate::error::{ApiResult, AppError};
use crate::AppState;

// ── Data Types ───────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct PlanTier {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub price_monthly: Option<rust_decimal::Decimal>,
    pub price_yearly: Option<rust_decimal::Decimal>,
    pub max_listings: Option<i32>,
    pub max_deals: Option<i32>,
    pub max_photos: Option<i32>,
    pub monthly_point_allowance: Option<i32>,
    pub has_reviews: Option<bool>,
    pub has_analytics: Option<bool>,
    pub has_crm: Option<bool>,
    pub has_email: Option<bool>,
    pub has_call_tracking: Option<bool>,
    pub has_import_export: Option<bool>,
    pub has_api_access: Option<bool>,
    pub featured_listing: Option<bool>,
    pub description: Option<String>,
    pub plan_sales_page_url: Option<String>,
    /// Embeddable checkout for the MONTHLY price (work-queue "MONETIZATION CHECKOUT EMBED"):
    /// iframe URL or embed snippet rendered inline on the purchase screen instead of a link-out.
    /// ScalePay's priceConfig holds one price object, so monthly and yearly are two separate embeds.
    pub checkout_embed_monthly: Option<String>,
    /// Embeddable checkout for the YEARLY price. NULL = none.
    pub checkout_embed_yearly: Option<String>,
    pub payment_provider: Option<String>,
    /// CoreSwift family tag applied to the business owner's CoreSwift contact when this plan is
    /// bought or upgraded into (kanban t_50e64459). Empty/NULL = no tag. Admin-editable.
    pub coreswift_tag: Option<String>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct BusinessSubscription {
    pub id: Uuid,
    pub business_id: Uuid,
    pub tier_id: Option<Uuid>,
    pub status: Option<String>,
    pub billing_cycle: Option<String>,
    pub price_paid: Option<rust_decimal::Decimal>,
    pub currency: Option<String>,
    pub start_date: Option<chrono::NaiveDate>,
    pub end_date: Option<chrono::NaiveDate>,
    pub auto_renew: Option<bool>,
    pub stripe_subscription_id: Option<String>,
    pub external_payment_ref: Option<String>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct AdZone {
    pub id: Uuid,
    pub name: String,
    pub zone_key: String,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub price_monthly: Option<rust_decimal::Decimal>,
    pub directory_id: Option<Uuid>,
    pub status: Option<String>,
    pub current_advertiser_id: Option<Uuid>,
    pub current_ad_url: Option<String>,
    pub current_ad_image: Option<String>,
    pub external_payment_ref: Option<String>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct DirectoryTier {
    pub id: Uuid,
    pub directory_id: Uuid,
    pub tier_slug: String,
    pub tier_name: String,
    pub is_active: Option<bool>,
    pub started_at: Option<chrono::DateTime<chrono::Utc>>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    pub stripe_subscription_id: Option<String>,
    pub stripe_customer_id: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub plan_tier_id: Option<Uuid>,
    pub external_plan_id: Option<String>,
    pub external_checkout_url: Option<String>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct SponsoredListing {
    pub id: Uuid,
    pub directory_id: Uuid,
    pub business_id: Uuid,
    pub slot_position: Option<i32>,
    pub start_date: Option<chrono::NaiveDate>,
    pub end_date: Option<chrono::NaiveDate>,
    pub is_active: Option<bool>,
    pub price_paid: Option<rust_decimal::Decimal>,
    pub currency: Option<String>,
    pub stripe_payment_intent_id: Option<String>,
    pub external_payment_ref: Option<String>,
    pub featured: Option<bool>,
    pub badge_text: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

// ── Plan Tiers ──────────────────────────────────────────────────────────────

/// The approved CoreSwift family tag for a PAID plan tier, if any (kanban t_11e521b5).
///
/// `None` when the tier has no `coreswift_tag`, the tag is blank, or the tier is FREE — the free
/// "Listed" tier's tag (`Directory Listing - Claimed (Free)`) is applied by the CLAIM flow, not by
/// a subscription push. Only paid tiers stamp a family tag on subscribe/upgrade.
async fn paid_tier_tag(db: &sqlx::PgPool, tier_id: Option<Uuid>) -> Option<String> {
    let tier_id = tier_id?;
    let row: Option<(Option<String>, Option<rust_decimal::Decimal>)> =
        sqlx::query_as::<_, (Option<String>, Option<rust_decimal::Decimal>)>(
            "SELECT coreswift_tag, price_monthly FROM plan_tiers WHERE id = $1",
        )
        .bind(tier_id)
        .fetch_optional(db)
        .await
        .ok()
        .flatten();
    let (tag, price) = row?;
    let tag = tag?;
    if tag.trim().is_empty() {
        return None;
    }
    let paid = price
        .map(|p| p > rust_decimal::Decimal::ZERO)
        .unwrap_or(false);
    if paid {
        Some(tag.trim().to_string())
    } else {
        None
    }
}

/// The plan's SKU (its own `plan_tiers.slug`) for a paid plan. `None` when the tier is absent.
async fn plan_sku(db: &sqlx::PgPool, tier_id: Option<Uuid>) -> Option<String> {
    let tier_id = tier_id?;
    sqlx::query_scalar::<_, String>("SELECT slug FROM plan_tiers WHERE id = $1")
        .bind(tier_id)
        .fetch_optional(db)
        .await
        .ok()
        .flatten()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// The ad-zone purchase SKU at placement granularity: `ad_zone:<directory-slug>:<zone-key>`.
/// This exact lowercased key is what CoreSwift maps to one of its 66 per-placement products, so an
/// ad-zone sale lands on the matching product instead of product_id NULL. Falls back to the bare
/// `ad_zone` code when the zone has no directory (or the row is missing), keeping the push
/// best-effort rather than dropping it.
async fn ad_zone_sku(db: &sqlx::PgPool, directory_id: Option<Uuid>, zone_key: &str) -> String {
    let slug = match directory_id {
        Some(id) => sqlx::query_scalar::<_, String>("SELECT slug FROM directories WHERE id = $1")
            .bind(id)
            .fetch_optional(db)
            .await
            .ok()
            .flatten()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        None => None,
    };
    match slug {
        Some(slug) => format!("{}:{}:{}", crate::coreswift::sku::AD_ZONE, slug, zone_key),
        None => crate::coreswift::sku::AD_ZONE.to_string(),
    }
}

/// True when the plan tier is a PAID tier (price_monthly > 0). A paid plan records a purchase
/// even when it has no `coreswift_tag` (kanban t_07dbd043).
async fn plan_is_paid(db: &sqlx::PgPool, tier_id: Option<Uuid>) -> bool {
    let tier_id = match tier_id {
        Some(id) => id,
        None => return false,
    };
    sqlx::query_scalar::<_, Option<rust_decimal::Decimal>>(
        "SELECT price_monthly FROM plan_tiers WHERE id = $1",
    )
    .bind(tier_id)
    .fetch_optional(db)
    .await
    .ok()
    .flatten()
    .flatten()
    .map(|p| p > rust_decimal::Decimal::ZERO)
    .unwrap_or(false)
}

/// GET /api/v1/tiers
pub async fn list_tiers(State(s): State<AppState>) -> ApiResult<impl IntoResponse> {
    let tiers =
        sqlx::query_as::<_, PlanTier>("SELECT * FROM plan_tiers ORDER BY price_monthly ASC ")
            .fetch_all(&s.db)
            .await?;

    Ok(Json(json!(tiers)))
}

/// POST /api/v1/tiers
pub async fn create_tier(
    State(s): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let name = body
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Validation("name is required".to_string()))?;
    let slug = body
        .get("slug")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Validation("slug is required".to_string()))?;

    let tier = sqlx::query_as::<_, PlanTier>(
        r#"INSERT INTO plan_tiers (name, slug, price_monthly, price_yearly, max_listings, max_deals, max_photos,
            monthly_point_allowance,
            has_reviews, has_analytics, has_crm, has_email, has_call_tracking, has_import_export, has_api_access,
            featured_listing, description, plan_sales_page_url, payment_provider, checkout_embed_monthly, checkout_embed_yearly, coreswift_tag)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22)
        RETURNING id, name, slug, price_monthly, price_yearly, max_listings, max_deals, max_photos,
            monthly_point_allowance,
            has_reviews, has_analytics, has_crm, has_email, has_call_tracking, has_import_export, has_api_access,
            featured_listing, description, plan_sales_page_url, payment_provider, checkout_embed_monthly, checkout_embed_yearly, coreswift_tag, created_at"#
    )
    .bind(name)
    .bind(slug)
    .bind(body.get("price_monthly").and_then(|v| v.as_f64()).map(|v| rust_decimal::Decimal::try_from(v).unwrap_or_default()))
    .bind(body.get("price_yearly").and_then(|v| v.as_f64()).map(|v| rust_decimal::Decimal::try_from(v).unwrap_or_default()))
    .bind(body.get("max_listings").and_then(|v| v.as_i64()).map(|v| v as i32))
    .bind(body.get("max_deals").and_then(|v| v.as_i64()).map(|v| v as i32))
    .bind(body.get("max_photos").and_then(|v| v.as_i64()).map(|v| v as i32))
    .bind(body.get("monthly_point_allowance").and_then(|v| v.as_i64()).map(|v| v as i32))
    .bind(body.get("has_reviews").and_then(|v| v.as_bool()))
    .bind(body.get("has_analytics").and_then(|v| v.as_bool()))
    .bind(body.get("has_crm").and_then(|v| v.as_bool()))
    .bind(body.get("has_email").and_then(|v| v.as_bool()))
    .bind(body.get("has_call_tracking").and_then(|v| v.as_bool()))
    .bind(body.get("has_import_export").and_then(|v| v.as_bool()))
    .bind(body.get("has_api_access").and_then(|v| v.as_bool()))
    .bind(body.get("featured_listing").and_then(|v| v.as_bool()))
    .bind(body.get("description").and_then(|v| v.as_str()))
    .bind(body.get("plan_sales_page_url").and_then(|v| v.as_str()))
    .bind(body.get("payment_provider").and_then(|v| v.as_str()))
    .bind(body.get("checkout_embed_monthly").and_then(|v| v.as_str()))
    .bind(body.get("checkout_embed_yearly").and_then(|v| v.as_str()))
    .bind(body.get("coreswift_tag").and_then(|v| v.as_str()))
    .fetch_one(&s.db)
    .await?;

    Ok((StatusCode::CREATED, Json(json!(tier))))
}

/// GET /api/v1/tiers/:id
pub async fn get_tier(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let tier = sqlx::query_as::<_, PlanTier>("SELECT * FROM plan_tiers WHERE id = \x241 ")
        .bind(id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Plan tier not found".to_string()))?;

    Ok(Json(json!(tier)))
}

/// PUT /api/v1/tiers/:id
pub async fn update_tier(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let existing = sqlx::query_as::<_, PlanTier>("SELECT * FROM plan_tiers WHERE id = \x241 ")
        .bind(id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Plan tier not found".to_string()))?;

    let name = body
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or(&existing.name);
    let slug = body
        .get("slug")
        .and_then(|v| v.as_str())
        .unwrap_or(&existing.slug);

    // An explicit null (or empty string) CLEARS the provider; omitting the field keeps it.
    // Without this the screen's "Not set — use the active gateway" choice was a no-op once a
    // provider had been saved, which made the control lie about what it does.
    let payment_provider: Option<String> = match body.get("payment_provider") {
        Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(v)) if v.trim().is_empty() => None,
        Some(serde_json::Value::String(v)) => Some(v.clone()),
        _ => existing.payment_provider.clone(),
    };

    // Same rule for the payment-page link: an explicit null or empty string CLEARS it, omitting
    // the field keeps it. Without this an operator could set a link once and never remove it —
    // the screen's "clear the box and save" would silently keep the old URL.
    let plan_sales_page_url: Option<String> = match body.get("plan_sales_page_url") {
        Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(v)) if v.trim().is_empty() => None,
        Some(serde_json::Value::String(v)) => Some(v.trim().to_string()),
        _ => existing.plan_sales_page_url.clone(),
    };

    // Same rule for the two embeddable checkouts: an explicit null or empty string CLEARS it,
    // omitting the field keeps it (the screen's "clear the box and save" must actually remove it).
    let checkout_embed_monthly: Option<String> = match body.get("checkout_embed_monthly") {
        Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(v)) if v.trim().is_empty() => None,
        Some(serde_json::Value::String(v)) => Some(v.trim().to_string()),
        _ => existing.checkout_embed_monthly.clone(),
    };
    let checkout_embed_yearly: Option<String> = match body.get("checkout_embed_yearly") {
        Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(v)) if v.trim().is_empty() => None,
        Some(serde_json::Value::String(v)) => Some(v.trim().to_string()),
        _ => existing.checkout_embed_yearly.clone(),
    };

    // Same rule for the CoreSwift family tag (kanban t_50e64459): an explicit null or empty string
    // CLEARS it (no tag on purchase), omitting the field keeps the current value.
    let coreswift_tag: Option<String> = match body.get("coreswift_tag") {
        Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(v)) if v.trim().is_empty() => None,
        Some(serde_json::Value::String(v)) => Some(v.trim().to_string()),
        _ => existing.coreswift_tag.clone(),
    };

    let tier = sqlx::query_as::<_, PlanTier>(
        r#"UPDATE plan_tiers SET
            name = $1, slug = $2,
            price_monthly = $3, price_yearly = $4,
            max_listings = $5, max_deals = $6, max_photos = $7,
            has_reviews = $8, has_analytics = $9, has_crm = $10,
            has_email = $11, has_call_tracking = $12,
            has_import_export = $13, has_api_access = $14,
            featured_listing = $15, description = $16,
            plan_sales_page_url = $17,
            payment_provider = $18,
            monthly_point_allowance = $19,
            checkout_embed_monthly = $20,
            checkout_embed_yearly = $21,
            coreswift_tag = $22
        WHERE id = $23
        RETURNING id, name, slug, price_monthly, price_yearly, max_listings, max_deals, max_photos,
            monthly_point_allowance,
            has_reviews, has_analytics, has_crm, has_email, has_call_tracking, has_import_export, has_api_access,
            featured_listing, description, plan_sales_page_url, payment_provider, checkout_embed_monthly, checkout_embed_yearly, coreswift_tag, created_at"#
    )
    .bind(name)
    .bind(slug)
    .bind(body.get("price_monthly").and_then(|v| v.as_f64()).or(
        existing.price_monthly.as_ref().and_then(|d| d.to_string().parse::<f64>().ok())
    ).map(|v| rust_decimal::Decimal::try_from(v).unwrap_or_default()))
    .bind(body.get("price_yearly").and_then(|v| v.as_f64()).or(
        existing.price_yearly.as_ref().and_then(|d| d.to_string().parse::<f64>().ok())
    ).map(|v| rust_decimal::Decimal::try_from(v).unwrap_or_default()))
    .bind(body.get("max_listings").and_then(|v| v.as_i64()).map(|v| v as i32).or(existing.max_listings))
    .bind(body.get("max_deals").and_then(|v| v.as_i64()).map(|v| v as i32).or(existing.max_deals))
    .bind(body.get("max_photos").and_then(|v| v.as_i64()).map(|v| v as i32).or(existing.max_photos))
    .bind(body.get("has_reviews").and_then(|v| v.as_bool()).or(existing.has_reviews))
    .bind(body.get("has_analytics").and_then(|v| v.as_bool()).or(existing.has_analytics))
    .bind(body.get("has_crm").and_then(|v| v.as_bool()).or(existing.has_crm))
    .bind(body.get("has_email").and_then(|v| v.as_bool()).or(existing.has_email))
    .bind(body.get("has_call_tracking").and_then(|v| v.as_bool()).or(existing.has_call_tracking))
    .bind(body.get("has_import_export").and_then(|v| v.as_bool()).or(existing.has_import_export))
    .bind(body.get("has_api_access").and_then(|v| v.as_bool()).or(existing.has_api_access))
    .bind(body.get("featured_listing").and_then(|v| v.as_bool()).or(existing.featured_listing))
    .bind(body.get("description").and_then(|v| v.as_str()).or(existing.description.as_deref()))
    .bind(plan_sales_page_url.as_deref())
    .bind(payment_provider.as_deref())
    .bind(body.get("monthly_point_allowance").and_then(|v| v.as_i64()).map(|v| v as i32).or(existing.monthly_point_allowance))
    .bind(checkout_embed_monthly.as_deref())
    .bind(checkout_embed_yearly.as_deref())
    .bind(coreswift_tag.as_deref())
    .bind(id)
    .fetch_one(&s.db)
    .await?;

    Ok(Json(json!(tier)))
}

/// DELETE /api/v1/tiers/:id
pub async fn delete_tier(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let result = sqlx::query("DELETE FROM plan_tiers WHERE id = \x241")
        .bind(id)
        .execute(&s.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Plan tier not found".to_string()));
    }

    Ok(Json(json!({"message": "Plan tier deleted"})))
}

// ── Subscriptions ───────────────────────────────────────────────────────────

/// GET /api/v1/subscriptions
pub async fn list_subscriptions(State(s): State<AppState>) -> ApiResult<impl IntoResponse> {
    let subs = sqlx::query_as::<_, BusinessSubscription>(
        "SELECT * FROM business_subscriptions ORDER BY created_at DESC ",
    )
    .fetch_all(&s.db)
    .await?;

    // Resolve the linked business + plan names in one round trip each, so the admin panel shows
    // human names instead of raw UUIDs (David's rule: no raw ids / table names to the operator).
    // Additive only — the subscription fields are unchanged; two read-only display fields are added.
    let biz_ids: Vec<Uuid> = subs
        .iter()
        .map(|x| x.business_id)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    let biz_names: HashMap<Uuid, String> = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT id, name FROM businesses WHERE id = ANY($1::uuid[])",
    )
    .bind(&biz_ids)
    .fetch_all(&s.db)
    .await?
    .into_iter()
    .collect();

    let tier_ids: Vec<Uuid> = subs
        .iter()
        .filter_map(|x| x.tier_id)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    let tier_names: HashMap<Uuid, String> = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT id, name FROM plan_tiers WHERE id = ANY($1::uuid[])",
    )
    .bind(&tier_ids)
    .fetch_all(&s.db)
    .await?
    .into_iter()
    .collect();

    let out: Vec<serde_json::Value> = subs
        .iter()
        .map(|sub| {
            let mut v = serde_json::to_value(sub).unwrap_or_else(|_| json!({}));
            if let serde_json::Value::Object(ref mut m) = v {
                m.insert(
                    "business_name".to_string(),
                    json!(biz_names.get(&sub.business_id)),
                );
                m.insert(
                    "plan_name".to_string(),
                    json!(sub.tier_id.and_then(|t| tier_names.get(&t))),
                );
            }
            v
        })
        .collect();

    Ok(Json(json!(out)))
}

/// POST /api/v1/subscriptions
pub async fn create_subscription(
    State(s): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let business_id = body
        .get("business_id")
        .and_then(|v| v.as_str())
        .and_then(|v| Uuid::parse_str(v).ok())
        .ok_or_else(|| AppError::Validation("business_id is required (UUID)".to_string()))?;

    let tier_id = body
        .get("tier_id")
        .and_then(|v| v.as_str())
        .and_then(|v| Uuid::parse_str(v).ok());

    let start_date_str = body
        .get("start_date")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Validation("start_date is required (YYYY-MM-DD)".to_string()))?;
    let start_date =
        chrono::NaiveDate::parse_from_str(start_date_str, "%Y-%m-%d").map_err(|_| {
            AppError::Validation("Invalid start_date format, use YYYY-MM-DD".to_string())
        })?;

    let end_date_str = body.get("end_date").and_then(|v| v.as_str());
    let end_date = end_date_str.and_then(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok());

    let sub = sqlx::query_as::<_, BusinessSubscription>(
        r#"INSERT INTO business_subscriptions (business_id, tier_id, status, billing_cycle, price_paid, currency, start_date, end_date, auto_renew, stripe_subscription_id, external_payment_ref)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        RETURNING id, business_id, tier_id, status, billing_cycle, price_paid, currency, start_date, end_date, auto_renew, stripe_subscription_id, external_payment_ref, created_at"#
    )
    .bind(business_id)
    .bind(tier_id)
    .bind(body.get("status").and_then(|v| v.as_str()))
    .bind(body.get("billing_cycle").and_then(|v| v.as_str()))
    .bind(body.get("price_paid").and_then(|v| v.as_f64()).map(|v| rust_decimal::Decimal::try_from(v).unwrap_or_default()))
    .bind(body.get("currency").and_then(|v| v.as_str()))
    .bind(start_date)
    .bind(end_date)
    .bind(body.get("auto_renew").and_then(|v| v.as_bool()))
    .bind(body.get("stripe_subscription_id").and_then(|v| v.as_str()))
    .bind(body.get("external_payment_ref").and_then(|v| v.as_str()))
    .fetch_one(&s.db)
    .await?;

    // Satellite cities: recompute this business's placements from its new subscription.
    let _ = crate::entitlements::sync_placements(&s.db, business_id).await;

    // CoreSwift (kanban t_11e521b5 + t_07dbd043): stamp the plan's approved family tag AND push a
    // purchase record (sku + interval + amount) for every PAID plan. Best-effort and idempotent —
    // CoreSwift down never blocks the subscription.
    let family_tag = paid_tier_tag(&s.db, sub.tier_id).await.unwrap_or_default();
    if plan_is_paid(&s.db, sub.tier_id).await {
        let sku = plan_sku(&s.db, sub.tier_id).await.unwrap_or_default();
        let interval = match sub.billing_cycle.as_deref() {
            Some("yearly") => crate::coreswift::purchase_interval::YEARLY,
            _ => crate::coreswift::purchase_interval::MONTHLY,
        };
        let amount = sub
            .price_paid
            .as_ref()
            .map(crate::coreswift::decimal_to_cents);
        crate::coreswift::spawn_monetization_push(
            s.service_db.clone(),
            business_id,
            family_tag,
            false,
            vec![],
            format!("md-sub-{}", sub.id),
            sku,
            interval.to_string(),
            amount,
        );
    }

    Ok((StatusCode::CREATED, Json(json!(sub))))
}

/// GET /api/v1/subscriptions/:id
pub async fn get_subscription(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let sub = sqlx::query_as::<_, BusinessSubscription>(
        "SELECT * FROM business_subscriptions WHERE id = \x241 ",
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Subscription not found".to_string()))?;

    Ok(Json(json!(sub)))
}

/// PUT /api/v1/subscriptions/:id
pub async fn update_subscription(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let existing = sqlx::query_as::<_, BusinessSubscription>(
        "SELECT * FROM business_subscriptions WHERE id = \x241 ",
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Subscription not found".to_string()))?;

    let business_id = body
        .get("business_id")
        .and_then(|v| v.as_str())
        .and_then(|v| Uuid::parse_str(v).ok())
        .unwrap_or(existing.business_id);

    let tier_id = if body.get("tier_id").is_some() {
        body.get("tier_id")
            .and_then(|v| v.as_str())
            .and_then(|v| Uuid::parse_str(v).ok())
    } else {
        existing.tier_id
    };

    let status = body
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or(existing.status.as_deref().unwrap_or("active"));
    let billing_cycle = body
        .get("billing_cycle")
        .and_then(|v| v.as_str())
        .unwrap_or(existing.billing_cycle.as_deref().unwrap_or("monthly"));

    let start_date = if let Some(s) = body.get("start_date").and_then(|v| v.as_str()) {
        chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
            .map_err(|_| AppError::Validation("Invalid start_date format".to_string()))?
    } else {
        existing
            .start_date
            .unwrap_or_else(|| chrono::Utc::now().date_naive())
    };

    let end_date = if body.get("end_date").is_some() {
        body.get("end_date")
            .and_then(|v| v.as_str())
            .and_then(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
    } else {
        existing.end_date
    };

    let price_paid = if body.get("price_paid").is_some() {
        body.get("price_paid")
            .and_then(|v| v.as_f64())
            .map(|v| rust_decimal::Decimal::try_from(v).unwrap_or_default())
    } else {
        existing.price_paid
    };

    let sub = sqlx::query_as::<_, BusinessSubscription>(
        r#"UPDATE business_subscriptions SET
            business_id = $1, tier_id = $2, status = $3, billing_cycle = $4,
            price_paid = $5, currency = $6, start_date = $7, end_date = $8,
            auto_renew = $9, stripe_subscription_id = $10,
            external_payment_ref = $11
        WHERE id = $12
        RETURNING id, business_id, tier_id, status, billing_cycle, price_paid, currency, start_date, end_date, auto_renew, stripe_subscription_id, external_payment_ref, created_at"#
    )
    .bind(business_id)
    .bind(tier_id)
    .bind(status)
    .bind(billing_cycle)
    .bind(price_paid)
    .bind(body.get("currency").and_then(|v| v.as_str()).or(existing.currency.as_deref()))
    .bind(start_date)
    .bind(end_date)
    .bind(body.get("auto_renew").and_then(|v| v.as_bool()).or(existing.auto_renew))
    .bind(body.get("stripe_subscription_id").and_then(|v| v.as_str()).or(existing.stripe_subscription_id.as_deref()))
    .bind(body.get("external_payment_ref").and_then(|v| v.as_str()).or(existing.external_payment_ref.as_deref()))
    .bind(id)
    .fetch_one(&s.db)
    .await?;

    // Satellite cities: a tier/status change recomputes placements (a lapse clears them).
    let _ = crate::entitlements::sync_placements(&s.db, business_id).await;

    Ok(Json(json!(sub)))
}

/// DELETE /api/v1/subscriptions/:id
pub async fn delete_subscription(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let business_id: Option<Uuid> =
        sqlx::query_scalar(r#"SELECT business_id FROM business_subscriptions WHERE id = $1"#)
            .bind(id)
            .fetch_optional(&s.db)
            .await?;

    let result = sqlx::query(r#"DELETE FROM business_subscriptions WHERE id = $1"#)
        .bind(id)
        .execute(&s.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Subscription not found".to_string()));
    }

    // Satellite cities: deleting the subscription lapses it — clear the placements.
    if let Some(business_id) = business_id {
        let _ = crate::entitlements::sync_placements(&s.db, business_id).await;
    }

    Ok(Json(json!({"message": "Subscription deleted"})))
}

/// GET /api/v1/businesses/:id/subscription
pub async fn business_subscription(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let sub = sqlx::query_as::<_, BusinessSubscription>(
        "SELECT * FROM business_subscriptions WHERE business_id = \x241 ORDER BY created_at DESC LIMIT 1 "
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("No subscription found for this business".to_string()))?;

    Ok(Json(json!(sub)))
}

// ── Ad Zones ────────────────────────────────────────────────────────────────

/// GET /api/v1/ad-zones
pub async fn list_ad_zones(State(s): State<AppState>) -> ApiResult<impl IntoResponse> {
    let zones = sqlx::query_as::<_, AdZone>("SELECT * FROM ad_zones ORDER BY created_at DESC ")
        .fetch_all(&s.db)
        .await?;

    Ok(Json(json!(zones)))
}

/// POST /api/v1/ad-zones
pub async fn create_ad_zone(
    State(s): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let name = body
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Validation("name is required".to_string()))?;
    let zone_key = body
        .get("zone_key")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Validation("zone_key is required".to_string()))?;

    let directory_id = body
        .get("directory_id")
        .and_then(|v| v.as_str())
        .and_then(|v| Uuid::parse_str(v).ok());

    let zone = sqlx::query_as::<_, AdZone>(
        r#"INSERT INTO ad_zones (name, zone_key, width, height, price_monthly, directory_id, status, current_advertiser_id, current_ad_url, current_ad_image, external_payment_ref)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        RETURNING id, name, zone_key, width, height, price_monthly, directory_id, status, current_advertiser_id, current_ad_url, current_ad_image, external_payment_ref, created_at"#
    )
    .bind(name)
    .bind(zone_key)
    .bind(body.get("width").and_then(|v| v.as_i64()).map(|v| v as i32))
    .bind(body.get("height").and_then(|v| v.as_i64()).map(|v| v as i32))
    .bind(body.get("price_monthly").and_then(|v| v.as_f64()).map(|v| rust_decimal::Decimal::try_from(v).unwrap_or_default()))
    .bind(directory_id)
    .bind(body.get("status").and_then(|v| v.as_str()))
    .bind(body.get("current_advertiser_id").and_then(|v| v.as_str()).and_then(|v| Uuid::parse_str(v).ok()))
    .bind(body.get("current_ad_url").and_then(|v| v.as_str()))
    .bind(body.get("current_ad_image").and_then(|v| v.as_str()))
    .bind(body.get("external_payment_ref").and_then(|v| v.as_str()))
    .fetch_one(&s.db)
    .await?;

    // CoreSwift (kanban t_11e521b5 + t_07dbd043): an ad zone sold to an advertiser stamps the
    // family tag AND records a purchase (sku `ad_zone`, monthly, at the zone's price).
    if let Some(advertiser_id) = zone.current_advertiser_id {
        crate::coreswift::spawn_monetization_push(
            s.service_db.clone(),
            advertiser_id,
            "ZaarHub - Ad Zone".to_string(),
            false,
            vec![],
            format!("md-adzone-{}", zone.id),
            ad_zone_sku(&s.db, zone.directory_id, &zone.zone_key).await,
            crate::coreswift::purchase_interval::MONTHLY.to_string(),
            zone.price_monthly
                .as_ref()
                .map(crate::coreswift::decimal_to_cents),
        );
    }

    Ok((StatusCode::CREATED, Json(json!(zone))))
}

/// GET /api/v1/ad-zones/:id
pub async fn get_ad_zone(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let zone = sqlx::query_as::<_, AdZone>("SELECT * FROM ad_zones WHERE id = \x241 ")
        .bind(id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Ad zone not found".to_string()))?;

    Ok(Json(json!(zone)))
}

/// PUT /api/v1/ad-zones/:id
pub async fn update_ad_zone(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let existing = sqlx::query_as::<_, AdZone>("SELECT * FROM ad_zones WHERE id = \x241 ")
        .bind(id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Ad zone not found".to_string()))?;

    let zone = sqlx::query_as::<_, AdZone>(
        r#"UPDATE ad_zones SET
            name = $1, zone_key = $2, width = $3, height = $4,
            price_monthly = $5, directory_id = $6, status = $7,
            current_advertiser_id = $8, current_ad_url = $9, current_ad_image = $10,
            external_payment_ref = $11
        WHERE id = $12
        RETURNING id, name, zone_key, width, height, price_monthly, directory_id, status, current_advertiser_id, current_ad_url, current_ad_image, external_payment_ref, created_at"#
    )
    .bind(body.get("name").and_then(|v| v.as_str()).unwrap_or(&existing.name))
    .bind(body.get("zone_key").and_then(|v| v.as_str()).unwrap_or(&existing.zone_key))
    .bind(body.get("width").and_then(|v| v.as_i64()).map(|v| v as i32).or(existing.width))
    .bind(body.get("height").and_then(|v| v.as_i64()).map(|v| v as i32).or(existing.height))
    .bind(body.get("price_monthly").and_then(|v| v.as_f64()).map(|v| rust_decimal::Decimal::try_from(v).unwrap_or_default()).or(existing.price_monthly))
    .bind(body.get("directory_id").and_then(|v| v.as_str()).and_then(|v| Uuid::parse_str(v).ok()).or(existing.directory_id))
    .bind(body.get("status").and_then(|v| v.as_str()).or(existing.status.as_deref()))
    .bind(body.get("current_advertiser_id").and_then(|v| v.as_str()).and_then(|v| Uuid::parse_str(v).ok()).or(existing.current_advertiser_id))
    .bind(body.get("current_ad_url").and_then(|v| v.as_str()).or(existing.current_ad_url.as_deref()))
    .bind(body.get("current_ad_image").and_then(|v| v.as_str()).or(existing.current_ad_image.as_deref()))
    .bind(body.get("external_payment_ref").and_then(|v| v.as_str()).or(existing.external_payment_ref.as_deref()))
    .bind(id)
    .fetch_one(&s.db)
    .await?;

    // CoreSwift (kanban t_11e521b5 + t_07dbd043): a NEW advertiser on the zone stamps the family
    // tag AND records a purchase (an edit that keeps the same advertiser does not re-push).
    if let Some(advertiser_id) = zone.current_advertiser_id {
        if zone.current_advertiser_id != existing.current_advertiser_id {
            crate::coreswift::spawn_monetization_push(
                s.service_db.clone(),
                advertiser_id,
                "ZaarHub - Ad Zone".to_string(),
                false,
                vec![],
                format!("md-adzone-{}", zone.id),
                ad_zone_sku(&s.db, zone.directory_id, &zone.zone_key).await,
                crate::coreswift::purchase_interval::MONTHLY.to_string(),
                zone.price_monthly
                    .as_ref()
                    .map(crate::coreswift::decimal_to_cents),
            );
        }
    }

    Ok(Json(json!(zone)))
}

/// DELETE /api/v1/ad-zones/:id
pub async fn delete_ad_zone(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let result = sqlx::query("DELETE FROM ad_zones WHERE id = \x241")
        .bind(id)
        .execute(&s.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Ad zone not found".to_string()));
    }

    Ok(Json(json!({"message": "Ad zone deleted"})))
}

/// GET /api/v1/directories/:slug/ad-zones
pub async fn directory_ad_zones(
    State(s): State<AppState>,
    Path(slug): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let dir = sqlx::query_as::<_, (Uuid,)>("SELECT id FROM directories WHERE slug = \x241 ")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Directory not found".to_string()))?;

    let zones = sqlx::query_as::<_, AdZone>(
        "SELECT * FROM ad_zones WHERE directory_id = \x241 ORDER BY created_at DESC ",
    )
    .bind(dir.0)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(json!(zones)))
}

// ── Directory Tiers ─────────────────────────────────────────────────────────

pub async fn list_directory_tiers(State(s): State<AppState>) -> ApiResult<impl IntoResponse> {
    let tiers = sqlx::query_as::<_, DirectoryTier>(
        "SELECT * FROM directory_tiers ORDER BY created_at DESC",
    )
    .fetch_all(&s.db)
    .await?;
    Ok(Json(json!(tiers)))
}

pub async fn create_directory_tier(
    State(s): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let directory_id = body
        .get("directory_id")
        .and_then(|v| v.as_str())
        .and_then(|v| Uuid::parse_str(v).ok())
        .ok_or_else(|| AppError::Validation("directory_id is required (UUID)".into()))?;

    let tier_slug = body
        .get("tier_slug")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Validation("tier_slug is required".into()))?;
    let tier_name = body
        .get("tier_name")
        .and_then(|v| v.as_str())
        .unwrap_or("Free");

    let expires_at = body
        .get("expires_at")
        .and_then(|v| v.as_str())
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&chrono::Utc));

    let dt = sqlx::query_as::<_, DirectoryTier>(
        r#"
INSERT INTO directory_tiers (directory_id, tier_slug, tier_name, is_active, expires_at, stripe_subscription_id, stripe_customer_id, metadata, plan_tier_id, external_plan_id, external_checkout_url)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
ON CONFLICT (directory_id) DO UPDATE SET
    tier_slug = EXCLUDED.tier_slug,
    tier_name = EXCLUDED.tier_name,
    is_active = EXCLUDED.is_active,
    expires_at = EXCLUDED.expires_at,
    stripe_subscription_id = EXCLUDED.stripe_subscription_id,
    stripe_customer_id = EXCLUDED.stripe_customer_id,
    metadata = EXCLUDED.metadata,
    plan_tier_id = EXCLUDED.plan_tier_id,
    external_plan_id = EXCLUDED.external_plan_id,
    external_checkout_url = EXCLUDED.external_checkout_url,
    updated_at = NOW()
RETURNING id, directory_id, tier_slug, tier_name, is_active, started_at, expires_at,
    stripe_subscription_id, stripe_customer_id, metadata, plan_tier_id, external_plan_id, external_checkout_url, created_at, updated_at
"#
    )
    .bind(directory_id)
    .bind(tier_slug)
    .bind(tier_name)
    .bind(body.get("is_active").and_then(|v| v.as_bool()).unwrap_or(true))
    .bind(expires_at)
    .bind(body.get("stripe_subscription_id").and_then(|v| v.as_str()))
    .bind(body.get("stripe_customer_id").and_then(|v| v.as_str()))
    .bind(body.get("metadata").cloned().unwrap_or(serde_json::Value::Object(serde_json::Map::new())))
    .bind(body.get("plan_tier_id").and_then(|v| v.as_str()).and_then(|v| Uuid::parse_str(v).ok()))
    .bind(body.get("external_plan_id").and_then(|v| v.as_str()))
    .bind(body.get("external_checkout_url").and_then(|v| v.as_str()))
    .fetch_one(&s.db)
    .await?;

    Ok((StatusCode::CREATED, Json(json!(dt))))
}

pub async fn get_directory_tier(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let dt = sqlx::query_as::<_, DirectoryTier>("SELECT * FROM directory_tiers WHERE id = $1")
        .bind(id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Directory tier not found".into()))?;
    Ok(Json(json!(dt)))
}

pub async fn update_directory_tier(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let existing =
        sqlx::query_as::<_, DirectoryTier>("SELECT * FROM directory_tiers WHERE id = $1")
            .bind(id)
            .fetch_optional(&s.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Directory tier not found".into()))?;

    let expires_at = body
        .get("expires_at")
        .and_then(|v| v.as_str())
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .or(existing.expires_at);

    let dt = sqlx::query_as::<_, DirectoryTier>(
        r#"
UPDATE directory_tiers SET
    tier_slug = $1, tier_name = $2, is_active = $3,
    expires_at = $4, stripe_subscription_id = $5,
    stripe_customer_id = $6, metadata = $7,
    plan_tier_id = $8, external_plan_id = $9, external_checkout_url = $10,
    updated_at = NOW()
WHERE id = $11
RETURNING id, directory_id, tier_slug, tier_name, is_active, started_at, expires_at,
    stripe_subscription_id, stripe_customer_id, metadata, plan_tier_id, external_plan_id, external_checkout_url, created_at, updated_at
"#
    )
    .bind(body.get("tier_slug").and_then(|v| v.as_str()).unwrap_or(&existing.tier_slug))
    .bind(body.get("tier_name").and_then(|v| v.as_str()).unwrap_or(&existing.tier_name))
    .bind(body.get("is_active").and_then(|v| v.as_bool()).unwrap_or(existing.is_active.unwrap_or(true)))
    .bind(expires_at)
    .bind(body.get("stripe_subscription_id").and_then(|v| v.as_str()).or(existing.stripe_subscription_id.as_deref()))
    .bind(body.get("stripe_customer_id").and_then(|v| v.as_str()).or(existing.stripe_customer_id.as_deref()))
    .bind(body.get("metadata").cloned().or(existing.metadata))
    .bind(body.get("plan_tier_id").and_then(|v| v.as_str()).and_then(|v| Uuid::parse_str(v).ok()).or(existing.plan_tier_id))
    .bind(body.get("external_plan_id").and_then(|v| v.as_str()).or(existing.external_plan_id.as_deref()))
    .bind(body.get("external_checkout_url").and_then(|v| v.as_str()).or(existing.external_checkout_url.as_deref()))
    .bind(id)
    .fetch_one(&s.db)
    .await?;

    Ok(Json(json!(dt)))
}

pub async fn delete_directory_tier(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let result = sqlx::query("DELETE FROM directory_tiers WHERE id = $1")
        .bind(id)
        .execute(&s.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Directory tier not found".into()));
    }

    Ok(Json(json!({"message": "Directory tier deleted"})))
}

pub async fn directory_tier_by_slug(
    State(s): State<AppState>,
    Path(slug): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let dir = sqlx::query_as::<_, (Uuid,)>("SELECT id FROM directories WHERE slug = $1")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Directory not found".into()))?;

    let dt =
        sqlx::query_as::<_, DirectoryTier>("SELECT * FROM directory_tiers WHERE directory_id = $1")
            .bind(dir.0)
            .fetch_optional(&s.db)
            .await?;

    Ok(Json(json!(dt)))
}

// ── Sponsored Listings ──────────────────────────────────────────────────────

pub async fn list_sponsored_listings(State(s): State<AppState>) -> ApiResult<impl IntoResponse> {
    let listings = sqlx::query_as::<_, SponsoredListing>(
        "SELECT * FROM sponsored_listings ORDER BY slot_position ASC, created_at DESC",
    )
    .fetch_all(&s.db)
    .await?;
    Ok(Json(json!(listings)))
}

pub async fn create_sponsored_listing(
    State(s): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let directory_id = body
        .get("directory_id")
        .and_then(|v| v.as_str())
        .and_then(|v| Uuid::parse_str(v).ok())
        .ok_or_else(|| AppError::Validation("directory_id is required (UUID)".into()))?;
    let business_id = body
        .get("business_id")
        .and_then(|v| v.as_str())
        .and_then(|v| Uuid::parse_str(v).ok())
        .ok_or_else(|| AppError::Validation("business_id is required (UUID)".into()))?;

    let start_date_str = body
        .get("start_date")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Validation("start_date is required (YYYY-MM-DD)".into()))?;
    let start_date = chrono::NaiveDate::parse_from_str(start_date_str, "%Y-%m-%d")
        .map_err(|_| AppError::Validation("Invalid start_date".into()))?;

    let end_date_str = body
        .get("end_date")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Validation("end_date is required (YYYY-MM-DD)".into()))?;
    let end_date = chrono::NaiveDate::parse_from_str(end_date_str, "%Y-%m-%d")
        .map_err(|_| AppError::Validation("Invalid end_date".into()))?;

    let listing = sqlx::query_as::<_, SponsoredListing>(
        r#"
INSERT INTO sponsored_listings (directory_id, business_id, slot_position, start_date, end_date, is_active, price_paid, currency, stripe_payment_intent_id, external_payment_ref, featured, badge_text, metadata)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
RETURNING id, directory_id, business_id, slot_position, start_date, end_date, is_active, price_paid, currency, stripe_payment_intent_id, external_payment_ref, featured, badge_text, metadata, created_at, updated_at
"#
    )
    .bind(directory_id)
    .bind(business_id)
    .bind(body.get("slot_position").and_then(|v| v.as_i64()).map(|v| v as i32).unwrap_or(1))
    .bind(start_date)
    .bind(end_date)
    .bind(body.get("is_active").and_then(|v| v.as_bool()).unwrap_or(true))
    .bind(body.get("price_paid").and_then(|v| v.as_f64()).map(|v| rust_decimal::Decimal::try_from(v).unwrap_or_default()))
    .bind(body.get("currency").and_then(|v| v.as_str()))
    .bind(body.get("stripe_payment_intent_id").and_then(|v| v.as_str()))
    .bind(body.get("external_payment_ref").and_then(|v| v.as_str()))
    .bind(body.get("featured").and_then(|v| v.as_bool()).unwrap_or(false))
    .bind(body.get("badge_text").and_then(|v| v.as_str()))
    .bind(body.get("metadata").cloned().unwrap_or(serde_json::Value::Object(serde_json::Map::new())))
    .fetch_one(&s.db)
    .await?;

    // kanban t_63ffc2de: a new sponsored listing is the "they upgraded to sponsor" event. Push the
    // business to the directory's CoreSwift Sponsors list (list 3 of 3) fire-and-forget, and stamp
    // crm_pushed_at only when the push succeeded. The enquiry must not wait on the CRM.
    if listing.is_active.unwrap_or(true) {
        spawn_sponsor_push(s.service_db.clone(), listing.id, listing.business_id);
    }

    Ok((StatusCode::CREATED, Json(json!(listing))))
}

/// Fire-and-forget Sponsors-list push for a sponsored listing. On success stamps
/// `sponsored_listings.crm_pushed_at`, so the membership loop is auditable per listing.
pub(crate) fn spawn_sponsor_push(db: sqlx::PgPool, listing_id: Uuid, business_id: Uuid) {
    tokio::spawn(async move {
        // The buyer's paid amount for the sponsorship (kanban t_07dbd043).
        let amount_cents = sqlx::query_scalar::<_, Option<rust_decimal::Decimal>>(
            "SELECT price_paid FROM sponsored_listings WHERE id = $1",
        )
        .bind(listing_id)
        .fetch_optional(&db)
        .await
        .ok()
        .flatten()
        .flatten()
        .map(|p| crate::coreswift::decimal_to_cents(&p));
        match crate::coreswift::push_sponsor_business(
            &db,
            business_id,
            amount_cents,
            &format!("md-sponsored-{listing_id}"),
        )
        .await
        {
            Ok(()) => {
                let _ = sqlx::query(
                    "UPDATE sponsored_listings SET crm_pushed_at = NOW() WHERE id = $1",
                )
                .bind(listing_id)
                .execute(&db)
                .await;
                tracing::info!("[monetization] sponsor push ok for listing {listing_id}");
            }
            Err(e) => {
                tracing::warn!(
                    "[monetization] CoreSwift sponsor push failed for listing {listing_id} (business {business_id}): {e}"
                );
            }
        }
    });
}

pub async fn get_sponsored_listing(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let listing =
        sqlx::query_as::<_, SponsoredListing>("SELECT * FROM sponsored_listings WHERE id = $1")
            .bind(id)
            .fetch_optional(&s.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Sponsored listing not found".into()))?;
    Ok(Json(json!(listing)))
}

pub async fn update_sponsored_listing(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let existing =
        sqlx::query_as::<_, SponsoredListing>("SELECT * FROM sponsored_listings WHERE id = $1")
            .bind(id)
            .fetch_optional(&s.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Sponsored listing not found".into()))?;

    let start_date = if let Some(s) = body.get("start_date").and_then(|v| v.as_str()) {
        chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
    } else {
        existing.start_date
    };

    let end_date = if let Some(s) = body.get("end_date").and_then(|v| v.as_str()) {
        chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
    } else {
        existing.end_date
    };

    let listing = sqlx::query_as::<_, SponsoredListing>(
        r#"
UPDATE sponsored_listings SET
    slot_position = $1, start_date = $2, end_date = $3,
    is_active = $4, price_paid = $5, currency = $6,
    stripe_payment_intent_id = $7, external_payment_ref = $8, featured = $9, badge_text = $10,
    metadata = $11, updated_at = NOW()
WHERE id = $12
RETURNING id, directory_id, business_id, slot_position, start_date, end_date, is_active, price_paid, currency, stripe_payment_intent_id, external_payment_ref, featured, badge_text, metadata, created_at, updated_at
"#
    )
    .bind(body.get("slot_position").and_then(|v| v.as_i64()).map(|v| v as i32).or(existing.slot_position))
    .bind(start_date)
    .bind(end_date)
    .bind(body.get("is_active").and_then(|v| v.as_bool()).or(existing.is_active))
    .bind(body.get("price_paid").and_then(|v| v.as_f64()).map(|v| rust_decimal::Decimal::try_from(v).unwrap_or_default()).or(existing.price_paid))
    .bind(body.get("currency").and_then(|v| v.as_str()).or(existing.currency.as_deref()))
    .bind(body.get("stripe_payment_intent_id").and_then(|v| v.as_str()).or(existing.stripe_payment_intent_id.as_deref()))
    .bind(body.get("external_payment_ref").and_then(|v| v.as_str()).or(existing.external_payment_ref.as_deref()))
    .bind(body.get("featured").and_then(|v| v.as_bool()).or(existing.featured))
    .bind(body.get("badge_text").and_then(|v| v.as_str()).or(existing.badge_text.as_deref()))
    .bind(body.get("metadata").cloned().or(existing.metadata))
    .bind(id)
    .fetch_one(&s.db)
    .await?;

    // kanban t_63ffc2de: (re)activating a sponsorship is the same "upgraded to sponsor" event as
    // creating one — an expired or paused sponsorship turned back on must land in the Sponsors list.
    if listing.is_active.unwrap_or(false) && existing.is_active != Some(true) {
        spawn_sponsor_push(s.service_db.clone(), listing.id, listing.business_id);
    }

    Ok(Json(json!(listing)))
}

pub async fn delete_sponsored_listing(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let result = sqlx::query("DELETE FROM sponsored_listings WHERE id = $1")
        .bind(id)
        .execute(&s.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Sponsored listing not found".into()));
    }

    Ok(Json(json!({"message": "Sponsored listing deleted"})))
}

pub async fn directory_sponsored_listings(
    State(s): State<AppState>,
    Path(slug): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let dir = sqlx::query_as::<_, (Uuid,)>("SELECT id FROM directories WHERE slug = $1")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Directory not found".into()))?;

    let listings = sqlx::query_as::<_, SponsoredListing>(
        "SELECT * FROM sponsored_listings WHERE directory_id = $1 AND is_active = true AND start_date <= CURRENT_DATE AND end_date >= CURRENT_DATE ORDER BY slot_position ASC"
    )
    .bind(dir.0)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(json!(listings)))
}

// ── Sponsored-listing expiry sweep ─────────────────────────────────────────────
// Every hour: (1) deactivate sponsorships whose end_date has passed, and (2) re-derive
// `business_listings.is_featured` from the ONLY real source — an active, in-date Featured
// sponsorship. The city import had bulk-set `is_featured` true on ~85% of cards, so a
// listing is "Featured" only while it actually holds the badge (kanban t_38d6c83f).
// Mirrors migration 245_sponsored_listing_expiry.sql, which does the same two statements
// once at boot; this keeps them true on a running box without a rebuild.

const EXPIRY_SWEEP_INTERVAL_SECS: u64 = 3600;

pub fn start_sponsored_listing_expiry_sweep(db: PgPool) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(EXPIRY_SWEEP_INTERVAL_SECS));
        loop {
            interval.tick().await;
            match sweep_expired_sponsored_listings(&db).await {
                Ok((deactivated, featured_flipped)) => {
                    if deactivated > 0 || featured_flipped > 0 {
                        tracing::info!(
                            "[sponsored-listings] sweep deactivated={deactivated} featured_flipped={featured_flipped}"
                        );
                    }
                }
                Err(e) => tracing::error!("[sponsored-listings] expiry sweep failed: {e}"),
            }
        }
    });
}

/// Deactivate expired sponsorships and re-derive the featured flag. Returns
/// (sponsorships deactivated, business_listings rows whose is_featured changed).
pub async fn sweep_expired_sponsored_listings(db: &PgPool) -> Result<(u64, u64), sqlx::Error> {
    let expired: Vec<(Uuid, Uuid, Uuid)> = sqlx::query_as(
        "UPDATE sponsored_listings SET is_active = false, updated_at = NOW() \
          WHERE is_active = true AND end_date < CURRENT_DATE \
          RETURNING id, business_id, directory_id",
    )
    .fetch_all(db)
    .await?;
    let deactivated = expired.len() as u64;

    // For every sponsorship this sweep actually deactivated, push the lapsed-sponsor tag flip to
    // CoreSwift (add "<XX> - Inactive", remove "<XX> - Sponsor") so the win-back campaign enrols
    // the lapsed sponsor. Best-effort: a failed push warns but never fails the sweep, and the
    // is_active / is_featured updates below are unaffected.
    for (sponsorship_id, business_id, directory_id) in &expired {
        if let Err(e) = crate::coreswift::push_lapsed_sponsor(db, *business_id, *directory_id).await
        {
            tracing::warn!(
                "[sponsored-listings] lapse tag push failed for sponsorship {sponsorship_id} (business {business_id}): {e}"
            );
        }
    }

    let flipped = sqlx::query(
        "UPDATE business_listings bl \
            SET is_featured = EXISTS ( \
                  SELECT 1 FROM sponsored_listings sl \
                   WHERE sl.business_id = bl.business_id \
                     AND sl.featured = true \
                     AND sl.is_active = true \
                     AND sl.start_date <= CURRENT_DATE \
                     AND sl.end_date >= CURRENT_DATE \
                ) \
          WHERE bl.is_featured IS DISTINCT FROM ( \
                  EXISTS ( \
                    SELECT 1 FROM sponsored_listings sl2 \
                     WHERE sl2.business_id = bl.business_id \
                       AND sl2.featured = true \
                       AND sl2.is_active = true \
                       AND sl2.start_date <= CURRENT_DATE \
                       AND sl2.end_date >= CURRENT_DATE \
                  ) \
                )",
    )
    .execute(db)
    .await?
    .rows_affected();

    Ok((deactivated, flipped))
}

// ?????? Monetization Dashboard ??????????????????????????????????????????????????????????????????????????????????????????????????????????????????????????????????????????????????????

/// GET /api/v1/monetization
pub async fn monetization_dashboard(State(s): State<AppState>) -> ApiResult<impl IntoResponse> {
    use rust_decimal::Decimal;

    let tier_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM plan_tiers")
        .fetch_one(&s.db)
        .await?;

    let subscription_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM business_subscriptions")
        .fetch_one(&s.db)
        .await?;

    let active_subscriptions: (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM business_subscriptions WHERE status = 'active'")
            .fetch_one(&s.db)
            .await?;

    let ad_zone_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM ad_zones")
        .fetch_one(&s.db)
        .await?;

    let directory_tier_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM directory_tiers")
        .fetch_one(&s.db)
        .await?;

    let sponsored_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM sponsored_listings")
        .fetch_one(&s.db)
        .await?;

    let active_sponsored: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM sponsored_listings WHERE is_active = true AND end_date >= CURRENT_DATE"
    )
    .fetch_one(&s.db)
    .await?;

    let total_revenue_row: Option<(Option<Decimal>,)> = sqlx::query_as(
        "SELECT COALESCE(SUM(price_paid), 0) FROM business_subscriptions WHERE price_paid IS NOT NULL"
    )
    .fetch_optional(&s.db)
    .await?;
    let total_subscription_revenue = total_revenue_row.and_then(|r| r.0);

    let sponsored_revenue_row: Option<(Option<Decimal>,)> = sqlx::query_as(
        "SELECT COALESCE(SUM(price_paid), 0) FROM sponsored_listings WHERE price_paid IS NOT NULL",
    )
    .fetch_optional(&s.db)
    .await?;
    let total_sponsored_revenue = sponsored_revenue_row.and_then(|r| r.0);

    Ok(Json(json!({
        "plan_tiers": tier_count.0,
        "subscriptions": {
            "total": subscription_count.0,
            "active": active_subscriptions.0,
        },
        "ad_zones": ad_zone_count.0,
        "directory_tiers": directory_tier_count.0,
        "sponsored_listings": {
            "total": sponsored_count.0,
            "active": active_sponsored.0,
        },
        "revenue": {
            "subscriptions": total_subscription_revenue,
            "sponsored": total_sponsored_revenue,
        },
        "status": "ok"
    })))
}

/// GET /api/v1/subscriptions/plans — list available plan tiers with feature access
pub async fn list_plans(State(s): State<AppState>) -> ApiResult<impl IntoResponse> {
    // The public plan list is what a business with no subscription sees, so it must carry the
    // operator's own payment-page link (plan_sales_page_url). Without it the screen could only
    // say "contact admin", even when the operator had pasted an NMI/EPD hosted payment page.
    let plans = sqlx::query_as::<_, (Uuid, String, rust_decimal::Decimal, rust_decimal::Decimal, Option<String>, Option<serde_json::Value>, Option<i32>, Option<i32>, String, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>)>(
        "SELECT id, name, price_monthly, price_yearly, description, feature_access, max_listings, monthly_point_allowance, slug, plan_sales_page_url, payment_provider, checkout_embed_monthly, checkout_embed_yearly, coreswift_tag FROM plan_tiers ORDER BY price_monthly ASC "
    )
    .fetch_all(&s.db)
    .await?;

    let result: Vec<serde_json::Value> = plans
        .into_iter()
        .map(|p| {
            json!({
                "id": p.0, "name": p.1, "price_monthly": p.2, "price_yearly": p.3,
                "description": p.4, "features": p.5, "max_listings": p.6,
                "monthly_point_allowance": p.7, "slug": p.8,
                "plan_sales_page_url": p.9, "payment_provider": p.10,
                "checkout_embed_monthly": p.11, "checkout_embed_yearly": p.12,
                "coreswift_tag": p.13
            })
        })
        .collect();

    Ok(Json(json!({ "plans": result })))
}

/// POST /api/v1/subscriptions/upgrade — upgrade a business subscription (self-serve)
#[derive(Debug, Deserialize)]
pub struct UpgradeRequest {
    pub business_id: Uuid,
    pub plan_id: Uuid,
    pub billing_cycle: Option<String>,
}

pub async fn upgrade_subscription(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<UpgradeRequest>,
) -> ApiResult<impl IntoResponse> {
    // A business changes only its OWN plan. Without this check any signed-in account could
    // move another business onto (or off) a paid tier (kanban t_14927725 — the business
    // portal now exposes the real upgrade control).
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &s.config.jwt_secret)?;
    crate::handlers::tenant_scope::assert_business_admin_or_claimant(
        &s.db,
        &claims,
        req.business_id,
    )
    .await?;

    let plan = sqlx::query_as::<
        _,
        (
            String,
            rust_decimal::Decimal,
            rust_decimal::Decimal,
            Option<serde_json::Value>,
        ),
    >(
        "SELECT name, price_monthly, price_yearly, feature_access FROM plan_tiers WHERE id = $1",
    )
    .bind(req.plan_id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Plan not found".into()))?;

    let price: f64 = if req.billing_cycle.as_deref() == Some("yearly") {
        plan.2.try_into().unwrap_or(0.0)
    } else {
        plan.1.try_into().unwrap_or(0.0)
    };

    // SERVER-SIDE GATE (B113). A paid plan may only be activated by a completed checkout —
    // calling this endpoint directly used to flip any business onto any paid tier for free,
    // i.e. a fake purchase (the business portal did exactly that). A platform operator is
    // still allowed to assign or comp a plan by hand; a business owner/claimant is not, and
    // is told HONESTLY what is missing instead of the plan silently coming on.
    if price > 0.0 && !crate::handlers::tenant_scope::is_platform_operator(&claims) {
        let configured: Option<(String,)> = sqlx::query_as(
            "SELECT provider_type FROM payment_providers \
             WHERE is_active = true AND api_key_encrypted IS NOT NULL AND api_key_encrypted <> '' \
             ORDER BY provider_type LIMIT 1",
        )
        .fetch_optional(&s.db)
        .await?;

        return Err(match configured {
            None => AppError::BadRequest(
                "Payments are not configured for this directory yet, so a paid plan cannot be \
                 purchased. Ask the directory operator to connect a payment provider in the \
                 admin panel first."
                    .into(),
            ),
            Some(_) => AppError::BadRequest(
                "Paid plans must be purchased through checkout. Choose the plan in Plan & Billing \
                 and complete the payment — the plan activates once payment is confirmed."
                    .into(),
            ),
        });
    }

    // Capture the tier the business is LEAVING, so the CoreSwift push can move the tag.
    let old_tier_id: Option<Uuid> = sqlx::query_scalar::<_, Option<Uuid>>(
        "SELECT tier_id FROM business_subscriptions WHERE business_id = $1",
    )
    .bind(req.business_id)
    .fetch_optional(&s.db)
    .await?
    .flatten();

    // business_subscriptions carries tier_id (FK -> plan_tiers.id), price_paid and
    // billing_cycle — there is no plan_name / price / updated_at column, and no unique index
    // on business_id, so the previous INSERT ... ON CONFLICT (business_id) could never work:
    // every upgrade 500'd. Set the tier on the row the business already has, else create one.
    let cycle = req.billing_cycle.as_deref().unwrap_or("monthly");
    let updated = sqlx::query(
        "UPDATE business_subscriptions SET tier_id = $1, price_paid = $2, billing_cycle = $3, \
         status = 'active', start_date = COALESCE(start_date, CURRENT_DATE) WHERE business_id = $4",
    )
    .bind(req.plan_id)
    .bind(price)
    .bind(cycle)
    .bind(req.business_id)
    .execute(&s.db)
    .await?;

    if updated.rows_affected() == 0 {
        sqlx::query(
            "INSERT INTO business_subscriptions \
             (id, business_id, tier_id, price_paid, currency, billing_cycle, status, start_date, auto_renew) \
             VALUES ($1, $2, $3, $4, 'USD', $5, 'active', CURRENT_DATE, true)",
        )
        .bind(Uuid::new_v4())
        .bind(req.business_id)
        .bind(req.plan_id)
        .bind(price)
        .bind(cycle)
        .execute(&s.db)
        .await?;
    }

    // Satellite cities: a plan change recomputes placements (Featured -> region, Premium -> all).
    let _ = crate::entitlements::sync_placements(&s.db, req.business_id).await;

    // CoreSwift (kanban t_11e521b5 + t_07dbd043): move the plan family tag (remove the old, stamp
    // the new) and record the plan change. Best-effort, idempotent. No amount is sent here —
    // payment happens through checkout, never this endpoint, so we do not invent a paid figure.
    let old_tag = paid_tier_tag(&s.db, old_tier_id).await;
    let new_tag = paid_tier_tag(&s.db, Some(req.plan_id)).await;
    if old_tag.is_some() || new_tag.is_some() {
        let remove: Vec<String> = old_tag.into_iter().collect();
        let sku = if price > 0.0 {
            plan_sku(&s.db, Some(req.plan_id)).await.unwrap_or_default()
        } else {
            String::new()
        };
        let interval = if cycle == "yearly" {
            crate::coreswift::purchase_interval::YEARLY
        } else {
            crate::coreswift::purchase_interval::MONTHLY
        };
        crate::coreswift::spawn_monetization_push(
            s.service_db.clone(),
            req.business_id,
            new_tag.unwrap_or_default(),
            false,
            remove,
            format!("md-upgrade-{}", req.business_id),
            sku,
            interval.to_string(),
            None,
        );
    }

    Ok(Json(
        json!({"status": "upgraded", "plan": plan.0, "price": price.to_string(), "features": plan.3}),
    ))
}

/// POST /api/v1/subscriptions/downgrade — downgrade or cancel
#[derive(Debug, Deserialize)]
pub struct DowngradeRequest {
    pub business_id: Uuid,
    pub plan_id: Option<Uuid>,
}

pub async fn downgrade_subscription(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<DowngradeRequest>,
) -> ApiResult<impl IntoResponse> {
    // Same rule as the upgrade: you may only change your own business's plan.
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &s.config.jwt_secret)?;
    crate::handlers::tenant_scope::assert_business_admin_or_claimant(
        &s.db,
        &claims,
        req.business_id,
    )
    .await?;

    // Capture the tier the business is LEAVING, so the CoreSwift push can move the tag.
    let old_tier_id: Option<Uuid> = sqlx::query_scalar::<_, Option<Uuid>>(
        "SELECT tier_id FROM business_subscriptions WHERE business_id = $1",
    )
    .bind(req.business_id)
    .fetch_optional(&s.db)
    .await?
    .flatten();

    if let Some(plan_id) = req.plan_id {
        // plan_tiers.price_monthly is numeric(10,2) and sqlx has no f64 decode for NUMERIC, so
        // this tuple failed every downgrade with a decode error (t_4f883b9a). Decimal is right.
        let plan = sqlx::query_as::<_, (String, rust_decimal::Decimal)>(
            "SELECT name, price_monthly FROM plan_tiers WHERE id = $1",
        )
        .bind(plan_id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Plan not found".into()))?;

        // business_subscriptions carries tier_id (FK -> plan_tiers.id) and price_paid; the
        // plan_name/price/updated_at columns this statement used to name do not exist (t_a42eb313),
        // so every downgrade failed before the price_monthly read above could return.
        sqlx::query(
            "UPDATE business_subscriptions SET tier_id = $1, price_paid = $2, status = 'active' WHERE business_id = $3"
        )
        .bind(plan_id)
        .bind(plan.1)
        .bind(req.business_id)
        .execute(&s.db)
        .await?;

        // Satellite cities: a downgrade recomputes placements.
        let _ = crate::entitlements::sync_placements(&s.db, req.business_id).await;

        // CoreSwift (kanban t_11e521b5 + t_07dbd043): move the plan family tag on downgrade.
        // No purchase is recorded — a downgrade is not a sale (no money moves).
        let old_tag = paid_tier_tag(&s.db, old_tier_id).await;
        let new_tag = paid_tier_tag(&s.db, Some(plan_id)).await;
        if old_tag.is_some() || new_tag.is_some() {
            let remove: Vec<String> = old_tag.into_iter().collect();
            crate::coreswift::spawn_monetization_push(
                s.service_db.clone(),
                req.business_id,
                new_tag.unwrap_or_default(),
                false,
                remove,
                format!("md-downgrade-{}", req.business_id),
                String::new(),
                crate::coreswift::purchase_interval::ONE_OFF.to_string(),
                None,
            );
        }

        Ok(Json(json!({"status": "downgraded", "plan": plan.0})))
    } else {
        sqlx::query(
            "UPDATE business_subscriptions SET status = 'cancelled' WHERE business_id = $1",
        )
        .bind(req.business_id)
        .execute(&s.db)
        .await?;

        // Satellite cities: cancelling lapses the subscription — clear the placements.
        let _ = crate::entitlements::sync_placements(&s.db, req.business_id).await;

        // CoreSwift (kanban t_11e521b5 + t_07dbd043): a cancellation drops the paid family tag.
        // No purchase is recorded — a cancellation is not a sale.
        if let Some(old_tag) = paid_tier_tag(&s.db, old_tier_id).await {
            crate::coreswift::spawn_monetization_push(
                s.service_db.clone(),
                req.business_id,
                String::new(),
                false,
                vec![old_tag],
                format!("md-cancel-{}", req.business_id),
                String::new(),
                crate::coreswift::purchase_interval::ONE_OFF.to_string(),
                None,
            );
        }

        Ok(Json(json!({"status": "cancelled"})))
    }
}

/// GET /api/v1/subscriptions/features — check feature access for a business
pub async fn check_feature_access(
    State(s): State<AppState>,
    Query(qs): Query<FeatureCheckQuery>,
) -> ApiResult<impl IntoResponse> {
    let features = sqlx::query_as::<_, (Option<String>, Option<serde_json::Value>, Option<i32>)>(
        r#"SELECT pt.name, pt.feature_access, pt.max_listings
           FROM business_subscriptions bs
           LEFT JOIN plan_tiers pt ON pt.id = bs.tier_id
           WHERE bs.business_id = $1 AND bs.status = 'active'"#,
    )
    .bind(qs.business_id)
    .fetch_optional(&s.db)
    .await?;

    match features {
        Some((plan_name, feature_access, max_cats)) => Ok(Json(json!({
            "plan": plan_name,
            "features": feature_access.unwrap_or(serde_json::json!({})),
            "max_listings": max_cats.unwrap_or(1)
        }))),
        None => Ok(Json(json!({
            "plan": "Listed",
            "features": {
                "deals": false, "community_posts": false, "blogging": false,
                "b2b_access": false, "multi_category": false, "custom_branding": false
            },
            "max_listings": 1
        }))),
    }
}

#[derive(Debug, Deserialize)]
pub struct FeatureCheckQuery {
    pub business_id: Uuid,
}

// ── Sponsors ─────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Sponsor {
    pub id: Uuid,
    pub directory_id: Uuid,
    pub business_id: Uuid,
    pub status: String,
    pub commission_rate: Option<rust_decimal::Decimal>,
    pub notes: Option<String>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSponsorRequest {
    pub business_id: Uuid,
    pub status: Option<String>,
    pub commission_rate: Option<rust_decimal::Decimal>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSponsorRequest {
    pub status: Option<String>,
    pub commission_rate: Option<rust_decimal::Decimal>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct SponsorWithBusiness {
    pub id: Uuid,
    pub directory_id: Uuid,
    pub business_id: Uuid,
    pub business_name: String,
    pub status: String,
    pub commission_rate: Option<rust_decimal::Decimal>,
    pub notes: Option<String>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// GET /api/v1/monetization/sponsors — list sponsors for a directory
pub async fn list_sponsors(
    State(s): State<AppState>,
    Query(q): Query<std::collections::HashMap<String, String>>,
) -> ApiResult<impl IntoResponse> {
    let _dir_id = q
        .get("directory_id")
        .ok_or_else(|| AppError::Validation("directory_id is required".to_string()))?;
    let dir_id = q
        .get("directory_id")
        .ok_or_else(|| AppError::Validation("directory_id is required".to_string()))?;
    let dir_uuid = Uuid::parse_str(dir_id)
        .map_err(|_| AppError::Validation("invalid directory_id".to_string()))?;

    let sponsors = sqlx::query_as::<_, SponsorWithBusiness>(
        r#"SELECT sp.id, sp.directory_id, sp.business_id, b.name as business_name,
                  sp.status, sp.commission_rate, sp.notes, sp.created_at
           FROM sponsors sp
           LEFT JOIN businesses b ON b.id = sp.business_id
           WHERE sp.directory_id = $1
           ORDER BY sp.created_at DESC"#,
    )
    .bind(dir_uuid)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(sponsors))
}

/// POST /api/v1/monetization/sponsors — create a sponsor
pub async fn create_sponsor(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateSponsorRequest>,
) -> ApiResult<impl IntoResponse> {
    // Get directory_id from the business
    // t_959ee844: directory_id is NULLABLE (14 live NULLs) and T was not Option, so a NULL row
    // 500d here before the admin check below. A business with no directory cannot be sponsored.
    let dir_id: Uuid = sqlx::query_scalar(
        "SELECT directory_id FROM businesses WHERE id = $1 AND directory_id IS NOT NULL",
    )
    .bind(req.business_id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Business not found".to_string()))?;

    // A sponsor row is the directory owner's own arrangement with one of its businesses, so
    // only that directory's admin (or the platform operator) may create it (kanban
    // t_14927725 — the admin panel now exposes "+ Add creative", which needs a sponsor, and
    // without this guard any signed-in account could plant one in another directory).
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &s.config.jwt_secret)?;
    crate::handlers::tenant_scope::assert_directory_admin(&s.db, &claims, dir_id).await?;

    let sponsor = sqlx::query_as::<_, Sponsor>(
        r#"INSERT INTO sponsors (directory_id, business_id, status, commission_rate, notes)
           VALUES ($1, $2, $3, $4, $5)
           ON CONFLICT (directory_id, business_id)
           DO UPDATE SET status = EXCLUDED.status, updated_at = NOW()
           RETURNING id, directory_id, business_id, status, commission_rate, notes, created_at, updated_at"#
    )
    .bind(dir_id)
    .bind(req.business_id)
    .bind(req.status.unwrap_or_else(|| "pending".to_string()))
    .bind(req.commission_rate)
    .bind(req.notes)
    .fetch_one(&s.db)
    .await?;

    Ok((StatusCode::CREATED, Json(json!(sponsor))))
}

/// PUT /api/v1/monetization/sponsors/:id — update a sponsor
pub async fn update_sponsor(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateSponsorRequest>,
) -> ApiResult<impl IntoResponse> {
    // Changing a sponsor's status/commission is the owning directory's call, not any
    // signed-in account's (kanban t_14927725).
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &s.config.jwt_secret)?;
    let owned_dir: Option<Option<Uuid>> =
        sqlx::query_scalar("SELECT directory_id FROM sponsors WHERE id = $1")
            .bind(id)
            .fetch_optional(&s.db)
            .await?;
    match owned_dir {
        Some(Some(dir)) => {
            crate::handlers::tenant_scope::assert_directory_admin(&s.db, &claims, dir).await?
        }
        _ => return Err(AppError::NotFound("Sponsor not found".to_string())),
    }

    let sponsor = sqlx::query_as::<_, Sponsor>(
        r#"UPDATE sponsors SET
            status = COALESCE($1, status),
            commission_rate = COALESCE($2, commission_rate),
            notes = COALESCE($3, notes),
            updated_at = NOW()
           WHERE id = $4
           RETURNING id, directory_id, business_id, status, commission_rate, notes, created_at, updated_at"#
    )
    .bind(&req.status)
    .bind(req.commission_rate)
    .bind(&req.notes)
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Sponsor not found".to_string()))?;

    Ok(Json(json!(sponsor)))
}

/// DELETE /api/v1/monetization/sponsors/:id — delete a sponsor
pub async fn delete_sponsor(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    // Same rule as update: removing a sponsor is the owning directory's call.
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &s.config.jwt_secret)?;
    let owned_dir: Option<Option<Uuid>> =
        sqlx::query_scalar("SELECT directory_id FROM sponsors WHERE id = $1")
            .bind(id)
            .fetch_optional(&s.db)
            .await?;
    match owned_dir {
        Some(Some(dir)) => {
            crate::handlers::tenant_scope::assert_directory_admin(&s.db, &claims, dir).await?
        }
        _ => return Err(AppError::NotFound("Sponsor not found".to_string())),
    }

    let result = sqlx::query("DELETE FROM sponsors WHERE id = $1")
        .bind(id)
        .execute(&s.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Sponsor not found".to_string()));
    }
    Ok(Json(json!({"status": "deleted"})))
}

// ── Ad Creatives ─────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct AdCreative {
    pub id: Uuid,
    pub sponsor_id: Uuid,
    pub name: String,
    pub image_url: String,
    pub target_url: Option<String>,
    pub width: i32,
    pub height: i32,
    pub mime_type: Option<String>,
    pub file_size_bytes: Option<i32>,
    pub status: String,
    pub rejection_reason: Option<String>,
    pub is_active: Option<bool>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCreativeRequest {
    pub name: String,
    pub image_url: String,
    pub target_url: Option<String>,
    pub width: i32,
    pub height: i32,
    pub mime_type: Option<String>,
    pub file_size_bytes: Option<i32>,
}

/// GET /api/v1/monetization/sponsors/:id/creatives — list creatives for a sponsor
pub async fn list_creatives(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(sponsor_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    // Sponsor creatives belong to the directory that sponsors them (operator included).
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &s.config.jwt_secret)?;
    let sponsor_dir: Option<Uuid> =
        sqlx::query_scalar("SELECT directory_id FROM sponsors WHERE id = $1")
            .bind(sponsor_id)
            .fetch_optional(&s.db)
            .await?;
    let sponsor_dir = sponsor_dir.ok_or_else(|| AppError::NotFound("Sponsor not found".into()))?;
    crate::handlers::tenant_scope::assert_directory_admin(&s.db, &claims, sponsor_dir).await?;

    let creatives = sqlx::query_as::<_, AdCreative>(
        r#"SELECT id, sponsor_id, name, image_url, target_url, width, height,
                  mime_type, file_size_bytes, status, rejection_reason, is_active, created_at
           FROM ad_creatives
           WHERE sponsor_id = $1
           ORDER BY created_at DESC"#,
    )
    .bind(sponsor_id)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(creatives))
}

/// POST /api/v1/monetization/sponsors/:id/creatives — create a creative
/// Validates dimensions against available ad zone slots for the directory
pub async fn create_creative(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(sponsor_id): Path<Uuid>,
    Json(req): Json<CreateCreativeRequest>,
) -> ApiResult<impl IntoResponse> {
    // Adding a creative is a directory-owner action on a sponsor that directory owns.
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &s.config.jwt_secret)?;
    let owner_dir: Option<Uuid> =
        sqlx::query_scalar("SELECT directory_id FROM sponsors WHERE id = $1")
            .bind(sponsor_id)
            .fetch_optional(&s.db)
            .await?;
    let owner_dir = owner_dir.ok_or_else(|| AppError::NotFound("Sponsor not found".into()))?;
    crate::handlers::tenant_scope::assert_directory_admin(&s.db, &claims, owner_dir).await?;

    // Validate dimensions match an existing ad zone
    let sponsor_dir: Uuid = sqlx::query_scalar("SELECT directory_id FROM sponsors WHERE id = $1")
        .bind(sponsor_id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Sponsor not found".to_string()))?;

    // Check that a zone slot exists with these dimensions
    let zone_exists: bool = sqlx::query_scalar(
        r#"SELECT EXISTS(
            SELECT 1 FROM ad_zones
            WHERE (directory_id = $1 OR directory_id IS NULL)
            AND width = $2 AND height = $3
            AND status = 'active' OR status IS NULL
        )"#,
    )
    .bind(sponsor_dir)
    .bind(req.width)
    .bind(req.height)
    .fetch_one(&s.db)
    .await?;

    if !zone_exists {
        return Err(AppError::Validation(
            format!("Dimensions {}x{} do not match any available ad slot. Available slots: use GET /api/v1/ad-zones to see sizes", req.width, req.height)
        ));
    }

    let creative = sqlx::query_as::<_, AdCreative>(
        r#"INSERT INTO ad_creatives (sponsor_id, name, image_url, target_url, width, height, mime_type, file_size_bytes, status)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'pending')
           RETURNING id, sponsor_id, name, image_url, target_url, width, height,
                     mime_type, file_size_bytes, status, rejection_reason, is_active, created_at"#
    )
    .bind(sponsor_id)
    .bind(&req.name)
    .bind(&req.image_url)
    .bind(&req.target_url)
    .bind(req.width)
    .bind(req.height)
    .bind(&req.mime_type)
    .bind(req.file_size_bytes)
    .fetch_one(&s.db)
    .await?;

    // Auto-add to approval queue
    sqlx::query(
        r#"INSERT INTO approval_queue (directory_id, item_type, item_id, status)
           VALUES ($1, 'ad_creative', $2, 'pending')
           ON CONFLICT (item_type, item_id) DO NOTHING"#,
    )
    .bind(sponsor_dir)
    .bind(creative.id)
    .execute(&s.db)
    .await?;

    Ok((StatusCode::CREATED, Json(json!(creative))))
}

/// PUT /api/v1/monetization/creatives/:id — update a creative
pub async fn update_creative(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let name = req.get("name").and_then(|v| v.as_str());
    let target_url = req.get("target_url").and_then(|v| v.as_str());
    let status = req.get("status").and_then(|v| v.as_str());
    let rejection_reason = req.get("rejection_reason").and_then(|v| v.as_str());
    let is_active = req.get("is_active").and_then(|v| v.as_bool());

    let creative = sqlx::query_as::<_, AdCreative>(
        r#"UPDATE ad_creatives SET
            name = COALESCE($1, name),
            target_url = COALESCE($2, target_url),
            status = COALESCE($3, status),
            rejection_reason = COALESCE($4, rejection_reason),
            is_active = COALESCE($5, is_active)
           WHERE id = $6
           RETURNING id, sponsor_id, name, image_url, target_url, width, height,
                     mime_type, file_size_bytes, status, rejection_reason, is_active, created_at"#,
    )
    .bind(name)
    .bind(target_url)
    .bind(status)
    .bind(rejection_reason)
    .bind(is_active)
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Creative not found".to_string()))?;

    Ok(Json(json!(creative)))
}

/// DELETE /api/v1/monetization/creatives/:id — delete a creative
pub async fn delete_creative(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let result = sqlx::query("DELETE FROM ad_creatives WHERE id = $1")
        .bind(id)
        .execute(&s.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Creative not found".to_string()));
    }
    Ok(Json(json!({"status": "deleted"})))
}

// ── Ad Schedules ─────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct AdSchedule {
    pub id: Uuid,
    pub directory_id: Uuid,
    pub ad_zone_id: Uuid,
    pub sponsor_id: Uuid,
    pub creative_id: Uuid,
    pub start_date: chrono::DateTime<chrono::Utc>,
    pub end_date: chrono::DateTime<chrono::Utc>,
    pub price_monthly: rust_decimal::Decimal,
    pub total_price: rust_decimal::Decimal,
    pub status: String,
    pub auto_renew: Option<bool>,
    pub created_by: Option<Uuid>,
    pub approved_at: Option<chrono::DateTime<chrono::Utc>>,
    pub approved_by: Option<Uuid>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub booking_id: Option<Uuid>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdScheduleWithDetails {
    pub id: Uuid,
    pub directory_id: Uuid,
    pub ad_zone_id: Uuid,
    pub ad_zone_name: String,
    pub sponsor_id: Uuid,
    pub sponsor_name: String,
    pub creative_id: Uuid,
    pub creative_name: String,
    pub creative_image_url: String,
    pub width: i32,
    pub height: i32,
    pub start_date: String,
    pub end_date: String,
    pub price_monthly: String,
    pub total_price: String,
    pub status: String,
    pub auto_renew: bool,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateScheduleRequest {
    pub ad_zone_id: Uuid,
    pub sponsor_id: Uuid,
    pub creative_id: Uuid,
    pub start_date: chrono::DateTime<chrono::Utc>,
    pub end_date: chrono::DateTime<chrono::Utc>,
    pub auto_renew: Option<bool>,
}

// ── Bookings (a booking groups N schedule positions) ─────────────────────────

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct AdBooking {
    pub id: Uuid,
    pub directory_id: Uuid,
    pub sponsor_id: Uuid,
    pub created_by: Option<Uuid>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub status: String,
    pub external_payment_ref: Option<String>,
    pub confirmed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub core_booking_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct CreateBookingRequest {
    pub directory_id: Uuid,
    pub sponsor_id: Uuid,
    pub creative_id: Uuid,
    pub start_date: chrono::DateTime<chrono::Utc>,
    pub end_date: chrono::DateTime<chrono::Utc>,
    pub auto_renew: Option<bool>,
    pub external_payment_ref: Option<String>,
    /// One schedule is created per position, so a Full Takeover is ONE booking with N positions.
    pub ad_zone_ids: Vec<Uuid>,
    /// Soft reference to the CoreSwift `booking_bookings` row that drove this sale, when one did.
    /// Validated over CoreSwift's API at confirmation; never a FK (separate databases).
    pub core_booking_id: Option<Uuid>,
}

/// GET /api/v1/monetization/schedules — list ad schedules
pub async fn list_schedules(
    State(s): State<AppState>,
    Query(q): Query<std::collections::HashMap<String, String>>,
) -> ApiResult<impl IntoResponse> {
    let _dir_id = q
        .get("directory_id")
        .ok_or_else(|| AppError::Validation("directory_id is required".to_string()))?;
    let dir_id = q
        .get("directory_id")
        .ok_or_else(|| AppError::Validation("directory_id is required".to_string()))?;
    let dir_uuid = Uuid::parse_str(dir_id)
        .map_err(|_| AppError::Validation("invalid directory_id".to_string()))?;

    let rows: Vec<(serde_json::Value,)> = sqlx::query_as(
        r#"SELECT jsonb_build_object(
                'id', s.id, 'directory_id', s.directory_id,
                'ad_zone_id', s.ad_zone_id, 'ad_zone_name', z.name,
                'sponsor_id', s.sponsor_id, 'sponsor_name', b.name,
                'creative_id', s.creative_id, 'creative_name', c.name,
                'creative_image_url', c.image_url, 'width', c.width, 'height', c.height,
                'start_date', s.start_date::text, 'end_date', s.end_date::text,
                'price_monthly', s.price_monthly::text, 'total_price', s.total_price::text,
                'status', s.status, 'auto_renew', COALESCE(s.auto_renew, false),
                'created_at', s.created_at
            ) as data
           FROM ad_schedules s
           LEFT JOIN ad_zones z ON z.id = s.ad_zone_id
           LEFT JOIN sponsors sp ON sp.id = s.sponsor_id
           LEFT JOIN businesses b ON b.id = sp.business_id
           LEFT JOIN ad_creatives c ON c.id = s.creative_id
           WHERE s.directory_id = $1
           ORDER BY s.created_at DESC
           LIMIT 100"#,
    )
    .bind(dir_uuid)
    .fetch_all(&s.db)
    .await?;

    let schedules: Vec<AdScheduleWithDetails> = rows
        .into_iter()
        .map(|r| {
            let d = &r.0.get("data").unwrap_or(&r.0);
            AdScheduleWithDetails {
                id: d
                    .get("id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .unwrap_or_default(),
                directory_id: d
                    .get("directory_id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .unwrap_or_default(),
                ad_zone_id: d
                    .get("ad_zone_id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .unwrap_or_default(),
                ad_zone_name: d
                    .get("ad_zone_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                sponsor_id: d
                    .get("sponsor_id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .unwrap_or_default(),
                sponsor_name: d
                    .get("sponsor_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                creative_id: d
                    .get("creative_id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .unwrap_or_default(),
                creative_name: d
                    .get("creative_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                creative_image_url: d
                    .get("creative_image_url")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                width: d.get("width").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                height: d.get("height").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                start_date: d
                    .get("start_date")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                end_date: d
                    .get("end_date")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                price_monthly: d
                    .get("price_monthly")
                    .and_then(|v| v.as_str())
                    .unwrap_or("0")
                    .to_string(),
                total_price: d
                    .get("total_price")
                    .and_then(|v| v.as_str())
                    .unwrap_or("0")
                    .to_string(),
                status: d
                    .get("status")
                    .and_then(|v| v.as_str())
                    .unwrap_or("pending")
                    .to_string(),
                auto_renew: d
                    .get("auto_renew")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                created_at: d.get("created_at").and_then(|v| v.as_str()).and_then(|s| {
                    chrono::DateTime::parse_from_rfc3339(s)
                        .ok()
                        .map(|dt| dt.with_timezone(&chrono::Utc))
                }),
            }
        })
        .collect();

    Ok(Json(schedules))
}

/// POST /api/v1/monetization/schedules — create an ad schedule
pub async fn create_schedule(
    State(s): State<AppState>,
    Json(req): Json<CreateScheduleRequest>,
) -> ApiResult<impl IntoResponse> {
    // Validate dates
    if req.end_date <= req.start_date {
        return Err(AppError::Validation(
            "end_date must be after start_date".to_string(),
        ));
    }

    // Get directory and price info
    let (dir_id, price_monthly): (Uuid, rust_decimal::Decimal) = sqlx::query_as(
        r#"SELECT sp.directory_id, COALESCE(z.price_monthly, 0)
           FROM sponsors sp
           CROSS JOIN ad_zones z
           WHERE sp.id = $1 AND z.id = $2"#,
    )
    .bind(req.sponsor_id)
    .bind(req.ad_zone_id)
    .fetch_one(&s.db)
    .await?;

    // Calculate total price (months * monthly)
    let days = (req.end_date - req.start_date).num_days().max(1) as f64;
    let months = (days / 30.0).ceil();
    let total = price_monthly
        * rust_decimal::Decimal::try_from(months).unwrap_or(rust_decimal::Decimal::ZERO);

    let schedule = sqlx::query_as::<_, AdSchedule>(
        r#"INSERT INTO ad_schedules (directory_id, ad_zone_id, sponsor_id, creative_id,
              start_date, end_date, price_monthly, total_price, status, auto_renew)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'pending', $9)
           RETURNING id, directory_id, ad_zone_id, sponsor_id, creative_id,
                     start_date, end_date, price_monthly, total_price, status,
                     auto_renew, created_by, approved_at, approved_by, created_at, booking_id"#,
    )
    .bind(dir_id)
    .bind(req.ad_zone_id)
    .bind(req.sponsor_id)
    .bind(req.creative_id)
    .bind(req.start_date)
    .bind(req.end_date)
    .bind(price_monthly)
    .bind(total)
    .bind(req.auto_renew.unwrap_or(false))
    .fetch_one(&s.db)
    .await?;

    // Auto-add to approval queue
    sqlx::query(
        r#"INSERT INTO approval_queue (directory_id, item_type, item_id, status)
           VALUES ($1, 'ad_schedule', $2, 'pending')
           ON CONFLICT (item_type, item_id) DO NOTHING"#,
    )
    .bind(dir_id)
    .bind(schedule.id)
    .execute(&s.db)
    .await?;

    Ok((StatusCode::CREATED, Json(json!(schedule))))
}

/// PUT /api/v1/monetization/schedules/:id — update a schedule
pub async fn update_schedule(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let status = req.get("status").and_then(|v| v.as_str());
    let creative_id = req.get("creative_id").and_then(|v| {
        if let Some(s) = v.as_str() {
            Uuid::parse_str(s).ok()
        } else {
            v.as_str().and_then(|s| Uuid::parse_str(s).ok())
        }
    });

    let schedule = sqlx::query_as::<_, AdSchedule>(
        r#"UPDATE ad_schedules SET
            status = COALESCE($1, status),
            creative_id = COALESCE($2, creative_id),
            approved_at = CASE WHEN $1 = 'active' THEN NOW() ELSE approved_at END,
            updated_at = NOW()
           WHERE id = $3
           RETURNING id, directory_id, ad_zone_id, sponsor_id, creative_id,
                     start_date, end_date, price_monthly, total_price, status,
                     auto_renew, created_by, approved_at, approved_by, created_at, booking_id"#,
    )
    .bind(status)
    .bind(creative_id)
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Schedule not found".to_string()))?;

    // Activation records publishing only — it no longer writes (or re-writes) the artwork chase.
    // The ad_fulfillment rows are written once at CONFIRMATION, so flipping a schedule active here
    // must not touch the object. Cancelling still archives (idempotent).
    if schedule.status.as_str() == "cancelled" {
        archive_fulfillment_for_schedule(&s.db, id).await;
    }

    Ok(Json(json!(schedule)))
}

/// DELETE /api/v1/monetization/schedules/:id — delete a schedule
pub async fn delete_schedule(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    // Archive the fulfillment row BEFORE deleting the schedule: once the schedule row is gone,
    // its booking_id + zone_key (the archive key) are unrecoverable.
    archive_fulfillment_for_schedule(&s.db, id).await;

    let result = sqlx::query("DELETE FROM ad_schedules WHERE id = $1")
        .bind(id)
        .execute(&s.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Schedule not found".to_string()));
    }
    Ok(Json(json!({"status": "deleted"})))
}

// ── Bookings (a booking groups N schedule positions) ─────────────────────────

/// POST /api/v1/monetization/bookings — create ONE booking + one schedule per position.
/// A Full Takeover is therefore a single booking carrying N positions, not N loose schedules.
pub async fn create_booking(
    State(s): State<AppState>,
    Json(req): Json<CreateBookingRequest>,
) -> ApiResult<impl IntoResponse> {
    if req.end_date <= req.start_date {
        return Err(AppError::Validation(
            "end_date must be after start_date".to_string(),
        ));
    }
    if req.ad_zone_ids.is_empty() {
        return Err(AppError::Validation(
            "at least one ad_zone_id is required".to_string(),
        ));
    }

    // The directory must match the sponsor's own directory (single source of truth, as in
    // create_schedule); the operator states the directory, the sponsor row must agree.
    let sponsor_dir: Uuid = sqlx::query_scalar("SELECT directory_id FROM sponsors WHERE id = $1")
        .bind(req.sponsor_id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Sponsor not found".to_string()))?;
    if sponsor_dir != req.directory_id {
        return Err(AppError::Validation(format!(
            "sponsor belongs to directory {sponsor_dir}, not {}",
            req.directory_id
        )));
    }
    let dir_id = req.directory_id;

    // Load every zone's price and confirm it belongs to this directory (or is a network-wide zone).
    let mut zone_prices: Vec<(Uuid, rust_decimal::Decimal)> = Vec::new();
    for zid in &req.ad_zone_ids {
        let zone: Option<(Option<Uuid>, Option<rust_decimal::Decimal>)> =
            sqlx::query_as("SELECT directory_id, price_monthly FROM ad_zones WHERE id = $1")
                .bind(*zid)
                .fetch_optional(&s.db)
                .await?;
        let Some((zone_dir, price)) = zone else {
            return Err(AppError::NotFound(format!("Ad zone {zid} not found")));
        };
        if let Some(zd) = zone_dir {
            if zd != dir_id {
                return Err(AppError::Validation(format!(
                    "Ad zone {zid} belongs to a different directory"
                )));
            }
        }
        zone_prices.push((*zid, price.unwrap_or(rust_decimal::Decimal::ZERO)));
    }

    // Total price = monthly price × ceiling(days / 30), the same rule create_schedule uses.
    let days = (req.end_date - req.start_date).num_days().max(1) as f64;
    let months = (days / 30.0).ceil();
    let months_dec = rust_decimal::Decimal::try_from(months).unwrap_or(rust_decimal::Decimal::ZERO);

    let mut tx = s.db.begin().await?;

    let booking = sqlx::query_as::<_, AdBooking>(
        r#"INSERT INTO ad_bookings (directory_id, sponsor_id, status, external_payment_ref, core_booking_id)
           VALUES ($1, $2, 'pending', $3, $4)
           RETURNING id, directory_id, sponsor_id, created_by, created_at, status, external_payment_ref, confirmed_at, core_booking_id"#,
    )
    .bind(dir_id)
    .bind(req.sponsor_id)
    .bind(req.external_payment_ref.as_deref())
    .bind(req.core_booking_id)
    .fetch_one(&mut *tx)
    .await?;

    let mut schedule_ids: Vec<Uuid> = Vec::with_capacity(req.ad_zone_ids.len());
    for (zid, price) in &zone_prices {
        let total = *price * months_dec;
        let sid: Uuid = sqlx::query_scalar(
            r#"INSERT INTO ad_schedules (directory_id, ad_zone_id, sponsor_id, creative_id,
                  start_date, end_date, price_monthly, total_price, status, auto_renew, booking_id)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'pending', $9, $10)
               RETURNING id"#,
        )
        .bind(dir_id)
        .bind(*zid)
        .bind(req.sponsor_id)
        .bind(req.creative_id)
        .bind(req.start_date)
        .bind(req.end_date)
        .bind(*price)
        .bind(total)
        .bind(req.auto_renew.unwrap_or(false))
        .bind(booking.id)
        .fetch_one(&mut *tx)
        .await?;
        schedule_ids.push(sid);
    }

    tx.commit().await?;

    // One approval for the WHOLE booking (activation fans out every position, not one row).
    sqlx::query(
        r#"INSERT INTO approval_queue (directory_id, item_type, item_id, status)
           VALUES ($1, 'ad_booking', $2, 'pending')
           ON CONFLICT (item_type, item_id) DO NOTHING"#,
    )
    .bind(dir_id)
    .bind(booking.id)
    .execute(&s.db)
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "booking": booking, "schedule_ids": schedule_ids })),
    ))
}

/// GET /api/v1/monetization/bookings — list bookings (optional ?directory_id=)
pub async fn list_bookings(
    State(s): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult<impl IntoResponse> {
    let bookings: Vec<AdBooking> = if let Some(dir) = q.get("directory_id") {
        let dir_uuid = Uuid::parse_str(dir)
            .map_err(|_| AppError::Validation("invalid directory_id".to_string()))?;
        sqlx::query_as::<_, AdBooking>(
            "SELECT id, directory_id, sponsor_id, created_by, created_at, status, external_payment_ref, confirmed_at, core_booking_id \
             FROM ad_bookings WHERE directory_id = $1 ORDER BY created_at DESC",
        )
        .bind(dir_uuid)
        .fetch_all(&s.db)
        .await?
    } else {
        sqlx::query_as::<_, AdBooking>(
            "SELECT id, directory_id, sponsor_id, created_by, created_at, status, external_payment_ref, confirmed_at, core_booking_id \
             FROM ad_bookings ORDER BY created_at DESC",
        )
        .fetch_all(&s.db)
        .await?
    };

    Ok(Json(bookings))
}

/// GET /api/v1/monetization/bookings/:id — one booking + its schedule positions
pub async fn get_booking(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let booking = sqlx::query_as::<_, AdBooking>(
        "SELECT id, directory_id, sponsor_id, created_by, created_at, status, external_payment_ref, confirmed_at, core_booking_id \
         FROM ad_bookings WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Booking not found".to_string()))?;

    let schedules: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM ad_schedules WHERE booking_id = $1 ORDER BY created_at")
            .bind(id)
            .fetch_all(&s.db)
            .await?;

    Ok(Json(
        json!({ "booking": booking, "schedule_ids": schedules }),
    ))
}

/// POST /api/v1/monetization/ad-bookings/:id/activate — activate a CONFIRMED booking.
///
/// Activation records publishing only: the booking and every position move `confirmed` → `active`.
/// It writes NO ad_fulfillment rows — those were already written at confirmation, so the artwork
/// chase (keyed on `confirmed_at`) does not restart when the schedule goes live.
pub async fn activate_booking(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let booking: Option<(String,)> = sqlx::query_as("SELECT status FROM ad_bookings WHERE id = $1")
        .bind(id)
        .fetch_optional(&s.db)
        .await?;

    let Some((status,)) = booking else {
        return Err(AppError::NotFound("Booking not found".to_string()));
    };
    if status != "confirmed" {
        return Err(AppError::Conflict(format!(
            "booking must be 'confirmed' before activation (it is '{status}')"
        )));
    }

    sqlx::query("UPDATE ad_bookings SET status = 'active' WHERE id = $1")
        .bind(id)
        .execute(&s.db)
        .await?;
    sqlx::query(
        "UPDATE ad_schedules SET status = 'active', approved_at = NOW(), updated_at = NOW() \
         WHERE booking_id = $1 AND status = 'confirmed'",
    )
    .bind(id)
    .execute(&s.db)
    .await?;

    Ok(Json(json!({ "status": "active", "booking_id": id })))
}

// ── Ad-fulfillment fan-out (bookings → CoreSwift `ad_fulfillment` object) ─────

/// The one fulfillment row's inputs, resolved from a schedule row. `booking_ref` is the
/// booking's id (text) and `position` the zone's `zone_key`, the object's composite key.
struct FulfillmentInput {
    booking_ref: String,
    position: String,
    city: String,
    issue_date: String,
    buyer_email: String,
}

/// Resolve the fields one fulfillment row needs for a schedule. `None` means the schedule has no
/// booking (a legacy row) — there is no `ad_bookings.id` to use as `booking_ref`, so nothing is
/// written (and the caller logs it) rather than inventing a key outside the schema.
async fn fulfillment_input(
    db: &sqlx::PgPool,
    schedule_id: Uuid,
) -> Result<Option<FulfillmentInput>, AppError> {
    let row = sqlx::query_as::<
        _,
        (
            Option<Uuid>,
            Option<String>,
            Option<String>,
            chrono::NaiveDate,
            Option<String>,
        ),
    >(
        r#"SELECT s.booking_id, z.zone_key, d.city, s.start_date::date, b.email
           FROM ad_schedules s
           JOIN ad_zones z ON z.id = s.ad_zone_id
           JOIN directories d ON d.id = s.directory_id
           JOIN sponsors sp ON sp.id = s.sponsor_id
           JOIN businesses b ON b.id = sp.business_id
           WHERE s.id = $1"#,
    )
    .bind(schedule_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::NotFound("Schedule not found".to_string()))?;

    let (booking_id, zone_key, city, issue_date, email) = row;
    let Some(booking_id) = booking_id else {
        return Ok(None);
    };
    let position =
        zone_key.ok_or_else(|| AppError::Validation("ad zone has no zone_key".to_string()))?;
    let city = city.ok_or_else(|| AppError::Validation("directory has no city".to_string()))?;

    Ok(Some(FulfillmentInput {
        booking_ref: booking_id.to_string(),
        position,
        city,
        issue_date: issue_date.format("%Y-%m-%d").to_string(),
        buyer_email: email.unwrap_or_default(),
    }))
}

/// Write the fulfillment row for ONE schedule (one position). Idempotent: re-running the
/// activation upserts the same row instead of inserting a second.
async fn write_fulfillment_for_schedule(db: &sqlx::PgPool, schedule_id: Uuid) {
    let Some(key) = crate::ad_fulfillment::fulfillment_key() else {
        tracing::warn!(
            "[ad_fulfillment] CORESWIFT_AD_FULFILLMENT_KEY not set — skipping fulfillment for schedule {schedule_id}"
        );
        return;
    };
    let base = crate::ad_fulfillment::base_url();

    let input = match fulfillment_input(db, schedule_id).await {
        Ok(Some(i)) => i,
        Ok(None) => {
            tracing::warn!(
                "[ad_fulfillment] schedule {schedule_id} has no booking — nothing to fan out"
            );
            return;
        }
        Err(e) => {
            tracing::error!("[ad_fulfillment] cannot resolve schedule {schedule_id}: {e}");
            return;
        }
    };

    // An unmapped city FAILS LOUDLY: we never write a value outside the object's enum.
    let Some(city) = crate::ad_fulfillment::normalize_city(&input.city) else {
        tracing::error!(
            "[ad_fulfillment] directory city {:?} is not in the ad_fulfillment city enum — refusing to write schedule {schedule_id}",
            input.city
        );
        return;
    };

    let row = crate::ad_fulfillment::FulfillmentRow {
        booking_ref: input.booking_ref,
        position: input.position.clone(),
        city,
        issue_date: input.issue_date,
        buyer_email: input.buyer_email,
    };

    match crate::ad_fulfillment::upsert(&key, &base, &row).await {
        Ok((rec_id, inserted)) => {
            if inserted {
                tracing::info!(
                    "[ad_fulfillment] wrote {} for schedule {schedule_id} (record {rec_id})",
                    row.position
                );
            } else {
                tracing::info!(
                    "[ad_fulfillment] replay — {}/{} unchanged (record {rec_id})",
                    row.booking_ref,
                    row.position
                );
            }
        }
        Err(e) => tracing::error!("[ad_fulfillment] upsert failed for schedule {schedule_id}: {e}"),
    }
}

/// Fan a whole booking out: write one fulfillment row per position.
async fn fan_out_booking(db: &sqlx::PgPool, booking_id: Uuid) {
    let schedules: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM ad_schedules WHERE booking_id = $1 ORDER BY created_at")
            .bind(booking_id)
            .fetch_all(db)
            .await
            .unwrap_or_default();
    for sid in schedules {
        write_fulfillment_for_schedule(db, sid).await;
    }
}

/// Fail-closed check on `ad_bookings.core_booking_id`. A booking without one passes (nothing to
/// verify). A booking WITH one must resolve over CoreSwift's API, otherwise the confirmation is
/// refused so the sale can retry rather than persist an unchecked reference.
async fn validate_core_booking(db: &sqlx::PgPool, booking_id: Uuid) -> Result<(), AppError> {
    let core_booking_id: Option<Uuid> = sqlx::query_scalar::<_, Option<Uuid>>(
        "SELECT core_booking_id FROM ad_bookings WHERE id = $1",
    )
    .bind(booking_id)
    .fetch_optional(db)
    .await?
    .flatten();

    let Some(core) = core_booking_id else {
        return Ok(());
    };

    match crate::coreswift::core_booking_resolves(core).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(AppError::Validation(format!(
            "core_booking_id {core} does not resolve to a CoreSwift booking"
        ))),
        Err(e) => Err(AppError::ServiceUnavailable(format!(
            "cannot verify core_booking_id against CoreSwift: {e}"
        ))),
    }
}

/// Archive the fulfillment row for ONE schedule's position (soft-delete on the object).
async fn archive_fulfillment_for_schedule(db: &sqlx::PgPool, schedule_id: Uuid) {
    let Some(key) = crate::ad_fulfillment::fulfillment_key() else {
        return;
    };
    let base = crate::ad_fulfillment::base_url();
    let input = match fulfillment_input(db, schedule_id).await {
        Ok(Some(i)) => i,
        Ok(None) | Err(_) => return,
    };
    match crate::ad_fulfillment::archive(&key, &base, &input.booking_ref, Some(&input.position))
        .await
    {
        Ok(n) => tracing::info!("[ad_fulfillment] archived {n} row(s) for schedule {schedule_id}"),
        Err(e) => {
            tracing::error!("[ad_fulfillment] archive failed for schedule {schedule_id}: {e}")
        }
    }
}

/// Archive every position of a cancelled booking.
async fn archive_fulfillment_for_booking(_db: &sqlx::PgPool, booking_id: Uuid) {
    let Some(key) = crate::ad_fulfillment::fulfillment_key() else {
        return;
    };
    let base = crate::ad_fulfillment::base_url();
    match crate::ad_fulfillment::archive(&key, &base, &booking_id.to_string(), None).await {
        Ok(n) => tracing::info!("[ad_fulfillment] archived {n} row(s) for booking {booking_id}"),
        Err(e) => tracing::error!("[ad_fulfillment] archive failed for booking {booking_id}: {e}"),
    }
}

// ── Active Ads (for public rendering) ────────────────────────────────────────

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ActiveAd {
    pub zone_key: String,
    pub width: i32,
    pub height: i32,
    pub image_url: String,
    pub target_url: Option<String>,
    pub sponsor_name: String,
}

/// GET /api/v1/monetization/ads/active/:directory_id — get active ads for public rendering
pub async fn get_active_ads(
    State(s): State<AppState>,
    Path(dir_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let ads = sqlx::query_as::<_, ActiveAd>(
        r#"SELECT z.zone_key, z.width, z.height,
                  c.image_url, c.target_url,
                  b.name as sponsor_name
           FROM ad_schedules s
           JOIN ad_zones z ON z.id = s.ad_zone_id
           JOIN ad_creatives c ON c.id = s.creative_id
           JOIN sponsors sp ON sp.id = s.sponsor_id
           JOIN businesses b ON b.id = sp.business_id
           WHERE s.directory_id = $1
             AND s.status = 'active'
             AND s.start_date <= NOW()
             AND s.end_date >= NOW()
             AND c.status = 'approved'
             AND c.is_active = true
           ORDER BY s.created_at DESC"#,
    )
    .bind(dir_id)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(ads))
}

// ── Earnings ─────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize)]
pub struct AdEarningSummary {
    pub zone_id: Uuid,
    pub zone_name: String,
    pub total_earned: String,
    pub active_schedules: i64,
    pub pending_amount: String,
}

/// GET /api/v1/monetization/earnings/:directory_id — earnings summary
pub async fn get_earnings_summary(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(dir_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    // Directory earnings are the directory owner's own numbers: revenue per ad zone. The
    // operator console keeps working (is_platform_operator passes), but an unrelated signed-in
    // account no longer reads another directory's revenue (kanban t_14927725).
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &s.config.jwt_secret)?;
    crate::handlers::tenant_scope::assert_directory_admin(&s.db, &claims, dir_id).await?;

    let summary = sqlx::query_as::<_, (Uuid, String, rust_decimal::Decimal, i64, rust_decimal::Decimal)>(
        r#"SELECT z.id, z.name,
                  COALESCE(SUM(s.total_price) FILTER (WHERE s.status = 'active' OR s.status = 'completed'), 0) as total,
                  COUNT(s.id) FILTER (WHERE s.status = 'active') as active,
                  COALESCE(SUM(s.total_price) FILTER (WHERE s.status = 'pending'), 0) as pending
           FROM ad_zones z
           LEFT JOIN ad_schedules s ON s.ad_zone_id = z.id
           WHERE z.directory_id = $1 OR z.directory_id IS NULL
           GROUP BY z.id, z.name
           ORDER BY total DESC"#
    )
    .bind(dir_id)
    .fetch_all(&s.db)
    .await?;

    let result: Vec<AdEarningSummary> = summary
        .into_iter()
        .map(|(id, name, total, active, pending)| AdEarningSummary {
            zone_id: id,
            zone_name: name,
            total_earned: total.to_string(),
            active_schedules: active,
            pending_amount: pending.to_string(),
        })
        .collect();

    Ok(Json(result))
}

// ── Approval Queue ───────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize)]
pub struct ApprovalItem {
    pub id: Uuid,
    pub item_type: String,
    pub item_id: Uuid,
    pub submitted_at: chrono::DateTime<chrono::Utc>,
    pub details: serde_json::Value,
}

/// GET /api/v1/monetization/approvals/:directory_id — list pending approvals
pub async fn list_approvals(
    State(s): State<AppState>,
    Query(q): Query<std::collections::HashMap<String, String>>,
) -> ApiResult<impl IntoResponse> {
    let dir_id = q
        .get("directory_id")
        .ok_or_else(|| AppError::Validation("directory_id is required".to_string()))?;
    let dir_uuid = Uuid::parse_str(dir_id)
        .map_err(|_| AppError::Validation("invalid directory_id".to_string()))?;
    let status_filter = q.get("status").map(|s| s.as_str()).unwrap_or("pending");
    let item_type = q.get("type");

    // Both statements are COMPILE-TIME literals and the filter is BOUND, never interpolated:
    // `type` is a raw URL query parameter, so the old `format!(" AND aq.item_type = '{}'", itype)`
    // let a caller inject SQL text (kanban t_9e938ad1, gate rule 5d / class 14 — found by reading
    // every 5d site, not by the scanner, which only saw the statement literal here).
    let sql: &str = if item_type.is_some() {
        r#"SELECT aq.id, aq.item_type, aq.item_id, aq.submitted_at, '{}'::jsonb as details
           FROM approval_queue aq
           WHERE aq.directory_id = $1 AND aq.status = $2 AND aq.item_type = $3
           ORDER BY aq.submitted_at DESC LIMIT 50"#
    } else {
        r#"SELECT aq.id, aq.item_type, aq.item_id, aq.submitted_at, '{}'::jsonb as details
           FROM approval_queue aq
           WHERE aq.directory_id = $1 AND aq.status = $2
           ORDER BY aq.submitted_at DESC LIMIT 50"#
    };

    let mut q = sqlx::query_as(sql).bind(dir_uuid).bind(status_filter);
    if let Some(itype) = item_type {
        q = q.bind(itype);
    }
    let approvals: Vec<(
        Uuid,
        String,
        Uuid,
        chrono::DateTime<chrono::Utc>,
        serde_json::Value,
    )> = q.fetch_all(&s.db).await?;

    let result: Vec<ApprovalItem> = approvals
        .into_iter()
        .map(|(id, itype, iid, submitted, details)| ApprovalItem {
            id,
            item_type: itype,
            item_id: iid,
            submitted_at: submitted,
            details,
        })
        .collect();

    Ok(Json(result))
}

/// PUT /api/v1/monetization/approvals/:id — approve or reject an approval
pub async fn update_approval(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let status = req
        .get("status")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Validation("status required (approved/rejected)".to_string()))?;

    if status != "approved" && status != "rejected" {
        return Err(AppError::Validation(
            "status must be 'approved' or 'rejected'".to_string(),
        ));
    }

    // Get the approval item to find what to update
    let item: (String, Uuid) =
        sqlx::query_as(r#"SELECT item_type, item_id FROM approval_queue WHERE id = $1"#)
            .bind(id)
            .fetch_optional(&s.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Approval not found".to_string()))?;

    // Confirming an ad booking WRITES the artwork chase. A soft core_booking_id reference must
    // be verified BEFORE anything is recorded — a persisted-but-unchecked id is the defect this
    // guards against, and a booking left half-confirmed is worse than one that retries whole.
    if item.0 == "ad_booking" && status == "approved" {
        validate_core_booking(&s.db, item.1).await?;
    }

    // Update approval queue status
    sqlx::query("UPDATE approval_queue SET status = $1, reviewed_at = NOW() WHERE id = $2")
        .bind(status)
        .bind(id)
        .execute(&s.db)
        .await?;

    // Cascade update to the referenced item
    match item.0.as_str() {
        "sponsor" => {
            sqlx::query("UPDATE sponsors SET status = $1 WHERE id = $2")
                .bind(if status == "approved" {
                    "active"
                } else {
                    "inactive"
                })
                .bind(item.1)
                .execute(&s.db)
                .await?;
        }
        "ad_creative" => {
            sqlx::query("UPDATE ad_creatives SET status = $1 WHERE id = $2")
                .bind(if status == "approved" {
                    "approved"
                } else {
                    "rejected"
                })
                .bind(item.1)
                .execute(&s.db)
                .await?;
        }
        "ad_schedule" => {
            sqlx::query("UPDATE ad_schedules SET status = $1, approved_at = CASE WHEN $1 = 'active' THEN NOW() ELSE NULL END, updated_at = NOW() WHERE id = $2")
                .bind(if status == "approved" { "active" } else { "cancelled" })
                .bind(item.1)
                .execute(&s.db).await?;

            // Approving a standalone schedule is ACTIVATION (publishing only). The artwork chase
            // is written at CONFIRMATION — which only the booking path has — so this must not
            // write. Cancelling still archives the position (idempotent).
            if status != "approved" {
                archive_fulfillment_for_schedule(&s.db, item.1).await;
            }
        }
        "ad_booking" => {
            // One approval for the WHOLE booking. APPROVING = CONFIRMING: the confirmation email
            // goes out here, so this is the moment the artwork chase writes one row per position
            // (artwork_status='Requested', ran=false). Activation is a SEPARATE later step that
            // only records publishing. Rejecting cancels the parent and every position together.
            if status == "approved" {
                sqlx::query(
                    "UPDATE ad_bookings SET status = 'confirmed', confirmed_at = NOW() WHERE id = $1",
                )
                .bind(item.1)
                .execute(&s.db)
                .await?;
                sqlx::query(
                    "UPDATE ad_schedules SET status = 'confirmed', updated_at = NOW() WHERE booking_id = $1",
                )
                .bind(item.1)
                .execute(&s.db)
                .await?;

                fan_out_booking(&s.db, item.1).await;
            } else {
                sqlx::query("UPDATE ad_bookings SET status = 'cancelled' WHERE id = $1")
                    .bind(item.1)
                    .execute(&s.db)
                    .await?;
                sqlx::query(
                    "UPDATE ad_schedules SET status = 'cancelled', updated_at = NOW() WHERE booking_id = $1",
                )
                .bind(item.1)
                .execute(&s.db)
                .await?;

                archive_fulfillment_for_booking(&s.db, item.1).await;
            }
        }
        _ => {}
    }

    Ok(Json(json!({"status": "updated", "item_status": status})))
}

// ── Directory Notifications ──────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct DirectoryNotification {
    pub id: Uuid,
    pub directory_id: Uuid,
    pub message: String,
    pub link_text: Option<String>,
    pub link_url: Option<String>,
    pub notification_type: String,
    pub is_active: bool,
    pub starts_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateNotificationRequest {
    pub directory_id: Uuid,
    pub message: String,
    pub link_text: Option<String>,
    pub link_url: Option<String>,
    pub notification_type: Option<String>,
    pub is_active: Option<bool>,
    pub starts_at: Option<chrono::DateTime<chrono::Utc>>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// GET /api/v1/monetization/notifications — list all notifications (optional ?directory_id=)
pub async fn list_notifications(
    State(s): State<AppState>,
    Query(q): Query<std::collections::HashMap<String, String>>,
) -> ApiResult<impl IntoResponse> {
    let notifications = if let Some(dir_id) = q.get("directory_id") {
        let uuid = Uuid::parse_str(dir_id)
            .map_err(|_| AppError::Validation("invalid directory_id".to_string()))?;
        sqlx::query_as::<_, DirectoryNotification>(
            "SELECT * FROM directory_notifications WHERE directory_id = $1 ORDER BY created_at DESC"
        )
        .bind(uuid)
        .fetch_all(&s.db)
        .await?
    } else {
        sqlx::query_as::<_, DirectoryNotification>(
            "SELECT * FROM directory_notifications ORDER BY created_at DESC",
        )
        .fetch_all(&s.db)
        .await?
    };

    Ok(Json(notifications))
}

/// POST /api/v1/monetization/notifications — create a notification
pub async fn create_notification(
    State(s): State<AppState>,
    Json(req): Json<CreateNotificationRequest>,
) -> ApiResult<impl IntoResponse> {
    let notification = sqlx::query_as::<_, DirectoryNotification>(
        r#"INSERT INTO directory_notifications (directory_id, message, link_text, link_url, notification_type, is_active, starts_at, expires_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING id, directory_id, message, link_text, link_url, notification_type, is_active, starts_at, expires_at, created_at, updated_at"#
    )
    .bind(req.directory_id)
    .bind(&req.message)
    .bind(&req.link_text)
    .bind(&req.link_url)
    .bind(req.notification_type.unwrap_or_else(|| "info".to_string()))
    .bind(req.is_active.unwrap_or(true))
    .bind(req.starts_at.unwrap_or_else(chrono::Utc::now))
    .bind(req.expires_at)
    .fetch_one(&s.db)
    .await?;

    Ok((StatusCode::CREATED, Json(json!(notification))))
}

/// PUT /api/v1/monetization/notifications/:id — update notification
pub async fn update_notification(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<impl IntoResponse> {
    let existing = sqlx::query_as::<_, DirectoryNotification>(
        "SELECT * FROM directory_notifications WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Notification not found".to_string()))?;

    let notification = sqlx::query_as::<_, DirectoryNotification>(
        r#"UPDATE directory_notifications SET
            message = COALESCE($1, message),
            link_text = COALESCE($2, link_text),
            link_url = COALESCE($3, link_url),
            notification_type = COALESCE($4, notification_type),
            is_active = COALESCE($5, is_active),
            starts_at = COALESCE($6, starts_at),
            expires_at = $7,
            updated_at = NOW()
        WHERE id = $8
        RETURNING id, directory_id, message, link_text, link_url, notification_type, is_active, starts_at, expires_at, created_at, updated_at"#
    )
    .bind(body.get("message").and_then(|v| v.as_str()).or(Some(&existing.message)))
    .bind(body.get("link_text").and_then(|v| v.as_str()).or(existing.link_text.as_deref()))
    .bind(body.get("link_url").and_then(|v| v.as_str()).or(existing.link_url.as_deref()))
    .bind(body.get("notification_type").and_then(|v| v.as_str()).or(Some(&existing.notification_type)))
    .bind(body.get("is_active").and_then(|v| v.as_bool()).or(Some(existing.is_active)))
    .bind(body.get("starts_at").and_then(|v| v.as_str()).and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()).map(|dt| dt.with_timezone(&chrono::Utc)).or(Some(existing.starts_at)))
    .bind(body.get("expires_at").and_then(|v| v.as_str()).and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()).map(|dt| dt.with_timezone(&chrono::Utc)).or(existing.expires_at))
    .bind(id)
    .fetch_one(&s.db)
    .await?;

    Ok(Json(json!(notification)))
}

/// DELETE /api/v1/monetization/notifications/:id — delete notification
pub async fn delete_notification(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let result = sqlx::query("DELETE FROM directory_notifications WHERE id = $1")
        .bind(id)
        .execute(&s.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Notification not found".to_string()));
    }

    Ok(Json(json!({"message": "Notification deleted"})))
}

// ── Public Spotlight Endpoint ────────────────────────────────────────────────

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct SpotlightBusiness {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub rating: Option<f64>,
    pub review_count: Option<i32>,
    pub badge_text: Option<String>,
    pub slot_position: i32,
    pub featured: Option<bool>,
}

/// GET /api/v1/spotlight/:directory_id — public endpoint for active spotlight listings with business details
pub async fn get_spotlight_businesses(
    State(s): State<AppState>,
    Path(dir_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let spotlights = sqlx::query_as::<_, SpotlightBusiness>(
        r#"SELECT sl.id, b.name, b.slug, b.description,
                  dc.name as category,
                  b.phone, b.website, b.address, b.city,
                  b.rating, b.review_count,
                  sl.badge_text, sl.slot_position, sl.featured
           FROM sponsored_listings sl
           JOIN businesses b ON b.id = sl.business_id
           LEFT JOIN directory_categories dc ON dc.id = b.category_id
           WHERE sl.directory_id = $1
             AND sl.is_active = true
             AND sl.start_date <= CURRENT_DATE
             AND sl.end_date >= CURRENT_DATE
           ORDER BY sl.slot_position ASC, sl.featured DESC"#,
    )
    .bind(dir_id)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(spotlights))
}

// ── Public Notifications Endpoint ────────────────────────────────────────────

/// GET /api/v1/notifications/:directory_id — public endpoint for active notifications
pub async fn get_active_notifications(
    State(s): State<AppState>,
    Path(dir_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let notifications = sqlx::query_as::<_, DirectoryNotification>(
        r#"SELECT id, directory_id, message, link_text, link_url, notification_type, is_active, starts_at, expires_at, created_at, updated_at
           FROM directory_notifications
           WHERE directory_id = $1
             AND is_active = true
             AND starts_at <= NOW()
             AND (expires_at IS NULL OR expires_at >= NOW())
           ORDER BY created_at DESC"#
    )
    .bind(dir_id)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(notifications))
}

// ── Business Self-Serve Ad Submission ────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct BusinessAdSubmitRequest {
    pub image_url: String,
    pub target_url: Option<String>,
    pub name: String,
    pub zone_id: Uuid, // ad_zone_id to match dimensions
}

#[derive(Debug, Serialize)]
pub struct BusinessAdSubmitResponse {
    pub creative: AdCreative,
    pub sponsor: Sponsor,
    pub is_new_sponsor: bool,
}

/// POST /api/v1/businesses/:business_id/ads/submit
/// Self-serve ad submission for business owners.
/// Auto-creates sponsor profile if none exists.
pub async fn submit_business_ad(
    State(s): State<AppState>,
    Path(business_id): Path<Uuid>,
    Json(req): Json<BusinessAdSubmitRequest>,
) -> ApiResult<impl IntoResponse> {
    // Get business info (needed for directory_id and name)
    let biz = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT directory_id, name FROM businesses WHERE id = $1",
    )
    .bind(business_id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Business not found".to_string()))?;

    let (directory_id, biz_name) = biz;

    // Validate zone exists and belongs to this directory
    let zone = sqlx::query_as::<_, (i32, i32, Option<String>,)>(
        "SELECT width, height, name FROM ad_zones WHERE id = $1 AND (directory_id = $2 OR directory_id IS NULL) AND (status = 'active' OR status IS NULL)"
    )
    .bind(req.zone_id)
    .bind(directory_id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Ad zone not found or not available for this directory".to_string()))?;

    let (zone_w, zone_h, _zone_name) = zone;

    // Auto-create or find existing sponsor
    let existing_sponsor = sqlx::query_as::<_, Sponsor>(
        "SELECT id, directory_id, business_id, status, commission_rate, notes, created_at, updated_at FROM sponsors WHERE directory_id = $1 AND business_id = $2"
    )
    .bind(directory_id)
    .bind(business_id)
    .fetch_optional(&s.db)
    .await?;

    let (sponsor, is_new) = if let Some(sp) = existing_sponsor {
        (sp, false)
    } else {
        let new_sp = sqlx::query_as::<_, Sponsor>(
            r#"INSERT INTO sponsors (directory_id, business_id, status, notes)
               VALUES ($1, $2, 'pending', $3)
               RETURNING id, directory_id, business_id, status, commission_rate, notes, created_at, updated_at"#
        )
        .bind(directory_id)
        .bind(business_id)
        .bind(Some(format!("Auto-created from business: {}", biz_name)))
        .fetch_one(&s.db)
        .await?;

        // Add sponsor to approval queue
        sqlx::query(
            r#"INSERT INTO approval_queue (directory_id, item_type, item_id, status)
               VALUES ($1, 'sponsor', $2, 'pending')
               ON CONFLICT (item_type, item_id) DO NOTHING"#,
        )
        .bind(directory_id)
        .bind(new_sp.id)
        .execute(&s.db)
        .await?;

        (new_sp, true)
    };

    // Create the ad creative with dimensions matching the zone
    let creative = sqlx::query_as::<_, AdCreative>(
        r#"INSERT INTO ad_creatives (sponsor_id, name, image_url, target_url, width, height, mime_type, status)
           VALUES ($1, $2, $3, $4, $5, $6, 'image/png', 'pending')
           RETURNING id, sponsor_id, name, image_url, target_url, width, height,
                     mime_type, file_size_bytes, status, rejection_reason, is_active, created_at"#
    )
    .bind(sponsor.id)
    .bind(&req.name)
    .bind(&req.image_url)
    .bind(&req.target_url)
    .bind(zone_w)
    .bind(zone_h)
    .fetch_one(&s.db)
    .await?;

    // Add creative to approval queue
    sqlx::query(
        r#"INSERT INTO approval_queue (directory_id, item_type, item_id, status)
           VALUES ($1, 'ad_creative', $2, 'pending')
           ON CONFLICT (item_type, item_id) DO NOTHING"#,
    )
    .bind(directory_id)
    .bind(creative.id)
    .execute(&s.db)
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!(BusinessAdSubmitResponse {
            creative,
            sponsor,
            is_new_sponsor: is_new,
        })),
    ))
}

/// GET /api/v1/businesses/:business_id/ads
/// List all ads submitted by this business with their status
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct BusinessAdListItem {
    pub id: Uuid,
    pub name: String,
    pub image_url: String,
    pub target_url: Option<String>,
    pub width: i32,
    pub height: i32,
    pub status: String,
    pub rejection_reason: Option<String>,
    pub is_active: Option<bool>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub zone_name: Option<String>,
    pub zone_key: Option<String>,
    pub sponsor_id: Uuid,
    pub sponsor_status: String,
}

pub async fn list_business_ads(
    State(s): State<AppState>,
    Path(business_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let ads = sqlx::query_as::<_, BusinessAdListItem>(
        r#"SELECT c.id, c.name, c.image_url, c.target_url, c.width, c.height,
                  c.status, c.rejection_reason, c.is_active, c.created_at,
                  z.name as zone_name, z.zone_key,
                  sp.id as sponsor_id, sp.status as sponsor_status
           FROM ad_creatives c
           JOIN sponsors sp ON sp.id = c.sponsor_id
           LEFT JOIN ad_schedules sch ON sch.creative_id = c.id
           LEFT JOIN ad_zones z ON z.id = sch.ad_zone_id OR (z.width = c.width AND z.height = c.height AND (z.directory_id = sp.directory_id OR z.directory_id IS NULL))
           WHERE sp.business_id = $1
           ORDER BY c.created_at DESC"#
    )
    .bind(business_id)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(ads))
}

/// GET /api/v1/businesses/:business_id/ads/earnings
/// Shows total earned from ads for this business
pub async fn get_business_ad_earnings(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(business_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    // Ad revenue is money owed to a business: platform operator or an admin of that business only.
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &s.config.jwt_secret)?;
    crate::handlers::tenant_scope::assert_business_admin_or_claimant(&s.db, &claims, business_id)
        .await?;

    let sponsor_id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM sponsors WHERE business_id = $1 LIMIT 1")
            .bind(business_id)
            .fetch_optional(&s.db)
            .await?;

    let Some(sid) = sponsor_id else {
        return Ok(Json(json!({
            "total_earned": "0",
            "by_schedule": [],
            "total_schedules": 0
        })));
    };

    let total: String = sqlx::query_scalar::<_, Option<rust_decimal::Decimal>>(
        r#"SELECT COALESCE(SUM(amount), 0) FROM ad_earnings WHERE sponsor_id = $1 AND status = 'paid'"#
    )
    .bind(sid)
    .fetch_one(&s.db)
    .await?
    .map(|d| d.to_string())
    .unwrap_or_else(|| "0".to_string());

    let by_schedule: Vec<serde_json::Value> =
        sqlx::query_as::<_, (Uuid, String, String, String, String)>(
            r#"SELECT e.id, e.amount::text, e.status, e.period_start::text, e.period_end::text
           FROM ad_earnings e
           WHERE e.sponsor_id = $1
           ORDER BY e.period_start DESC"#,
        )
        .bind(sid)
        .fetch_all(&s.db)
        .await?
        .into_iter()
        .map(|(id, amount, status, pstart, pend)| {
            json!({
                "id": id,
                "amount": amount,
                "status": status,
                "period_start": pstart,
                "period_end": pend
            })
        })
        .collect();

    let total_schedules: i64 =
        sqlx::query_scalar(r#"SELECT COUNT(*) FROM ad_schedules WHERE sponsor_id = $1"#)
            .bind(sid)
            .fetch_one(&s.db)
            .await?;

    Ok(Json(json!({
        "total_earned": total,
        "by_schedule": by_schedule,
        "total_schedules": total_schedules
    })))
}
