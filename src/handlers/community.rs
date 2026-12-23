//! Community layer (David, 2026-12-23) — the hyperlocal feed + neighbor Q&A.
//!
//! The missing Nextdoor-style layer: residents ask the neighbourhood, recommend businesses, and
//! a geographic feed mixes it together. Moderation-first — every resident post lands `pending`
//! and is published by a directory lead/operator; a business's own announcement is live
//! immediately. Nothing goes public unmoderated.

use crate::auth::models::Claims;
use crate::error::{ApiResult, AppError};
use crate::handlers::tenant_scope::{
    assert_directory_admin_by_slug, claims_from_headers, directory_id_by_slug,
};
use crate::handlers::visitors::extract_visitor_id_optional;
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use uuid::Uuid;

fn claims_of(s: &AppState, headers: &HeaderMap) -> Result<Claims, AppError> {
    claims_from_headers(headers, &s.config.jwt_secret)
}

#[derive(Deserialize)]
pub struct NewPost {
    kind: String,
    #[serde(default)]
    title: String,
    body: String,
    #[serde(default)]
    topic: Option<String>,
    #[serde(default)]
    business_id: Option<Uuid>,
}

/// POST /directories/:slug/community/posts — a resident posts (question / recommendation /
/// update). Lands pending for moderation. The author is the signed-in visitor.
pub async fn create_post(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Json(b): Json<NewPost>,
) -> ApiResult<Json<Value>> {
    let visitor_id = extract_visitor_id_optional(&headers, &s.config.jwt_secret)
        .ok_or(AppError::Unauthorized)?;
    let directory_id = directory_id_by_slug(&s.db, &slug).await?;
    const KINDS: [&str; 3] = ["question", "recommendation", "update"];
    if !KINDS.contains(&b.kind.as_str()) {
        return Err(AppError::Validation(
            "kind must be question, recommendation or update".into(),
        ));
    }
    let body = b.body.trim().to_string();
    if body.is_empty() || body.len() > 2000 {
        return Err(AppError::Validation(
            "Post must be between 1 and 2000 characters".into(),
        ));
    }
    // A recommendation must name the business it endorses.
    if b.kind == "recommendation" && b.business_id.is_none() {
        return Err(AppError::Validation(
            "A recommendation must name the business".into(),
        ));
    }
    // The author's display name (first name or email prefix — no full email leak).
    let name: String = sqlx::query_scalar(
        "SELECT COALESCE(NULLIF(first_name,''), split_part(email,'@',1)) FROM visitor_accounts WHERE id = $1",
    )
    .bind(visitor_id)
    .fetch_optional(&s.db)
    .await?
    .unwrap_or_else(|| "A neighbor".to_string());

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO community_posts (directory_id, author_kind, author_id, author_name, business_id, kind, topic, title, body, status)
         VALUES ($1, 'visitor', $2, $3, $4, $5, $6, $7, $8, 'pending')
         RETURNING id",
    )
    .bind(directory_id)
    .bind(visitor_id)
    .bind(&name)
    .bind(b.business_id)
    .bind(&b.kind)
    .bind(b.topic.as_deref().map(str::trim).filter(|t| !t.is_empty()))
    .bind(b.title.trim())
    .bind(&body)
    .fetch_one(&s.db)
    .await?;

    Ok(Json(json!({"id": id, "status": "pending"})))
}

/// GET /directories/:slug/community/feed — the public hyperlocal feed: published community
/// posts + upcoming events + recent deals, newest first. Public (a logged-out resident and a
/// crawler must see it).
pub async fn list_feed(
    State(s): State<AppState>,
    Path(slug): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    let directory_id = directory_id_by_slug(&s.db, &slug).await?;
    let kind = params
        .get("kind")
        .map(|k| k.as_str())
        .filter(|k| !k.is_empty());
    let topic = params
        .get("topic")
        .map(|t| t.as_str())
        .filter(|t| !t.is_empty());
    let limit: i64 = params
        .get("limit")
        .and_then(|l| l.parse().ok())
        .unwrap_or(50)
        .clamp(1, 200);

    let posts: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(p) || jsonb_build_object(
             'business', (SELECT to_jsonb(b) FROM businesses b WHERE b.id = p.business_id)
         ) ORDER BY p.published_at DESC NULLS LAST, p.created_at DESC), '[]')
         FROM community_posts p
         WHERE p.directory_id = $1 AND p.status = 'published'
           AND ($2::text IS NULL OR p.kind = $2)
           AND ($3::text IS NULL OR lower(p.topic) = lower($3))
         LIMIT $4",
    )
    .bind(directory_id)
    .bind(kind)
    .bind(topic)
    .bind(limit)
    .fetch_one(&s.db)
    .await?;

    // The same feed also carries the directory's upcoming events and live deals, so a resident
    // gets "what's happening here" in one scroll.
    let events: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(e) ORDER BY e.event_date ASC), '[]')
         FROM community_events e WHERE e.directory_id = $1 AND e.event_date >= now() LIMIT 10",
    )
    .bind(directory_id)
    .fetch_one(&s.db)
    .await?;
    let deals: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(d) ORDER BY d.created_at DESC), '[]')
         FROM deals d WHERE d.directory_id = $1 AND d.is_active = true LIMIT 10",
    )
    .bind(directory_id)
    .fetch_one(&s.db)
    .await?;

    Ok(Json(json!({
        "posts": posts,
        "events": events,
        "deals": deals,
    })))
}

// ── Moderation ───────────────────────────────────────────────────────────────

/// GET /admin/community/posts?directory_id=&status= — the moderation queue.
pub async fn list_moderation(
    State(s): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    let directory_id = match params.get("directory_id") {
        Some(d) => {
            Uuid::parse_str(d).map_err(|_| AppError::BadRequest("bad directory_id".into()))?
        }
        None => return Err(AppError::BadRequest("directory_id is required".into())),
    };
    // The directory admin (or operator) moderates their own directory's posts.
    let dir = sqlx::query_scalar::<_, String>("SELECT slug FROM directories WHERE id = $1")
        .bind(directory_id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("directory not found".into()))?;
    assert_directory_admin_by_slug(&s.db, &claims, &dir).await?;

    let status = params
        .get("status")
        .map(|s| s.as_str())
        .unwrap_or("pending");
    let rows: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(p) ORDER BY p.created_at ASC), '[]')
         FROM community_posts p WHERE p.directory_id = $1 AND p.status = $2 LIMIT 200",
    )
    .bind(directory_id)
    .bind(status)
    .fetch_one(&s.db)
    .await?;
    Ok(Json(rows))
}

#[derive(Deserialize)]
pub struct Moderate {
    action: String,
}

/// POST /admin/community/posts/:id/moderate — publish or reject a pending post.
pub async fn moderate(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(b): Json<Moderate>,
) -> ApiResult<Json<Value>> {
    let claims = claims_of(&s, &headers)?;
    let (directory_id, author_kind): (Uuid, String) =
        sqlx::query_as("SELECT directory_id, author_kind FROM community_posts WHERE id = $1")
            .bind(id)
            .fetch_optional(&s.db)
            .await?
            .ok_or_else(|| AppError::NotFound("post not found".into()))?;
    let dir = sqlx::query_scalar::<_, String>("SELECT slug FROM directories WHERE id = $1")
        .bind(directory_id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("directory not found".into()))?;
    assert_directory_admin_by_slug(&s.db, &claims, &dir).await?;

    // A business's own announcement can be published by the business; residents always wait.
    // `delete` hard-removes a violating post (it does not linger anywhere); `publish`/`reject`
    // move it between statuses.
    if b.action == "delete" {
        sqlx::query("DELETE FROM community_posts WHERE id = $1")
            .bind(id)
            .execute(&s.db)
            .await?;
        let _ = author_kind;
        return Ok(Json(json!({"ok": true, "status": "deleted"})));
    }
    let new_status = match b.action.as_str() {
        "publish" => "published",
        "reject" => "rejected",
        _ => {
            return Err(AppError::Validation(
                "action must be publish, reject or delete".into(),
            ))
        }
    };
    sqlx::query(
        "UPDATE community_posts SET status = $2, reviewed_by = $3, reviewed_at = now(),
         published_at = CASE WHEN $2 = 'published' THEN now() ELSE published_at END
         WHERE id = $1",
    )
    .bind(id)
    .bind(new_status)
    .bind(&claims.sub)
    .execute(&s.db)
    .await?;
    let _ = author_kind;
    Ok(Json(json!({"ok": true, "status": new_status})))
}
