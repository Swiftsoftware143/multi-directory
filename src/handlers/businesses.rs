//! Business CRUD and search handlers.

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::error::{validate_pagination, ApiResult, AppError};
use crate::models::*;
use crate::utils;
use crate::AppState;

/// W29 — the single place that answers "is this business already here?".
///
/// Identity order: the Google place id (durable — it survives renames and
/// re-imports), then the exact name + address pair (the best match available
/// for rows that do not carry a place id yet). A name alone is never an
/// identity: two different businesses legitimately share one.
pub(crate) async fn find_business_by_identity(
    db: &sqlx::PgPool,
    directory_id: Uuid,
    place_id: Option<&str>,
    name: &str,
    address: &str,
) -> Result<Option<Uuid>, AppError> {
    if let Some(pid) = place_id.map(str::trim).filter(|p| !p.is_empty()) {
        let hit = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM businesses WHERE directory_id = $1 AND place_id = $2 LIMIT 1",
        )
        .bind(directory_id)
        .bind(pid)
        .fetch_optional(db)
        .await?;
        if hit.is_some() {
            return Ok(hit);
        }
    }
    let hit = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM businesses
          WHERE directory_id = $1
            AND lower(btrim(name)) = lower(btrim($2))
            AND lower(btrim(COALESCE(address, ''))) = lower(btrim($3))
          LIMIT 1",
    )
    .bind(directory_id)
    .bind(name)
    .bind(address)
    .fetch_optional(db)
    .await?;
    Ok(hit)
}

/// W29 — a slug that cannot collide. Two distinct businesses that share a name
/// get their own record and their own URL instead of overwriting each other.
pub(crate) async fn unique_business_slug(
    db: &sqlx::PgPool,
    directory_id: Uuid,
    base: &str,
) -> Result<String, AppError> {
    let base = base.trim();
    let base = if base.is_empty() { "business" } else { base };
    for n in 1..=60u32 {
        let cand = if n == 1 {
            base.to_string()
        } else {
            format!("{base}-{n}")
        };
        let taken: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM businesses WHERE directory_id = $1 AND slug = $2",
        )
        .bind(directory_id)
        .bind(&cand)
        .fetch_one(db)
        .await?;
        if taken == 0 {
            return Ok(cand);
        }
    }
    Ok(format!(
        "{base}-{}",
        &Uuid::new_v4().simple().to_string()[..6]
    ))
}

/// GET /api/v1/directories/:slug/businesses
pub async fn list_businesses(
    State(s): State<AppState>,
    Path(slug): Path<String>,
    Query(qs): Query<ListBusinessesQuery>,
) -> ApiResult<impl IntoResponse> {
    let dir = sqlx::query_as::<_, Directory>("SELECT * FROM directories WHERE slug = \x241 ")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or(AppError::NotFound(format!(
            "Directory '{}' not found",
            slug
        )))?;

    let (page, per_page) = validate_pagination(qs.page, qs.per_page);
    let offset = (page - 1) * per_page;
    let dir_id = dir.id;

    // Statement text is a compile-time literal; every optional filter is appended as a
    // BIND only, so nothing is assembled at run time (class-14 paydown, kanban t_0d0e26a9).
    // Public listing excludes non-local business types (suppliers, farms, wholesalers,
    // distributors, manufacturers, associations — all B2B, surfaced only in the back office)
    // and franchises/big chains (is_franchise = true). These are NOT part of the public
    // community directory.
    const PUBLIC_FILTERS: &str = " AND COALESCE(b.business_type, 'local') = 'local' \
                                   AND COALESCE(b.is_franchise, false) = false \
                                   AND COALESCE(b.is_active, true) = true \
                                   AND COALESCE(b.status, 'active') NOT IN ('draft', 'prospect')";

    // Satellite cities: a paid business has a placement row in this directory. `$1` = the viewed
    // directory id, referenced from both the visibility clause and the locals-first sort.
    let sat = crate::entitlements::placement_visible("$1");

    let mut count_qb = sqlx::QueryBuilder::<sqlx::Postgres>::new(
        "SELECT COUNT(*) FROM businesses b WHERE (b.directory_id = ",
    );
    count_qb
        .push_bind(dir_id)
        .push(" OR ")
        .push(sat.as_str())
        .push(")")
        .push(PUBLIC_FILTERS);

    if let Some(ref q) = qs.q {
        if !q.is_empty() {
            count_qb
                .push(
                    " AND to_tsvector('english', b.name || ' ' || COALESCE(b.description, '') || ' ' || COALESCE(array_to_string(b.tags, ' '), '') || ' ' || COALESCE(array_to_string(b.owner_tags, ' '), '')) \
                     @@ plainto_tsquery('english', ",
                )
                .push_bind(q.as_str())
                .push(")");
        }
    }
    if let Some(cat_id) = qs.category_id {
        count_qb.push(" AND b.category_id = ").push_bind(cat_id);
    }
    if let Some(ref city) = qs.city {
        if !city.is_empty() {
            count_qb
                .push(" AND LOWER(b.city) = LOWER(")
                .push_bind(city.as_str())
                .push(")");
        }
    }
    if qs.lat.is_some() && qs.lng.is_some() && qs.radius.is_some() {
        count_qb
            .push(
                " AND b.latitude IS NOT NULL AND b.longitude IS NOT NULL AND \
                 (6371 * acos(cos(radians(",
            )
            .push_bind(qs.lat)
            .push(")) * cos(radians(b.latitude)) * cos(radians(b.longitude) - radians(")
            .push_bind(qs.lng)
            .push(")) + sin(radians(")
            .push_bind(qs.lat)
            .push(")) * sin(radians(b.latitude)))) < ")
            .push_bind(qs.radius);
    }

    let (total,): (i64,) = count_qb.build_query_as::<(i64,)>().fetch_one(&s.db).await?;

    // Sort — locals first (a satellite business must never outrank a business whose home is this
    // directory), then reassigned businesses (local_priority = 0, moved in from another directory
    // per work-queue line 41) sink to the bottom, then the secondary key. The leading boolean keys
    // leave every other business in its existing order.
    let order_by = match qs.sort.as_deref() {
        Some("rating") => {
            "(b.directory_id = $1) DESC, (COALESCE(b.local_priority, 3) = 0) ASC, b.rating DESC NULLS LAST, b.review_count DESC NULLS LAST"
        }
        Some("newest") => "(b.directory_id = $1) DESC, (COALESCE(b.local_priority, 3) = 0) ASC, b.created_at DESC",
        Some("oldest") => "(b.directory_id = $1) DESC, (COALESCE(b.local_priority, 3) = 0) ASC, b.created_at ASC",
        Some("name") => "(b.directory_id = $1) DESC, (COALESCE(b.local_priority, 3) = 0) ASC, b.name ASC",
        _ => "(b.directory_id = $1) DESC, (COALESCE(b.local_priority, 3) = 0) ASC, b.name ASC",
    };

    // Data query — same compile-time head and the same predicate set as the count above.
    let mut data_qb = sqlx::QueryBuilder::<sqlx::Postgres>::new(
        "SELECT b.* FROM businesses b WHERE (b.directory_id = ",
    );
    data_qb
        .push_bind(dir_id)
        .push(" OR ")
        .push(sat.as_str())
        .push(")")
        .push(PUBLIC_FILTERS);

    if let Some(ref q) = qs.q {
        if !q.is_empty() {
            data_qb
                .push(
                    " AND to_tsvector('english', b.name || ' ' || COALESCE(b.description, '') || ' ' || COALESCE(array_to_string(b.tags, ' '), '') || ' ' || COALESCE(array_to_string(b.owner_tags, ' '), '')) \
                     @@ plainto_tsquery('english', ",
                )
                .push_bind(q.as_str())
                .push(")");
        }
    }
    if let Some(cat_id) = qs.category_id {
        data_qb.push(" AND b.category_id = ").push_bind(cat_id);
    }
    if let Some(ref city) = qs.city {
        if !city.is_empty() {
            data_qb
                .push(" AND LOWER(b.city) = LOWER(")
                .push_bind(city.as_str())
                .push(")");
        }
    }
    if qs.lat.is_some() && qs.lng.is_some() && qs.radius.is_some() {
        data_qb
            .push(
                " AND b.latitude IS NOT NULL AND b.longitude IS NOT NULL AND \
                 (6371 * acos(cos(radians(",
            )
            .push_bind(qs.lat)
            .push(")) * cos(radians(b.latitude)) * cos(radians(b.longitude) - radians(")
            .push_bind(qs.lng)
            .push(")) + sin(radians(")
            .push_bind(qs.lat)
            .push(")) * sin(radians(b.latitude)))) < ")
            .push_bind(qs.radius);
    }

    // `order_by` is one of five hardcoded literals chosen by the match above, never request text.
    data_qb
        .push(" ORDER BY ")
        .push(order_by)
        .push(" LIMIT ")
        .push_bind(per_page)
        .push(" OFFSET ")
        .push_bind(offset);

    let businesses = data_qb
        .build_query_as::<Business>()
        .fetch_all(&s.db)
        .await?;

    let total_pages = (total as f64 / per_page as f64).ceil() as i64;

    Ok(Json(json!(PaginatedResponse {
        data: businesses,
        page,
        per_page,
        total,
        total_pages,
    })))
}

/// GET /api/v1/directories/:slug/businesses/:business_id_or_slug
pub async fn get_business(
    State(s): State<AppState>,
    Path((slug, business_id)): Path<(String, String)>,
) -> ApiResult<impl IntoResponse> {
    let dir = sqlx::query_as::<_, Directory>("SELECT * FROM directories WHERE slug = \x241 ")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or(AppError::NotFound(format!(
            "Directory '{}' not found",
            slug
        )))?;

    // Try by UUID first, then by slug
    let business = if let Ok(bid) = Uuid::parse_str(&business_id) {
        sqlx::query_as::<_, Business>(
            "SELECT * FROM businesses WHERE id = \x241 AND directory_id = \x242 AND COALESCE(is_active, true) = true AND COALESCE(status, 'active') NOT IN ('draft', 'prospect') ",
        )
        .bind(bid)
        .bind(dir.id)
        .fetch_optional(&s.db)
        .await?
    } else {
        sqlx::query_as::<_, Business>(
            "SELECT * FROM businesses WHERE slug = \x241 AND directory_id = \x242 AND COALESCE(is_active, true) = true AND COALESCE(status, 'active') NOT IN ('draft', 'prospect') ",
        )
        .bind(&business_id)
        .bind(dir.id)
        .fetch_optional(&s.db)
        .await?
    };

    let business = business.ok_or(AppError::NotFound("Business not found".to_string()))?;

    Ok(Json(json!(business)))
}

/// POST /api/v1/directories/:slug/businesses
pub async fn create_business(
    State(s): State<AppState>,
    Path(slug): Path<String>,
    Json(req): Json<CreateBusinessRequest>,
) -> ApiResult<impl IntoResponse> {
    if req.name.is_empty() || req.slug.is_empty() {
        return Err(AppError::Validation(
            "Name and slug are required".to_string(),
        ));
    }
    // One canonical address for every new listing (card W19): the same rule the directory
    // and network slugs use, so a new page never lands at a mixed-case or padded URL.
    let slug_c = crate::utils::slug::slugify(&req.slug);
    if slug_c.is_empty() {
        return Err(AppError::Validation(
            "The web address needs at least one letter or number, e.g. \"joes-plumbing\"."
                .to_string(),
        ));
    }

    // B119: refuse an unknown merge field in an authored description at save time.
    if let Some(ref desc) = req.description {
        let unknown = crate::merge_fields::unknown_fields(&[desc.as_str()]);
        if !unknown.is_empty() {
            return Err(AppError::BadRequest(format!(
                "Unknown merge field(s) in description: {}. Available fields: {}",
                unknown.join(", "),
                crate::merge_fields::names().join(", ")
            )));
        }
    }

    let dir = sqlx::query_as::<_, Directory>("SELECT * FROM directories WHERE slug = \x241 ")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or(AppError::NotFound(format!(
            "Directory '{}' not found",
            slug
        )))?;

    // Duplicate detection: same name AND same address in the same directory = a
    // duplicate. (A business may appear in multiple directories — different city
    // listings are distinct. A chain with multiple real locations in one city is
    // NOT a duplicate because the addresses differ.)
    //
    // Match rules:
    //   1. name matched (case-insensitive, trimmed) AND address matched (case/space normalised)
    //   2. OR same slug (backward-compat safety net for legacy imports)
    let dup = sqlx::query_scalar::<_, i64>(
        r#"SELECT COUNT(*) FROM businesses
           WHERE directory_id = $1 AND (
             (LOWER(TRIM(name)) = LOWER(TRIM($3))
               AND LOWER(REGEXP_REPLACE(COALESCE(address,''), '\s+', ' ', 'g'))
                   = LOWER(REGEXP_REPLACE(COALESCE($4,''), '\s+', ' ', 'g'))
               AND COALESCE($4,'') <> '')
             OR lower(slug) = lower($2)
           )"#,
    )
    .bind(dir.id)
    .bind(&slug_c)
    .bind(&req.name)
    .bind(&req.address)
    .fetch_one(&s.db)
    .await?;

    if dup > 0 {
        return Err(AppError::Duplicate(format!(
            "A business named '{}' already exists at this address in this directory",
            req.name
        )));
    }

    // Lifecycle (card B81): a record created as a draft/prospect is pre-populated but stays
    // hidden from every public surface until it is promoted to 'active'.
    let status = req
        .status
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "active".to_string());
    if !matches!(status.as_str(), "active" | "draft" | "prospect") {
        return Err(AppError::Validation(format!(
            "status must be 'active', 'draft' or 'prospect' (got '{status}')"
        )));
    }

    let business = sqlx::query_as::<_, Business>(
        r#"INSERT INTO businesses (directory_id, name, slug, description, category_id,
           address, city, state, zip, phone, email, website, latitude, longitude,
           business_type, is_franchise, status, is_active)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14,
           COALESCE($15, 'local'), COALESCE($16, false), $17, ($17 = 'active'))
           RETURNING *"#,
    )
    .bind(dir.id)
    .bind(&req.name)
    .bind(&slug_c)
    .bind(&req.description)
    .bind(req.category_id)
    .bind(&req.address)
    .bind(&req.city)
    .bind(&req.state)
    .bind(&req.zip)
    .bind(&req.phone)
    .bind(&req.email)
    .bind(&req.website)
    .bind(req.latitude)
    .bind(req.longitude)
    .bind(&req.business_type)
    .bind(req.is_franchise)
    .bind(&status)
    .fetch_one(&s.db)
    .await?;

    Ok((StatusCode::CREATED, Json(json!(business))))
}

/// PUT /api/v1/directories/:slug/businesses/:business_id
pub async fn update_business(
    State(s): State<AppState>,
    Path((_slug, business_id)): Path<(String, Uuid)>,
    Json(req): Json<UpdateBusinessRequest>,
) -> ApiResult<impl IntoResponse> {
    let _existing = sqlx::query_as::<_, Business>("SELECT * FROM businesses WHERE id = \x241 ")
        .bind(business_id)
        .fetch_optional(&s.db)
        .await?
        .ok_or(AppError::NotFound("Business not found".to_string()))?;

    // Validate cta_type if provided
    if let Some(ref cta) = req.cta_type {
        if !utils::is_valid_cta_type(cta) {
            return Err(AppError::BadRequest(format!(
                "Invalid CTA type '{}'. Must be one of: {}",
                cta,
                utils::VALID_CTA_TYPES.join(", ")
            )));
        }
    }

    // B119: a business description may use merge fields; refuse an unknown one with a
    // plain-English message rather than shipping raw braces to the listing page.
    if let Some(ref desc) = req.description {
        let unknown = crate::merge_fields::unknown_fields(&[desc.as_str()]);
        if !unknown.is_empty() {
            return Err(AppError::BadRequest(format!(
                "Unknown merge field(s) in description: {}. Available fields: {}",
                unknown.join(", "),
                crate::merge_fields::names().join(", ")
            )));
        }
    }

    // Lifecycle (card B81): promoting to 'active' publishes; 'draft'/'prospect' hides the
    // record from every public surface. One field drives both status and is_active.
    let status = req
        .status
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());
    if let Some(ref st) = status {
        if !matches!(st.as_str(), "active" | "draft" | "prospect") {
            return Err(AppError::Validation(format!(
                "status must be 'active', 'draft' or 'prospect' (got '{st}')"
            )));
        }
    }

    // Availability indicator (card B90): validate the weekly hours payload up-front so a
    // non-technical operator gets a plain-English 400 rather than a raw SQL/JSON error.
    // An explicit JSON null is the "Clear hours" action, NOT a payload to validate — skip it.
    if let Some(ref hours) = req.hours {
        if !hours.is_null() {
            validate_hours(hours).map_err(AppError::BadRequest)?;
        }
    }

    // "Typical response time" indicator (card B90, Thumbtack-style): a short plain-English note.
    // Validate up-front so an over-long value returns a plain-English 400. An empty/whitespace
    // value is the "Clear" action, not a payload to validate — skip it.
    if let Some(ref rt) = req.response_time {
        let t = rt.trim();
        if !t.is_empty() && t.chars().count() > 120 {
            return Err(AppError::BadRequest(
                "Response time must be 120 characters or fewer (e.g. \"usually responds within an hour\").".to_string(),
            ));
        }
    }

    // Neighbourhood granularity (card B90, Nextdoor-style): a free-text suburb/community label,
    // operator-set. Validate length up-front so an over-long value is a plain-English 400. An
    // empty/whitespace value is the "Clear" action (stored as NULL), not a payload to validate.
    if let Some(ref nb) = req.neighbourhood {
        if nb.trim().chars().count() > 80 {
            return Err(AppError::BadRequest(
                "Neighbourhood must be 80 characters or fewer (e.g. \"Palm Bay West\")."
                    .to_string(),
            ));
        }
    }

    // Public web address (card W19): the owner may rename the listing's page from the portal,
    // but the change has to be safe — a tidy address, a plain-English refusal when another
    // listing already uses it, and the OLD address remembered so existing links, printed QR
    // codes and search results redirect instead of dying.
    let new_slug = match req.slug.as_deref() {
        Some(raw) => {
            let want = crate::utils::slug::slugify(raw);
            if want.is_empty() {
                return Err(AppError::BadRequest(
                    "The web address cannot be blank — use letters, numbers and dashes, e.g. \
                     \"joes-plumbing\"."
                        .to_string(),
                ));
            }
            if want.chars().count() > 120 {
                return Err(AppError::BadRequest(
                    "The web address must be 120 characters or fewer.".to_string(),
                ));
            }
            if want != _existing.slug {
                let taken: Option<(Uuid,)> = sqlx::query_as(
                    "SELECT id FROM businesses WHERE directory_id = $1 AND lower(slug) = lower($2) \
                     AND id <> $3 LIMIT 1",
                )
                .bind(_existing.directory_id)
                .bind(&want)
                .bind(business_id)
                .fetch_optional(&s.db)
                .await?;
                if taken.is_some() {
                    return Err(AppError::BadRequest(format!(
                        "Another listing already uses the web address \"{want}\". Please choose a \
                         different one."
                    )));
                }
                // Remember the address being replaced so /…/businesses/<old> 301s to the new one.
                if !_existing.slug.trim().is_empty() {
                    let moved = sqlx::query(
                        "INSERT INTO business_slug_history (business_id, directory_id, slug) \
                         VALUES ($1, $2, $3) ON CONFLICT (directory_id, slug) DO NOTHING",
                    )
                    .bind(business_id)
                    .bind(_existing.directory_id)
                    .bind(&_existing.slug)
                    .execute(&s.db)
                    .await
                    .map_err(|e| {
                        AppError::Internal(format!("could not record old address: {e}"))
                    })?;
                    if moved.rows_affected() == 0 {
                        eprintln!(
                            "slug history: old address '{}' already recorded for another listing",
                            _existing.slug
                        );
                    }
                }
            }
            Some(want)
        }
        None => None,
    };

    let business = sqlx::query_as::<_, Business>(
        r#"UPDATE businesses SET
           name = COALESCE($1, name),
           slug = COALESCE($2, slug),
           description = COALESCE($3, description),
           content_updated_at = CASE WHEN COALESCE($3, description) IS DISTINCT FROM description
                                     THEN NOW() ELSE content_updated_at END,
           category_id = COALESCE($4, category_id),
           address = COALESCE($5, address),
           city = COALESCE($6, city),
           state = COALESCE($7, state),
           zip = COALESCE($8, zip),
           phone = COALESCE($9, phone),
           email = COALESCE($10, email),
           website = COALESCE($11, website),
           latitude = COALESCE($12, latitude),
           longitude = COALESCE($13, longitude),
           is_active = CASE WHEN $17 IS NOT NULL THEN ($17 = 'active') ELSE COALESCE($14, is_active) END,
           status = COALESCE($17, status),
           business_type = COALESCE($15, business_type),
           supplier_fields = COALESCE($16, supplier_fields),
           licensed = COALESCE($18, licensed),
           insured = COALESCE($19, insured),
           license_number = COALESCE($20, license_number),
           neighbourhood = CASE WHEN $21 IS NULL THEN neighbourhood
                                WHEN btrim($21) = '' THEN NULL
                                ELSE btrim($21) END,
           booking_widget_enabled = COALESCE($23, booking_widget_enabled),
           incentive_widget_enabled = COALESCE($24, incentive_widget_enabled),
           incentive_campaign_slug = CASE WHEN $25 IS NULL THEN incentive_campaign_slug
                                          WHEN btrim($25) = '' THEN NULL
                                          ELSE btrim($25) END,
           booking_checkout_url = CASE WHEN $26 IS NULL THEN booking_checkout_url
                                       WHEN btrim($26) = '' THEN NULL
                                       ELSE btrim($26) END,
           booking_charge_timing = COALESCE($27, booking_charge_timing),
           owner_tags = COALESCE($28, owner_tags),
           updated_at = NOW()
           WHERE id = $22 RETURNING *"#,
    )
    .bind(&req.name)
    .bind(new_slug.as_deref())
    .bind(&req.description)
    .bind(req.category_id)
    .bind(&req.address)
    .bind(&req.city)
    .bind(&req.state)
    .bind(&req.zip)
    .bind(&req.phone)
    .bind(&req.email)
    .bind(&req.website)
    .bind(req.latitude)
    .bind(req.longitude)
    .bind(req.is_active)
    .bind(&req.business_type)
    .bind(&req.supplier_fields)
    .bind(status.as_deref())
    .bind(req.licensed)
    .bind(req.insured)
    .bind(&req.license_number)
    .bind(&req.neighbourhood)
    .bind(business_id)
    .bind(req.booking_widget_enabled)
    .bind(req.incentive_widget_enabled)
    .bind(&req.incentive_campaign_slug)
    .bind(&req.booking_checkout_url)
    .bind(&req.booking_charge_timing)
    .bind(&req.owner_tags)
    .fetch_one(&s.db)
    .await?;

    // W29 — one edit, shown everywhere. A town/hub appearance is a REFERENCE to this
    // business, so the copy the public pages render is refreshed from the record the
    // owner just edited. It used to keep the values captured when the listing was
    // created, so an owner's correction never reached the public page.
    sqlx::query(
        r#"UPDATE business_listings SET
             business_name = b.name,
             address = b.address,
             phone = b.phone,
             website = b.website,
             description = b.description,
             logo_url = COALESCE(b.logo_url, business_listings.logo_url),
             updated_at = NOW()
           FROM businesses b
           WHERE business_listings.business_id = b.id AND b.id = $1"#,
    )
    .bind(business_id)
    .execute(&s.db)
    .await?;
    if req.cta_type.is_some() {
        let cta_value = req.cta_type.as_deref().unwrap_or("none");
        let meta_patch = serde_json::json!({"cta_type": cta_value});
        sqlx::query(
            r#"INSERT INTO business_meta (business_id, template, meta_data)
               VALUES ($1, $2, $3::jsonb)
               ON CONFLICT (business_id, template)
               DO UPDATE SET meta_data = business_meta.meta_data || $3::jsonb,
                             updated_at = NOW()"#,
        )
        .bind(business_id)
        .bind(crate::template_engine::TEMPLATE_BUSINESS_DETAIL)
        .bind(&meta_patch)
        .execute(&s.db)
        .await?;
    }

    // Availability indicator (card B90): persist the weekly opening hours into
    // `business_meta.meta_data->'hours'` — the exact place `get_business_detail` already reads
    // from. A JSON `null` clears them (the key is removed so the listing hides the block).
    if let Some(ref hours) = req.hours {
        if hours.is_null() {
            sqlx::query(
                r#"UPDATE business_meta
                   SET meta_data = meta_data - 'hours', updated_at = NOW()
                   WHERE business_id = $1"#,
            )
            .bind(business_id)
            .execute(&s.db)
            .await?;
            // Do not leave an empty shell behind: if the business-detail metadata row exists only
            // to carry hours and is now empty, remove it so "Clear hours" is a true no-op.
            sqlx::query(
                r#"DELETE FROM business_meta
                   WHERE business_id = $1 AND template = $2 AND meta_data = '{}'::jsonb"#,
            )
            .bind(business_id)
            .bind(crate::template_engine::TEMPLATE_BUSINESS_DETAIL)
            .execute(&s.db)
            .await?;
        } else {
            sqlx::query(
                r#"INSERT INTO business_meta (business_id, template, meta_data)
                   VALUES ($1, $2, jsonb_build_object('hours', $3::jsonb))
                   ON CONFLICT (business_id, template)
                   DO UPDATE SET meta_data = business_meta.meta_data || jsonb_build_object('hours', $3::jsonb),
                                 updated_at = NOW()"#,
            )
            .bind(business_id)
            .bind(crate::template_engine::TEMPLATE_BUSINESS_DETAIL)
            .bind(hours)
            .execute(&s.db)
            .await?;
        }
    }

    // "Typical response time" indicator (card B90, Thumbtack-style): persist the operator's note
    // into `business_meta.meta_data->'response_time'` — the place `get_business_detail` reads
    // from. An empty/whitespace string CLEARS it (key removed; an empty shell row is deleted so a
    // clear is a true no-op). The hours row and the response-time note share one business_meta row
    // (same template), so `meta_data || {...}` merges rather than clobbers.
    if let Some(ref rt) = req.response_time {
        let note = rt.trim();
        if note.is_empty() {
            sqlx::query(
                r#"UPDATE business_meta
                   SET meta_data = meta_data - 'response_time', updated_at = NOW()
                   WHERE business_id = $1"#,
            )
            .bind(business_id)
            .execute(&s.db)
            .await?;
            sqlx::query(
                r#"DELETE FROM business_meta
                   WHERE business_id = $1 AND template = $2 AND meta_data = '{}'::jsonb"#,
            )
            .bind(business_id)
            .bind(crate::template_engine::TEMPLATE_BUSINESS_DETAIL)
            .execute(&s.db)
            .await?;
        } else {
            sqlx::query(
                r#"INSERT INTO business_meta (business_id, template, meta_data)
                   VALUES ($1, $2, jsonb_build_object('response_time', to_jsonb($3::text)))
                   ON CONFLICT (business_id, template)
                   DO UPDATE SET meta_data = business_meta.meta_data || jsonb_build_object('response_time', to_jsonb($3::text)),
                                 updated_at = NOW()"#,
            )
            .bind(business_id)
            .bind(crate::template_engine::TEMPLATE_BUSINESS_DETAIL)
            .bind(note)
            .execute(&s.db)
            .await?;
        }
    }

    Ok(Json(json!(business)))
}

/// Validate the weekly-hours payload for the availability indicator (card B90). Accepts an
/// object whose optional `tz` is a non-empty string and whose `mon`..`sun` keys are either
/// `null` (closed) or `{"open":"HH:MM","close":"HH:MM"}`. Returns a plain-English message.
fn validate_hours(v: &serde_json::Value) -> Result<(), String> {
    let obj = v
        .as_object()
        .ok_or_else(|| "Hours must be an object of days (mon..sun).".to_string())?;
    const DAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
    let hhmm = |s: &str| {
        let b = s.as_bytes();
        b.len() == 5
            && b[2] == b':'
            && b[..2].iter().all(|c| c.is_ascii_digit())
            && b[3..].iter().all(|c| c.is_ascii_digit())
    };
    for (k, day) in obj.iter() {
        if k == "tz" {
            match day.as_str() {
                Some(s) if !s.trim().is_empty() => {}
                _ => return Err("Hours timezone (tz) must be a non-empty string.".to_string()),
            }
            continue;
        }
        if !DAYS.contains(&k.as_str()) {
            return Err(format!(
                "Unknown day '{k}' in hours. Use mon, tue, wed, thu, fri, sat, sun (and optional tz)."
            ));
        }
        if day.is_null() {
            continue; // closed that day
        }
        let d = day.as_object().ok_or_else(|| {
            format!("Hours for '{k}' must be null (closed) or an open/close object.")
        })?;
        let open = d
            .get("open")
            .and_then(|x| x.as_str())
            .ok_or_else(|| format!("Hours for '{k}' need an 'open' time (HH:MM)."))?;
        let close = d
            .get("close")
            .and_then(|x| x.as_str())
            .ok_or_else(|| format!("Hours for '{k}' need a 'close' time (HH:MM)."))?;
        if !hhmm(open) || !hhmm(close) {
            return Err(format!(
                "Hours for '{k}' must use 24-hour HH:MM (e.g. 09:00)."
            ));
        }
        if close.as_bytes() <= open.as_bytes() {
            return Err(format!(
                "Hours for '{k}': close time must be after open time (overnight hours are not supported)."
            ));
        }
    }
    Ok(())
}

/// GET /api/v1/listings

#[derive(Debug, Serialize)]
pub struct ListBusinessResult {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub rating: Option<f64>,
    pub directory_name: Option<String>,
    pub directory_slug: Option<String>,
}

impl sqlx::FromRow<'_, sqlx::postgres::PgRow> for ListBusinessResult {
    fn from_row(row: &sqlx::postgres::PgRow) -> sqlx::Result<Self> {
        use sqlx::Row;
        Ok(Self {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            slug: row.try_get("slug")?,
            description: row.try_get("description")?,
            category: row.try_get("category")?,
            city: row.try_get("city")?,
            state: row.try_get("state")?,
            phone: row.try_get("phone")?,
            website: row.try_get("website")?,
            rating: row.try_get("rating")?,
            directory_name: row.try_get("directory_name")?,
            directory_slug: row.try_get("directory_slug")?,
        })
    }
}

pub async fn list_all_businesses(State(s): State<AppState>) -> ApiResult<impl IntoResponse> {
    let businesses = sqlx::query_as::<_, ListBusinessResult>(
        "SELECT b.id, b.name, b.slug, b.description, cat.name AS category, \
                b.city, b.state, b.phone, b.website, b.rating, \
                d.name AS directory_name, d.slug AS directory_slug \
         FROM businesses b \
         LEFT JOIN directory_categories cat ON b.category_id = cat.id \
         LEFT JOIN directories d ON b.directory_id = d.id \
         ORDER BY b.name",
    )
    .fetch_all(&s.db)
    .await?;

    Ok(Json(businesses))
}

/// DELETE /api/v1/directories/:slug/businesses/:business_id
pub async fn delete_business(
    State(s): State<AppState>,
    Path((_slug, business_id)): Path<(String, Uuid)>,
) -> ApiResult<impl IntoResponse> {
    let result = sqlx::query("DELETE FROM businesses WHERE id = \x241")
        .bind(business_id)
        .execute(&s.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Business not found".to_string()));
    }

    Ok(Json(json!({"message": "Business deleted successfully"})))
}

/// GET /api/v1/directories/:slug/businesses/suggestions?q=...
pub async fn search_suggestions(
    State(s): State<AppState>,
    Path(slug): Path<String>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> ApiResult<axum::Json<serde_json::Value>> {
    let dir = sqlx::query_as::<_, Directory>("SELECT * FROM directories WHERE slug = \x241 ")
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or(AppError::NotFound(format!(
            "Directory '{}' not found",
            slug
        )))?;

    let q = params.get("q").cloned().unwrap_or_default();
    let limit = params
        .get("limit")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(10);

    if q.len() < 2 {
        let empty: Vec<BusinessSearchResult> = Vec::new();
        return Ok(Json(json!(empty)));
    }

    let results: Vec<BusinessSearchResult> = sqlx::query_as::<_, BusinessSearchResult>(
        r#"SELECT b.id, b.name, b.slug, b.city, b.state, dc.name as category_name
           FROM businesses b
           LEFT JOIN directory_categories dc ON b.category_id = dc.id
           WHERE b.directory_id = $1
             AND (b.name ILIKE $2 OR b.city ILIKE $2)
           ORDER BY
             CASE WHEN b.name ILIKE $2 THEN 0 ELSE 1 END,
             b.name ASC
           LIMIT $3"#,
    )
    .bind(dir.id)
    .bind(format!("%{}%", q))
    .bind(limit)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(serde_json::json!(results)))
}

#[derive(Debug, Deserialize)]
pub struct UploadImagesRequest {
    pub images: Vec<String>, // base64-encoded or full data URIs
}

/// Generous cap that still protects the box: the portal sends one photo per request
/// after the owner picks it from their phone, so a normal upload is 1 file.
const MAX_PHOTOS_PER_BUSINESS: usize = 12;
const MAX_PHOTO_BYTES: usize = 6 * 1024 * 1024;

/// POST /api/v1/businesses/:id/images — upload images for a business
/// Accepts JSON with `images` array of base64 or data URIs.
///
/// W24 part 2: this used to be a logged-in-but-unowned route (any account could add photos
/// to anybody's listing) with no size cap and fixed filenames (`photo_0.jpg` overwritten by
/// the next upload). It now requires the caller to administer or hold the claim on the
/// business, caps each file and the total count, and stores under a unique name.
pub async fn upload_business_images(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(business_id): Path<Uuid>,
    Json(req): Json<UploadImagesRequest>,
) -> ApiResult<impl IntoResponse> {
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &s.config.jwt_secret)?;
    crate::handlers::tenant_scope::assert_business_admin_or_claimant(&s.db, &claims, business_id)
        .await?;

    // Verify business exists
    let exists = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM businesses WHERE id = $1")
        .bind(business_id)
        .fetch_one(&s.db)
        .await?;

    if exists == 0 {
        return Err(AppError::NotFound("Business not found".to_string()));
    }

    if req.images.is_empty() {
        return Err(AppError::Validation("No images were sent".to_string()));
    }

    // Cap BEFORE writing any file, so a rejected upload never leaves orphan files behind.
    let current_photos: i64 = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_array_length(images), 0)::bigint FROM businesses WHERE id = $1",
    )
    .bind(business_id)
    .fetch_one(&s.db)
    .await?;
    if current_photos + req.images.len() as i64 > MAX_PHOTOS_PER_BUSINESS as i64 {
        return Err(AppError::Validation(format!(
            "This listing already has {current_photos} photos and you sent {} — the limit is {MAX_PHOTOS_PER_BUSINESS}. Remove a photo first.",
            req.images.len()
        )));
    }

    // B113: server-side plan photo-slot gate. No-op unless the business holds an active
    // subscription, so unsubscribed listings are unaffected.
    crate::entitlements::require_photo_slot(&s.db, business_id, req.images.len() as i64).await?;

    // Build URLs for uploaded images — for now store references to /uploads/
    // In future, upload to CDN. For MVP, we save base64 data to local files.
    let upload_dir = business_upload_dir(business_id);
    tokio::fs::create_dir_all(&upload_dir)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to create upload dir: {e}")))?;

    let mut saved_images: Vec<String> = Vec::new();

    for (i, img_data) in req.images.iter().enumerate() {
        // Support both data URIs and raw base64
        let (format_name, base64_data) =
            if let Some(stripped) = img_data.strip_prefix("data:image/") {
                let parts: Vec<&str> = stripped.splitn(2, ';').collect();
                let fmt = parts[0].to_string(); // e.g., "jpeg", "png", "webp"
                if parts.len() < 2 || !parts[1].starts_with("base64,") {
                    continue;
                }
                let data = &parts[1][7..]; // after "base64,"
                (fmt, data.to_string())
            } else {
                // Assume raw base64, default to jpeg
                ("jpeg".to_string(), img_data.clone())
            };

        // Only real web-image formats; anything else (or a decode failure) is skipped with a
        // warning instead of writing a file the browser cannot render.
        let ext = match format_name.as_str() {
            "jpeg" | "jpg" => "jpg",
            "png" => "png",
            "webp" => "webp",
            "gif" => "gif",
            other => {
                tracing::warn!(
                    "Refusing photo {i} for business {business_id}: unsupported type '{other}'"
                );
                continue;
            }
        };

        match base64::engine::general_purpose::STANDARD.decode(&base64_data) {
            Ok(bytes) => {
                if bytes.len() > MAX_PHOTO_BYTES {
                    tracing::warn!(
                        "Refusing photo {i} for business {business_id}: {} bytes exceeds the {MAX_PHOTO_BYTES}-byte limit",
                        bytes.len()
                    );
                    continue;
                }
                // Unique name per upload: the old `photo_0.jpg` was overwritten by the next
                // upload of the same slot, so the URL never changed and every browser cache
                // kept serving the first picture.
                let filename = format!("photo_{}.{}", Uuid::new_v4(), ext);
                let path = format!("{}/{}", upload_dir, filename);
                if let Err(e) = tokio::fs::write(&path, &bytes).await {
                    tracing::warn!("Failed to write photo {i} for business {business_id}: {e}");
                    continue;
                }
                // URL accessible at /uploads/businesses/{uuid}/photo_{i}.{ext}
                saved_images.push(format!("/uploads/businesses/{}/{}", business_id, filename));
            }
            Err(e) => {
                tracing::warn!("Failed to decode base64 photo {i}: {e}");
            }
        }
    }

    if saved_images.is_empty() {
        return Err(AppError::Validation(
            "No valid images found in request".to_string(),
        ));
    }

    // Append to existing images JSONB array (dedup by URL)
    let existing: Vec<String> = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT COALESCE(images, '[]'::jsonb) FROM businesses WHERE id = $1",
    )
    .bind(business_id)
    .fetch_one(&s.db)
    .await?
    .as_array()
    .map(|arr| {
        arr.iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect()
    })
    .unwrap_or_default();

    // Merge: existing first, then new ones that aren't already present
    let all_images: Vec<String> = {
        let mut seen = std::collections::HashSet::new();
        let mut merged = Vec::new();
        for img in &existing {
            if seen.insert(img.clone()) {
                merged.push(img.clone());
            }
        }
        for img in &saved_images {
            if seen.insert(img.clone()) {
                merged.push(img.clone());
            }
        }
        merged
    };

    let images_json = serde_json::to_value(&all_images)
        .map_err(|e| AppError::Internal(format!("JSON error: {e}")))?;

    sqlx::query("UPDATE businesses SET images = $1::jsonb, updated_at = NOW() WHERE id = $2")
        .bind(&images_json)
        .bind(business_id)
        .execute(&s.db)
        .await?;

    // Advance any open deal to "Contacted" stage if we're still at "Lead"
    let _ = advance_deal_to_contacted(&s.db, business_id).await;

    Ok((
        StatusCode::OK,
        Json(json!({
            "success": true,
            "uploaded": saved_images.len(),
            "total_images": all_images.len(),
            "images": all_images
        })),
    ))
}

#[derive(Debug, Deserialize)]
pub struct SetImagesRequest {
    pub images: Vec<String>,
}

/// Photo storage root: the container bind-mounts `/opt/swift/www/zaarhub.com/uploads`
/// (`docker inspect multidirectory`) and `audience::serve_media` serves it back at `/uploads/*`,
/// so a URL stored here is publicly fetchable.
fn business_upload_dir(business_id: Uuid) -> String {
    format!("/opt/swift/www/zaarhub.com/uploads/businesses/{business_id}")
}

async fn load_business_images(
    db: &sqlx::PgPool,
    business_id: Uuid,
) -> Result<Vec<String>, AppError> {
    let raw: Option<serde_json::Value> =
        sqlx::query_scalar("SELECT images FROM businesses WHERE id = $1")
            .bind(business_id)
            .fetch_optional(db)
            .await?
            .flatten();
    Ok(raw
        .and_then(|v| v.as_array().cloned())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default())
}

/// GET /api/v1/businesses/:id/images — the listing's own photos, in display order.
pub async fn list_business_images(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(business_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &s.config.jwt_secret)?;
    crate::handlers::tenant_scope::assert_business_admin_or_claimant(&s.db, &claims, business_id)
        .await?;
    let images = load_business_images(&s.db, business_id).await?;
    Ok(Json(json!({ "images": images })))
}

/// PUT /api/v1/businesses/:id/images — keep exactly these photos (remove and reorder).
///
/// Only URLs already stored on this business are accepted, so the endpoint can never be used
/// to point a listing at somebody else's file or an off-site image.
pub async fn set_business_images(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(business_id): Path<Uuid>,
    Json(req): Json<SetImagesRequest>,
) -> ApiResult<impl IntoResponse> {
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(&headers, &s.config.jwt_secret)?;
    crate::handlers::tenant_scope::assert_business_admin_or_claimant(&s.db, &claims, business_id)
        .await?;

    let current = load_business_images(&s.db, business_id).await?;
    if let Some(unknown) = req.images.iter().find(|u| !current.contains(u)) {
        return Err(AppError::Validation(format!(
            "'{unknown}' is not a photo of this listing"
        )));
    }

    let images_json = serde_json::to_value(&req.images)
        .map_err(|e| AppError::Internal(format!("JSON error: {e}")))?;
    sqlx::query("UPDATE businesses SET images = $1::jsonb, updated_at = NOW() WHERE id = $2")
        .bind(&images_json)
        .bind(business_id)
        .execute(&s.db)
        .await?;

    Ok(Json(json!({ "success": true, "images": req.images })))
}

/// Advance a deal from "Lead" to "Contacted" when images are uploaded.
async fn advance_deal_to_contacted(db: &sqlx::PgPool, business_id: Uuid) -> Result<(), String> {
    // Find a claimed business that has an open deal at "Lead" stage
    let deal_id: Option<Uuid> = sqlx::query_scalar(
        r#"SELECT dr.id FROM crm_deal_records dr
           JOIN claimed_businesses cb ON cb.business_id = $1
           WHERE dr.title ILIKE (SELECT name FROM businesses WHERE id = $1) || '%'
             AND dr.stage = 'Lead'
             AND dr.status = 'open'
           LIMIT 1"#,
    )
    .bind(business_id)
    .fetch_optional(db)
    .await
    .map_err(|e| format!("DB error finding deal: {e}"))?
    .flatten();

    if let Some(deal_id) = deal_id {
        sqlx::query(
            "UPDATE crm_deal_records SET stage = 'Contacted', updated_at = NOW() WHERE id = $1",
        )
        .bind(deal_id)
        .execute(db)
        .await
        .map_err(|e| format!("Failed to advance deal: {e}"))?;
        tracing::info!("[pipeline] Advanced deal {deal_id} to 'Contacted' after image upload");
    }

    Ok(())
}
