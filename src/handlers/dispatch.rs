//! CoreSwift dispatch doors — the directory side (Builds' lane).
//!
//! CoreSwift owns the jobs; Multi-Directory is a SPOKE that creates a job from a
//! booking and watches it move through the status machine (booked -> assigned ->
//! accepted -> en_route -> in_progress -> done -> paid) via CoreSwift's outbound
//! `job.status_changed` webhook.
//!
//! This module is the HTTP surface the "Best of" admin tab drives, plus the inbound
//! webhook receiver:
//!
//!   * GET  /integrations/coreswift/dispatch/niches        — the 15 Neighbor niches
//!     with their category-created state and the "Best of" umbrella badge.
//!   * GET  /integrations/coreswift/dispatch/contractors   — the subcontractor list
//!     (live call; OFF answers empty/503 → "not switched on yet").
//!   * GET  /integrations/coreswift/dispatch/contractors/:id — one subcontractor
//!     with their work numbers (jobs given / finished / mean rating, null until rated).
//!   * GET  /integrations/coreswift/dispatch/contractors/:id/jobs — that
//!     subcontractor's jobs, newest first, same shape as the job screen.
//!   * GET  /integrations/coreswift/dispatch/jobs          — the LOCAL dispatch queue
//!     (jobs this directory created + status events received; CoreSwift has no list).
//!   * POST /integrations/coreswift/dispatch/jobs          — create a job from a
//!     booking (idempotent per booking id, both here and on CoreSwift).
//!   * GET  /integrations/coreswift/dispatch/jobs/:id      — one job's live status.
//!   * POST /webhooks/coreswift/job-status-changed         — the inbound webhook
//!     CoreSwift registers for `job.status_changed` (public; machine-only).
//!
//! Directory-admin scoped (same rule as the entity sync routes): the caller must be
//! the platform operator, the directory's owner tenant, or the owning network's
//! tenant — otherwise a 404, never a 403.

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use std::collections::HashMap;
use uuid::Uuid;

use crate::coreswift::{
    create_job as cs_create_job, get_contractor as cs_get_contractor,
    get_contractor_jobs as cs_get_contractor_jobs, get_job as cs_get_job,
    list_contractors as cs_list_contractors, resolve_lead_conn, DispatchOutcome,
};
use crate::error::{ApiResult, AppError};
use crate::handlers::tenant_scope::{assert_directory_admin, caller_tenant, claims_from_headers};
use crate::AppState;

/// The 15 Neighbor niches (the data the "Best of" tab lists), in the order David
/// laid them out. `umbrella_brand` is the "Best of" umbrella brand from migration 262
/// (NeighborValet/Wash/Haul/Flow/Build/Shine/Turf/Fix); the five with a category
/// created (migration 263) are the launched ones.
const NEIGHBOR_NICHES: &[(&str, &str, &str, Option<&str>)] = &[
    ("Trash Valet", "trash-valet", "🗑️", Some("NeighborValet")),
    (
        "Pressure Washing",
        "pressure-washing",
        "💦",
        Some("NeighborWash"),
    ),
    ("Junk Removal", "junk-removal", "🚚", Some("NeighborHaul")),
    (
        "Gutter Cleaning",
        "gutter-cleaning",
        "🍃",
        Some("NeighborFlow"),
    ),
    (
        "Furniture Assembly",
        "furniture-assembly",
        "🪑",
        Some("NeighborBuild"),
    ),
    (
        "Mobile Car Detailing",
        "mobile-car-detailing",
        "🚗",
        Some("NeighborShine"),
    ),
    ("Lawn Care", "lawn-care", "🌱", Some("NeighborTurf")),
    ("Handyman", "handyman", "🔧", Some("NeighborFix")),
    ("Window Cleaning", "window-cleaning", "🪟", None),
    (
        "Residential Maid Service",
        "residential-maid-service",
        "🧹",
        None,
    ),
    ("Commercial Janitorial", "commercial-janitorial", "🏢", None),
    (
        "Apartment Turnkey / Make-Ready Cleaning",
        "apartment-make-ready",
        "🔑",
        None,
    ),
    (
        "Porter & Groundskeeping",
        "porter-groundskeeping",
        "🧺",
        None,
    ),
    (
        "Bulk Junk / Eviction Cleanouts",
        "eviction-cleanouts",
        "📦",
        None,
    ),
    (
        "Dryer Vent & Air Duct Cleaning",
        "dryer-vent-duct-cleaning",
        "🌬️",
        None,
    ),
];

#[derive(Debug, Deserialize)]
pub struct ScopeQuery {
    pub directory_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct ContractorJobsQuery {
    pub directory_id: Uuid,
    /// Page size for a subcontractor's work history (1-100, defaulted by CoreSwift).
    pub limit: Option<u32>,
}

/// GET /api/v1/integrations/coreswift/dispatch/niches
pub async fn niches(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Json<Value>> {
    // auth_guard has already required a session; read the claim so the handler holds
    // on its own if this route is ever re-mounted outside that layer.
    let _claims = claims_from_headers(&headers, &state.config.jwt_secret)?;

    let slugs: Vec<&str> = NEIGHBOR_NICHES.iter().map(|n| n.1).collect();
    let rows = sqlx::query("SELECT slug, id, name FROM directory_categories WHERE slug = ANY($1)")
        .bind(&slugs)
        .fetch_all(&state.db)
        .await
        .map_err(|e| AppError::Internal(format!("DB error reading categories: {e}")))?;

    let mut created: HashMap<String, (Uuid, String)> = HashMap::new();
    for r in &rows {
        let slug: String = r.get("slug");
        let id: Uuid = r.get("id");
        let name: String = r.get("name");
        created.insert(slug, (id, name));
    }

    let niches = NEIGHBOR_NICHES
        .iter()
        .map(|(name, slug, icon, brand)| {
            let (category_id, category_name) = created
                .get(*slug)
                .map(|(id, nm)| (id.to_string(), nm.clone()))
                .unwrap_or_default();
            json!({
                "name": name,
                "slug": slug,
                "icon": icon,
                "best_of": brand.is_some(),
                "umbrella_brand": brand,
                "category_created": created.contains_key(*slug),
                "category_id": category_id,
                "category_name": category_name,
            })
        })
        .collect::<Vec<_>>();

    Ok(Json(json!({
        "total": niches.len(),
        "categories_created": created.len(),
        "niches": niches,
    })))
}

/// Resolve the dispatch connection for a directory the caller may administer.
/// `Ok(None)` = no CoreSwift connection for this directory (dispatch not set up).
async fn resolve_dispatch(
    state: &AppState,
    headers: &HeaderMap,
    directory_id: Uuid,
) -> ApiResult<Option<crate::coreswift::CoreSwiftConn>> {
    let claims = claims_from_headers(headers, &state.config.jwt_secret)?;
    assert_directory_admin(&state.db, &claims, directory_id).await?;
    let tenant_id = caller_tenant(&claims)?;
    resolve_lead_conn(&state.db, Some(tenant_id), Some(directory_id))
        .await
        .map_err(|e| AppError::Internal(format!("CoreSwift connection: {e}")))
}

/// The "no connection" / "off" answers, as one JSON shape the tab renders verbatim.
fn dispatch_state_json(connected: Option<bool>, state: &str, message: &str, extra: Value) -> Value {
    let mut m = serde_json::Map::new();
    m.insert("connected".to_string(), json!(connected.unwrap_or(false)));
    m.insert("switched_on".to_string(), json!(state == "on"));
    m.insert("state".to_string(), json!(state));
    m.insert("message".to_string(), json!(message));
    if let Value::Object(x) = extra {
        m.extend(x);
    }
    Value::Object(m)
}

/// GET /api/v1/integrations/coreswift/dispatch/contractors?directory_id=
pub async fn contractors(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<ScopeQuery>,
) -> ApiResult<Json<Value>> {
    let Some(conn) = resolve_dispatch(&state, &headers, q.directory_id).await? else {
        return Ok(Json(dispatch_state_json(
            None,
            "not_connected",
            "No CoreSwift connection for this directory — dispatch is not set up yet.",
            json!({ "contractors": [] }),
        )));
    };

    Ok(Json(match cs_list_contractors(&conn).await {
        DispatchOutcome::Data(v) => {
            dispatch_state_json(Some(true), "on", "", json!({ "contractors": v }))
        }
        DispatchOutcome::Off => dispatch_state_json(
            Some(true),
            "off",
            "Dispatch is not switched on for this account yet.",
            json!({ "contractors": [] }),
        ),
        DispatchOutcome::NotFound => dispatch_state_json(
            Some(true),
            "not_found",
            "The contractor list was not found on CoreSwift.",
            json!({ "contractors": [] }),
        ),
        DispatchOutcome::Error(e) => {
            dispatch_state_json(Some(true), "error", &e, json!({ "contractors": [] }))
        }
    }))
}

/// GET /api/v1/integrations/coreswift/dispatch/contractors/:id?directory_id=
/// One subcontractor with their work numbers (jobs given / finished, and the mean
/// rating — null until someone rates them, never 0).
pub async fn get_contractor(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(contractor_id): Path<String>,
    Query(q): Query<ScopeQuery>,
) -> ApiResult<Json<Value>> {
    let Some(conn) = resolve_dispatch(&state, &headers, q.directory_id).await? else {
        return Ok(Json(dispatch_state_json(
            None,
            "not_connected",
            "No CoreSwift connection for this directory — dispatch is not set up yet.",
            json!({ "contractor": null }),
        )));
    };

    Ok(Json(match cs_get_contractor(&conn, &contractor_id).await {
        DispatchOutcome::Data(v) => {
            // CoreSwift answers `{ contractor: {...} }` — surface the object under the
            // same key so the tab reads `r.contractor` directly.
            let contractor = v.get("contractor").cloned().unwrap_or(v);
            dispatch_state_json(Some(true), "on", "", json!({ "contractor": contractor }))
        }
        DispatchOutcome::Off => dispatch_state_json(
            Some(true),
            "off",
            "Dispatch is not switched on for this account yet.",
            json!({ "contractor": null }),
        ),
        DispatchOutcome::NotFound => dispatch_state_json(
            Some(true),
            "not_found",
            "No subcontractor with that id on CoreSwift.",
            json!({ "contractor": null }),
        ),
        DispatchOutcome::Error(e) => {
            dispatch_state_json(Some(true), "error", &e, json!({ "contractor": null }))
        }
    }))
}

/// GET /api/v1/integrations/coreswift/dispatch/contractors/:id/jobs?directory_id=&limit=
/// That subcontractor's jobs, newest first, in the same shape as the job screen.
pub async fn get_contractor_jobs(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(contractor_id): Path<String>,
    Query(q): Query<ContractorJobsQuery>,
) -> ApiResult<Json<Value>> {
    let Some(conn) = resolve_dispatch(&state, &headers, q.directory_id).await? else {
        return Ok(Json(dispatch_state_json(
            None,
            "not_connected",
            "No CoreSwift connection for this directory — dispatch is not set up yet.",
            json!({ "jobs": [] }),
        )));
    };

    Ok(Json(
        match cs_get_contractor_jobs(&conn, &contractor_id, q.limit).await {
            // CoreSwift answers `{ jobs: [...], count, stats }` — spread it so the tab
            // reads `r.jobs` (array), `r.count` and `r.stats` at the top level.
            DispatchOutcome::Data(v) => dispatch_state_json(Some(true), "on", "", v),
            DispatchOutcome::Off => dispatch_state_json(
                Some(true),
                "off",
                "Dispatch is not switched on for this account yet.",
                json!({ "jobs": [] }),
            ),
            DispatchOutcome::NotFound => dispatch_state_json(
                Some(true),
                "not_found",
                "No subcontractor with that id on CoreSwift.",
                json!({ "jobs": [] }),
            ),
            DispatchOutcome::Error(e) => {
                dispatch_state_json(Some(true), "error", &e, json!({ "jobs": [] }))
            }
        },
    ))
}

/// GET /api/v1/integrations/coreswift/dispatch/jobs?directory_id= — the local queue.
pub async fn list_jobs(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<ScopeQuery>,
) -> ApiResult<Json<Value>> {
    let _conn = resolve_dispatch(&state, &headers, q.directory_id).await?;

    let rows = sqlx::query(
        "SELECT id, booking_id, coreswift_job_id, niche, status, customer, scheduled_at, \
                location, payload, events, created_at, updated_at \
           FROM dispatch_jobs \
          WHERE directory_id = $1 \
          ORDER BY created_at DESC \
          LIMIT 200",
    )
    .bind(q.directory_id)
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("DB error listing dispatch jobs: {e}")))?;

    let jobs = rows.iter().map(job_row_json).collect::<Vec<_>>();
    Ok(Json(json!({ "count": jobs.len(), "jobs": jobs })))
}

/// GET /api/v1/integrations/coreswift/dispatch/jobs/:job_id?directory_id=
pub async fn get_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(job_id): Path<String>,
    Query(q): Query<ScopeQuery>,
) -> ApiResult<Json<Value>> {
    let Some(conn) = resolve_dispatch(&state, &headers, q.directory_id).await? else {
        return Ok(Json(dispatch_state_json(
            None,
            "not_connected",
            "No CoreSwift connection for this directory — dispatch is not set up yet.",
            json!({}),
        )));
    };

    Ok(Json(match cs_get_job(&conn, &job_id).await {
        DispatchOutcome::Data(v) => {
            // Refresh the local ledger row so the queue reflects the latest status.
            let fields = extract_job_fields(&v);
            upsert_from_get(&state.db, q.directory_id, &job_id, &fields, &v).await;
            dispatch_state_json(Some(true), "on", "", json!({ "job": v }))
        }
        DispatchOutcome::Off => dispatch_state_json(
            Some(true),
            "off",
            "Dispatch is not switched on for this account yet.",
            json!({ "job": null }),
        ),
        DispatchOutcome::NotFound => dispatch_state_json(
            Some(true),
            "not_found",
            "No job with that id on CoreSwift.",
            json!({ "job": null }),
        ),
        DispatchOutcome::Error(e) => {
            dispatch_state_json(Some(true), "error", &e, json!({ "job": null }))
        }
    }))
}

#[derive(Debug, Deserialize)]
pub struct CreateJobRequest {
    pub directory_id: Uuid,
    /// The directory's own booking id — CoreSwift's idempotency key.
    pub booking_id: String,
    pub niche: String,
    pub customer: Value,
    #[serde(default)]
    pub scheduled_at: Option<String>,
    #[serde(default)]
    pub location: Value,
}

/// POST /api/v1/integrations/coreswift/dispatch/jobs — create a job from a booking.
pub async fn create_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateJobRequest>,
) -> ApiResult<Json<Value>> {
    let Some(conn) = resolve_dispatch(&state, &headers, req.directory_id).await? else {
        return Ok(Json(json!({
            "idempotent": false,
            "switched_on": false,
            "state": "not_connected",
            "message": "No CoreSwift connection for this directory — dispatch is not set up yet.",
        })));
    };

    // Idempotent on OUR side: a retry with the same booking id returns the stored row.
    if let Some(existing) =
        find_job_by_booking(&state.db, req.directory_id, &req.booking_id).await?
    {
        return Ok(Json(json!({
            "idempotent": true,
            "switched_on": true,
            "job": existing,
        })));
    }

    let mut body = serde_json::Map::new();
    body.insert("booking_id".to_string(), json!(req.booking_id));
    body.insert("niche".to_string(), json!(req.niche));
    body.insert("customer".to_string(), req.customer.clone());
    if let Some(s) = &req.scheduled_at {
        if !s.trim().is_empty() {
            body.insert("scheduled_at".to_string(), json!(s));
        }
    }
    body.insert("location".to_string(), req.location.clone());

    match cs_create_job(&conn, &Value::Object(body)).await {
        DispatchOutcome::Data(v) => {
            let job_id = job_id_of(&v).map(str::to_string);
            let fields = extract_job_fields(&v);
            upsert_from_create(
                &state.db,
                req.directory_id,
                job_id.as_deref(),
                &req.booking_id,
                &fields,
                &v,
            )
            .await;
            let stored = find_job_by_booking(&state.db, req.directory_id, &req.booking_id)
                .await?
                .unwrap_or(v.clone());
            Ok(Json(
                json!({ "idempotent": false, "switched_on": true, "job": stored }),
            ))
        }
        DispatchOutcome::Off => Ok(Json(json!({
            "idempotent": false,
            "switched_on": false,
            "message": "Dispatch is not switched on for this account yet.",
        }))),
        DispatchOutcome::NotFound => Ok(Json(json!({
            "idempotent": false,
            "switched_on": false,
            "message": "Not found on CoreSwift.",
        }))),
        DispatchOutcome::Error(e) => Ok(Json(json!({
            "idempotent": false,
            "switched_on": false,
            "message": e,
        }))),
    }
}

/// POST /api/v1/webhooks/coreswift/job-status-changed — the inbound webhook.
///
/// CoreSwift registers this URL for its outbound `job.status_changed` event and POSTs
/// `{ from_status, to_status, ...job }`. This is a MACHINE-ONLY public route (like
/// /webhooks/stripe), so it carries no console caller and sits on the public allowlist.
pub async fn webhook_job_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> ApiResult<Json<Value>> {
    // 1. Verify the HMAC signature (X-CoreSwift-Signature: t=…,v1=…, keyed over
    // `<t>.<raw body>`). The secret is optional: absent, the receiver stays public
    // (machine-only route); present, a missing/bad/stale signature is rejected before
    // any parse — the timestamp tolerance inside verify_* stops replay.
    if let Some(secret) = crate::coreswift::webhook_secret_opt() {
        let ok = headers
            .get("x-coreswift-signature")
            .and_then(|v| v.to_str().ok())
            .map(|sig| {
                crate::handlers::checkout_handler::verify_stripe_signature(&body, sig, &secret)
            })
            .unwrap_or(false);
        if !ok {
            return Err(AppError::Unauthorized);
        }
    }

    // 2. Parse the JSON (the signature was over these exact bytes) + unwrap the envelope.
    let value: Value = serde_json::from_slice(&body)
        .map_err(|e| AppError::BadRequest(format!("invalid webhook body: {e}")))?;
    let body = value.get("data").cloned().unwrap_or(value);
    let from_status = str_of(&body, "from_status");
    let to_status = str_of(&body, "to_status");
    // The job id may arrive flat (`job_id` / `id`) or nested under `job`.
    let job_id = first_str(&body, &["job_id", "id"]).or_else(|| {
        body.get("job")
            .and_then(|j| first_str(j, &["id", "job_id"]))
    });

    tracing::info!(
        "[dispatch] job.status_changed job={} {} -> {}",
        job_id.as_deref().unwrap_or("?"),
        from_status.as_deref().unwrap_or("?"),
        to_status.as_deref().unwrap_or("?")
    );

    let Some(job_id) = job_id else {
        return Ok(Json(
            json!({ "received": true, "ignored": "no job id in body" }),
        ));
    };

    let job = body.get("job").cloned().unwrap_or_else(|| body.clone());
    let status = to_status
        .clone()
        .or_else(|| str_of(&job, "status"))
        .unwrap_or_else(|| "unknown".to_string());

    upsert_status_event(
        &state.db,
        &job_id,
        &status,
        from_status.as_deref(),
        to_status.as_deref(),
        &job,
    )
    .await
    .map_err(|e| AppError::Internal(format!("DB error recording job status: {e}")))?;

    Ok(Json(json!({ "received": true, "job_id": job_id })))
}

// ── helpers ───────────────────────────────────────────────────────────────────

fn job_row_json(r: &sqlx::postgres::PgRow) -> Value {
    let id: Uuid = r.get("id");
    let booking_id: Option<String> = r.try_get("booking_id").unwrap_or(None);
    let coreswift_job_id: Option<String> = r.try_get("coreswift_job_id").unwrap_or(None);
    let niche: String = r.get("niche");
    let status: String = r.get("status");
    let customer: Value = r.try_get("customer").unwrap_or(Value::Null);
    let scheduled_at: Option<chrono::DateTime<chrono::Utc>> =
        r.try_get("scheduled_at").unwrap_or(None);
    let location: Value = r.try_get("location").unwrap_or(Value::Null);
    let payload: Value = r.try_get("payload").unwrap_or(Value::Null);
    let events: Value = r.try_get("events").unwrap_or(Value::Null);
    let created_at: chrono::DateTime<chrono::Utc> = r.get("created_at");
    let updated_at: chrono::DateTime<chrono::Utc> = r.get("updated_at");
    json!({
        "id": id,
        "booking_id": booking_id,
        "coreswift_job_id": coreswift_job_id,
        "niche": niche,
        "status": status,
        "customer": customer,
        "scheduled_at": scheduled_at,
        "location": location,
        "payload": payload,
        "events": events,
        "created_at": created_at,
        "updated_at": updated_at,
    })
}

fn str_of(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(|x| x.as_str()).map(str::to_string)
}

fn first_str(v: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|k| str_of(v, k))
}

fn job_id_of(v: &Value) -> Option<&str> {
    v.get("id")
        .or_else(|| v.get("job_id"))
        .and_then(|x| x.as_str())
}

async fn find_job_by_booking(
    db: &sqlx::PgPool,
    directory_id: Uuid,
    booking_id: &str,
) -> ApiResult<Option<Value>> {
    let row = sqlx::query(
        "SELECT id, booking_id, coreswift_job_id, niche, status, customer, scheduled_at, \
                location, payload, events, created_at, updated_at \
           FROM dispatch_jobs \
          WHERE directory_id = $1 AND booking_id = $2",
    )
    .bind(directory_id)
    .bind(booking_id)
    .fetch_optional(db)
    .await
    .map_err(|e| AppError::Internal(format!("DB error reading dispatch job: {e}")))?;
    Ok(row.as_ref().map(job_row_json))
}

/// Fields the dispatch ledger stores from a CoreSwift job payload.
struct JobFields {
    niche: String,
    status: String,
    customer: Value,
    location: Value,
    scheduled_at: Option<chrono::DateTime<chrono::Utc>>,
}

fn extract_job_fields(payload: &Value) -> JobFields {
    JobFields {
        niche: str_of(payload, "niche").unwrap_or_default(),
        status: str_of(payload, "status").unwrap_or_else(|| "booked".to_string()),
        customer: payload.get("customer").cloned().unwrap_or(Value::Null),
        location: payload.get("location").cloned().unwrap_or(Value::Null),
        scheduled_at: str_of(payload, "scheduled_at")
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
            .map(|d| d.with_timezone(&chrono::Utc)),
    }
}

/// Upsert a local ledger row for a job CREATED from a booking. The idempotency key is
/// the booking id; the CoreSwift job id rides along once the hub answers.
async fn upsert_from_create(
    db: &sqlx::PgPool,
    directory_id: Uuid,
    job_id: Option<&str>,
    booking_id: &str,
    fields: &JobFields,
    payload: &Value,
) {
    let _ = sqlx::query(
        "INSERT INTO dispatch_jobs \
             (directory_id, booking_id, coreswift_job_id, niche, status, customer, scheduled_at, location, payload) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
         ON CONFLICT (booking_id) DO UPDATE SET \
             coreswift_job_id = COALESCE(EXCLUDED.coreswift_job_id, dispatch_jobs.coreswift_job_id), \
             niche = EXCLUDED.niche, status = EXCLUDED.status, customer = EXCLUDED.customer, \
             scheduled_at = COALESCE(EXCLUDED.scheduled_at, dispatch_jobs.scheduled_at), \
             location = EXCLUDED.location, payload = EXCLUDED.payload, updated_at = now()",
    )
    .bind(directory_id)
    .bind(booking_id)
    .bind(job_id)
    .bind(&fields.niche)
    .bind(&fields.status)
    .bind(&fields.customer)
    .bind(fields.scheduled_at)
    .bind(&fields.location)
    .bind(payload)
    .execute(db)
    .await;
}

/// Refresh a local ledger row from a GET /api/v1/jobs/:id snapshot, keyed on the
/// CoreSwift job id (the row already exists, or this creates it).
async fn upsert_from_get(
    db: &sqlx::PgPool,
    directory_id: Uuid,
    job_id: &str,
    fields: &JobFields,
    payload: &Value,
) {
    let _ = sqlx::query(
        "INSERT INTO dispatch_jobs \
             (directory_id, coreswift_job_id, niche, status, customer, scheduled_at, location, payload) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         ON CONFLICT (coreswift_job_id) DO UPDATE SET \
             directory_id = COALESCE(EXCLUDED.directory_id, dispatch_jobs.directory_id), \
             niche = EXCLUDED.niche, status = EXCLUDED.status, customer = EXCLUDED.customer, \
             scheduled_at = COALESCE(EXCLUDED.scheduled_at, dispatch_jobs.scheduled_at), \
             location = EXCLUDED.location, payload = EXCLUDED.payload, updated_at = now()",
    )
    .bind(directory_id)
    .bind(job_id)
    .bind(&fields.niche)
    .bind(&fields.status)
    .bind(&fields.customer)
    .bind(fields.scheduled_at)
    .bind(&fields.location)
    .bind(payload)
    .execute(db)
    .await;
}

/// Record a `job.status_changed` event against a local row (webhook path). Appends the
/// transition to `events` and moves `status` to the new state.
async fn upsert_status_event(
    db: &sqlx::PgPool,
    job_id: &str,
    status: &str,
    from_status: Option<&str>,
    to_status: Option<&str>,
    payload: &Value,
) -> Result<(), sqlx::Error> {
    let niche = str_of(payload, "niche").unwrap_or_default();
    let customer = payload.get("customer").cloned().unwrap_or(Value::Null);
    let location = payload.get("location").cloned().unwrap_or(Value::Null);
    let event = json!({
        "from_status": from_status,
        "to_status": to_status,
        "at": chrono::Utc::now(),
    });

    sqlx::query(
        "INSERT INTO dispatch_jobs \
             (coreswift_job_id, niche, status, customer, location, payload, events) \
         VALUES ($1, $2, $3, $4, $5, $6, jsonb_build_array($7::jsonb)) \
         ON CONFLICT (coreswift_job_id) DO UPDATE SET \
             niche = EXCLUDED.niche, \
             status = EXCLUDED.status, \
             customer = EXCLUDED.customer, \
             location = EXCLUDED.location, \
             payload = EXCLUDED.payload, \
             events = dispatch_jobs.events || EXCLUDED.events, \
             updated_at = now()",
    )
    .bind(job_id)
    .bind(&niche)
    .bind(status)
    .bind(&customer)
    .bind(&location)
    .bind(payload)
    .bind(&event)
    .execute(db)
    .await?;
    Ok(())
}
