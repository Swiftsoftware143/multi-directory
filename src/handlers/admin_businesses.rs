//! Admin "Businesses" tab — directory listings AND claimed businesses in ONE place
//! (kanban B73).
//!
//! David's ask (2026-09-29): "in the admin panel I should have a list of businesses
//! that claim their business and obviously there should be business listings — I
//! should be able to have it in one tab and I should also have it set up so it can
//! go into my CRM once I connect it."
//!
//! One operator-guarded endpoint backs the panel's "Businesses" card:
//!   * `GET /admin/businesses` — every business in scope with its city, whether it is
//!     claimed or merely listed, the linked account/owner, rating/review count and its
//!     CoreSwift sync state, filterable by claim state and searchable by name/owner.
//!
//! Scope is the same as the rest of the operator surface: an optional `network_id`
//! and/or `directory_id` (the panel passes the persistent context-bar scope). No
//! scope means the whole platform, which is what "All networks and directories" means.
//!
//! Every statement is a compile-time literal and every filter is a bind (class-14).

use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

use crate::error::{validate_pagination, ApiResult, AppError};
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct BusinessesQuery {
    pub network_id: Option<Uuid>,
    pub directory_id: Option<Uuid>,
    pub q: Option<String>,
    /// `claimed` / `unclaimed` / `all` (default) — which population to show.
    pub claim: Option<String>,
    /// Lifecycle filter (card B81): `active` (published), `draft`, `prospect`,
    /// `hidden` (draft+prospect) or `all` (default) — which records to show.
    pub status: Option<String>,
    /// Audience filter: `owner` (regular business owners) / `supplier` (B2B suppliers) /
    /// none (all). Splits the combined list cleanly for the approval queue.
    pub kind: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

/// Rows for one page. `$1` network, `$2` directory, `$3` search, `$4` claim filter
/// (`claimed`/`unclaimed`/NULL = all), `$5` lifecycle filter, `$6` limit, `$7` offset.
///
/// `count(*) OVER()` carries the filtered total in the same round trip.
const ROWS_SQL: &str = r#"
SELECT COALESCE(jsonb_agg(row_to_json(t)::jsonb - 'total'), '[]'::jsonb) AS rows,
       COALESCE(max(t.total), 0) AS total
FROM (
    SELECT b.id::text AS id,
           b.name AS name,
           b.slug AS slug,
           COALESCE(b.city, d.city) AS city,
           COALESCE(b.state, d.state) AS state,
           d.name AS directory_name,
           d.slug AS directory_slug,
           d.id::text AS directory_id,
           COALESCE(b.business_type, 'local') AS type,
           CASE WHEN b.claimed THEN 'claimed'
                WHEN b.verified THEN 'verified'
                ELSE 'listed' END AS status,
           COALESCE(b.status, 'active') AS lifecycle,
           COALESCE(b.is_active, true) AS is_active,
           b.claimed,
           b.verified,
           b.licensed,
           b.insured,
           b.neighbourhood,
           COALESCE(b.booking_widget_enabled, false) AS booking_widget_enabled,
           COALESCE(b.incentive_widget_enabled, false) AS incentive_widget_enabled,
           b.incentive_campaign_slug AS incentive_campaign_slug,
           b.booking_checkout_url AS booking_checkout_url,
           COALESCE(b.booking_charge_timing, 'after') AS booking_charge_timing,
           (SELECT bm.meta_data->'hours' FROM business_meta bm
             WHERE bm.business_id = b.id AND bm.meta_data ? 'hours' LIMIT 1) AS hours,
           (SELECT bm.meta_data->>'response_time' FROM business_meta bm
             WHERE bm.business_id = b.id AND bm.meta_data ? 'response_time' LIMIT 1) AS response_time,
           (c.id IS NOT NULL) AS has_account,
           c.id::text AS claim_id,
           c.is_active AS claim_active,
           (c.verified_at IS NOT NULL) AS claim_approved,
           (c.email_verified_at IS NOT NULL) AS claim_email_confirmed,
           c.owner_email AS owner_email,
           c.owner_name AS owner_name,
           COALESCE(b.rating, 0) AS rating,
           COALESCE(b.review_count, 0) AS review_count,
           COALESCE(cs.status, 'not_synced') AS sync_status,
           cs.last_pushed_at::text AS sync_last_pushed_at,
           b.created_at::text AS created_at,
           count(*) OVER() AS total
    FROM businesses b
    LEFT JOIN directories d ON d.id = b.directory_id
    LEFT JOIN claimed_businesses c ON c.business_id = b.id
    LEFT JOIN coreswift_sync_state cs
           ON cs.entity_kind = 'business' AND cs.entity_id = b.id
    WHERE ($1::uuid IS NULL OR d.network_id = $1)
      AND ($2::uuid IS NULL OR d.id = $2)
      AND ($3::text IS NULL OR b.name ILIKE '%' || $3 || '%'
                            OR COALESCE(c.owner_email, '') ILIKE '%' || $3 || '%'
                            OR COALESCE(c.owner_name, '') ILIKE '%' || $3 || '%')
      AND ($4::text IS NULL
           OR ($4 = 'claimed' AND b.claimed)
           OR ($4 = 'unclaimed' AND NOT b.claimed))
      AND ($5::text IS NULL
           OR ($5 = 'active' AND COALESCE(b.status, 'active') = 'active')
           OR ($5 = 'draft' AND b.status = 'draft')
           OR ($5 = 'prospect' AND b.status = 'prospect')
           OR ($5 = 'hidden' AND b.status IN ('draft', 'prospect')))
      AND ($8::text IS NULL
           OR ($8 = 'supplier' AND b.business_type IS NOT NULL AND b.business_type <> 'local')
           OR ($8 = 'owner' AND (b.business_type IS NULL OR b.business_type = 'local')))
    ORDER BY b.claimed DESC, d.name, b.name
    LIMIT $6 OFFSET $7
) t
"#;

/// Filtered counts for each population, in the same scope (search applied, claim not).
const COUNTS_SQL: &str = r#"
SELECT count(*) FILTER (WHERE b.claimed) AS claimed,
       count(*) FILTER (WHERE NOT b.claimed) AS unclaimed,
       count(*) FILTER (WHERE COALESCE(b.status, 'active') = 'active') AS published,
       count(*) FILTER (WHERE b.status = 'draft') AS drafts,
       count(*) FILTER (WHERE b.status = 'prospect') AS prospects,
       count(*) FILTER (WHERE b.status IN ('draft', 'prospect')) AS hidden,
       count(*) AS all_rows
FROM businesses b
LEFT JOIN directories d ON d.id = b.directory_id
LEFT JOIN claimed_businesses c ON c.business_id = b.id
WHERE ($1::uuid IS NULL OR d.network_id = $1)
  AND ($2::uuid IS NULL OR d.id = $2)
  AND ($3::text IS NULL OR b.name ILIKE '%' || $3 || '%'
                        OR COALESCE(c.owner_email, '') ILIKE '%' || $3 || '%'
                        OR COALESCE(c.owner_name, '') ILIKE '%' || $3 || '%')
  AND ($4::text IS NULL
       OR ($4 = 'supplier' AND b.business_type IS NOT NULL AND b.business_type <> 'local')
       OR ($4 = 'owner' AND (b.business_type IS NULL OR b.business_type = 'local')))
"#;

/// True when any directory in scope has a CoreSwift tenant, directly or via its
/// network — the same source the connection endpoints store.
const CONNECTED_SQL: &str = r#"
SELECT EXISTS (
    SELECT 1 FROM directories d
    LEFT JOIN networks n ON n.id = d.network_id
    WHERE ($1::uuid IS NULL OR d.network_id = $1)
      AND ($2::uuid IS NULL OR d.id = $2)
      AND COALESCE(d.coreswift_tenant_id, n.coreswift_tenant_id) IS NOT NULL
) AS connected
"#;

/// GET /admin/businesses — listings + claimed businesses in one list (operator-guarded).
pub async fn list_businesses(
    State(s): State<AppState>,
    Query(q): Query<BusinessesQuery>,
) -> ApiResult<impl IntoResponse> {
    let claim = q
        .claim
        .as_deref()
        .map(|c| c.trim().to_ascii_lowercase())
        .filter(|c| !c.is_empty() && c != "all");
    if let Some(ref c) = claim {
        if c != "claimed" && c != "unclaimed" {
            return Err(AppError::Validation(format!(
                "claim must be 'all', 'claimed' or 'unclaimed' (got '{c}')"
            )));
        }
    }

    let search = q.q.as_deref().map(str::trim).filter(|v| !v.is_empty());

    // Lifecycle filter (card B81): 'all' clears it; anything else must be a known bucket.
    let lifecycle = q
        .status
        .as_deref()
        .map(|c| c.trim().to_ascii_lowercase())
        .filter(|c| !c.is_empty() && c != "all");
    if let Some(ref c) = lifecycle {
        if !matches!(c.as_str(), "active" | "draft" | "prospect" | "hidden") {
            return Err(AppError::Validation(format!(
                "status must be 'all', 'active', 'draft', 'prospect' or 'hidden' (got '{c}')"
            )));
        }
    }

    // Audience filter: 'owner' / 'supplier' / none (all) — splits the combined list cleanly.
    let kind = q
        .kind
        .as_deref()
        .map(|c| c.trim().to_ascii_lowercase())
        .filter(|c| !c.is_empty() && c != "all");
    if let Some(ref c) = kind {
        if !matches!(c.as_str(), "owner" | "supplier") {
            return Err(AppError::Validation(format!(
                "kind must be 'all', 'owner' or 'supplier' (got '{c}')"
            )));
        }
    }

    let (page, per_page) = validate_pagination(q.page, q.per_page);
    let offset = (page - 1) * per_page;

    let row = sqlx::query(ROWS_SQL)
        .bind(q.network_id)
        .bind(q.directory_id)
        .bind(search)
        .bind(claim.as_deref())
        .bind(lifecycle.as_deref())
        .bind(kind.as_deref())
        .bind(per_page)
        .bind(offset)
        .fetch_one(&s.db)
        .await?;
    let rows: serde_json::Value = row.try_get("rows")?;
    let total: i64 = row.try_get("total")?;

    let counts = sqlx::query(COUNTS_SQL)
        .bind(q.network_id)
        .bind(q.directory_id)
        .bind(search)
        .bind(kind.as_deref())
        .fetch_one(&s.db)
        .await?;

    let connected: bool = sqlx::query(CONNECTED_SQL)
        .bind(q.network_id)
        .bind(q.directory_id)
        .fetch_one(&s.db)
        .await?
        .try_get("connected")?;

    Ok(Json(json!({
        "network_id": q.network_id,
        "directory_id": q.directory_id,
        "q": search,
        "claim": claim.clone().unwrap_or_else(|| "all".to_string()),
        "status": lifecycle.clone().unwrap_or_else(|| "all".to_string()),
        "page": page,
        "per_page": per_page,
        "total": total,
        "counts": {
            "all": counts.try_get::<i64, _>("all_rows").unwrap_or(0),
            "claimed": counts.try_get::<i64, _>("claimed").unwrap_or(0),
            "unclaimed": counts.try_get::<i64, _>("unclaimed").unwrap_or(0),
            "published": counts.try_get::<i64, _>("published").unwrap_or(0),
            "drafts": counts.try_get::<i64, _>("drafts").unwrap_or(0),
            "prospects": counts.try_get::<i64, _>("prospects").unwrap_or(0),
            "hidden": counts.try_get::<i64, _>("hidden").unwrap_or(0),
        },
        "coreswift_connected": connected,
        "rows": rows,
    })))
}

/// POST /admin/claims/:id/approve — an operator approves a REVIEWED ownership claim.
///
/// A claim whose email domain did not match the listing is created INACTIVE: it is recorded, its
/// email can be confirmed, and it grants nothing — no portal, no review moderation, no payouts —
/// until this runs. Approving records the verification, publishes the listing, creates the owner's
/// login (or keeps the account they already have) and emails them. Idempotent: approving twice says
/// so and changes nothing.
pub async fn approve_claim(
    State(s): State<AppState>,
    Path(claim_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let row = sqlx::query_as::<
        _,
        (
            Uuid,
            Option<Uuid>,
            String,
            Option<String>,
            Option<String>,
            bool,
            String,
        ),
    >(
        r#"SELECT cb.business_id, b.directory_id, cb.owner_email, cb.owner_name,
                  cb.owner_phone, (cb.verified_at IS NOT NULL), b.name
           FROM claimed_businesses cb
           JOIN businesses b ON b.id = cb.business_id
           WHERE cb.id = $1"#,
    )
    .bind(claim_id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("that claim no longer exists".to_string()))?;

    let (business_id, directory_id, owner_email, owner_name, owner_phone, already, biz_name) = row;
    if already {
        return Ok(Json(
            json!({"ok": true, "business_id": business_id, "already_approved": true}),
        ));
    }

    let new_owner_account = crate::handlers::visitors::grant_claim_ownership(
        &s.db,
        claim_id,
        business_id,
        directory_id,
        &owner_email,
        owner_name.as_deref(),
        owner_phone.as_deref(),
        "manual",
    )
    .await
    .map_err(|e| match e {
        // A claim whose stored address is not a usable login cannot be approved into an owner.
        // Say so (and say nothing changed) instead of letting the refusal surface as a bare 500
        // after the listing had already been published and locked. The screen offers only
        // Approve/Reject (there is no edit-the-claimant's-address control), so the instruction has
        // to point at the action that exists — promising a correction an operator cannot make
        // leaves them clicking Approve again.
        crate::handlers::visitors::ClaimGrantError::InvalidEmail(m) => {
            AppError::Validation(format!(
                "This claim's email address cannot be used to sign in ({m}). Nothing was changed — \
                 the listing is still free to claim. Reject this claim, then ask the claimant to \
                 submit it again with an address they can receive mail at."
            ))
        }
        crate::handlers::visitors::ClaimGrantError::Db(e) => AppError::Database(e),
    })?;

    // Visitor→business referral auto-verify (kanban t_039645e3): approval makes the claim
    // ACTIVE — the "claimed" half of the pair. If the business is already enrolled in loyalty,
    // its pending business-referral rows are now payable. A failure here must not fail approval.
    if let Err(e) =
        crate::handlers::referral::auto_verify_business_referrals(&s.db, business_id).await
    {
        tracing::warn!(
            "[claim] business referral auto-verify failed for business {business_id}: {e}"
        );
    }

    // David's sign-up rule: a password is never emailed. A newly created owner account gets its
    // own single-use "set your password" link (mailed separately below); an account that already
    // existed keeps the password its owner set. The approval mail just tells them the listing is
    // theirs.
    let setup_token = match new_owner_account {
        Some(aid) => crate::auth::mint_set_password_token(&s.db, &owner_email, Some(aid), None)
            .await
            .ok(),
        None => None,
    };

    let signin = if new_owner_account.is_some() {
        format!(
            "<p style=\"color:#1e293b;font-size:14px;\">Your listing <b>{biz_name}</b> is now yours. \
             We just emailed you a link to set your password — open it, choose a password, then \
             sign in to the business portal with <b>{owner_email}</b>.</p>"
        )
    } else {
        format!(
            "<p style=\"color:#1e293b;font-size:14px;\">Your listing <b>{biz_name}</b> is now yours. \
             Sign in to the business portal with <b>{owner_email}</b> and the password you already use.</p>"
        )
    };
    let html = format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"></head>\
<body style=\"font-family:Arial,sans-serif;max-width:480px;margin:40px auto;padding:20px;\">\
<div style=\"background:#f8f9fa;border-radius:12px;padding:32px;text-align:center;\">\
<h1 style=\"color:#1e293b;margin:0 0 8px;\">Your listing is approved</h1>\
{biz_name_marker}{signin}\
<p style=\"margin:24px 0;\"><a href=\"https://zaarhub.com/business-portal.html\" style=\"background:#6366f1;\
color:#fff;text-decoration:none;padding:12px 24px;border-radius:8px;font-weight:600;\">Open the business portal</a></p>\
</div></body></html>",
        biz_name_marker = format!("<p style=\"color:#64748b;font-size:14px;margin:0 0 16px;\">{biz_name}</p>")
    );
    let text = if new_owner_account.is_some() {
        format!(
            "Your listing {biz_name} is approved.\nWe just emailed you a link to set your password. \
             Choose one, then sign in at https://zaarhub.com/business-portal.html with {owner_email}."
        )
    } else {
        format!(
            "Your listing {biz_name} is approved.\nSign in at https://zaarhub.com/business-portal.html \
             with {owner_email} and the password you already use."
        )
    };
    let db = s.db.clone();
    let to = owner_email.clone();
    // Await the send so the operator's screen can say whether the sign-in actually left. A
    // fire-and-forget send reported "approved" whether the owner was told or not, and an owner who
    // is never told cannot sign in at all.
    let send_result = crate::email::send_rendered_email_for_directory(
        &db,
        directory_id,
        &to,
        "Your listing is approved",
        &html,
        Some(&text),
    )
    .await;
    let email_error = match &send_result {
        Ok(()) => {
            tracing::info!("[claim] approval email sent to {to}");
            None
        }
        Err(e) => {
            let msg = e.to_string();
            tracing::warn!("[claim] approval email NOT sent to {to}: {msg}");
            Some(msg.chars().take(200).collect::<String>())
        }
    };
    let email_sent = email_error.is_none();

    // The set-password link, when a new account was created, goes in its OWN mail (never a
    // password in the approval mail). Report its delivery separately so the operator can see
    // whether the owner was handed the way to set their credential.
    let mut setup_email_sent = setup_token.is_none();
    if let Some(tok) = setup_token {
        match crate::email::send_set_password_email(
            &db,
            directory_id,
            &to,
            owner_name.as_deref(),
            &tok,
        )
        .await
        {
            Ok(()) => {
                tracing::info!("[claim] set-password email sent to {to}");
                setup_email_sent = true;
            }
            Err(e) => {
                tracing::warn!("[claim] set-password email NOT sent to {to}: {e}");
            }
        }
    }

    Ok(Json(json!({
        "ok": true,
        "business_id": business_id,
        "owner_email": owner_email,
        "already_approved": false,
        "account_created": new_owner_account.is_some(),
        "email_sent": email_sent,
        "email_error": email_error,
        "setup_email_sent": setup_email_sent,
    })))
}

/// POST /admin/claims/:id/reject — an operator rejects a reviewed ownership claim.
///
/// Deletes the claim so the listing is free to be claimed by its real owner (a pending claim holds
/// the one-claim-per-business slot). The claimant's email confirmation is discarded with it.
pub async fn reject_claim(
    State(s): State<AppState>,
    Path(claim_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let row = sqlx::query_as::<_, (Uuid, String, bool, Option<Uuid>, String)>(
        r#"SELECT cb.business_id, cb.owner_email, (cb.verified_at IS NOT NULL),
                  b.directory_id, b.name
           FROM claimed_businesses cb
           JOIN businesses b ON b.id = cb.business_id
           WHERE cb.id = $1"#,
    )
    .bind(claim_id)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("that claim no longer exists".to_string()))?;

    let (business_id, owner_email, approved, directory_id, biz_name) = row;
    if approved {
        // An approved claim is ownership: refuse instead of silently stripping a real owner.
        return Err(AppError::Validation(
            "this claim is already approved — transfer or remove the listing instead".to_string(),
        ));
    }

    sqlx::query("DELETE FROM claimed_businesses WHERE id = $1")
        .bind(claim_id)
        .execute(&s.db)
        .await?;

    tracing::info!(
        "[claim] operator rejected the claim by {owner_email} on business {business_id}"
    );

    // Close the loop with the claimant: they were told a human would review their claim, so a
    // silent rejection leaves them waiting forever. Best-effort — the decision already stands.
    let html = format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"></head>\
<body style=\"font-family:Arial,sans-serif;max-width:480px;margin:40px auto;padding:20px;\">\
<div style=\"background:#f8f9fa;border-radius:12px;padding:32px;text-align:center;\">\
<h1 style=\"color:#1e293b;margin:0 0 8px;\">We could not verify your claim</h1>\
<p style=\"color:#64748b;font-size:14px;margin:0 0 16px;\">{biz_name}</p>\
<p style=\"color:#1e293b;font-size:14px;\">We were not able to confirm that <b>{owner_email}</b> \
belongs to this business, so the listing has not been handed over. The listing is still free to be \
claimed again.</p>\
<p style=\"color:#1e293b;font-size:14px;\">To claim it, start the claim again from the listing page \
using an email address on the business's own website domain, or reply to this message with proof \
that you run the business.</p>\
<p style=\"margin:24px 0;\"><a href=\"https://zaarhub.com\" style=\"background:#6366f1;color:#fff;\
text-decoration:none;padding:12px 24px;border-radius:8px;font-weight:600;\">Back to ZaarHub</a></p>\
</div></body></html>"
    );
    let text = format!(
        "We could not verify your claim on {biz_name}. The listing has not been handed over and is \
         still free to claim. Re-claim it from the listing page using an email address on the \
         business's own website domain, or reply with proof that you run the business."
    );
    let db = s.db.clone();
    let to = owner_email.clone();
    let email_sent = match crate::email::send_rendered_email_for_directory(
        &db,
        directory_id,
        &to,
        "Your claim was not verified",
        &html,
        Some(&text),
    )
    .await
    {
        Ok(()) => {
            tracing::info!("[claim] rejection notice sent to {to}");
            true
        }
        Err(e) => {
            tracing::warn!("[claim] rejection notice NOT sent to {to}: {e}");
            false
        }
    };

    Ok(Json(json!({
        "ok": true,
        "business_id": business_id,
        "owner_email": owner_email,
        "rejected": true,
        "email_sent": email_sent,
    })))
}

// ── Satellite cities: manual placement management (work-queue t_5306e167) ────────────────────
// An employee points/verifies a paid business's non-home appearances here. `satellite` rows are
// capped by entitlements::satellite_cap_for (the "no extra listing" gate); `secondary_office`
// rows are real branches, added manually and never auto-deleted by sync_placements (so a business
// with a genuine second office is never cheated out of its listing).

#[derive(Debug, Deserialize)]
pub struct AddPlacementBody {
    pub directory_id: Uuid,
    /// 'satellite' (default, capped by max_listings) or 'secondary_office' (real branch, uncapped).
    pub placement_type: Option<String>,
}

/// GET /admin/businesses/:business_id/placements — current placements + the entitlement budget.
pub async fn list_placements(
    State(s): State<AppState>,
    Path(business_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let home: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT b.directory_id, d.slug FROM businesses b \
           JOIN directories d ON d.id = b.directory_id WHERE b.id = $1",
    )
    .bind(business_id)
    .fetch_optional(&s.db)
    .await?;
    let Some((home_dir_id, home_slug)) = home else {
        return Err(AppError::NotFound("Business not found".to_string()));
    };

    let plan_name: Option<String> = sqlx::query_scalar(
        "SELECT pt.name FROM business_subscriptions bs \
           JOIN plan_tiers pt ON pt.id = bs.tier_id \
          WHERE bs.business_id = $1 AND bs.status = 'active' \
            AND (bs.end_date IS NULL OR bs.end_date >= CURRENT_DATE) \
          ORDER BY bs.created_at DESC LIMIT 1",
    )
    .bind(business_id)
    .fetch_optional(&s.db)
    .await?;

    let cap = crate::entitlements::satellite_cap_for(&s.db, business_id).await?;
    let satellite_used: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM business_placements \
          WHERE business_id = $1 AND placement_type = 'satellite'",
    )
    .bind(business_id)
    .fetch_one(&s.db)
    .await?;

    let rows = sqlx::query(
        "SELECT bp.directory_id, d.slug, d.name, bp.placement_type \
           FROM business_placements bp JOIN directories d ON d.id = bp.directory_id \
          WHERE bp.business_id = $1 ORDER BY bp.placement_type, d.slug",
    )
    .bind(business_id)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(json!({
        "business_id": business_id,
        "home_directory_id": home_dir_id,
        "home_slug": home_slug,
        "plan": plan_name,
        "satellite_cap": cap,
        "satellite_used": satellite_used,
        "placements": rows.iter().map(|r| json!({
            "directory_id": r.try_get::<Uuid, _>("directory_id").ok(),
            "slug": r.try_get::<String, _>("slug").ok(),
            "name": r.try_get::<String, _>("name").ok(),
            "placement_type": r.try_get::<String, _>("placement_type").ok(),
        })).collect::<Vec<_>>(),
    })))
}

/// POST /admin/businesses/:business_id/placements — add a manual placement, gated by the plan cap.
pub async fn add_placement(
    State(s): State<AppState>,
    Path(business_id): Path<Uuid>,
    Json(body): Json<AddPlacementBody>,
) -> ApiResult<impl IntoResponse> {
    let ptype = body.placement_type.as_deref().unwrap_or("satellite");
    if ptype != "satellite" && ptype != "secondary_office" {
        return Err(AppError::Validation(
            "placement_type must be 'satellite' or 'secondary_office'".to_string(),
        ));
    }

    let dir_exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM directories WHERE id = $1)")
            .bind(body.directory_id)
            .fetch_one(&s.db)
            .await?;
    if !dir_exists {
        return Err(AppError::NotFound("Directory not found".to_string()));
    }
    let home_dir: Option<Uuid> =
        sqlx::query_scalar("SELECT directory_id FROM businesses WHERE id = $1")
            .bind(business_id)
            .fetch_optional(&s.db)
            .await?;
    if home_dir.is_none() {
        return Err(AppError::NotFound("Business not found".to_string()));
    }

    // "No extra listing" gate: a SATELLITE placement must not exceed the plan's budget. Secondary
    // offices are real branches and are gated instead by the employee verifying them.
    if ptype == "satellite" {
        let cap = crate::entitlements::satellite_cap_for(&s.db, business_id).await?;
        let used: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM business_placements \
              WHERE business_id = $1 AND placement_type = 'satellite' AND directory_id != $2",
        )
        .bind(business_id)
        .bind(body.directory_id)
        .fetch_one(&s.db)
        .await?;
        if used >= cap {
            return Err(AppError::Validation(format!(
                "Satellite cap reached: this plan allows {cap} satellite cities. Remove one first, \
                 or set placement_type to 'secondary_office' if it is a real branch."
            )));
        }
    }

    sqlx::query(
        "INSERT INTO business_placements (business_id, directory_id, placement_type) \
         VALUES ($1, $2, $3) \
         ON CONFLICT (business_id, directory_id) DO UPDATE SET placement_type = EXCLUDED.placement_type",
    )
    .bind(business_id)
    .bind(body.directory_id)
    .bind(ptype)
    .execute(&s.db)
    .await?;

    Ok((
        axum::http::StatusCode::CREATED,
        Json(json!({
            "business_id": business_id,
            "directory_id": body.directory_id,
            "placement_type": ptype,
        })),
    ))
}

/// DELETE /admin/businesses/:business_id/placements/:directory_id — remove a placement.
pub async fn remove_placement(
    State(s): State<AppState>,
    Path((business_id, directory_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<impl IntoResponse> {
    let result =
        sqlx::query("DELETE FROM business_placements WHERE business_id = $1 AND directory_id = $2")
            .bind(business_id)
            .bind(directory_id)
            .execute(&s.db)
            .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Placement not found".to_string()));
    }
    Ok(Json(json!({"removed": true})))
}
