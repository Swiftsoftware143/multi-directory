//! Business Service Catalog — stage 5 booking services.
//!
//! Each business can list services/products that visitors can browse and book.
//! These are the per-business services (not the directory-level service_prices).

use axum::{
    extract::{Extension, Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::auth::middleware::{is_business_owner, is_super_admin};
use crate::auth::models::Claims;
use crate::error::{ApiResult, AppError};
use crate::handlers::tenant_scope::assert_business_admin;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct ServicesQuery {
    pub business_id: Option<Uuid>,
    pub directory_id: Option<Uuid>,
    pub category: Option<String>,
    pub active_only: Option<bool>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct BusinessServiceRow {
    pub id: Uuid,
    pub business_id: Uuid,
    pub directory_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub price: Option<rust_decimal::Decimal>,
    pub currency: String,
    pub duration_minutes: Option<i32>,
    pub category: Option<String>,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateServiceRequest {
    pub business_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub price: Option<rust_decimal::Decimal>,
    pub currency: Option<String>,
    pub duration_minutes: Option<i32>,
    pub category: Option<String>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateServiceRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub price: Option<rust_decimal::Decimal>,
    pub currency: Option<String>,
    pub duration_minutes: Option<i32>,
    pub category: Option<String>,
    pub is_active: Option<bool>,
    pub sort_order: Option<i32>,
}

/// GET /api/v1/services — list services for a business
///
/// Query params:
/// - business_id (optional): filter by business
/// - directory_id (optional): filter by directory
/// - category (optional): filter by category
/// - active_only (optional, default true): only active services
pub async fn list_services(
    State(s): State<AppState>,
    Query(query): Query<ServicesQuery>,
) -> ApiResult<impl IntoResponse> {
    // `sqlx::QueryBuilder` owns the `$N` numbering, so the statement and its WHERE clause are
    // never assembled as text (gate rule 5d). The ids bind as UUID: `business_services.business_id`
    // and `.directory_id` are uuid columns, so binding them as TEXT made Postgres refuse the
    // comparison (`operator does not exist: uuid = text`) and every filtered list answered 500.
    let mut qb = sqlx::QueryBuilder::<sqlx::Postgres>::new(
        "SELECT id, business_id, directory_id, name, description, price, currency, \
         duration_minutes, category, is_active, sort_order, created_at, updated_at \
         FROM business_services",
    );
    let mut first = true;

    if let Some(biz_id) = query.business_id {
        qb.push(if first { " WHERE " } else { " AND " });
        qb.push("business_id = ").push_bind(biz_id);
        first = false;
    }
    if let Some(dir_id) = query.directory_id {
        qb.push(if first { " WHERE " } else { " AND " });
        qb.push("directory_id = ").push_bind(dir_id);
        first = false;
    }
    if let Some(ref cat) = query.category {
        qb.push(if first { " WHERE " } else { " AND " });
        qb.push("category = ").push_bind(cat.clone());
        first = false;
    }
    let active_only = query.active_only.unwrap_or(true);
    if active_only {
        qb.push(if first { " WHERE " } else { " AND " });
        qb.push("is_active = true");
    }

    qb.push(" ORDER BY sort_order, name");

    let services = qb
        .build_query_as::<BusinessServiceRow>()
        .fetch_all(&s.db)
        .await?;

    Ok(Json(json!({
        "success": true,
        "services": services,
    })))
}

/// GET /api/v1/services/:id — get a single service
pub async fn get_service(
    State(s): State<AppState>,
    Path(service_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let service = sqlx::query_as::<_, BusinessServiceRow>(
        "SELECT id, business_id, directory_id, name, description, price, currency, \
         duration_minutes, category, is_active, sort_order, created_at, updated_at \
         FROM business_services WHERE id = $1",
    )
    .bind(service_id)
    .fetch_optional(&s.db)
    .await?
    .ok_or(AppError::NotFound("Service not found".to_string()))?;

    Ok(Json(json!({ "success": true, "service": service })))
}

/// POST /api/v1/services — create a new service for a business
///
/// Requires business_owner or admin role.
pub async fn create_service(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<CreateServiceRequest>,
) -> ApiResult<impl IntoResponse> {
    if req.name.trim().is_empty() {
        return Err(AppError::Validation("name is required".to_string()));
    }

    // Verify authorization
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

    let is_authorized = if is_super_admin(&claims) {
        true
    } else if is_business_owner(&claims) {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM claimed_businesses WHERE business_id = $1 AND user_id = $2 AND is_active = true"
        )
        .bind(req.business_id)
        .bind(user_id)
        .fetch_one(&s.db)
        .await?;
        count > 0
    } else {
        false
    };

    if !is_authorized {
        return Err(AppError::Forbidden(
            "Not authorized to manage this business's services".to_string(),
        ));
    }

    // Get directory_id from business
    // t_959ee844: NULLABLE directory_id, T not Option -> a NULL row 500d before the insert.
    let directory_id: Uuid = sqlx::query_scalar(
        "SELECT directory_id FROM businesses WHERE id = $1 AND directory_id IS NOT NULL",
    )
    .bind(req.business_id)
    .fetch_optional(&s.db)
    .await?
    .ok_or(AppError::NotFound("Business not found".to_string()))?;

    let row = sqlx::query_as::<_, BusinessServiceRow>(
        r#"INSERT INTO business_services (business_id, directory_id, name, description, price, currency, duration_minutes, category, sort_order)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
           RETURNING id, business_id, directory_id, name, description, price, currency,
                     duration_minutes, category, is_active, sort_order, created_at, updated_at"#
    )
    .bind(req.business_id)
    .bind(directory_id)
    .bind(&req.name)
    .bind(&req.description)
    .bind(req.price)
    .bind(req.currency.unwrap_or_else(|| "USD".to_string()))
    .bind(req.duration_minutes)
    .bind(&req.category)
    .bind(req.sort_order.unwrap_or(0))
    .fetch_one(&s.db)
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "success": true, "service": row })),
    ))
}

/// PUT /api/v1/services/:id — update a service
pub async fn update_service(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(service_id): Path<Uuid>,
    Json(req): Json<UpdateServiceRequest>,
) -> ApiResult<impl IntoResponse> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

    // Get business_id for verification
    let biz_id: Option<(Uuid,)> =
        sqlx::query_as("SELECT business_id FROM business_services WHERE id = $1")
            .bind(service_id)
            .fetch_optional(&s.db)
            .await?;

    let (business_id,) = biz_id.ok_or(AppError::NotFound("Service not found".to_string()))?;

    let is_authorized = if is_super_admin(&claims) {
        true
    } else if is_business_owner(&claims) {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM claimed_businesses WHERE business_id = $1 AND user_id = $2 AND is_active = true"
        )
        .bind(business_id)
        .bind(user_id)
        .fetch_one(&s.db)
        .await?;
        count > 0
    } else {
        false
    };

    if !is_authorized {
        return Err(AppError::Forbidden(
            "Not authorized to update this service".to_string(),
        ));
    }

    sqlx::query(
        r#"UPDATE business_services
           SET name = COALESCE($1, name),
               description = COALESCE($2, description),
               price = COALESCE($3, price),
               currency = COALESCE($4, currency),
               duration_minutes = COALESCE($5, duration_minutes),
               category = COALESCE($6, category),
               is_active = COALESCE($7, is_active),
               sort_order = COALESCE($8, sort_order)
           WHERE id = $9"#,
    )
    .bind(&req.name)
    .bind(&req.description)
    .bind(req.price)
    .bind(&req.currency)
    .bind(req.duration_minutes)
    .bind(&req.category)
    .bind(req.is_active)
    .bind(req.sort_order)
    .bind(service_id)
    .execute(&s.db)
    .await?;

    let updated = sqlx::query_as::<_, BusinessServiceRow>(
        "SELECT id, business_id, directory_id, name, description, price, currency, \
         duration_minutes, category, is_active, sort_order, created_at, updated_at \
         FROM business_services WHERE id = $1",
    )
    .bind(service_id)
    .fetch_one(&s.db)
    .await?;

    Ok(Json(json!({ "success": true, "service": updated })))
}

/// DELETE /api/v1/services/:id — soft-delete (set inactive) a service
pub async fn delete_service(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(service_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

    let biz_id: Option<(Uuid,)> =
        sqlx::query_as("SELECT business_id FROM business_services WHERE id = $1")
            .bind(service_id)
            .fetch_optional(&s.db)
            .await?;

    let (business_id,) = biz_id.ok_or(AppError::NotFound("Service not found".to_string()))?;

    let is_authorized = if is_super_admin(&claims) {
        true
    } else if is_business_owner(&claims) {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM claimed_businesses WHERE business_id = $1 AND user_id = $2 AND is_active = true"
        )
        .bind(business_id)
        .bind(user_id)
        .fetch_one(&s.db)
        .await?;
        count > 0
    } else {
        false
    };

    if !is_authorized {
        return Err(AppError::Forbidden(
            "Not authorized to delete this service".to_string(),
        ));
    }

    sqlx::query("UPDATE business_services SET is_active = false WHERE id = $1")
        .bind(service_id)
        .execute(&s.db)
        .await?;

    Ok(Json(
        json!({ "success": true, "message": "Service deleted" }),
    ))
}

/// GET /api/v1/businesses/:business_id/services — list services for a business
///
/// Public endpoint (no auth required). Returns only active services.
pub async fn list_services_for_business(
    State(s): State<AppState>,
    Path(business_id): Path<Uuid>,
    Extension(claims): Extension<Claims>,
) -> ApiResult<impl IntoResponse> {
    // Tenant isolation: services belong to a business, which belongs to a tenant.
    assert_business_admin(&s.db, &claims, business_id).await?;
    let services = sqlx::query_as::<_, BusinessServiceRow>(
        r#"SELECT id, business_id, directory_id, name, description, price, currency,
                  duration_minutes, category, is_active, sort_order, created_at, updated_at
           FROM business_services
           WHERE business_id = $1 AND is_active = true
           ORDER BY sort_order, name"#,
    )
    .bind(business_id)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(json!({
        "success": true,
        "business_id": business_id,
        "services": services,
    })))
}
