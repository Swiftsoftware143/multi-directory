use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

use crate::error::{ApiResult, AppError};
use crate::AppState;

#[derive(Debug, Serialize, FromRow)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub directory_id: Option<Uuid>,
    pub image_url: Option<String>,
}

pub async fn list_all_categories(State(s): State<AppState>) -> ApiResult<Json<Vec<Category>>> {
    let cats = sqlx::query_as::<_, Category>(
        "SELECT c.id, c.name, c.slug, c.directory_id, \
                CASE WHEN img.slug IS NULL THEN NULL \
                     ELSE '/api/v1/category-image/' || c.slug END AS image_url \
           FROM directory_categories c \
           LEFT JOIN category_images img ON img.slug = c.slug \
         ORDER BY c.name",
    )
    .fetch_all(&s.db)
    .await?;

    Ok(Json(cats))
}

/// GET /api/v1/category-image/:slug — the official visual for a category tile. Bytes are stored
/// in `category_images` and served publicly (no auth) so the website and the mobile app both
/// render the same art from one source.
pub async fn serve_category_image(
    State(s): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    let row: Option<(String, Vec<u8>)> =
        sqlx::query_as("SELECT content_type, bytes FROM category_images WHERE slug = $1")
            .bind(&slug)
            .fetch_optional(&s.db)
            .await?;

    let Some((content_type, bytes)) = row else {
        return Err(AppError::NotFound("Category image".into()));
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
        .body(Body::from(bytes))
        .map_err(|e| AppError::Internal(format!("could not build the image response: {e}")))
}
