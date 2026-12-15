//! Per-account Legal Library — David fleet standard 2026-12-15 (bus seq 6104).
//!
//! Store once / inherit / per-item override. Multi-Directory's "account" is a DIRECTORY
//! (a city): each directory stores its privacy policy, terms of service and listing rules
//! ONCE in `legal_documents` (keyed `(account_id, doc_key)`). A business listing inherits the
//! directory default and may carry a per-item override (`businesses.listing_rules_override`).
//! Resolution order: item override → directory default → brand default (`zaarhub_legal_pages`)
//! → empty. Editing the directory default is one UPDATE on one row, so every non-overridden
//! item reflects it immediately.

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

use crate::error::{ApiResult, AppError};
use crate::AppState;

/// The three MD doc kinds. Text keys on purpose — a new doc kind needs no enum migration.
pub const DOC_KEYS: [&str; 3] = ["privacy_policy", "terms_of_service", "listing_rules"];

/// doc_key → shared-page slug (and back). The two known mappings + identity fallback.
pub fn doc_key_to_slug(key: &str) -> &str {
    match key {
        "privacy_policy" => "privacy",
        "terms_of_service" => "terms",
        "listing_rules" => "listing-rules",
        other => other,
    }
}

pub fn slug_to_doc_key(slug: &str) -> &str {
    match slug {
        "privacy" => "privacy_policy",
        "terms" => "terms_of_service",
        "listing-rules" => "listing_rules",
        other => other,
    }
}

/// A default title per doc kind, so a never-configured document still renders a heading.
pub fn default_title(doc_key: &str) -> &'static str {
    match doc_key {
        "privacy_policy" => "Privacy Policy",
        "terms_of_service" => "Terms of Service",
        "listing_rules" => "Listing Rules",
        _ => "Legal",
    }
}

/// A resolved legal document — the single shape every surface (pop-up, shared page, API,
/// MCP) reads, so they can never disagree.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ResolvedLegal {
    pub doc_key: String,
    pub slug: String,
    pub title: String,
    pub body: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ack_line: Option<String>,
    /// `override` | `account_default` | `brand_default` | `empty`
    pub source: &'static str,
    pub version: i32,
}

impl ResolvedLegal {
    /// The empty/unset document for a doc key — the "no text yet" shape every surface agrees on.
    pub fn empty(doc_key: &str) -> Self {
        ResolvedLegal {
            doc_key: doc_key.to_string(),
            slug: doc_key_to_slug(doc_key).to_string(),
            title: default_title(doc_key).to_string(),
            body: String::new(),
            ack_line: None,
            source: "empty",
            version: 0,
        }
    }
}

/// Resolve legal text for a directory + doc_key, honouring an optional item override.
/// Order: item override → directory default → brand default → empty (never another
/// account's text, never a code constant).
pub async fn resolve(
    db: &sqlx::PgPool,
    directory_id: Uuid,
    doc_key: &str,
    item_override: Option<&str>,
) -> Result<ResolvedLegal, AppError> {
    let slug = doc_key_to_slug(doc_key).to_string();
    let ctx = crate::merge_fields::MergeContext::for_network(db).await;

    // 1 ── item override (an explicitly overridden item is the item's own text).
    if let Some(body) = item_override {
        let body = body.trim();
        if !body.is_empty() {
            return Ok(ResolvedLegal {
                doc_key: doc_key.to_string(),
                slug,
                title: default_title(doc_key).to_string(),
                body: crate::merge_fields::render(body, &ctx).text,
                ack_line: None,
                source: "override",
                version: 0,
            });
        }
    }

    // 2 ── directory default (the account's own row).
    let dir_row = sqlx::query(
        "SELECT title, body, ack_line, version FROM legal_documents \
         WHERE account_id = $1 AND doc_key = $2",
    )
    .bind(directory_id)
    .bind(doc_key)
    .fetch_optional(db)
    .await?;
    if let Some(r) = dir_row {
        return Ok(ResolvedLegal {
            doc_key: doc_key.to_string(),
            slug,
            title: crate::merge_fields::render(
                &r.try_get::<String, _>("title").unwrap_or_default(),
                &ctx,
            )
            .text,
            body: crate::merge_fields::render(
                &r.try_get::<String, _>("body").unwrap_or_default(),
                &ctx,
            )
            .text,
            ack_line: r.try_get::<Option<String>, _>("ack_line").unwrap_or(None),
            source: "account_default",
            version: r.try_get::<i32, _>("version").unwrap_or(1),
        });
    }

    // 3 ── brand default (the platform's shared page for this doc kind, if published).
    let brand_row = sqlx::query(
        "SELECT title, content FROM zaarhub_legal_pages \
         WHERE slug = $1 AND tenant_id = $2 AND is_published = true",
    )
    .bind(&slug)
    .bind(crate::system_tenant::system_tenant_uuid())
    .fetch_optional(db)
    .await?;
    if let Some(r) = brand_row {
        return Ok(ResolvedLegal {
            doc_key: doc_key.to_string(),
            slug,
            title: crate::merge_fields::render(
                &r.try_get::<String, _>("title").unwrap_or_default(),
                &ctx,
            )
            .text,
            body: crate::merge_fields::render(
                &r.try_get::<String, _>("content").unwrap_or_default(),
                &ctx,
            )
            .text,
            ack_line: None,
            source: "brand_default",
            version: 0,
        });
    }

    // 4 ── empty/unset.
    Ok(ResolvedLegal {
        doc_key: doc_key.to_string(),
        slug,
        title: default_title(doc_key).to_string(),
        body: String::new(),
        ack_line: None,
        source: "empty",
        version: 0,
    })
}

/// Resolve the directory an ADMIN caller may manage. The operator (`super_admin`) may pass any
/// `directory_id`; a tenant-scoped admin may manage only a directory their tenant owns. A
/// foreign directory answers 404 (never 403), per the tenant_scope IDOR convention.
async fn resolve_admin_directory(
    db: &sqlx::PgPool,
    headers: &HeaderMap,
    jwt_secret: &str,
    directory_id: Uuid,
) -> Result<Uuid, AppError> {
    let claims = crate::handlers::tenant_scope::claims_from_headers(headers, jwt_secret)?;
    if crate::handlers::tenant_scope::is_platform_operator(&claims) {
        return Ok(directory_id);
    }
    let tid = crate::handlers::tenant_scope::caller_tenant(&claims)?;
    let owns = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM directories d JOIN users u ON u.id = d.owner_id \
         WHERE d.id = $1 AND u.tenant_id = $2)",
    )
    .bind(directory_id)
    .bind(tid)
    .fetch_one(db)
    .await?;
    if owns {
        Ok(directory_id)
    } else {
        Err(AppError::NotFound("directory not found".into()))
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Handlers
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct LegalLibraryQuery {
    pub directory_id: Option<Uuid>,
}

#[derive(Deserialize)]
pub struct ResolvedQuery {
    pub directory_id: Option<Uuid>,
    pub doc_key: String,
}

/// GET /api/v1/zaarhub/admin/legal-library — list an account's three defaults.
/// Synthesises an empty row for a never-configured doc kind so the admin console always shows
/// all three, and a blank body means "inherit the brand default".
pub async fn list_legal_library(
    State(state): State<AppState>,
    Query(q): Query<LegalLibraryQuery>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    let directory_id = q
        .directory_id
        .ok_or_else(|| AppError::BadRequest("directory_id is required".into()))?;
    let dir = resolve_admin_directory(&state.db, &headers, &state.config.jwt_secret, directory_id)
        .await?;

    let rows = sqlx::query(
        "SELECT doc_key, title, body, ack_line, version, updated_at FROM legal_documents \
         WHERE account_id = $1 ORDER BY doc_key",
    )
    .bind(dir)
    .fetch_all(&state.db)
    .await?;

    // Map existing rows by doc_key; then emit the three known keys in a stable order.
    let mut by_key = std::collections::HashMap::new();
    for r in &rows {
        let key: String = r.try_get::<String, _>("doc_key").unwrap_or_default();
        by_key.insert(key.clone(), r);
    }
    let documents: Vec<Value> = DOC_KEYS
        .iter()
        .map(|&key| {
            let (title, body, ack_line, version, updated_at) = match by_key.get(key) {
                Some(r) => (
                    r.try_get::<String, _>("title").unwrap_or_default(),
                    r.try_get::<String, _>("body").unwrap_or_default(),
                    r.try_get::<Option<String>, _>("ack_line").unwrap_or(None),
                    r.try_get::<i32, _>("version").unwrap_or(1),
                    r.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>("updated_at")
                        .unwrap_or_default(),
                ),
                None => (default_title(key).to_string(), String::new(), None, 0, None),
            };
            json!({
                "doc_key": key,
                "slug": doc_key_to_slug(key),
                "title": title,
                "body": body,
                "ack_line": ack_line,
                "version": version,
                "updated_at": updated_at,
            })
        })
        .collect();

    Ok(Json(
        json!({ "account_id": dir.to_string(), "documents": documents }),
    ))
}

#[derive(Deserialize)]
pub struct SetLegalDocumentPayload {
    pub title: Option<String>,
    pub body: Option<String>,
    pub ack_line: Option<String>,
}

/// PUT /api/v1/zaarhub/admin/legal-library/:doc_key — create or update an account default.
/// One UPSERT on one row; `version` increments so a consumer can detect the change.
pub async fn set_legal_document(
    State(state): State<AppState>,
    Path(doc_key): Path<String>,
    Query(q): Query<LegalLibraryQuery>,
    headers: HeaderMap,
    Json(payload): Json<SetLegalDocumentPayload>,
) -> ApiResult<Json<Value>> {
    if !DOC_KEYS.contains(&doc_key.as_str()) {
        return Err(AppError::BadRequest(format!(
            "unknown doc_key `{doc_key}`; allowed: {}",
            DOC_KEYS.join(", ")
        )));
    }
    let directory_id = q
        .directory_id
        .ok_or_else(|| AppError::BadRequest("directory_id is required".into()))?;
    let dir = resolve_admin_directory(&state.db, &headers, &state.config.jwt_secret, directory_id)
        .await?;

    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &state.config.jwt_secret)?;
    let updated_by = crate::handlers::tenant_scope::caller_user(&claims).ok();

    let title = payload
        .title
        .unwrap_or_else(|| default_title(&doc_key).to_string());
    let body = payload.body.unwrap_or_default();
    let ack_line = payload.ack_line;

    let row = sqlx::query(
        "INSERT INTO legal_documents (account_id, doc_key, title, body, ack_line, version, updated_by) \
         VALUES ($1, $2, $3, $4, $5, 1, $6) \
         ON CONFLICT (account_id, doc_key) DO UPDATE SET \
            title = EXCLUDED.title, body = EXCLUDED.body, ack_line = EXCLUDED.ack_line, \
            version = legal_documents.version + 1, updated_by = EXCLUDED.updated_by, updated_at = now() \
         RETURNING version, updated_at",
    )
    .bind(dir)
    .bind(&doc_key)
    .bind(&title)
    .bind(&body)
    .bind(&ack_line)
    .bind(updated_by)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({
        "account_id": dir.to_string(),
        "doc_key": doc_key,
        "slug": doc_key_to_slug(&doc_key),
        "title": title,
        "body": body,
        "ack_line": ack_line,
        "version": row.try_get::<i32, _>("version").unwrap_or(1),
        "updated_at": row.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>("updated_at").unwrap_or_default(),
        "updated": true,
    })))
}

/// GET /api/v1/zaarhub/legal/resolved — public read of the resolved legal text for a directory
/// + doc kind. Serves published text only (the directory default, or the brand default beneath
/// it); never a draft.
pub async fn resolved_legal(
    State(state): State<AppState>,
    Query(q): Query<ResolvedQuery>,
) -> ApiResult<Json<Value>> {
    let directory_id = q
        .directory_id
        .ok_or_else(|| AppError::BadRequest("directory_id is required".into()))?;
    let resolved = resolve(&state.db, directory_id, &q.doc_key, None).await?;
    Ok(Json(json!({
        "directory_id": directory_id.to_string(),
        "doc_key": resolved.doc_key,
        "slug": resolved.slug,
        "title": resolved.title,
        "body": resolved.body,
        "ack_line": resolved.ack_line,
        "source": resolved.source,
        "version": resolved.version,
    })))
}

/// GET /api/v1/zaarhub/businesses/:id/legal — public resolved legal for an item (a business
/// listing), applying its `listing_rules_override` when present.
pub async fn resolved_business_legal(
    State(state): State<AppState>,
    Path(business_id): Path<Uuid>,
    Query(q): Query<ResolvedQuery>,
) -> ApiResult<Json<Value>> {
    let row =
        sqlx::query("SELECT directory_id, listing_rules_override FROM businesses WHERE id = $1")
            .bind(business_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("business not found".into()))?;

    let directory_id: Option<Uuid> = row.try_get("directory_id").unwrap_or(None);
    let Some(directory_id) = directory_id else {
        return Ok(Json(json!({
            "business_id": business_id.to_string(),
            "doc_key": q.doc_key,
            "slug": doc_key_to_slug(&q.doc_key),
            "title": default_title(&q.doc_key),
            "body": "",
            "ack_line": null,
            "source": "empty",
            "version": 0,
        })));
    };
    let item_override: Option<String> = row.try_get("listing_rules_override").unwrap_or(None);

    let resolved = resolve(
        &state.db,
        directory_id,
        &q.doc_key,
        item_override.as_deref(),
    )
    .await?;

    Ok(Json(json!({
        "business_id": business_id.to_string(),
        "directory_id": directory_id.to_string(),
        "doc_key": resolved.doc_key,
        "slug": resolved.slug,
        "title": resolved.title,
        "body": resolved.body,
        "ack_line": resolved.ack_line,
        "source": resolved.source,
        "version": resolved.version,
    })))
}
