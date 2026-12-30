//! Deal CRUD handlers for Multi-Directory API.

use axum::{
    extract::{Extension, Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

use crate::auth::models::Claims;
use crate::error::{ApiResult, AppError};
use crate::handlers::loyalty_native::UNITS_PER_DOLLAR;
use crate::handlers::tenant_scope::assert_deal_admin;
use crate::AppState;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Deal {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub original_price: Option<String>,
    pub deal_price: Option<String>,
    pub discount_percent: Option<i32>,
    pub currency: Option<String>,
    pub image_url: Option<String>,
    pub terms: Option<String>,
    pub fine_print: Option<String>,
    pub redemption_limit: Option<i32>,
    pub redemption_count: Option<i32>,
    pub status: Option<String>,
    pub directory_id: Option<Uuid>,
    pub business_id: Uuid,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub featured: Option<bool>,
    pub zaarhub_featured: Option<bool>,
    pub deal_type: Option<String>,
    pub coupon_code: Option<String>,
    pub page_template: Option<String>,
    pub accent_color: Option<String>,
    pub cta_color: Option<String>,
    pub cta_text: Option<String>,
    pub show_timer: Option<bool>,
    pub gallery_images: Option<serde_json::Value>,
    pub rotation_schedule: Option<String>,
    pub rotation_order: Option<i32>,
    pub premium_features: Option<bool>,
    pub redemption_type: Option<String>,
    pub booking_url: Option<String>,
    pub show_qr: Option<bool>,
    pub per_user_limit: Option<i32>,
    pub highlights: Option<serde_json::Value>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateDealRequest {
    pub title: String,
    pub description: Option<String>,
    pub original_price: Option<String>,
    pub deal_price: Option<String>,
    pub discount_percent: Option<i32>,
    pub currency: Option<String>,
    pub image_url: Option<String>,
    pub terms: Option<String>,
    pub fine_print: Option<String>,
    pub redemption_limit: Option<i32>,
    pub directory_id: Option<Uuid>,
    pub business_id: Uuid,
    pub start_date: Option<chrono::DateTime<chrono::Utc>>,
    pub end_date: Option<chrono::DateTime<chrono::Utc>>,
    pub deal_type: Option<String>,
    pub coupon_code: Option<String>,
    pub page_template: Option<String>,
    pub accent_color: Option<String>,
    pub cta_color: Option<String>,
    pub cta_text: Option<String>,
    pub show_timer: Option<bool>,
    pub gallery_images: Option<Vec<String>>,
    pub status: Option<String>,
    pub featured: Option<bool>,
    pub zaarhub_featured: Option<bool>,
    pub rotation_schedule: Option<String>,
    pub premium_features: Option<bool>,
    pub redemption_type: Option<String>,
    pub booking_url: Option<String>,
    pub show_qr: Option<bool>,
    pub per_user_limit: Option<i32>,
    pub highlights: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateDealRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub original_price: Option<String>,
    pub deal_price: Option<String>,
    pub discount_percent: Option<i32>,
    pub currency: Option<String>,
    pub image_url: Option<String>,
    pub terms: Option<String>,
    pub fine_print: Option<String>,
    pub redemption_limit: Option<i32>,
    pub status: Option<String>,
    pub directory_id: Option<Uuid>,
    pub business_id: Option<Uuid>,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub featured: Option<bool>,
    pub zaarhub_featured: Option<bool>,
    pub deal_type: Option<String>,
    pub coupon_code: Option<String>,
    pub page_template: Option<String>,
    pub accent_color: Option<String>,
    pub cta_color: Option<String>,
    pub cta_text: Option<String>,
    pub show_timer: Option<bool>,
    pub gallery_images: Option<Vec<String>>,
    pub rotation_schedule: Option<String>,
    pub rotation_order: Option<i32>,
    pub premium_features: Option<bool>,
    pub redemption_type: Option<String>,
    pub booking_url: Option<String>,
    pub show_qr: Option<bool>,
    pub per_user_limit: Option<i32>,
    pub highlights: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct DealListQuery {
    pub business_id: Option<Uuid>,
}

/// GET /api/v1/deals — list all deals, optionally filter by business_id
pub async fn list_deals(
    State(s): State<AppState>,
    Query(q): Query<DealListQuery>,
) -> ApiResult<impl IntoResponse> {
    let deals = if let Some(biz_id) = q.business_id {
        sqlx::query_as::<_, Deal>(
            "SELECT id, title, description, original_price, deal_price, discount_percent, currency, image_url, terms, fine_print, redemption_limit, redemption_count, status, directory_id, business_id, start_date, end_date, featured, zaarhub_featured, deal_type, coupon_code, page_template, accent_color, cta_color, cta_text, show_timer, gallery_images, rotation_schedule, rotation_order, premium_features, redemption_type, booking_url, show_qr, per_user_limit, highlights, created_at, updated_at FROM deals WHERE business_id = \x241 ORDER BY created_at DESC "
        )
        .bind(biz_id)
        .fetch_all(&s.db)
        .await?
    } else {
        sqlx::query_as::<_, Deal>(
            "SELECT id, title, description, original_price, deal_price, discount_percent, currency, image_url, terms, fine_print, redemption_limit, redemption_count, status, directory_id, business_id, start_date, end_date, featured, zaarhub_featured, deal_type, coupon_code, page_template, accent_color, cta_color, cta_text, show_timer, gallery_images, rotation_schedule, rotation_order, premium_features, redemption_type, booking_url, show_qr, per_user_limit, highlights, created_at, updated_at FROM deals ORDER BY created_at DESC "
        )
        .fetch_all(&s.db)
        .await?
    };

    Ok(Json(deals))
}

/// GET /api/v1/deals/featured — featured deals across all directories
pub async fn list_featured_deals(State(s): State<AppState>) -> ApiResult<impl IntoResponse> {
    let deals = sqlx::query_as::<_, Deal>(
        "SELECT id, title, description, original_price, deal_price, discount_percent, currency, image_url, terms, fine_print, redemption_limit, redemption_count, status, directory_id, business_id, start_date, end_date, featured, zaarhub_featured, deal_type, coupon_code, page_template, accent_color, cta_color, cta_text, show_timer, gallery_images, rotation_schedule, rotation_order, premium_features, redemption_type, booking_url, show_qr, per_user_limit, highlights, created_at, updated_at FROM deals WHERE featured = true AND status = 'active' AND (start_date IS NULL OR start_date <= NOW()) AND (end_date IS NULL OR end_date >= NOW()) ORDER BY created_at DESC "
    )
    .fetch_all(&s.db)
    .await?;

    Ok(Json(deals))
}

/// POST /api/v1/deals — create a deal
pub async fn create_deal(
    State(s): State<AppState>,
    Json(req): Json<CreateDealRequest>,
) -> ApiResult<impl IntoResponse> {
    // B113: server-side plan entitlement gate. A business with no active subscription is not
    // gated (behaviour unchanged); a subscriber is held to its tier's deal/feature limits.
    let status = req.status.as_deref().unwrap_or("active");
    crate::entitlements::require_deal_slot(
        &s.db,
        req.business_id,
        status,
        req.featured.unwrap_or(false),
        req.rotation_schedule
            .as_deref()
            .map(|r| r != "none")
            .unwrap_or(false),
    )
    .await?;

    // A deal saved from the business portal carries no directory_id in its body, and a deal with a
    // NULL directory is unreachable in the product: GET /deals/:id/page INNER JOINs directories (404)
    // and every city page / storefront list filters on directory_id (measured 2026-10-15 — a
    // portal-created deal answered 404 on its own public page). A listing belongs to exactly one
    // directory, so inherit the listing's own directory when the caller does not name one.
    let directory_id: Option<Uuid> = match req.directory_id {
        Some(d) => Some(d),
        None => sqlx::query_scalar::<_, Option<Uuid>>(
            "SELECT directory_id FROM businesses WHERE id = \x241",
        )
        .bind(req.business_id)
        .fetch_optional(&s.db)
        .await?
        .flatten(),
    };

    let deal = sqlx::query_as::<_, Deal>(
        "INSERT INTO deals (title, description, original_price, deal_price, discount_percent, currency, image_url, terms, redemption_limit, status, directory_id, business_id, start_date, end_date, featured, zaarhub_featured, deal_type, coupon_code, page_template, accent_color, cta_color, cta_text, show_timer, premium_features, redemption_type, booking_url, show_qr, per_user_limit, highlights, gallery_images, rotation_schedule, fine_print, created_by_owner) VALUES (\x241, \x242, \x243, \x244, \x245, \x246, \x247, \x248, \x249, \x2410, \x2411, \x2412, \x2413, \x2414, \x2415, \x2416, \x2417, \x2418, \x2419, \x2420, \x2421, \x2422, \x2423, \x2424, \x2425, \x2426, \x2427, \x2428, \x2429, \x2430, \x2431, \x2432, true) RETURNING id, title, description, original_price, deal_price, discount_percent, currency, image_url, terms, fine_print, redemption_limit, redemption_count, status, directory_id, business_id, start_date, end_date, featured, zaarhub_featured, deal_type, coupon_code, page_template, accent_color, cta_color, cta_text, show_timer, gallery_images, rotation_schedule, rotation_order, premium_features, redemption_type, booking_url, show_qr, per_user_limit, highlights, created_at, updated_at "
    )
    .bind(&req.title)
    .bind(&req.description)
    .bind(&req.original_price)
    .bind(&req.deal_price)
    .bind(req.discount_percent)
    .bind(req.currency.as_deref().unwrap_or("USD"))
    .bind(&req.image_url)
    .bind(&req.terms)
    .bind(req.redemption_limit)
    .bind(req.status.as_deref().unwrap_or("active"))
    .bind(directory_id)
    .bind(req.business_id)
    .bind(req.start_date)
    .bind(req.end_date)
    .bind(req.featured.unwrap_or(false))
    .bind(req.zaarhub_featured.unwrap_or(false))
    .bind(req.deal_type.as_deref().unwrap_or("coupon"))
    .bind(&req.coupon_code)
    .bind(&req.page_template)
    .bind(&req.accent_color)
    .bind(&req.cta_color)
    .bind(&req.cta_text)
    .bind(req.show_timer)
    .bind(req.premium_features.unwrap_or(false))
    .bind(req.redemption_type.as_deref().unwrap_or("code"))
    .bind(&req.booking_url)
    .bind(req.show_qr.unwrap_or(false))
    .bind(req.per_user_limit)
    .bind(serde_json::to_value(req.highlights.unwrap_or_default()).ok())
    // gallery_images is a jsonb array of image URLs (portal gallery editor).
    .bind(serde_json::to_value(req.gallery_images.unwrap_or_default()).ok())
    // rotation_schedule: one of none|daily|weekly|biweekly|monthly (schema CHECK) or NULL.
    .bind(req.rotation_schedule.as_deref())
    .bind(&req.fine_print)
    .fetch_one(&s.db)
    .await?;

    Ok((StatusCode::CREATED, Json(deal)))
}

/// GET /api/v1/deals/:id — get single deal
pub async fn get_deal(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let deal = sqlx::query_as::<_, Deal>(
        "SELECT id, title, description, original_price, deal_price, discount_percent, currency, image_url, terms, fine_print, redemption_limit, redemption_count, status, directory_id, business_id, start_date, end_date, featured, zaarhub_featured, deal_type, coupon_code, page_template, accent_color, cta_color, cta_text, show_timer, gallery_images, rotation_schedule, rotation_order, premium_features, redemption_type, booking_url, show_qr, per_user_limit, highlights, created_at, updated_at FROM deals WHERE id = \x241 "
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Deal not found".into()))?;

    Ok(Json(deal))
}

/// PUT /api/v1/deals/:id — update deal
pub async fn update_deal(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateDealRequest>,
) -> ApiResult<impl IntoResponse> {
    // Round 13 IDOR audit: only the deal's own business/directory tenant may edit it.
    assert_deal_admin(&s.db, &claims, id).await?;
    let existing = sqlx::query_as::<_, Deal>(
        "SELECT id, title, description, original_price, deal_price, discount_percent, currency, image_url, terms, fine_print, redemption_limit, redemption_count, status, directory_id, business_id, start_date, end_date, featured, zaarhub_featured, deal_type, coupon_code, page_template, accent_color, cta_color, cta_text, show_timer, gallery_images, rotation_schedule, rotation_order, premium_features, redemption_type, booking_url, show_qr, per_user_limit, highlights, created_at, updated_at FROM deals WHERE id = \x241 "
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Deal not found".into()))?;

    let title = req.title.unwrap_or(existing.title);
    let description = req.description.or(existing.description);
    let original_price = req.original_price.or(existing.original_price);
    let deal_price = req.deal_price.or(existing.deal_price);
    let discount_percent = req.discount_percent.or(existing.discount_percent);
    let currency = req.currency.or(existing.currency);
    let image_url = req.image_url.or(existing.image_url);
    let terms = req.terms.or(existing.terms);
    let fine_print = req.fine_print.or(existing.fine_print);
    let redemption_limit = req.redemption_limit.or(existing.redemption_limit);
    let status = req.status.or(existing.status);
    let directory_id = req.directory_id.or(existing.directory_id);
    let business_id = req.business_id.unwrap_or(existing.business_id);
    let start_date = req.start_date.or(existing.start_date);
    let end_date = req.end_date.or(existing.end_date);
    let featured = req.featured.or(existing.featured);
    let zaarhub_featured = req.zaarhub_featured.or(existing.zaarhub_featured);
    let deal_type = req.deal_type.or(existing.deal_type);
    let coupon_code = req.coupon_code.or(existing.coupon_code);
    let page_template = req.page_template.or(existing.page_template);
    let accent_color = req.accent_color.or(existing.accent_color);
    let cta_color = req.cta_color.or(existing.cta_color);
    let cta_text = req.cta_text.or(existing.cta_text);
    let show_timer = req.show_timer.or(existing.show_timer);
    let premium_features = req.premium_features.or(existing.premium_features);
    let redemption_type = req.redemption_type.or(existing.redemption_type);
    let booking_url = req.booking_url.or(existing.booking_url);
    let show_qr = req.show_qr.or(existing.show_qr);
    let rotation_schedule = req.rotation_schedule.or(existing.rotation_schedule);
    // Keep the stored gallery when the field is absent so a partial PUT cannot wipe it;
    // an explicit [] clears it. The portal always sends the full list.
    let gallery_images = req
        .gallery_images
        .as_ref()
        .and_then(|v| serde_json::to_value(v).ok())
        .or_else(|| existing.gallery_images.clone());
    let rotation_order = req.rotation_order.or(existing.rotation_order);

    let deal = sqlx::query_as::<_, Deal>(
        "UPDATE deals SET title = \x241, description = \x242, original_price = \x243, deal_price = \x244, discount_percent = \x245, currency = \x246, image_url = \x247, terms = \x248, redemption_limit = \x249, status = \x2410, directory_id = \x2411, business_id = \x2412, start_date = \x2413, end_date = \x2414, featured = \x2415, zaarhub_featured = \x2416, deal_type = \x2417, coupon_code = \x2418, page_template = \x2419, accent_color = \x2420, cta_color = \x2421, cta_text = \x2422, show_timer = \x2423, premium_features = \x2424, redemption_type = \x2425, booking_url = \x2426, show_qr = \x2427, per_user_limit = \x2428, highlights = \x2429, rotation_schedule = \x2430, gallery_images = \x2431, rotation_order = \x2432, fine_print = \x2433, updated_at = NOW() WHERE id = \x2434 RETURNING id, title, description, original_price, deal_price, discount_percent, currency, image_url, terms, fine_print, redemption_limit, redemption_count, status, directory_id, business_id, start_date, end_date, featured, zaarhub_featured, deal_type, coupon_code, page_template, accent_color, cta_color, cta_text, show_timer, gallery_images, rotation_schedule, rotation_order, premium_features, redemption_type, booking_url, show_qr, per_user_limit, highlights, created_at, updated_at "
    )
    .bind(&title)
    .bind(&description)
    .bind(&original_price)
    .bind(&deal_price)
    .bind(discount_percent)
    .bind(&currency)
    .bind(&image_url)
    .bind(&terms)
    .bind(redemption_limit)
    .bind(&status)
    .bind(directory_id)
    .bind(business_id)
    .bind(start_date)
    .bind(end_date)
    .bind(featured)
    .bind(zaarhub_featured)
    .bind(&deal_type)
    .bind(&coupon_code)
    .bind(&page_template)
    .bind(&accent_color)
    .bind(&cta_color)
    .bind(&cta_text)
    .bind(show_timer)
    .bind(premium_features)
    .bind(&redemption_type)
    .bind(&booking_url)
    .bind(show_qr)
    .bind(req.per_user_limit.or(existing.per_user_limit))
    .bind(serde_json::to_value(req.highlights.unwrap_or_default()).ok())
    .bind(&rotation_schedule)
    .bind(gallery_images)
    .bind(rotation_order)
    .bind(&fine_print)
    .bind(id)
    .fetch_one(&s.db)
    .await?;

    Ok(Json(deal))
}

/// DELETE /api/v1/deals/:id — delete deal
pub async fn delete_deal(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    // Round 13 IDOR audit: cross-tenant delete — any tenant could delete any deal.
    assert_deal_admin(&s.db, &claims, id).await?;
    let result = sqlx::query("DELETE FROM deals WHERE id = \x241")
        .bind(id)
        .execute(&s.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Deal not found".into()));
    }

    Ok(StatusCode::NO_CONTENT)
}

/// POST /api/v1/deals/:id/claim — increment redemption_count
pub async fn claim_deal(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let deal = sqlx::query_as::<_, Deal>(
        "SELECT id, title, description, original_price, deal_price, discount_percent, currency, image_url, terms, fine_print, redemption_limit, redemption_count, status, directory_id, business_id, start_date, end_date, featured, zaarhub_featured, deal_type, coupon_code, page_template, accent_color, cta_color, cta_text, show_timer, gallery_images, rotation_schedule, rotation_order, premium_features, redemption_type, booking_url, show_qr, per_user_limit, highlights, created_at, updated_at FROM deals WHERE id = \x241 "
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Deal not found".into()))?;

    if deal.status.as_deref() != Some("active") {
        return Err(AppError::BadRequest(
            "This deal is no longer available".into(),
        ));
    }

    // A deal is only claimable inside its own validity window. The public listings hide ended
    // deals, but the id is public, so without this check an expired coupon could still be
    // claimed (and its redemption counter bumped) straight from the API.
    let now = Utc::now();
    if let Some(start) = deal.start_date {
        if start > now {
            return Err(AppError::BadRequest("This deal has not started yet".into()));
        }
    }
    if let Some(end) = deal.end_date {
        if end < now {
            return Err(AppError::BadRequest("This deal has expired".into()));
        }
    }

    if let Some(limit) = deal.redemption_limit {
        let count = deal.redemption_count.unwrap_or(0);
        if count >= limit {
            return Err(AppError::BadRequest(
                "Redemption limit reached for this deal".into(),
            ));
        }
    }

    // Per-user claim limit enforcement
    if let Some(per_user_limit) = deal.per_user_limit {
        // Count existing redemptions for this deal (check by visitor/anonymous context)
        // For now, check total redemptions — full user-tracking requires auth session
        let user_claims: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM deal_redemptions WHERE deal_id = \x241")
                .bind(id)
                .fetch_one(&s.db)
                .await?;
        if user_claims.0 as i32 >= per_user_limit {
            return Err(AppError::BadRequest(
                "You have already claimed this deal the maximum number of times".into(),
            ));
        }
    }

    let updated = sqlx::query_as::<_, Deal>(
        "UPDATE deals SET redemption_count = COALESCE(redemption_count, 0) + 1, updated_at = NOW() WHERE id = \x241 RETURNING id, title, description, original_price, deal_price, discount_percent, currency, image_url, terms, fine_print, redemption_limit, redemption_count, status, directory_id, business_id, start_date, end_date, featured, zaarhub_featured, deal_type, coupon_code, page_template, accent_color, cta_color, cta_text, show_timer, gallery_images, rotation_schedule, rotation_order, premium_features, redemption_type, booking_url, show_qr, per_user_limit, highlights, created_at, updated_at "
    )
    .bind(id)
    .fetch_one(&s.db)
    .await?;

    Ok(Json(updated))
}

/// GET /api/v1/directories/:slug/deals — deals for a directory
pub async fn list_directory_deals(
    State(s): State<AppState>,
    Path(slug): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let dir = sqlx::query_as::<_, (Uuid,)>("SELECT id FROM directories WHERE slug = \x241 ")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Directory not found".into()))?;

    let deals = sqlx::query_as::<_, Deal>(
        "SELECT id, title, description, original_price, deal_price, discount_percent, currency, image_url, terms, fine_print, redemption_limit, redemption_count, status, directory_id, business_id, start_date, end_date, featured, zaarhub_featured, deal_type, coupon_code, page_template, accent_color, cta_color, cta_text, show_timer, gallery_images, rotation_schedule, rotation_order, premium_features, redemption_type, booking_url, show_qr, per_user_limit, highlights, created_at, updated_at FROM deals WHERE directory_id = \x241 AND status = 'active' AND (start_date IS NULL OR start_date <= NOW()) AND (end_date IS NULL OR end_date >= NOW()) ORDER BY created_at DESC "
    )
    .bind(dir.0)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(deals))
}

/// GET /api/v1/directories/:slug/businesses/:business_id/deals — deals for a business
pub async fn list_business_deals(
    State(s): State<AppState>,
    Path((slug, business_id)): Path<(String, Uuid)>,
) -> ApiResult<impl IntoResponse> {
    let dir = sqlx::query_as::<_, (Uuid,)>("SELECT id FROM directories WHERE slug = \x241 ")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Directory not found".into()))?;

    let deals = sqlx::query_as::<_, Deal>(
        "SELECT id, title, description, original_price, deal_price, discount_percent, currency, image_url, terms, fine_print, redemption_limit, redemption_count, status, directory_id, business_id, start_date, end_date, featured, zaarhub_featured, deal_type, coupon_code, page_template, accent_color, cta_color, cta_text, show_timer, gallery_images, rotation_schedule, rotation_order, premium_features, redemption_type, booking_url, show_qr, per_user_limit, highlights, created_at, updated_at FROM deals WHERE directory_id = \x241 AND business_id = \x242 ORDER BY created_at DESC "
    )
    .bind(dir.0)
    .bind(business_id)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(deals))
}

/// POST /api/v1/deals/:id/redeem — generate redemption code and store claim
pub async fn redeem_deal(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    use rand::Rng;
    let code: String = rand::thread_rng()
        .sample_iter(&rand::distributions::Alphanumeric)
        .take(8)
        .map(char::from)
        .collect();
    let code = code.to_uppercase();

    // Attribute the redemption to the signed-in visitor when one is present. Without this the
    // redemption is anonymous (visitor_id NULL), so no loyalty member can ever be credited — which
    // is why a customer could redeem repeatedly and their wallet stayed at zero. Anonymous
    // redemptions remain allowed: this endpoint is public by design.
    let visitor_id =
        crate::handlers::visitors::extract_visitor_id_optional(&headers, &s.config.jwt_secret);
    // The redemption id is public, so the deal's own validity has to be checked here as well as
    // in the listings: an ended (or not-yet-started) deal must never mint a redemption code, and
    // a bogus id must not create a redemption row with a NULL business.
    let deal_state: Option<(
        Option<String>,
        Option<DateTime<Utc>>,
        Option<DateTime<Utc>>,
        Uuid,
    )> =
        sqlx::query_as("SELECT status, start_date, end_date, business_id FROM deals WHERE id = $1")
            .bind(id)
            .fetch_optional(&s.db)
            .await?;
    let (status, start_date, end_date, business_id) =
        deal_state.ok_or_else(|| AppError::NotFound("Deal not found".into()))?;
    if status.as_deref() != Some("active") {
        return Err(AppError::BadRequest(
            "This deal is no longer available".into(),
        ));
    }
    let now = Utc::now();
    if let Some(start) = start_date {
        if start > now {
            return Err(AppError::BadRequest("This deal has not started yet".into()));
        }
    }
    if let Some(end) = end_date {
        if end < now {
            return Err(AppError::BadRequest("This deal has expired".into()));
        }
    }

    let redemption = sqlx::query_as::<_, (Uuid, String)>(
        "INSERT INTO deal_redemptions (id, deal_id, visitor_id, business_id, redemption_code, status)
         VALUES ($1, $2, $3, $4, $5, 'active') RETURNING id, redemption_code",
    )
    .bind(Uuid::new_v4())
    .bind(id)
    .bind(visitor_id)
    .bind(business_id)
    .bind(&code)
    .fetch_one(&s.db)
    .await?;

    sqlx::query(
        "UPDATE deals SET redemption_count = COALESCE(redemption_count, 0) + 1 WHERE id = $1",
    )
    .bind(id)
    .execute(&s.db)
    .await
    .ok();

    Ok(Json(json!({
        "redemption_id": redemption.0,
        "redemption_code": redemption.1,
        "status": "active"
    })))
}

/// GET /api/v1/deals/redemptions/code/:code — look up a redemption by code
pub async fn lookup_redemption(
    State(s): State<AppState>,
    Path(code): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let redemption = sqlx::query_as::<_, (Uuid, Uuid, String, String, String)>(
        r#"SELECT dr.id, dr.deal_id, dr.redemption_code, dr.status,
                  COALESCE(d.title, '') as deal_title
           FROM deal_redemptions dr
           LEFT JOIN deals d ON d.id = dr.deal_id
           WHERE dr.redemption_code = $1"#,
    )
    .bind(&code)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Redemption not found".into()))?;

    Ok(Json(json!({
        "id": redemption.0,
        "deal_id": redemption.1,
        "code": redemption.2,
        "status": redemption.3,
        "deal_title": redemption.4
    })))
}

/// POST /api/v1/deals/redemptions/:id/use — mark a redemption as used (business scans code)
///
/// Also the one place currency is credited, and the only place it is spent. The rules enforced here
/// are per-programme settings an admin edits in the ⭐ Loyalty Programmes card — nothing hardwired:
///   earn_rate          units credited per $1 of earnable spend
///   redemption_cap_pct the most of a bill that may be paid in currency
///   min_redeem_balance a member must hold this much before redeeming
///   exclude_free_items a free / fully-discounted item earns nothing
///
/// Round 13 IDOR audit follow-up (2026-10-04): this endpoint MUTATES the redemption and the
/// member's wallet, so it carries the same `assert_deal_admin` guard as `update_deal` and
/// `list_deal_redemptions`. Only the deal's own business/directory tenant (or the platform
/// operator) may mark a redemption used — a plain authenticated visitor could otherwise burn
/// another business's voucher and debit the member's balance by guessing the redemption id.
#[derive(Debug, Deserialize, Default)]
pub struct UseRedemptionInput {
    /// Bill total in dollars, when the member pays (part of) it with loyalty currency.
    pub bill_amount: Option<f64>,
    /// Currency units the member wants to apply to that bill.
    pub redeem_units: Option<i32>,
}

pub async fn use_redemption(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
    body: Option<Json<UseRedemptionInput>>,
) -> ApiResult<impl IntoResponse> {
    let input = body.map(|Json(b)| b).unwrap_or_default();
    let bill_amount = input.bill_amount.filter(|b| *b > 0.0);
    let requested_units = input.redeem_units.unwrap_or(0).max(0);

    // Everything the guardrails need in one read: the redemption's state, the visitor it belongs
    // to, the deal's price and discount, the governing programme (network-wide for ZaarHub,
    // city-scoped otherwise) and the member's balance. deal_price is free text in this schema
    // ("$25.50"), so it is digit-stripped in SQL and falls back to 0 rather than failing the scan.
    let ctx = sqlx::query(
        r#"SELECT dr.status, dr.deal_id, dr.visitor_id, d.directory_id, dir.network_id,
                  CASE WHEN regexp_replace(COALESCE(d.deal_price, ''), '[^0-9.]', '', 'g') ~ '^[0-9]+(\.[0-9]+)?$'
                       THEN regexp_replace(d.deal_price, '[^0-9.]', '', 'g')::float8
                       ELSE 0 END AS deal_price,
                  COALESCE(d.discount_percent, 0) AS discount_percent,
                  p.id AS program_id, p.earn_rate, p.best_of_multiplier, p.redemption_cap_pct, p.min_redeem_balance,
                  p.exclude_free_items, p.points_per_redemption, p.currency_name,
                  COALESCE(b.best_of, false) AS best_of,
                  m.id AS member_id, COALESCE(m.points_balance, 0) AS points_balance
           FROM deal_redemptions dr
           JOIN deals d ON d.id = dr.deal_id
           LEFT JOIN directories dir ON dir.id = d.directory_id
           LEFT JOIN businesses b ON b.id = d.business_id
           LEFT JOIN LATERAL (
               SELECT lp.* FROM loyalty_programs lp
               WHERE lp.is_active
                 AND ((lp.network_id IS NOT NULL AND lp.network_id = dir.network_id)
                      OR (lp.network_id IS NULL AND lp.directory_id = d.directory_id))
               ORDER BY (lp.network_id IS NOT NULL) DESC, lp.created_at
               LIMIT 1
           ) p ON TRUE
           LEFT JOIN loyalty_members m
                  ON m.program_id = p.id AND m.visitor_account_id = dr.visitor_id
           WHERE dr.id = $1"#,
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await?;

    let Some(ctx) = ctx else {
        return Err(AppError::NotFound("Redemption not found".into()));
    };

    // Round 13 IDOR audit: this endpoint mutates the redemption and the member's wallet, so it
    // carries the same guard as update_deal / list_deal_redemptions. Only the deal's own
    // business/directory tenant (or the platform operator) may verify a redemption; everyone
    // else gets 404 (never 403) so the endpoint cannot confirm the id exists.
    let deal_id: Uuid = ctx.get("deal_id");
    assert_deal_admin(&s.db, &claims, deal_id).await?;

    if ctx
        .get::<Option<String>, _>("status")
        .unwrap_or_default()
        .as_str()
        != "active"
    {
        return Err(AppError::NotFound(
            "Redemption not found or already used".into(),
        ));
    }

    let program_id: Option<Uuid> = ctx.try_get("program_id").unwrap_or(None);
    let visitor_id: Option<Uuid> = ctx.try_get("visitor_id").unwrap_or(None);
    let network_id: Option<Uuid> = ctx.try_get("network_id").unwrap_or(None);
    let member_id: Option<Uuid> = ctx.try_get("member_id").unwrap_or(None);
    let currency_name: String = ctx
        .try_get::<Option<String>, _>("currency_name")
        .unwrap_or(None)
        .unwrap_or_else(|| "points".to_string());
    let earn_rate: f64 = ctx
        .try_get::<Option<f64>, _>("earn_rate")
        .unwrap_or(None)
        .unwrap_or(0.0);
    let redemption_cap_pct: i32 = ctx
        .try_get::<Option<i32>, _>("redemption_cap_pct")
        .unwrap_or(None)
        .unwrap_or(0);
    let min_redeem_balance: i32 = ctx
        .try_get::<Option<i32>, _>("min_redeem_balance")
        .unwrap_or(None)
        .unwrap_or(0);
    let exclude_free_items: bool = ctx
        .try_get::<Option<bool>, _>("exclude_free_items")
        .unwrap_or(None)
        .unwrap_or(false);
    let points_per_redemption: i32 = ctx
        .try_get::<Option<i32>, _>("points_per_redemption")
        .unwrap_or(None)
        .unwrap_or(0);
    let best_of: bool = ctx
        .try_get::<Option<bool>, _>("best_of")
        .unwrap_or(None)
        .unwrap_or(false);
    let best_of_multiplier: f64 = ctx
        .try_get::<Option<f64>, _>("best_of_multiplier")
        .unwrap_or(None)
        .unwrap_or(1.0);
    let deal_price: f64 = ctx.try_get("deal_price").unwrap_or(0.0);
    let discount_percent: i32 = ctx.try_get("discount_percent").unwrap_or(0);
    let balance_before: i32 = ctx.try_get("points_balance").unwrap_or(0);

    // Settlement: how much of the bill the currency may cover. The cap is a % of the bill, converted
    // to units at 100 units = $1. A member below the programme's minimum is refused outright, with
    // the reason, before anything is marked used.
    let cap_units: i32 = (bill_amount.unwrap_or(0.0) * redemption_cap_pct as f64 / 100.0
        * UNITS_PER_DOLLAR)
        .floor()
        .max(0.0) as i32;
    let mut applied_units: i32 = 0;
    if requested_units > 0 {
        if program_id.is_none() {
            return Err(AppError::Validation(
                "No active loyalty programme — create one in the ⭐ Loyalty Programmes card first."
                    .into(),
            ));
        }
        if min_redeem_balance > 0 && balance_before < min_redeem_balance {
            return Err(AppError::Validation(format!(
                "Minimum balance of {min_redeem_balance} {currency_name} (US${:.2}) required to redeem — current balance is {balance_before}.",
                min_redeem_balance as f64 / UNITS_PER_DOLLAR
            )));
        }
        applied_units = requested_units.min(cap_units).min(balance_before);
    }

    // Earning: units per $1 of earnable spend, plus the programme's flat per-redemption bonus. A
    // free / fully-discounted item earns nothing while exclude_free_items is on.
    let earnable_spend: f64 = bill_amount.unwrap_or(deal_price).max(0.0);
    let is_free_item = deal_price <= 0.0 || discount_percent >= 100;
    let excluded_free_item = exclude_free_items && (is_free_item || earnable_spend <= 0.0);
    let earned: i32 = if program_id.is_some() && !excluded_free_item {
        // 'Best of' umbrella brands earn the programme's configured multiplier on top of the base
        // rate (default 2 = double). best_of is false for a normal business, so the multiplier is
        // never applied and the ordinary earn_rate (10 = $1) path is unchanged.
        let effective_rate = if best_of {
            earn_rate * best_of_multiplier.max(1.0)
        } else {
            earn_rate
        };
        let rate_credit = if effective_rate > 0.0 {
            (earnable_spend * effective_rate).floor() as i32
        } else {
            0
        };
        rate_credit + points_per_redemption.max(0)
    } else {
        0
    };

    let result = sqlx::query(
        "UPDATE deal_redemptions SET status = 'used', used_at = NOW() WHERE id = $1 AND status = 'active'"
    )
    .bind(id)
    .execute(&s.db)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "Redemption not found or already used".into(),
        ));
    }

    // Spend first, earn second: the currency the member pays with leaves the balance, then the
    // currency this redemption earns goes back in. Both steps are best-effort — a failure is logged
    // and the scan still succeeds (the redemption itself has already been marked used).
    let mut balance_after = balance_before;
    if applied_units > 0 {
        if let Some(member_id) = member_id {
            match sqlx::query(
                "UPDATE loyalty_members SET points_balance = points_balance - $2,
                                            last_activity_date = CURRENT_DATE
                 WHERE id = $1 AND points_balance >= $2 RETURNING points_balance",
            )
            .bind(member_id)
            .bind(applied_units)
            .fetch_optional(&s.db)
            .await
            {
                Ok(Some(row)) => {
                    balance_after = row.get::<i32, _>("points_balance");
                    let _ = sqlx::query(
                        "INSERT INTO loyalty_activity (id, member_id, activity_type, description,
                                                       points_earned, created_at)
                         VALUES (gen_random_uuid(), $1, 'currency_redemption', $2, $3, NOW())",
                    )
                    .bind(member_id)
                    .bind(format!(
                        "{applied_units} {currency_name} applied to a US${:.2} bill",
                        bill_amount.unwrap_or(0.0)
                    ))
                    .bind(-(applied_units as i64))
                    .execute(&s.db)
                    .await;
                }
                Ok(None) => eprintln!(
                    "[loyalty] settlement skipped for {id}: balance changed under us, nothing debited"
                ),
                Err(e) => eprintln!("[loyalty] settlement failed for {id}: {e}"),
            }
        }
    }

    // Loyalty credit — native to Multi-Directory, at a rate the directory's admin controls. The
    // programme was resolved through the deal's directory above (network-wide for ZaarHub,
    // city-scoped otherwise). Best-effort by design: a missing programme, a missing visitor link or
    // a duplicate programme must never fail the redemption itself.
    let credited: Option<i32> = match (program_id, visitor_id, earned) {
        (Some(program_id), Some(visitor_id), earned) if earned > 0 => sqlx::query_scalar(
            r#"WITH ctx AS (
                   SELECT $2::uuid AS program_id, $3::uuid AS visitor_id, $4::uuid AS network_id
               ), ins AS (
                   INSERT INTO loyalty_members (id, program_id, visitor_account_id, points_balance,
                                                lifetime_points, member_since, last_activity_date, network_id)
                   SELECT gen_random_uuid(), ctx.program_id, ctx.visitor_id, $1, $1, NOW(),
                          CURRENT_DATE, ctx.network_id
                   FROM ctx
                   WHERE ctx.visitor_id IS NOT NULL
                   ON CONFLICT (program_id, visitor_account_id) DO UPDATE
                       SET points_balance = loyalty_members.points_balance + EXCLUDED.points_balance,
                           lifetime_points = loyalty_members.lifetime_points + EXCLUDED.lifetime_points,
                           last_activity_date = CURRENT_DATE
                   RETURNING id, points_balance
               ), act AS (
                   INSERT INTO loyalty_activity (id, member_id, activity_type, description,
                                                 points_earned, created_at)
                   SELECT gen_random_uuid(), ins.id, 'deal_redemption', $5, $1, NOW()
                   FROM ins
                   RETURNING member_id
               )
               SELECT ins.points_balance FROM ins"#,
        )
        .bind(earned)
        .bind(program_id)
        .bind(visitor_id)
        .bind(network_id)
        .bind(format!("Deal redeemed — {earned} {currency_name} earned"))
        .fetch_optional(&s.db)
        .await
        .unwrap_or_else(|e| {
            eprintln!("[loyalty] redemption credit skipped for {id}: {e}");
            None
        }),
        _ => None,
    };

    let mut out = json!({
        "status": "used",
        "loyalty": credited.map(|bal| json!({
            "points_earned": earned,
            "new_balance": bal,
        })),
        "earning": {
            "earn_rate": earn_rate,
            "earnable_spend": earnable_spend,
            "points_earned": earned,
            "excluded_free_item": excluded_free_item,
            "currency_name": currency_name,
        },
    });
    if requested_units > 0 {
        out["settlement"] = json!({
            "bill_amount": bill_amount,
            "requested_units": requested_units,
            "cap_pct": redemption_cap_pct,
            "cap_units": cap_units,
            "applied_units": applied_units,
            "capped": applied_units < requested_units,
            "balance_before": balance_before,
            "balance_after": balance_after,
            "units_per_dollar": UNITS_PER_DOLLAR,
            "value_usd": applied_units as f64 / UNITS_PER_DOLLAR,
            "currency_name": currency_name,
        });
    }

    Ok(Json(out))
}

/// GET /api/v1/deals/:id/redemptions — list all redemptions for a deal
pub async fn list_deal_redemptions(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    // Round 13 IDOR audit: redemption records carry customer identity + codes.
    assert_deal_admin(&s.db, &claims, id).await?;
    let redemptions =
        sqlx::query_as::<_, (Uuid, String, String, Option<DateTime<Utc>>, DateTime<Utc>)>(
            r#"SELECT id, redemption_code, status, used_at, created_at
           FROM deal_redemptions WHERE deal_id = $1
           ORDER BY created_at DESC"#,
        )
        .bind(id)
        .fetch_all(&s.db)
        .await?;

    let result: Vec<serde_json::Value> = redemptions
        .into_iter()
        .map(|r| {
            json!({
                "id": r.0,
                "code": r.1,
                "status": r.2,
                "used_at": r.3,
                "created_at": r.4
            })
        })
        .collect();

    Ok(Json(json!({"redemptions": result, "total": result.len()})))
}

/// GET /api/v1/deals/redemptions/expire — expire redemptions older than N days (default 30)
pub async fn expire_redemptions(
    State(s): State<AppState>,
    Query(q): Query<ExpireQuery>,
) -> ApiResult<impl IntoResponse> {
    let days = q.days.unwrap_or(30);
    let result = sqlx::query(
        "UPDATE deal_redemptions SET status = 'expired' WHERE status = 'active' AND created_at < NOW() - make_interval(days => $1)"
    )
    .bind(days as i32)
    .execute(&s.db)
    .await?;

    Ok(Json(json!({"expired": result.rows_affected()})))
}

#[derive(Debug, Deserialize)]
pub struct ExpireQuery {
    pub days: Option<i64>,
}

/// GET /api/v1/deals/:id/page — full deal detail page data with business + directory info
pub async fn get_deal_page(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let row = sqlx::query(
        r#"SELECT
            d.id, d.title, d.description, d.original_price, d.deal_price,
            d.discount_percent, d.currency, d.image_url, d.terms, d.fine_print,
            d.redemption_limit, d.redemption_count, d.status,
            d.directory_id, d.business_id,
            d.start_date, d.end_date, d.featured, d.zaarhub_featured,
            d.deal_type, d.coupon_code,
            d.page_template, d.accent_color, d.cta_color, d.cta_text,
            d.show_timer, d.gallery_images,
            d.rotation_schedule, d.rotation_order,
            d.created_at, d.updated_at,
            d.max_claims, d.claims_count,
            d.highlights,
            d.premium_features, d.redemption_type, d.booking_url, d.show_qr,
            d.per_user_limit,
            b.name AS business_name,
            b.address AS business_address,
            b.city AS business_city,
            b.state AS business_state,
            b.phone AS business_phone,
            b.website AS business_website,
            b.email AS business_email,
            b.description AS business_description,
            b.images AS business_images,
            b.latitude, b.longitude,
            b.rating, b.review_count,
            dc.name AS business_category,
            dc.slug AS business_category_slug,
            dir.slug AS directory_slug,
            dir.name AS directory_name,
            bv.status AS verification_status
        FROM deals d
        JOIN businesses b ON b.id = d.business_id
        LEFT JOIN directory_categories dc ON dc.id = b.category_id
        JOIN directories dir ON dir.id = d.directory_id
        LEFT JOIN business_verifications bv ON bv.business_id = b.id
        WHERE d.id = $1"#,
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Deal not found".into()))?;

    use sqlx::Row;
    let gallery: Option<serde_json::Value> = row.try_get("gallery_images").ok();
    let highlights: Option<serde_json::Value> = row.try_get("highlights").ok();
    let biz_images: Option<serde_json::Value> = row.try_get("business_images").ok();
    let biz_description: Option<String> = row.try_get("business_description").ok();
    let lat: Option<f64> = row.try_get("latitude").ok();
    let lng: Option<f64> = row.try_get("longitude").ok();
    let rating: Option<f64> = row.try_get("rating").ok();
    let review_count: Option<i32> = row.try_get("review_count").ok();
    let verification_status: Option<String> = row.try_get("verification_status").ok();
    let biz_city: Option<String> = row.try_get("business_city").ok();
    let biz_state: Option<String> = row.try_get("business_state").ok();

    // Extract first business image as logo_url if available
    let logo_url: Option<String> = biz_images.as_ref().and_then(|imgs| {
        imgs.as_array()
            .and_then(|arr| arr.first())
            .and_then(|v| v.as_str().map(String::from))
    });

    // Compute verified flag: true if verification_status is 'approved'
    let verified = verification_status
        .as_ref()
        .map(|s| s == "approved")
        .unwrap_or(false);

    let result = json!({
        "id": row.try_get::<Uuid, _>("id").ok(),
        "title": row.try_get::<String, _>("title").ok(),
        "description": row.try_get::<String, _>("description").ok(),
        "original_price": row.try_get::<String, _>("original_price").ok(),
        "deal_price": row.try_get::<String, _>("deal_price").ok(),
        "discount_percent": row.try_get::<i32, _>("discount_percent").ok(),
        "currency": row.try_get::<String, _>("currency").ok(),
        "image_url": row.try_get::<String, _>("image_url").ok(),
        "terms": row.try_get::<String, _>("terms").ok(),
        "fine_print": row.try_get::<String, _>("fine_print").ok(),
        "redemption_limit": row.try_get::<i32, _>("redemption_limit").ok(),
        "redemption_count": row.try_get::<i32, _>("redemption_count").ok(),
        "status": row.try_get::<String, _>("status").ok(),
        "directory_id": row.try_get::<Uuid, _>("directory_id").ok(),
        "business_id": row.try_get::<Uuid, _>("business_id").ok(),
        "start_date": row.try_get::<DateTime<Utc>, _>("start_date").ok(),
        "end_date": row.try_get::<DateTime<Utc>, _>("end_date").ok(),
        "featured": row.try_get::<bool, _>("featured").ok(),
        "zaarhub_featured": row.try_get::<bool, _>("zaarhub_featured").ok(),
        "deal_type": row.try_get::<String, _>("deal_type").ok(),
        "coupon_code": row.try_get::<String, _>("coupon_code").ok(),
        "page_template": row.try_get::<String, _>("page_template").ok(),
        "accent_color": row.try_get::<String, _>("accent_color").ok(),
        "cta_color": row.try_get::<String, _>("cta_color").ok(),
        "cta_text": row.try_get::<String, _>("cta_text").ok(),
        "show_timer": row.try_get::<bool, _>("show_timer").ok(),
        "gallery_images": gallery,
        "highlights": highlights,
        "rotation_schedule": row.try_get::<String, _>("rotation_schedule").ok(),
        "rotation_order": row.try_get::<i32, _>("rotation_order").ok(),
        "max_claims": row.try_get::<i32, _>("max_claims").ok(),
        "claims_count": row.try_get::<i32, _>("claims_count").ok(),
        "premium_features": row.try_get::<bool, _>("premium_features").ok().unwrap_or(false),
        "redemption_type": row.try_get::<String, _>("redemption_type").ok().unwrap_or_else(|| "code".to_string()),
        "booking_url": row.try_get::<String, _>("booking_url").ok(),
        "show_qr": row.try_get::<bool, _>("show_qr").ok().unwrap_or(false),
        "per_user_limit": row.try_get::<i32, _>("per_user_limit").ok(),
        "created_at": row.try_get::<DateTime<Utc>, _>("created_at").ok(),
        "updated_at": row.try_get::<DateTime<Utc>, _>("updated_at").ok(),
        "business_name": row.try_get::<String, _>("business_name").ok(),
        "business_address": row.try_get::<String, _>("business_address").ok(),
        "business_city": biz_city,
        "business_state": biz_state,
        "business_phone": row.try_get::<String, _>("business_phone").ok(),
        "business_website": row.try_get::<String, _>("business_website").ok(),
        "business_email": row.try_get::<String, _>("business_email").ok(),
        "business_description": biz_description,
        "business_category": row.try_get::<String, _>("business_category").ok(),
        "business_category_slug": row.try_get::<String, _>("business_category_slug").ok(),
        "directory_slug": row.try_get::<String, _>("directory_slug").ok(),
        "directory_name": row.try_get::<String, _>("directory_name").ok(),
        "logo_url": logo_url,
        "latitude": lat,
        "longitude": lng,
        "rating": rating,
        "review_count": review_count,
        "verified": verified,
    });

    Ok(Json(result))
}
