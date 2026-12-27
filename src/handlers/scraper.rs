//! Scraper Engine — BL18, BL19, BL21, BL24
//! Modular scraping system for business directories, chambers, and phone-image capture.
//! Each scraper is a separate module implementing the Scraper trait.
//! Results flow through the pipeline at /pipeline/ingest for dedup/merge.

use axum::{extract::State, response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::error::{ApiResult, AppError};
use crate::handlers::pipeline::{
    find_existing_by_phone, find_existing_by_website, pipeline_ingest,
};
use crate::handlers::provider_keys_handler::resolve_provider_key_for_directory_ref;
use crate::AppState;

// ── Scraper Configuration ──

#[derive(Debug, Deserialize)]
pub struct ScraperConfig {
    pub directory_id: Option<String>,
    pub location: Option<String>, // city, state or zip
    pub query: Option<String>,    // category or keyword filter
    pub max_results: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct ScraperResult {
    pub source: String,
    pub businesses: Vec<ScrapedBusiness>,
    pub total_found: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ScrapedBusiness {
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub zip: Option<String>,
    pub category: Option<String>,
    pub rating: Option<f64>,
    pub review_count: Option<i32>,
    pub image_urls: Vec<String>,
    pub source_url: Option<String>,
}

// ── Google Places Scraper (already has API in provider_keys) ──

/// POST /api/v1/scraper/import — unified data import endpoint
/// Admin selects source, business type, location, and keyword.
/// Returns matched/mergeable results for review before committing.

#[derive(Debug, Deserialize)]
pub struct DataImportRequest {
    /// Source: "google_places", "brightlocal", "yext", "uberall", "chamber", "nextdoor", "yellowpages", "manta"
    pub source: String,
    /// "business" or "supplier" — determines business_type tag
    pub business_type: String,
    pub location: String,
    pub keyword: Option<String>,
    pub directory_id: Option<String>,
    pub max_results: Option<i32>,
    /// If true, import directly without review
    pub auto_import: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ImportReviewResult {
    pub source: String,
    pub business_type: String,
    pub location: String,
    pub keyword: String,
    pub businesses: Vec<ImportReviewBusiness>,
    pub total_found: usize,
}

#[derive(Debug, Serialize)]
pub struct ImportReviewBusiness {
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub zip: Option<String>,
    pub category: Option<String>,
    pub rating: Option<f64>,
    pub review_count: Option<i32>,
    pub image_urls: Vec<String>,
    /// If a match exists in the DB, show the existing business info
    pub existing_match: Option<ExistingMatch>,
    /// Whether this would be a create or merge
    pub action: String, // "create", "merge", "duplicate"
}

#[derive(Debug, Serialize)]
pub struct ExistingMatch {
    pub id: String,
    pub name: String,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub fields_to_merge: Vec<String>,
}

/// Unified data import endpoint
pub async fn data_import(
    State(s): State<AppState>,
    Json(req): Json<DataImportRequest>,
) -> ApiResult<impl IntoResponse> {
    // Route to the appropriate source handler
    match req.source.as_str() {
        "google_places" => google_places_import(State(s), req).await,
        _ => Err(AppError::BadRequest(format!(
            "Source '{}' not yet implemented. Available: google_places",
            req.source
        ))),
    }
}

async fn google_places_import(
    s: State<AppState>,
    req: DataImportRequest,
) -> ApiResult<impl IntoResponse> {
    // The key is resolved as the TARGET directory reads it: its own key first, then its network's,
    // then the platform key. A key belonging to another city is never used for this import.
    let api_key = resolve_provider_key_for_directory_ref(
        &s.db,
        req.directory_id.as_deref(),
        "google_places",
    )
    .await
    .ok_or_else(|| AppError::BadRequest("Google Places API key not configured. Paste it in the admin panel > Provider API Keys.".into()))?;

    let query = match (&req.keyword, req.business_type.as_str()) {
        (Some(kw), _) if !kw.is_empty() => format!("{} in {}", kw, req.location),
        (_, "supplier") => format!("wholesale suppliers distributors in {}", req.location),
        (_, _) => format!("businesses in {}", req.location),
    };

    let max_results = req.max_results.unwrap_or(20).min(60);
    let url = format!(
        "https://maps.googleapis.com/maps/api/place/textsearch/json?query={}&key={}&maxresults={}",
        urlencoding_encode(&query),
        api_key,
        max_results
    );

    let resp = reqwest::get(&url)
        .await
        .map_err(|e| AppError::BadRequest(format!("Google Places API error: {}", e)))?
        .json::<serde_json::Value>()
        .await
        .map_err(|e| AppError::BadRequest(format!("Failed to parse response: {}", e)))?;

    let results = resp
        .get("results")
        .and_then(|r| r.as_array())
        .cloned()
        .unwrap_or_default();
    let mut businesses = Vec::new();

    // Resolve directory_id
    let dir_id = if let Some(ref did) = req.directory_id {
        if let Ok(u) = Uuid::parse_str(did) {
            Some(u)
        } else {
            sqlx::query_scalar("SELECT id FROM directories WHERE slug = $1 LIMIT 1")
                .bind(did)
                .fetch_optional(&s.db)
                .await
                .unwrap_or(None)
        }
    } else {
        None
    };

    for place in &results {
        let name = place
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown")
            .to_string();
        let formatted_addr = place
            .get("formatted_address")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let addr_parts: Vec<&str> = formatted_addr.split(',').collect();
        let city = addr_parts.first().map(|s| s.trim().to_string());
        let rest = addr_parts.get(1).map(|s| s.trim().to_string());

        // Check for existing match by phone, website, or name+city
        let phone = place
            .get("formatted_phone_number")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let website = place
            .get("website")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let mut existing_match = None;
        let mut action = "create".to_string();

        if let Some(ref p) = phone {
            if let Ok(Some(id)) = find_existing_by_phone(&s.db, p, dir_id).await {
                let existing_name: Option<String> =
                    sqlx::query_scalar("SELECT name FROM businesses WHERE id = $1")
                        .bind(id)
                        .fetch_optional(&s.db)
                        .await
                        .unwrap_or(None);
                existing_match = Some(ExistingMatch {
                    id: id.to_string(),
                    name: existing_name.unwrap_or_default(),
                    phone: phone.clone(),
                    website: website.clone(),
                    fields_to_merge: vec![
                        "description".into(),
                        "website".into(),
                        "rating".into(),
                        "review_count".into(),
                        "images".into(),
                    ],
                });
                action = "merge".to_string();
            }
        }

        if existing_match.is_none() {
            if let Some(ref w) = website {
                if let Ok(Some(id)) = find_existing_by_website(&s.db, w, dir_id).await {
                    let existing_name: Option<String> =
                        sqlx::query_scalar("SELECT name FROM businesses WHERE id = $1")
                            .bind(id)
                            .fetch_optional(&s.db)
                            .await
                            .unwrap_or(None);
                    existing_match = Some(ExistingMatch {
                        id: id.to_string(),
                        name: existing_name.unwrap_or_default(),
                        phone: phone.clone(),
                        website: website.clone(),
                        fields_to_merge: vec![
                            "phone".into(),
                            "description".into(),
                            "rating".into(),
                        ],
                    });
                    action = "merge".to_string();
                }
            }
        }

        let category = place
            .get("types")
            .and_then(|t| t.as_array())
            .and_then(|a| a.first())
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        businesses.push(ImportReviewBusiness {
            name,
            phone,
            email: None,
            website,
            address: Some(formatted_addr.to_string()),
            city,
            state: rest,
            zip: None,
            category,
            rating: place.get("rating").and_then(|v| v.as_f64()),
            review_count: place
                .get("user_ratings_total")
                .and_then(|v| v.as_i64())
                .map(|i| i as i32),
            image_urls: vec![],
            existing_match,
            action,
        });
    }

    // If auto_import, push through pipeline
    if req.auto_import.unwrap_or(false) && !businesses.is_empty() {
        let ingest_req = crate::handlers::pipeline::IngestRequest {
            source: "google_places".into(),
            directory_id: req.directory_id.clone(),
            businesses: businesses
                .iter()
                .map(|b| crate::handlers::pipeline::IngestBusiness {
                    name: Some(b.name.clone()),
                    description: None,
                    phone: b.phone.clone(),
                    email: b.email.clone(),
                    website: b.website.clone(),
                    address: b.address.clone(),
                    city: b.city.clone(),
                    state: b.state.clone(),
                    zip: b.zip.clone(),
                    latitude: None,
                    longitude: None,
                    category: b.category.clone(),
                    rating: b.rating,
                    review_count: b.review_count,
                    image_urls: None,
                    business_type: if req.business_type == "supplier" {
                        Some("supplier".into())
                    } else {
                        None
                    },
                })
                .collect(),
        };
        // Fire and forget — results go through pipeline
        let _ = pipeline_ingest(s, Json(ingest_req)).await;
    }

    Ok(Json(json!(ImportReviewResult {
        source: "google_places".into(),
        business_type: req.business_type,
        location: req.location,
        keyword: query,
        total_found: businesses.len(),
        businesses,
    })))
}

/// GET /api/v1/scraper/providers — list available scraper sources and their key status
/// POST /api/v1/scraper/populate-category — search Google Places and insert real
/// businesses directly into a specific directory category (e.g. a Fine Dining cuisine)
/// for a given city. Dedups on (directory_id, slug). This is the admin tool David asked
/// for to populate each dining sub-category with businesses per city.
#[derive(Debug, Deserialize)]
pub struct PopulateCategoryRequest {
    /// Directory (city network) to insert businesses into — UUID or slug.
    pub directory_id: String,
    /// Category (cuisine) to assign businesses to — UUID or slug.
    pub category_id: String,
    /// Human city name, e.g. "Tampa, FL".
    pub location: String,
    /// Override search query (defaults to "<cuisine-name> restaurants in <location>" if omitted).
    pub query: Option<String>,
    /// Max results to fetch from Google Places (capped at 60).
    pub max_results: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct PopulateCategoryResult {
    pub directory_id: String,
    pub category_id: String,
    pub location: String,
    pub query: String,
    pub total_found: usize,
    pub created: usize,
    pub skipped_duplicate: usize,
    /// Added as a listing but NOT filed under the requested category: the provider record named no
    /// decided trade, so the listing is a local business with no trade (kanban t_0f61ea40).
    pub unfiled: usize,
    pub failed: usize,
    pub errors: Vec<String>,
}

pub async fn populate_category(
    State(s): State<AppState>,
    Json(req): Json<PopulateCategoryRequest>,
) -> ApiResult<impl IntoResponse> {
    // Resolve directory (UUID or slug)
    let dir_id: Uuid = if let Ok(u) = Uuid::parse_str(&req.directory_id) {
        u
    } else {
        sqlx::query_scalar("SELECT id FROM directories WHERE slug = $1 LIMIT 1")
            .bind(&req.directory_id)
            .fetch_optional(&s.db)
            .await?
            .ok_or_else(|| AppError::BadRequest("Directory not found".into()))?
    };

    // Resolve category (UUID or slug)
    let (cat_id, cat_name): (Uuid, String) = if let Ok(u) = Uuid::parse_str(&req.category_id) {
        let name: Option<String> =
            sqlx::query_scalar("SELECT name FROM directory_categories WHERE id = $1")
                .bind(u)
                .fetch_optional(&s.db)
                .await?;
        let name = name.ok_or_else(|| AppError::BadRequest("Category not found".into()))?;
        (u, name)
    } else {
        sqlx::query_as::<_, (Uuid, String)>(
            "SELECT id, name FROM directory_categories WHERE slug = $1 LIMIT 1",
        )
        .bind(&req.category_id)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::BadRequest("Category not found".into()))?
    };

    // Build search query
    let query = req
        .query
        .filter(|q| !q.trim().is_empty())
        .unwrap_or_else(|| format!("{} restaurants in {}", cat_name, req.location));
    let max_results = req.max_results.unwrap_or(20).min(60);

    let api_key =
        crate::handlers::data_company::get_google_api_key(&s, Some(&dir_id.to_string())).await?;

    let url = format!(
        "https://maps.googleapis.com/maps/api/place/textsearch/json?query={}&key={}&maxresults={}",
        urlencoding_encode(&query),
        api_key,
        max_results
    );

    let resp = reqwest::get(&url)
        .await
        .map_err(|e| AppError::BadRequest(format!("Google Places API error: {}", e)))?;
    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| AppError::BadRequest(format!("Failed to parse response: {}", e)))?;

    let results = body
        .get("results")
        .and_then(|r| r.as_array())
        .cloned()
        .unwrap_or_default();

    let mut created = 0usize;
    let mut skipped = 0usize;
    let mut unfiled = 0usize;
    let mut failed = 0usize;
    let mut errors = Vec::new();

    for place in &results {
        let name = place
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        if name.is_empty() {
            continue;
        }
        let name = name.to_string();

        // Slugify name for the unique (directory_id, slug) key.
        let slug: String = name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-') // collapse runs
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join("-");

        // Parse address into street / city / state+zip
        let formatted_addr = place
            .get("formatted_address")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let parts: Vec<&str> = formatted_addr.split(',').map(|p| p.trim()).collect();
        let address = parts.first().map(|s| s.to_string()).unwrap_or_default();
        let city = if parts.len() > 1 {
            Some(parts[1].to_string())
        } else {
            None
        };
        let state_zip = if parts.len() > 2 {
            Some(parts[2].to_string())
        } else {
            None
        };
        let phone = place
            .get("formatted_phone_number")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let website = place
            .get("website")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let rating = place.get("rating").and_then(|v| v.as_f64());
        let review_count = place
            .get("user_ratings_total")
            .and_then(|v| v.as_i64())
            .map(|i| i as i32);
        // THE TRUTH RULE (kanban t_0f61ea40): this endpoint stamps the SEARCH TERM's category on
        // every result it returns, which is how a property-management company came to be published
        // as "Landscaping in Winter Garden". The provider record in hand says what the business
        // actually is, so a result is filed under `cat_name` only when that record decides it —
        // the same rule the retire sweep applies. Everything else is still listed, as a local
        // business with no trade, which is exactly what we can prove about it.
        let types: Vec<String> = place
            .get("types")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|t| t.as_str())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let filed = crate::utils::category_guard::is_decided(&name, &types, &cat_name);
        // Big chains / national franchises are not for the community directory (David):
        // flag them the same way the Google refresh does, so they are excluded from public
        // listings instead of being published as a small local business.
        let franchise = crate::utils::franchise::is_likely_franchise(&name, &types);
        let latitude = place
            .get("geometry")
            .and_then(|g| g.get("location"))
            .and_then(|l| l.get("lat"))
            .and_then(|v| v.as_f64());
        let longitude = place
            .get("geometry")
            .and_then(|g| g.get("location"))
            .and_then(|l| l.get("lng"))
            .and_then(|v| v.as_f64());

        let res = sqlx::query(
            "INSERT INTO businesses (directory_id, name, slug, category_id, address, city, state, \
             phone, email, website, latitude, longitude, rating, review_count, business_type, \
             is_franchise, is_active) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,NULL,$9,$10,$11,$12,$13,'local',$14,true) \
             ON CONFLICT (directory_id, slug) DO NOTHING",
        )
        .bind(dir_id)
        .bind(&name)
        .bind(&slug)
        .bind(if filed { Some(cat_id) } else { None })
        .bind(address)
        .bind(city)
        .bind(state_zip)
        .bind(&phone)
        .bind(&website)
        .bind(latitude)
        .bind(longitude)
        .bind(rating)
        .bind(review_count)
        .bind(franchise)
        .execute(&s.db)
        .await;

        match res {
            Ok(r) => {
                let rows_affected: u64 = r.rows_affected();
                if rows_affected > 0 {
                    created += 1;
                    if !filed {
                        unfiled += 1;
                    }
                } else {
                    skipped += 1;
                }
            }
            Err(e) => {
                failed += 1;
                errors.push(format!("'{}': {}", name, e));
            }
        }
    }

    Ok(Json(json!(PopulateCategoryResult {
        directory_id: dir_id.to_string(),
        category_id: cat_id.to_string(),
        location: req.location,
        query,
        total_found: results.len(),
        created,
        skipped_duplicate: skipped,
        // Added as a listing but not filed under the requested category: the provider record named
        // no decided trade, so it stays a local business with no trade (kanban t_0f61ea40).
        unfiled,
        failed,
        errors,
    })))
}

pub async fn list_scraper_providers(State(s): State<AppState>) -> ApiResult<impl IntoResponse> {
    let providers = sqlx::query_as::<_, (String, String, bool)>(
        r#"SELECT ap.key, ap.name, pk.api_key IS NOT NULL as has_key
           FROM available_providers ap
           LEFT JOIN provider_keys pk ON pk.provider = ap.key AND pk.tenant_id = $1
           WHERE ap.key IN ('google_places','brightlocal','yext','uberall')
           ORDER BY ap.name"#,
    )
    .bind(uuid::Uuid::nil())
    .fetch_all(&s.db)
    .await?;

    let result: Vec<serde_json::Value> = providers
        .into_iter()
        .map(|(key, name, has_key)| {
            json!({
                "key": key, "name": name, "configured": has_key
            })
        })
        .collect();

    Ok(Json(json!({"providers": result, "total": result.len()})))
}

/// POST /api/v1/scraper/google-places — run Google Places scraper
pub async fn scrape_google_places(
    State(s): State<AppState>,
    Json(cfg): Json<ScraperConfig>,
) -> ApiResult<impl IntoResponse> {
    // The key is resolved as the TARGET directory reads it: its own key first, then its network's,
    // then the platform key. A key belonging to another city is never used for this scrape.
    let api_key = resolve_provider_key_for_directory_ref(
        &s.db,
        cfg.directory_id.as_deref(),
        "google_places",
    )
    .await
    .ok_or_else(|| AppError::BadRequest("Google Places API key not configured. Paste it in the admin panel > Provider API Keys.".into()))?;

    let location = cfg.location.as_deref().unwrap_or("Tampa, FL");
    let query = cfg.query.as_deref().unwrap_or("restaurants");
    let max_results = cfg.max_results.unwrap_or(20).min(60);

    // Call Google Places API
    let url = format!(
        "https://maps.googleapis.com/maps/api/place/textsearch/json?query={}+in+{}&key={}&maxresults={}",
        urlencoding_encode(query),
        urlencoding_encode(location),
        api_key,
        max_results
    );

    let resp = reqwest::get(&url)
        .await
        .map_err(|e| AppError::BadRequest(format!("Google Places API error: {}", e)))?
        .json::<serde_json::Value>()
        .await
        .map_err(|e| AppError::BadRequest(format!("Failed to parse response: {}", e)))?;

    let results = resp
        .get("results")
        .and_then(|r| r.as_array())
        .cloned()
        .unwrap_or_default();
    let mut businesses = Vec::new();

    for place in &results {
        let name = place
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown")
            .to_string();
        let formatted_addr = place
            .get("formatted_address")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let parts: Vec<&str> = formatted_addr.split(',').collect();
        let city = parts.first().map(|s| s.trim().to_string());
        let state_zip = parts.get(1).map(|s| s.trim().to_string());

        businesses.push(ScrapedBusiness {
            name,
            phone: place
                .get("formatted_phone_number")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            email: None,
            website: place
                .get("website")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            address: Some(formatted_addr.to_string()),
            city,
            state: state_zip,
            zip: None,
            category: place
                .get("types")
                .and_then(|t| t.as_array())
                .and_then(|a| a.first())
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            rating: place.get("rating").and_then(|v| v.as_f64()),
            review_count: place
                .get("user_ratings_total")
                .and_then(|v| v.as_i64())
                .map(|i| i as i32),
            image_urls: vec![],
            source_url: place
                .get("url")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
        });
    }

    let total = businesses.len();
    Ok(Json(json!(ScraperResult {
        source: "google_places".into(),
        businesses,
        total_found: total,
        errors: vec![],
    })))
}

fn urlencoding_encode(s: &str) -> String {
    s.split(' ').collect::<Vec<_>>().join("+")
}
