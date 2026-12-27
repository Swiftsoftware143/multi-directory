//! Editable franchise / big-chain blocklist (David 2026-12-27).
//!
//! Operator-guarded list/add/remove endpoints so the "no big chains" guardrail can grow from
//! the panel instead of a code release. Reads/writes `franchise_blocklist`; every mutation
//! refreshes the in-memory cache the guardrail (`utils::franchise`) reads, so a change takes
//! effect immediately without a restart.

use axum::{
    extract::{Query, State},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::json;

use crate::error::{ApiResult, AppError};
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct AddTerm {
    pub term: String,
}

#[derive(Debug, Deserialize)]
pub struct RemoveQuery {
    pub term: String,
}

/// GET /admin/franchise-blocklist — the current terms, alphabetical.
pub async fn list_blocklist(State(s): State<AppState>) -> ApiResult<impl IntoResponse> {
    let terms: Vec<String> =
        sqlx::query_scalar("SELECT term FROM franchise_blocklist ORDER BY term")
            .fetch_all(&s.db)
            .await?;
    let total = terms.len();
    Ok(Json(json!({ "terms": terms, "total": total })))
}

/// POST /admin/franchise-blocklist — add a term (trimmed + lowercased, idempotent).
pub async fn add_blocklist(
    State(s): State<AppState>,
    Json(body): Json<AddTerm>,
) -> ApiResult<impl IntoResponse> {
    let term = body.term.trim().to_lowercase();
    if term.is_empty() {
        return Err(AppError::Validation("term must not be empty".into()));
    }
    sqlx::query("INSERT INTO franchise_blocklist (term) VALUES ($1) ON CONFLICT (term) DO NOTHING")
        .bind(&term)
        .execute(&s.db)
        .await?;
    let total = crate::utils::franchise::reload_blocklist_cache(&s.db).await?;
    Ok(Json(json!({ "term": term, "added": true, "total": total })))
}

/// DELETE /admin/franchise-blocklist?term=... — remove a term.
pub async fn remove_blocklist(
    State(s): State<AppState>,
    Query(q): Query<RemoveQuery>,
) -> ApiResult<impl IntoResponse> {
    let term = q.term.trim().to_lowercase();
    sqlx::query("DELETE FROM franchise_blocklist WHERE term = $1")
        .bind(&term)
        .execute(&s.db)
        .await?;
    let total = crate::utils::franchise::reload_blocklist_cache(&s.db).await?;
    Ok(Json(
        json!({ "term": term, "removed": true, "total": total }),
    ))
}
