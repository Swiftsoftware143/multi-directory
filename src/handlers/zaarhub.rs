//! ZaarHub community directory frontend API endpoints
//! New endpoints for the community-driven directory experience.

use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use std::collections::HashMap;
use uuid::Uuid;

use crate::error::{ApiResult, AppError};
use crate::handlers::subfolder::{state_slug, us_state_name};
use crate::AppState;

// ── Response types ──────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize)]
pub struct ActivityItem {
    pub id: String,
    pub activity_type: String, // "review", "deal_added", "business_claimed", "event"
    pub message: String,
    pub business_name: Option<String>,
    pub business_slug: Option<String>,
    pub directory_slug: Option<String>,
    pub directory_name: Option<String>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct ActivityQuery {
    /// Optional directory slug. When present the feed is scoped to that city (the card-B90
    /// city local feed); when absent it is the network-wide feed the homepage renders.
    pub directory: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DirectoryHomepageData {
    pub directory: DirectorySummary,
    pub stats: DirectoryStats,
    pub featured_businesses: Vec<BusinessCard>,
    /// Towns that make up this city's local area — the directory's own town first, then
    /// neighbouring towns inside [`LOCAL_AREA_KM`] of it (W22). The city page renders ONE town
    /// at a time and opens on `home_town`, so a business from another town is never presented
    /// as if it were in this city (a Melbourne FL business listed under Palm Bay).
    pub local_towns: Vec<LocalTown>,
    /// The directory's own town, normalised from `directories.city` (`"Palm Bay, FL"` -> `"Palm Bay"`).
    /// `None` when the directory has no city set — the page then keeps its old show-everything behaviour.
    pub home_town: Option<String>,
    /// Ranked, review-backed "top rated" list for this city (card B90 — top-rated lists).
    /// Ordered by rating then review volume; only listings with at least one review.
    pub top_rated: Vec<Value>,
    pub recent_reviews: Vec<ReviewCard>,
    pub active_deals: Vec<DealCard>,
    pub upcoming_events: Vec<EventCard>,
    pub categories: Vec<CategoryPill>,
    /// Slugs of the dining categories the synthetic "Places to Eat" pill resolves to, so the
    /// frontend filterCity('dining') can match the full browsable dining set per city.
    pub dining_slugs: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spotlights: Option<Vec<Value>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DirectorySummary {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub city: Option<String>,
    pub business_count: i64,
    pub image_url: Option<String>,
    /// B90: the directory's hiring/quality guarantee (Angie's-List style public trust
    /// statement), as configured in `directories.zaarhub_config.guarantee`. Present only
    /// when it is enabled AND carries text, so the front end never renders an empty badge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guarantee: Option<Value>,
    /// B90: Angie's-List-style "typical cost" rows for this city
    /// (`directories.zaarhub_config.cost_guides`). Present only when the list is non-empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_guides: Option<Value>,
    /// B90: Nextdoor-style local notices (short community announcements) for this city
    /// (`directories.zaarhub_config.notices`). Present only when the list is non-empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notices: Option<Value>,
    /// The company's Headquarters (ONE value for the whole company, from `zaarhub_site_config`;
    /// David's MD STRUCTURE rule). A city needs no address of its own. Present only when set, so
    /// the front end never renders an empty line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headquarters: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DirectoryStats {
    pub total_businesses: i64,
    pub total_reviews: i64,
    pub total_deals: i64,
    pub total_events: i64,
}

/// How far from a city's own centre a neighbouring town still counts as part of its local area
/// (W22). Palm Bay's own towns — Melbourne ~5 km, Indialantic ~12 km, Satellite Beach ~20 km,
/// Malabar ~15 km — are inside it; import errors such as Palm Beach Gardens (~140 km), Palm
/// Harbor (~250 km) and Palm City (~55 km) are outside it and are not shown on the city page.
pub const LOCAL_AREA_KM: f64 = 40.0;

/// The same local-area rule, shared with the server-rendered town pages
/// (`/<city>/<town>`, W26) so a town the city page counts is exactly a town a
/// crawler can reach — one definition, never two that drift.
pub(crate) fn town_slug(raw: &str) -> String {
    let key = town_key(raw);
    let mut out = String::with_capacity(key.len());
    let mut dash = false;
    for ch in key.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

/// One town on a city page: what the town is called, how many of its businesses this directory
/// holds, and whether it is the directory's own city (the town the page opens on).
#[derive(Debug, Serialize, Deserialize)]
pub struct LocalTown {
    /// `satellite_towns.town_key` — the lower-cased town name. The value an article,
    /// a town page and a listing's `city` all share, so the portal can file a post to
    /// exactly the town the directory already holds.
    pub key: String,
    pub name: String,
    pub count: i64,
    pub is_home: bool,
    /// Straight-line distance from the directory's own town centre, in km. `0.0` for the home town.
    pub distance_km: f64,
}

/// `"St. Cloud, FL"` -> `"st cloud"`: the key two rows must share to be the same town.
///
/// Punctuation and runs of whitespace are collapsed, so one town the importer spelled two
/// ways ("St. Cloud" and "St Cloud") is ONE town — one chip and one count — instead of two
/// chips that split a city's listings between them. The same normalisation is written as
/// `TRIM(REGEXP_REPLACE(LOWER(SPLIT_PART(TRIM(b.city), ',', 1)), '[^[:alnum:]]+', ' ', 'g'))`
/// in the SQL that groups and filters by town; the two must stay equivalent.
pub(crate) fn town_key(raw: &str) -> String {
    let town = raw.split(',').next().unwrap_or("").trim();
    let mut out = String::with_capacity(town.len());
    let mut gap = false;
    for ch in town.chars() {
        if ch.is_alphanumeric() {
            if gap && !out.is_empty() {
                out.push(' ');
            }
            out.extend(ch.to_lowercase());
            gap = false;
        } else {
            gap = true;
        }
    }
    out
}

/// Great-circle distance in km between two points.
pub(crate) fn haversine_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    const EARTH_KM: f64 = 6371.0;
    let dlat = (lat2 - lat1).to_radians();
    let dlon = (lon2 - lon1).to_radians();
    let a = (dlat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlon / 2.0).sin().powi(2);
    2.0 * EARTH_KM * a.sqrt().asin()
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BusinessCard {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub category_slug: Option<String>,
    pub rating: Option<f64>,
    pub review_count: Option<i32>,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub image_url: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub is_claimed: bool,
    pub has_deal: bool,
    /// True for a 'Best of' national umbrella brand (e.g. neighborValet) — earns the programme's
    /// best_of_multiplier × the directory earn rate. Drives the "Best of" badge on the city card.
    pub best_of: bool,
    /// Neighbourhood granularity (card B90, Nextdoor-style): the suburb/community within the
    /// city. Public; the city page groups and filters by it when present.
    pub neighbourhood: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReviewCard {
    pub id: Uuid,
    pub business_name: String,
    pub business_slug: String,
    pub reviewer_name: Option<String>,
    pub rating: i32,
    pub comment: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DealCard {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub deal_price: Option<String>,
    pub original_price: Option<String>,
    pub discount_percent: Option<i32>,
    pub image_url: Option<String>,
    pub business_name: String,
    pub business_slug: String,
    pub directory_slug: String,
    pub end_date: Option<DateTime<Utc>>,
    pub featured: Option<bool>,
    pub business_category: Option<String>,
    pub business_category_slug: Option<String>,
    /// true when a real business owner created the deal (portal/API); false for the seeded
    /// placeholder deals the network ships before any owner has posted. The frontend renders a
    /// diagonal "sample" banner on cards where this is false so customers never mistake a
    /// seeded example for a real offer.
    #[serde(default)]
    pub created_by_owner: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EventCard {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub event_date: Option<DateTime<Utc>>,
    pub location: Option<String>,
    pub image_url: Option<String>,
    pub business_name: Option<String>,
    pub business_slug: Option<String>,
    pub directory_slug: Option<String>,
    pub rsvp_count: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CategoryPill {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub business_count: i64,
    pub icon: Option<String>,
    pub group_name: Option<String>,
}

// ── Handlers ─────────────────────────────────────────────────────────────────

/// GET /api/v1/zaarhub/activity — recent platform-wide activity.
/// `?directory=<slug>` scopes the feed to one city (the city page's local feed, card B90);
/// unscoped it is the network-wide feed the homepage Community Buzz section renders.
pub async fn get_activity(
    State(s): State<AppState>,
    Query(q): Query<ActivityQuery>,
) -> ApiResult<Json<Vec<ActivityItem>>> {
    // Optional city scope: NULL = network-wide (homepage), Some = one city (city page).
    let scope: Option<String> = q.directory.clone();
    // Recent reviews (only from directories visible on network)
    let recent_reviews: Vec<(
        Uuid,
        String,
        Option<String>,
        i32,
        Option<String>,
        Option<DateTime<Utc>>,
        String,
        String,
    )> = sqlx::query_as(
        r#"SELECT r.id, b.name, r.reviewer_name, r.rating, r.content, r.created_at,
                  b.slug, d.slug as dir_slug
           FROM reviews r
           JOIN businesses b ON b.id = r.business_id
           JOIN directories d ON d.id = b.directory_id
           WHERE r.status = 'approved'
             AND (d.zaarhub_config->>'network_visible')::boolean = true
             AND COALESCE((d.zaarhub_config->>'show_reviews')::boolean, true) = true
             AND ($1::text IS NULL OR d.slug = $1)
           ORDER BY r.created_at DESC
           LIMIT 10"#,
    )
    .bind(scope.clone())
    .fetch_all(&s.db)
    .await?;

    let mut items: Vec<ActivityItem> = recent_reviews
        .into_iter()
        .map(
            |(id, biz_name, reviewer, rating, _comment, ts, biz_slug, dir_slug)| {
                let reviewer_name = reviewer.unwrap_or_else(|| "Someone".to_string());
                let _stars = "★".repeat(rating as usize);
                ActivityItem {
                    id: format!("review-{}", id),
                    activity_type: "review".to_string(),
                    message: format!(
                        "{} left a {}-star review for {}",
                        reviewer_name, rating, biz_name
                    ),
                    business_name: Some(biz_name),
                    business_slug: Some(biz_slug),
                    directory_slug: Some(dir_slug),
                    directory_name: None,
                    timestamp: ts.unwrap_or_else(Utc::now),
                }
            },
        )
        .collect();

    // Recent deals added (show_deals defaults ON when unset — defaults-over-blanks, B118)
    let recent_deals: Vec<(Uuid, String, String, String, DateTime<Utc>)> = sqlx::query_as(
        r#"SELECT de.id, de.title, b.slug, d.slug as dir_slug, de.created_at
           FROM deals de
           JOIN businesses b ON b.id = de.business_id
           JOIN directories d ON d.id = de.directory_id
           WHERE de.status = 'active'
             AND (d.zaarhub_config->>'network_visible')::boolean = true
             AND COALESCE((d.zaarhub_config->>'show_deals')::boolean, true) = true
             AND ($1::text IS NULL OR d.slug = $1)
           ORDER BY de.created_at DESC
           LIMIT 5"#,
    )
    .bind(scope.clone())
    .fetch_all(&s.db)
    .await?;

    for (id, title, biz_slug, dir_slug, ts) in recent_deals {
        items.push(ActivityItem {
            id: format!("deal-{}", id),
            activity_type: "deal_added".to_string(),
            message: format!("New deal: {} 🎉", title),
            business_name: None,
            business_slug: Some(biz_slug),
            directory_slug: Some(dir_slug),
            directory_name: None,
            timestamp: ts,
        });
    }

    // Recently claimed businesses (from visible directories)
    let recent_claimed: Vec<(Uuid, String, String, String, DateTime<Utc>)> = sqlx::query_as(
        r#"SELECT cb.id, b.name, b.slug, d.slug as dir_slug, cb.created_at
           FROM claimed_businesses cb
           JOIN businesses b ON b.id = cb.business_id
           JOIN directories d ON d.id = b.directory_id
           WHERE (d.zaarhub_config->>'network_visible')::boolean = true
             AND ($1::text IS NULL OR d.slug = $1)
           ORDER BY cb.created_at DESC
           LIMIT 5"#,
    )
    .bind(scope.clone())
    .fetch_all(&s.db)
    .await?;

    for (id, biz_name, biz_slug, dir_slug, ts) in recent_claimed {
        items.push(ActivityItem {
            id: format!("claimed-{}", id),
            activity_type: "business_claimed".to_string(),
            message: format!("{} is now a verified business", biz_name),
            business_name: Some(biz_name),
            business_slug: Some(biz_slug),
            directory_slug: Some(dir_slug),
            directory_name: None,
            timestamp: ts,
        });
    }

    // Answered local Q&A (card B90 Nextdoor parity) — an answered question is community content.
    let recent_answers: Vec<(Uuid, String, String, String, Option<DateTime<Utc>>)> =
        sqlx::query_as(
            r#"SELECT q.id, b.name, b.slug, d.slug as dir_slug, q.answered_at
               FROM business_questions q
               JOIN businesses b ON b.id = q.business_id
               JOIN directories d ON d.id = b.directory_id
               WHERE q.status = 'published' AND q.answer IS NOT NULL AND q.answered_at IS NOT NULL
                 AND (d.zaarhub_config->>'network_visible')::boolean = true
                 AND ($1::text IS NULL OR d.slug = $1)
               ORDER BY q.answered_at DESC
               LIMIT 5"#,
        )
        .bind(scope.clone())
        .fetch_all(&s.db)
        .await?;
    for (id, biz_name, biz_slug, dir_slug, ts) in recent_answers {
        items.push(ActivityItem {
            id: format!("question-{}", id),
            activity_type: "question_answered".to_string(),
            message: format!("A question about {} was answered", biz_name),
            business_name: Some(biz_name),
            business_slug: Some(biz_slug),
            directory_slug: Some(dir_slug),
            directory_name: None,
            timestamp: ts.unwrap_or_else(Utc::now),
        });
    }

    // Neighbour recommendations (card B90) — aggregated per business, newest activity first.
    let recent_recs: Vec<(Uuid, String, String, String, i64, Option<DateTime<Utc>>)> =
        sqlx::query_as(
            r#"SELECT b.id, b.name, b.slug, d.slug as dir_slug, COUNT(*) AS n, MAX(br.created_at) AS ts
               FROM business_recommendations br
               JOIN businesses b ON b.id = br.business_id
               JOIN directories d ON d.id = b.directory_id
               WHERE (d.zaarhub_config->>'network_visible')::boolean = true
                 AND ($1::text IS NULL OR d.slug = $1)
               GROUP BY b.id, b.name, b.slug, d.slug
               ORDER BY MAX(br.created_at) DESC
               LIMIT 5"#,
        )
        .bind(scope.clone())
        .fetch_all(&s.db)
        .await?;
    for (biz_id, biz_name, biz_slug, dir_slug, n, ts) in recent_recs {
        items.push(ActivityItem {
            id: format!("rec-{}", biz_id),
            activity_type: "recommendation".to_string(),
            message: if n == 1 {
                format!("1 neighbour recommends {}", biz_name)
            } else {
                format!("{} neighbours recommend {}", n, biz_name)
            },
            business_name: Some(biz_name),
            business_slug: Some(biz_slug),
            directory_slug: Some(dir_slug),
            directory_name: None,
            timestamp: ts.unwrap_or_else(Utc::now),
        });
    }

    // Sort by recency
    items.sort_by_key(|i| std::cmp::Reverse(i.timestamp));
    items.truncate(20);

    Ok(Json(items))
}

/// `GET /zaarhub/company` — the public company identity rendered in the site footer of every
/// page. Card 15 follow-up: `headquarters` reached only each city's *home* page, because the
/// city hero was the only surface that read it, so a visitor on a city's businesses, blog,
/// deals or a business page saw no company address at all. Presentation data only — exactly
/// the values the owner enters once in Branding; nothing operator-only is exposed.
pub async fn company_info(State(s): State<AppState>) -> ApiResult<Json<Value>> {
    let row: Option<(
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    )> = sqlx::query_as(
        "SELECT site_name, headquarters, contact_email, contact_phone \
             FROM zaarhub_site_config LIMIT 1",
    )
    .fetch_optional(&s.db)
    .await?;
    let (site_name, headquarters, contact_email, contact_phone) =
        row.unwrap_or((None, None, None, None));
    Ok(Json(json!({
        "site_name": site_name,
        "headquarters": headquarters,
        "contact_email": contact_email,
        "contact_phone": contact_phone,
    })))
}

/// Loyalty + plan enrichment for public listing badges (ZaarHub mobile, t_42476493).
///
/// Two round trips (one per map) so the search / detail / spotlight handlers never pay an
/// N+1 per row. The mobile app reads a `loyalty` boolean and a `tier_name` (the subscription
/// tier's plan name) to badge businesses in the ZaarCash programme and show the multiplier.
///
/// Returns:
///   - `loyalty`: the (directory_id, business_id) pairs with an ACTIVE `loy_businesses` row.
///   - `tier`:    business_id → (plan_tiers.name, loyalty_multiplier) from an ACTIVE
///     subscription. A business with no active subscription is simply absent from the map
///     (callers default to no badge / no tier name).
pub async fn loyalty_tier_maps(
    db: &PgPool,
    business_ids: &[Uuid],
) -> Result<
    (
        std::collections::HashSet<(Uuid, Uuid)>,
        HashMap<Uuid, (String, f64)>,
    ),
    sqlx::Error,
> {
    let loyalty: std::collections::HashSet<(Uuid, Uuid)> = if business_ids.is_empty() {
        std::collections::HashSet::new()
    } else {
        sqlx::query(
            "SELECT lb.directory_id, lb.business_id \
             FROM loy_businesses lb \
             WHERE lb.active = true AND lb.business_id = ANY($1)",
        )
        .bind(business_ids)
        .fetch_all(db)
        .await?
        .iter()
        .map(|r| {
            (
                r.try_get::<Uuid, _>("directory_id").unwrap_or_default(),
                r.try_get::<Uuid, _>("business_id").unwrap_or_default(),
            )
        })
        .collect()
    };

    let tier: HashMap<Uuid, (String, f64)> = if business_ids.is_empty() {
        HashMap::new()
    } else {
        sqlx::query(
            "SELECT bs.business_id, t.name, t.loyalty_multiplier::float8 AS loyalty_multiplier \
             FROM business_subscriptions bs \
             JOIN plan_tiers t ON t.id = bs.tier_id \
             WHERE bs.status = 'active' \
               AND (bs.end_date IS NULL OR bs.end_date >= CURRENT_DATE) \
               AND bs.business_id = ANY($1) \
             ORDER BY bs.start_date DESC",
        )
        .bind(business_ids)
        .fetch_all(db)
        .await?
        .iter()
        .map(|r| {
            (
                r.try_get::<Uuid, _>("business_id").unwrap_or_default(),
                (
                    r.try_get::<String, _>("name").unwrap_or_default(),
                    r.try_get::<f64, _>("loyalty_multiplier").unwrap_or(1.0),
                ),
            )
        })
        .collect()
    };

    Ok((loyalty, tier))
}

/// GET /api/v1/zaarhub/homepage — full homepage data for the ZaarHub network homepage
/// If a network slug is provided, scopes data to that network
pub async fn get_homepage(State(s): State<AppState>) -> ApiResult<Json<Value>> {
    // Featured/active cities with business counts
    let cities = sqlx::query_as::<_, (Uuid, String, String, Option<String>, Option<String>, i64, Option<serde_json::Value>, String, String)>(
        r#"SELECT d.id, d.name, d.slug, d.description, d.city,
                  COALESCE((SELECT COUNT(*) FROM businesses b WHERE b.directory_id = d.id AND b.is_active = true), 0) as business_count,
                  d.zaarhub_config,
                  COALESCE(NULLIF(btrim(d.state), ''), 'FL') AS state,
                  COALESCE(NULLIF(btrim(d.region), ''), '') AS region
           FROM directories d
           WHERE (d.status = 'active' OR d.status IS NULL)
             AND (d.zaarhub_config->>'network_visible')::boolean = true
           ORDER BY business_count DESC"#
    )
    .fetch_all(&s.db)
    .await?;

    let mut city_list: Vec<Value> = Vec::with_capacity(cities.len());
    for (id, name, slug, desc, _city, raw_count, zh_config, state, region) in cities {
        // A city card shows the directory's ACTIVE count (the canonical number the city page
        // and the SSR header also report) — one number, never a town-scoped subset.
        let count = raw_count;
        let featured_url = zh_config.and_then(|c| {
            c.get("featured_image_url")
                .and_then(|v| v.as_str().map(|s| s.to_string()))
        });
        // Geo fields so the homepage can switch from city cards to the
        // region -> state -> city drill-down by count (work-queue line 52d).
        let state_name = us_state_name(&state);
        let state_slug = state_slug(&state);
        city_list.push(json!({
            "id": id,
            "name": name,
            "slug": slug,
            "description": desc,
            "business_count": count,
            "featured_image": featured_url,
            "state": state,
            "state_name": state_name,
            "state_slug": state_slug,
            "region": region,
        }));
    }

    // Featured deals across the network (respects zaarhub_config.show_deals per directory)
    let deals = sqlx::query_as::<_, (Uuid, String, Option<String>, Option<String>, Option<String>, Option<i32>, Option<String>, String, String, String, Option<DateTime<Utc>>, Option<bool>, Option<String>, Option<String>, bool)>(
        r#"SELECT de.id, de.title, de.description, de.deal_price, de.original_price, de.discount_percent,
                  de.image_url, b.name as biz_name, b.slug as biz_slug, d.slug as dir_slug,
                  de.end_date, de.zaarhub_featured,
                  dc.name AS business_category, dc.slug AS business_category_slug, de.created_by_owner
           FROM deals de
           JOIN businesses b ON b.id = de.business_id
           JOIN directories d ON d.id = de.directory_id
           LEFT JOIN directory_categories dc ON dc.id = b.category_id
           WHERE de.status = 'active'
             AND de.zaarhub_featured = true
             AND (de.start_date IS NULL OR de.start_date <= NOW())
             AND (de.end_date IS NULL OR de.end_date >= NOW())
             AND COALESCE((d.zaarhub_config->>'show_deals')::boolean, true) = true
             AND (d.zaarhub_config->>'network_visible')::boolean = true
           ORDER BY de.created_at DESC
           LIMIT 8"#
    )
    .fetch_all(&s.db)
    .await?;

    let deal_list: Vec<DealCard> = deals
        .into_iter()
        .map(
            |(
                id,
                title,
                desc,
                deal_price,
                orig_price,
                discount,
                img,
                biz_name,
                biz_slug,
                dir_slug,
                end_date,
                featured,
                biz_cat,
                biz_cat_slug,
                created_by_owner,
            )| {
                DealCard {
                    id,
                    title,
                    description: desc,
                    deal_price,
                    original_price: orig_price,
                    discount_percent: discount,
                    image_url: img,
                    business_name: biz_name,
                    business_slug: biz_slug,
                    directory_slug: dir_slug,
                    end_date,
                    featured,
                    business_category: biz_cat,
                    business_category_slug: biz_cat_slug,
                    created_by_owner,
                }
            },
        )
        .collect();

    // Upcoming events across the network
    let events = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            Option<String>,
            Option<DateTime<Utc>>,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
            Option<i64>,
        ),
    >(
        r#"SELECT e.id, e.title, e.description, e.event_date, e.location,
                  e.image_url, b.slug as biz_slug, d.slug as dir_slug,
                  (SELECT COUNT(*) FROM event_rsvps r WHERE r.event_id = e.id) as rsvp_count
           FROM community_events e
           LEFT JOIN businesses b ON b.id = e.business_id
           JOIN directories d ON d.id = e.directory_id
           WHERE (e.event_date >= NOW() - INTERVAL '1 day')
             AND e.zaarhub_featured = true
             AND COALESCE((d.zaarhub_config->>'show_events')::boolean, true) = true
             AND (d.zaarhub_config->>'network_visible')::boolean = true
           ORDER BY e.event_date ASC
           LIMIT 6"#,
    )
    .fetch_all(&s.db)
    .await?;

    let event_list: Vec<EventCard> = events
        .into_iter()
        .map(
            |(id, title, desc, event_date, location, img, biz_slug, dir_slug, rsvp_count)| {
                EventCard {
                    id,
                    title,
                    description: desc,
                    event_date,
                    location,
                    image_url: img,
                    business_name: None,
                    business_slug: biz_slug,
                    directory_slug: Some(dir_slug),
                    rsvp_count,
                }
            },
        )
        .collect();

    // Network-wide stats
    let total_businesses: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM businesses WHERE is_active = true")
            .fetch_one(&s.db)
            .await
            .unwrap_or(0);
    let total_reviews: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM reviews WHERE status = 'approved'")
            .fetch_one(&s.db)
            .await
            .unwrap_or(0);
    let total_cities: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM directories WHERE (status = 'active' OR status IS NULL) AND (zaarhub_config->>'network_visible')::boolean = true"
    )
        .fetch_one(&s.db).await.unwrap_or(0);

    // Recent activity feed (top 8)
    let activity = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            Option<String>,
            i32,
            Option<String>,
            Option<DateTime<Utc>>,
            String,
            String,
        ),
    >(
        r#"SELECT r.id, b.name, r.reviewer_name, r.rating, r.content, r.created_at,
                  b.slug, d.slug as dir_slug
           FROM reviews r
           JOIN businesses b ON b.id = r.business_id
           JOIN directories d ON d.id = b.directory_id
           WHERE r.status = 'approved'
           ORDER BY r.created_at DESC
           LIMIT 8"#,
    )
    .fetch_all(&s.db)
    .await?;

    let activity_feed: Vec<Value> = activity.into_iter().map(|(id, biz_name, reviewer, rating, _comment, ts, biz_slug, dir_slug)| {
        json!({
            "id": format!("review-{}", id),
            "type": "review",
            "message": format!("{} rated {} {}★", reviewer.unwrap_or_else(|| "Someone".to_string()), biz_name, rating),
            "business_slug": biz_slug,
            "directory_slug": dir_slug,
            "timestamp": ts,
        })
    }).collect();

    // Categories for filter pills
    let categories = sqlx::query_as::<_, (Uuid, String, String, Option<i64>, Option<String>, Option<String>)>(
        r#"SELECT c.id, c.name, c.slug,
                  (SELECT COUNT(*) FROM businesses b WHERE b.category_id = c.id AND b.is_active = true) as biz_count,
                  c.icon, c.group_name
           FROM directory_categories c
           ORDER BY
             CASE c.slug
               WHEN 'fine-dining' THEN 1 WHEN 'fitness-studio' THEN 2 WHEN 'day-spa' THEN 3
               WHEN 'dentist' THEN 4 WHEN 'real-estate-agent' THEN 5 WHEN 'hair-salon' THEN 6
               WHEN 'auto-repair' THEN 7 WHEN 'plumber' THEN 8
               ELSE 100
             END ASC,
             biz_count DESC"#
    )
    .fetch_all(&s.db)
    .await?;

    let category_pills: Vec<Value> = categories
        .into_iter()
        .map(|(id, name, slug, count, icon, group_name)| {
            json!({
                "id": id, "name": name, "slug": slug, "business_count": count.unwrap_or(0),
                "icon": icon, "group_name": group_name,
            })
        })
        .collect();

    // ??? Phase 4: Spotlight/sponsored listings across active directories
    let spotlights = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            String,
            Option<String>,
            Option<String>,
            Option<f64>,
            Option<i32>,
            Option<String>,
            String,
            Option<String>,
            Uuid,
            Uuid,
        ),
    >(
        r#"SELECT sl.id, b.name, b.slug, b.description,
                  dc.name as category,
                  b.rating, b.review_count,
                  sl.badge_text, sl.slot_position::text, d.slug as dir_slug,
                  b.id AS business_id, sl.directory_id
           FROM sponsored_listings sl
           JOIN businesses b ON b.id = sl.business_id
           LEFT JOIN directory_categories dc ON dc.id = b.category_id
           JOIN directories d ON d.id = sl.directory_id
           WHERE sl.is_active = true
             AND sl.start_date <= CURRENT_DATE
             AND sl.end_date >= CURRENT_DATE
           ORDER BY sl.slot_position ASC
           LIMIT 12"#,
    )
    .fetch_all(&s.db)
    .await
    .unwrap_or_default();

    let spotlight_business_ids: Vec<Uuid> = spotlights.iter().map(|t| t.10).collect();
    let spotlight_pictures = resolve_card_pictures(&s.db, &spotlight_business_ids).await;
    let (loyalty_set, tier_map) = loyalty_tier_maps(&s.db, &spotlight_business_ids)
        .await
        .unwrap_or_else(|_| (std::collections::HashSet::new(), HashMap::new()));

    let spotlight_list: Vec<Value> = spotlights
        .into_iter()
        .map(
            |(
                id,
                name,
                slug,
                desc,
                cat,
                rating,
                rv_count,
                badge,
                _pos,
                dir_slug,
                business_id,
                directory_id,
            )| {
                let loyalty = loyalty_set.contains(&(directory_id, business_id));
                let (tier_name, loyalty_multiplier) = tier_map
                    .get(&business_id)
                    .map(|(n, m)| (Some(n.clone()), Some(*m)))
                    .unwrap_or((None, None));
                json!({
                    "id": id,
                    "name": name,
                    "slug": slug,
                    "description": desc,
                    "category": cat,
                    "rating": rating,
                    "review_count": rv_count,
                    "badge_text": badge,
                    "directory_slug": dir_slug,
                    "image_url": spotlight_pictures.get(&business_id).cloned().flatten(),
                    "loyalty": loyalty,
                    "tier_name": tier_name,
                    "loyalty_multiplier": loyalty_multiplier,
                })
            },
        )
        .collect();

    // Top-rated businesses across the network (card B90 — top-rated lists): only listings with
    // a real review history, ranked by rating then review volume. Same shape as the city-page
    // block so the homepage section and the city block stay one component.
    let top_rated = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            String,
            Option<String>,
            Option<f64>,
            Option<i32>,
            Option<String>,
            Option<String>,
            String,
        ),
    >(
        r#"SELECT b.id, b.name, b.slug, b.city, b.rating, b.review_count,
                  dc.name as category, dc.slug as category_slug, d.slug as dir_slug
           FROM businesses b
           JOIN directories d ON d.id = b.directory_id
           LEFT JOIN directory_categories dc ON dc.id = b.category_id
           WHERE b.is_active = true AND b.rating IS NOT NULL AND b.review_count > 0
             AND (d.status = 'active' OR d.status IS NULL)
             AND (d.zaarhub_config->>'network_visible')::boolean = true
           ORDER BY b.rating DESC, b.review_count DESC
           LIMIT 8"#,
    )
    .fetch_all(&s.db)
    .await
    .unwrap_or_default();

    let top_rated_ids: Vec<Uuid> = top_rated.iter().map(|t| t.0).collect();
    let top_rated_pictures = resolve_card_pictures(&s.db, &top_rated_ids).await;

    let top_rated_list: Vec<Value> = top_rated
        .into_iter()
        .map(
            |(id, name, slug, city, rating, rv, cat, cat_slug, dir_slug)| {
                json!({
                    "id": id,
                    "name": name,
                    "slug": slug,
                    "city": city,
                    "rating": rating,
                    "review_count": rv,
                    "category": cat,
                    "category_slug": cat_slug,
                    "directory_slug": dir_slug,
                    "image_url": top_rated_pictures.get(&id).cloned().flatten(),
                })
            },
        )
        .collect();

    // B90: network-wide "typical costs" strip — merge each visible city's cost guides by
    // category (first city wins), capped at 8, so the homepage can show Angie's-List-style ranges.
    let cg_rows = sqlx::query_scalar::<_, Option<Value>>(
        r#"SELECT zaarhub_config->'cost_guides' FROM directories
           WHERE (status = 'active' OR status IS NULL)
             AND (zaarhub_config->>'network_visible')::boolean = true
             AND jsonb_typeof(zaarhub_config->'cost_guides') = 'array'"#,
    )
    .fetch_all(&s.db)
    .await
    .unwrap_or_default();
    let mut cg_seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut cost_guide_list: Vec<Value> = Vec::new();
    'outer: for row in cg_rows.into_iter().flatten() {
        if let Some(arr) = row.as_array() {
            for item in arr {
                let cat = item
                    .get("category")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_lowercase();
                if cat.is_empty() || !cg_seen.insert(cat) {
                    continue;
                }
                cost_guide_list.push(item.clone());
                if cost_guide_list.len() >= 8 {
                    break 'outer;
                }
            }
        }
    }

    // B90: network-wide "local notices" strip — merge each visible city's notices
    // (deduped by title+body), capped at 12, so the homepage can show community announcements.
    let n_rows = sqlx::query_scalar::<_, Option<Value>>(
        r#"SELECT zaarhub_config->'notices' FROM directories
           WHERE (status = 'active' OR status IS NULL)
             AND (zaarhub_config->>'network_visible')::boolean = true
             AND jsonb_typeof(zaarhub_config->'notices') = 'array'"#,
    )
    .fetch_all(&s.db)
    .await
    .unwrap_or_default();
    let mut n_seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut notice_list: Vec<Value> = Vec::new();
    'notices: for row in n_rows.into_iter().flatten() {
        if let Some(arr) = row.as_array() {
            for item in arr {
                let title = item
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                let body = item
                    .get("body")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                if title.is_empty() && body.is_empty() {
                    continue;
                }
                let key = format!("{}|{}", title.to_lowercase(), body.to_lowercase());
                if !n_seen.insert(key) {
                    continue;
                }
                notice_list.push(item.clone());
                if notice_list.len() >= 12 {
                    break 'notices;
                }
            }
        }
    }

    Ok(Json(json!({
        "cities": city_list,
        "featured_deals": deal_list,
        "upcoming_events": event_list,
        "recent_activity": activity_feed,
        "category_pills": category_pills,
        "spotlights": spotlight_list,
        "cost_guides": cost_guide_list,
        "notices": notice_list,
        "top_rated": top_rated_list,
        "stats": {
            "total_businesses": total_businesses,
            "total_reviews": total_reviews,
            "total_cities": total_cities,
        }
    })))
}

/// The towns ONE directory's page covers, in display order, the town the page opens on, and
/// the SQL predicate list that scopes every count and grid query to exactly those towns.
///
/// Grouped in SQL, not from a capped card list, because the page needs exact per-town counts to
/// scope the grid, the category pills and the "N businesses" line to one city. A business imported
/// from another town must never be counted or shown as if it were in this city (a Melbourne FL
/// business listed under Palm Bay). A NEIGHBOURHOOD directory is addressed by its POSTAL city (every
/// Lake Nona listing says "Orlando, FL 32827"), so when no row carries the directory's own name the
/// postal city that carries most of its listings IS its home town; a directory with its own row, or
/// one with no dominant town, is unchanged.
///
/// Shared with the server-rendered city category chips (`subfolder::city_category_chips`) so a chip
/// exists iff this page would count a business behind it — one area definition, never two.
pub(crate) async fn city_town_scope(
    pool: &PgPool,
    dir_id: Uuid,
    dir_city: Option<&str>,
) -> (Vec<LocalTown>, Option<String>, Option<Vec<String>>) {
    let town_rows: Vec<(String, String, i64, Option<f64>, Option<f64>)> = sqlx::query_as(
        r#"SELECT town_key,
                  (ARRAY_AGG(town_label ORDER BY n DESC, town_label))[1] AS town_label,
                  SUM(n)::bigint AS n,
                  SUM(n * lat) / NULLIF(SUM(n), 0),
                  SUM(n * lon) / NULLIF(SUM(n), 0)
           FROM (
               SELECT TRIM(REGEXP_REPLACE(LOWER(SPLIT_PART(TRIM(b.city), ',', 1)), '[^[:alnum:]]+', ' ', 'g')) AS town_key,
                      TRIM(SPLIT_PART(TRIM(b.city), ',', 1)) AS town_label,
                      COUNT(*)::bigint AS n,
                      AVG(b.latitude) AS lat,
                      AVG(b.longitude) AS lon
               FROM businesses b
               WHERE b.directory_id = $1 AND b.is_active = true
                 AND b.city IS NOT NULL AND TRIM(b.city) <> ''
               GROUP BY 1, 2
           ) s
           GROUP BY town_key"#,
    )
    .bind(dir_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    let home_town: Option<String> = dir_city
        .map(|c| c.split(',').next().unwrap_or("").trim().to_string())
        .filter(|c| !c.is_empty());
    let home_key = home_town.as_deref().map(town_key);

    let home_key = match home_key {
        Some(k) if town_rows.iter().any(|(key, _, _, _, _)| *key == k) => Some(k),
        other => {
            let total: i64 = town_rows.iter().map(|(_, _, count, _, _)| *count).sum();
            town_rows
                .iter()
                .find(|(_, _, count, _, _)| {
                    total > 0 && count.saturating_mul(100) >= total.saturating_mul(60)
                })
                .map(|(key, _, _, _, _)| key.clone())
                .or(other)
        }
    };

    // The directory's own town centre = the average position of its own listings, so no
    // per-directory coordinates column is needed and a city always knows where it is.
    let centre: Option<(f64, f64)> = home_key
        .as_ref()
        .and_then(|hk| town_rows.iter().find(|(k, _, _, _, _)| k == hk))
        .and_then(|(_, _, _, la, lo)| la.zip(*lo));

    let mut local_towns: Vec<LocalTown> = town_rows
        .iter()
        .filter_map(|(key, label, count, la, lo)| {
            if home_key.as_deref() == Some(key.as_str()) {
                return Some(LocalTown {
                    key: key.clone(),
                    name: label.clone(),
                    count: *count,
                    is_home: true,
                    distance_km: 0.0,
                });
            }
            let (cla, clo) = centre?;
            let (tla, tlo) = la.zip(*lo)?;
            let distance_km = haversine_km(cla, clo, tla, tlo);
            (distance_km <= LOCAL_AREA_KM).then(|| LocalTown {
                key: key.clone(),
                name: label.clone(),
                count: *count,
                is_home: false,
                distance_km: (distance_km * 10.0).round() / 10.0,
            })
        })
        .collect();
    local_towns.sort_by(|a, b| {
        b.is_home
            .cmp(&a.is_home)
            .then(b.count.cmp(&a.count))
            .then(a.name.cmp(&b.name))
    });

    // The town the page opens on must be the NAME the listings actually carry.
    let home_town: Option<String> = local_towns
        .iter()
        .find(|t| t.is_home)
        .map(|t| t.name.clone())
        .or(home_town);

    // Bound to every listing/count query by the caller so the whole page agrees on ONE area.
    // `None` (a directory with no city set, or no town rows) keeps the show-everything path.
    let town_filter: Option<Vec<String>> = if local_towns.is_empty() {
        None
    } else {
        Some(local_towns.iter().map(|t| town_key(&t.name)).collect())
    };

    (local_towns, home_town, town_filter)
}

/// GET /api/v1/zaarhub/cities/:slug — full directory/city page data
pub async fn get_city_page(
    State(s): State<AppState>,
    Path(slug): Path<String>,
) -> ApiResult<Json<DirectoryHomepageData>> {
    // Look up directory (plus its ZaarHub config for the public guarantee, card B90)
    let dir = sqlx::query_as::<_, (Uuid, String, String, Option<String>, Option<String>, Value)>(
        "SELECT id, name, slug, description, city, COALESCE(zaarhub_config, '{}'::jsonb) FROM directories WHERE slug = $1",
    )
    .bind(&slug)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("City '{}' not found", slug)))?;

    let (dir_id, dir_name, dir_slug, dir_desc, dir_city, dir_zh) = dir;

    // B90: expose the directory's guarantee only when enabled and non-empty.
    let guarantee: Option<Value> = dir_zh.get("guarantee").cloned().filter(|g| {
        g.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false)
            && !g
                .get("text")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .is_empty()
    });

    // B90: expose cost guides only when there is at least one row.
    let cost_guides: Option<Value> = dir_zh
        .get("cost_guides")
        .cloned()
        .filter(|c| c.as_array().map(|a| !a.is_empty()).unwrap_or(false));

    // B90: expose local notices only when there is at least one entry.
    let notices: Option<Value> = dir_zh
        .get("notices")
        .cloned()
        .filter(|c| c.as_array().map(|a| !a.is_empty()).unwrap_or(false));

    // The company's Headquarters — ONE value for the whole company (zaarhub_site_config), shown on
    // every city page. A city never carries its own address.
    let headquarters: Option<String> = sqlx::query_scalar::<_, String>(
        "SELECT COALESCE(headquarters, '') FROM zaarhub_site_config LIMIT 1",
    )
    .fetch_optional(&s.db)
    .await
    .ok()
    .flatten()
    .filter(|h| !h.trim().is_empty());

    // ── W22: which towns belong to THIS city ────────────────────────────────────────────────
    // The area definition lives in `city_town_scope`, shared with the server-rendered city
    // category chips so a chip exists iff this JSON would count a business behind it.
    let (local_towns, home_town, town_filter) =
        city_town_scope(&s.db, dir_id, dir_city.as_deref()).await;
    // Business count — the directory's ACTIVE listings (businesses.is_active = true). One
    // canonical number across every surface: this city API, the SSR city header
    // (subfolder::directory_home `total`) and the MCP listing_count all answer the same value,
    // so the home-town subset is gone (lane decision, Muse seq 9710).
    let biz_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM businesses WHERE directory_id = $1 AND is_active = true",
    )
    .bind(dir_id)
    .fetch_one(&s.db)
    .await
    .unwrap_or(0);

    // Total reviews in this directory
    let total_reviews: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*) FROM reviews r
           JOIN businesses b ON b.id = r.business_id
           WHERE b.directory_id = $1 AND r.status = 'approved'"#,
    )
    .bind(dir_id)
    .fetch_one(&s.db)
    .await
    .unwrap_or(0);

    // Active deals
    let total_deals: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*) FROM deals de
           JOIN businesses b ON b.id = de.business_id
           WHERE b.directory_id = $1 AND de.status = 'active'"#,
    )
    .bind(dir_id)
    .fetch_one(&s.db)
    .await
    .unwrap_or(0);

    // Upcoming events
    let total_events: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*) FROM community_events e
           JOIN directories d ON d.id = e.directory_id
           WHERE d.id = $1 AND (e.event_date >= NOW() OR e.event_date IS NULL)"#,
    )
    .bind(dir_id)
    .fetch_one(&s.db)
    .await
    .unwrap_or(0);

    // Featured businesses (with rating + category)
    let businesses = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            String,
            Option<String>,
            Option<f64>,
            Option<i32>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<f64>,
            Option<f64>,
            Option<Uuid>,
            Option<String>,
            Option<String>,
            Option<String>,
        ),
    >(
        r#"SELECT b.id, b.name, b.slug, b.description, b.rating, b.review_count,
                  b.phone, b.website, b.address, b.city, b.latitude, b.longitude, b.category_id,
                  dc.name as category_name, dc.slug as category_slug, b.neighbourhood
           FROM businesses b
           LEFT JOIN directory_categories dc ON dc.id = b.category_id
           WHERE b.directory_id = $1 AND b.is_active = true
             AND COALESCE(b.is_franchise, false) = false
             AND ($2::text[] IS NULL OR TRIM(REGEXP_REPLACE(LOWER(SPLIT_PART(TRIM(b.city), ',', 1)), '[^[:alnum:]]+', ' ', 'g')) = ANY($2))
           ORDER BY b.rating DESC NULLS LAST, b.review_count DESC NULLS LAST
           -- The city page renders ONE town at a time from this list, so the cap must exceed the
           -- LARGEST local area, not the largest town: Palm Bay's area totals 505 listings and a
           -- 500 cap silently hid 4 of its 308 home-town cards (the page counted 308, showed 304).
           LIMIT 1200"#,
    )
    .bind(dir_id)
    .bind(town_filter.clone())
    .fetch_all(&s.db)
    .await?;

    // THE CARD PICTURE (kanban t_d08ceaa8). The card used to read only `logo_url`/`cover_url`
    // (and on this surface not even those — it hardcoded `None`), so a listing whose ONLY picture
    // is an owner upload rendered a card with no picture while the owner portal promised "it
    // becomes the main image on your public listing". `images` is loaded for the same rows and
    // ONE rule picks the picture (`card_image`), the rule the business detail page also uses, so
    // a Google Places resource name can never reach an `<img src>`.
    let mut card_sources: HashMap<Uuid, (Value, Option<String>, Option<String>)> = HashMap::new();
    {
        let ids: Vec<Uuid> = businesses.iter().map(|b| b.0).collect();
        if !ids.is_empty() {
            // `= ANY($1)` returns rows in no particular order, so the billed-photo budget is
            // spent below, walking `businesses` in PAGE order.
            let pic_rows = sqlx::query(
                "SELECT id, images, logo_url, cover_url FROM businesses WHERE id = ANY($1)",
            )
            .bind(&ids)
            .fetch_all(&s.db)
            .await?;
            for r in &pic_rows {
                card_sources.insert(
                    r.try_get::<Uuid, _>("id")?,
                    (
                        r.try_get::<Option<Value>, _>("images")?
                            .unwrap_or(Value::Null),
                        r.try_get("logo_url")?,
                        r.try_get("cover_url")?,
                    ),
                );
            }
        }
    }
    let mut proxy_budget = CARD_PHOTO_PROXY_BUDGET;
    let mut card_pictures: HashMap<Uuid, Option<String>> = HashMap::new();
    for b in &businesses {
        let (images, logo, cover) =
            card_sources
                .get(&b.0)
                .cloned()
                .unwrap_or((Value::Null, None, None));
        let pic = card_image(
            b.0,
            &images,
            logo.as_deref(),
            cover.as_deref(),
            &mut proxy_budget,
        );
        card_pictures.insert(b.0, pic);
    }

    // Which businesses carry an ACTIVE deal page — the deal badge on each card (David's 1.0.7
    // audit: this was hardcoded `false`, so the badge never showed even for seeded deals).
    let deal_biz_ids: std::collections::HashSet<Uuid> = sqlx::query_scalar(
        r#"SELECT DISTINCT de.business_id FROM deals de
           WHERE de.directory_id = $1 AND de.status = 'active' AND de.is_active = true
             AND (de.start_date IS NULL OR de.start_date <= NOW())
             AND (de.end_date IS NULL OR de.end_date >= NOW())"#,
    )
    .bind(dir_id)
    .fetch_all(&s.db)
    .await
    .unwrap_or_default()
    .into_iter()
    .collect();

    // 'Best of' umbrella brands (e.g. neighborValet, neighborWash) earn the programme's
    // best_of_multiplier × the base rate — drives the 🏆 Best of badge on each card.
    let best_of_biz_ids: std::collections::HashSet<Uuid> = sqlx::query_scalar(
        r#"SELECT id FROM businesses
           WHERE directory_id = $1 AND is_active = true AND best_of = true"#,
    )
    .bind(dir_id)
    .fetch_all(&s.db)
    .await
    .unwrap_or_default()
    .into_iter()
    .collect();

    let featured: Vec<BusinessCard> = businesses
        .into_iter()
        .map(
            |(
                id,
                name,
                slug,
                desc,
                rating,
                review_count,
                phone,
                website,
                address,
                city,
                lat,
                lng,
                _cat_id,
                cat_name,
                cat_slug,
                neighbourhood,
            )| {
                BusinessCard {
                    id,
                    name,
                    slug,
                    description: desc,
                    category: cat_name,
                    category_slug: cat_slug,
                    rating,
                    review_count,
                    phone,
                    website,
                    address,
                    city,
                    image_url: card_pictures.get(&id).cloned().flatten(),
                    latitude: lat,
                    longitude: lng,
                    is_claimed: false,
                    has_deal: deal_biz_ids.contains(&id),
                    best_of: best_of_biz_ids.contains(&id),
                    neighbourhood,
                }
            },
        )
        .collect();

    // Recent reviews
    let reviews = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            String,
            Option<String>,
            i32,
            Option<String>,
            Option<DateTime<Utc>>,
        ),
    >(
        r#"SELECT r.id, b.name, b.slug, r.reviewer_name, r.rating, r.content, r.created_at
           FROM reviews r
           JOIN businesses b ON b.id = r.business_id
           WHERE b.directory_id = $1 AND r.status = 'approved'
           ORDER BY r.created_at DESC
           LIMIT 10"#,
    )
    .bind(dir_id)
    .fetch_all(&s.db)
    .await?;

    let review_cards: Vec<ReviewCard> = reviews
        .into_iter()
        .map(
            |(id, biz_name, biz_slug, reviewer, rating, comment, ts)| ReviewCard {
                id,
                business_name: biz_name,
                business_slug: biz_slug,
                reviewer_name: reviewer,
                rating,
                comment,
                created_at: ts.unwrap_or_else(Utc::now),
            },
        )
        .collect();

    // Active deals in this city
    let deals = sqlx::query_as::<_, (Uuid, String, Option<String>, Option<String>, Option<String>, Option<i32>, Option<String>, String, String, Option<DateTime<Utc>>, Option<bool>, Option<String>, Option<String>, bool)>(
        r#"SELECT de.id, de.title, de.description, de.deal_price, de.original_price, de.discount_percent,
                  de.image_url, b.name as biz_name, b.slug as biz_slug, de.end_date, de.featured,
                  dc.name AS business_category, dc.slug AS business_category_slug, de.created_by_owner
           FROM deals de
           JOIN businesses b ON b.id = de.business_id
           LEFT JOIN directory_categories dc ON dc.id = b.category_id
           WHERE b.directory_id = $1 AND de.status = 'active'
             AND (de.start_date IS NULL OR de.start_date <= NOW())
             AND (de.end_date IS NULL OR de.end_date >= NOW())
           ORDER BY de.created_at DESC
           LIMIT 8"#
    )
    .bind(dir_id)
    .fetch_all(&s.db)
    .await?;

    let deal_cards: Vec<DealCard> = deals
        .into_iter()
        .map(
            |(
                id,
                title,
                desc,
                deal_price,
                orig_price,
                discount,
                img,
                biz_name,
                biz_slug,
                end_date,
                featured,
                biz_cat,
                biz_cat_slug,
                created_by_owner,
            )| {
                DealCard {
                    id,
                    title,
                    description: desc,
                    deal_price,
                    original_price: orig_price,
                    discount_percent: discount,
                    image_url: img,
                    business_name: biz_name,
                    business_slug: biz_slug,
                    directory_slug: dir_slug.clone(),
                    end_date,
                    featured,
                    business_category: biz_cat,
                    business_category_slug: biz_cat_slug,
                    created_by_owner,
                }
            },
        )
        .collect();

    // Upcoming events
    let events = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            Option<String>,
            Option<DateTime<Utc>>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<i64>,
        ),
    >(
        r#"SELECT e.id, e.title, e.description, e.event_date, e.location,
                  e.image_url, b.slug as biz_slug,
                  (SELECT COUNT(*) FROM event_rsvps r WHERE r.event_id = e.id) as rsvp_count
           FROM community_events e
           LEFT JOIN businesses b ON b.id = e.business_id
           WHERE e.directory_id = $1 AND (e.event_date >= NOW() - INTERVAL '1 day')
           ORDER BY e.event_date ASC
           LIMIT 6"#,
    )
    .bind(dir_id)
    .fetch_all(&s.db)
    .await?;

    let event_cards: Vec<EventCard> = events
        .into_iter()
        .map(
            |(id, title, desc, event_date, location, img, biz_slug, rsvp_count)| EventCard {
                id,
                title,
                description: desc,
                event_date,
                location,
                image_url: img,
                business_name: None,
                business_slug: biz_slug,
                directory_slug: Some(dir_slug.clone()),
                rsvp_count,
            },
        )
        .collect();

    // Categories for filtering
    // Always include the pinned featured 7 (non-dining) even if a city has 0 businesses in
    // them, then append any remaining categories that have active businesses in this city.
    //
    // Dining note: the 'fine-dining' parent (id 8ad7286b) holds cuisine children
    // (american, italian, chinese, indian, japanese, french, mediterranean, mexican,
    // steakhouse) and the 'Food & Drink' parent (id 3f44c007) holds pizza, seafood,
    // coffee-shop, catering, breakfast, food-trucks, bars-breweries. The real, browsable
    // restaurant businesses are stored on these LEAF children (pizza=121, coffee-shop=96,
    // catering=63, seafood=29 today; the Fine Dining cuisines are unpopulated). We pull all
    // children of both families so the synthetic "Places to Eat" pill (built below) always
    // resolves to the per-city dining set on every city — count-independent, all cities.
    let categories = sqlx::query_as::<_, (Uuid, String, String, Option<i64>, Option<String>, Option<String>)>(
        r#"SELECT c.id, c.name, c.slug,
                  (SELECT COUNT(*) FROM businesses b WHERE b.category_id = c.id AND b.directory_id = $1 AND b.is_active = true
                     AND ($2::text[] IS NULL OR TRIM(REGEXP_REPLACE(LOWER(SPLIT_PART(TRIM(b.city), ',', 1)), '[^[:alnum:]]+', ' ', 'g')) = ANY($2))) as biz_count,
                  c.icon, c.group_name
           FROM directory_categories c
           WHERE c.slug IN ('fitness-studio','day-spa','dentist','real-estate-agent','hair-salon','auto-repair','plumber')
              OR c.parent_id IN (SELECT id FROM directory_categories WHERE slug IN ('fine-dining','food-drink'))  -- Fine Dining / Food & Drink children (resolved by slug, never a copied id)
              OR EXISTS (SELECT 1 FROM businesses b WHERE b.category_id = c.id AND b.directory_id = $1 AND b.is_active = true
                     AND ($2::text[] IS NULL OR TRIM(REGEXP_REPLACE(LOWER(SPLIT_PART(TRIM(b.city), ',', 1)), '[^[:alnum:]]+', ' ', 'g')) = ANY($2)))
           ORDER BY
             CASE c.slug
               WHEN 'fitness-studio' THEN 0 WHEN 'day-spa' THEN 1 WHEN 'dentist' THEN 2
               WHEN 'real-estate-agent' THEN 3 WHEN 'hair-salon' THEN 4 WHEN 'auto-repair' THEN 5
               WHEN 'plumber' THEN 6
               ELSE 100
             END ASC,
             c.group_name, c.name"#
    )
    .bind(dir_id)
    .bind(town_filter.clone())
    .fetch_all(&s.db)
    .await?;

    let mut category_pills: Vec<CategoryPill> = categories
        .into_iter()
        .map(|(id, name, slug, count, icon, group_name)| CategoryPill {
            id,
            name,
            slug,
            business_count: count.unwrap_or(0),
            icon,
            group_name,
        })
        .collect();

    // Dining set: the categories the "Places to Eat" pill should match. We aggregate
    // every leaf dining category from BOTH the Fine Dining group (cuisines) AND the
    // Food & Drink group (pizza, coffee-shop, catering, seafood, breakfast, etc.), but
    // exclude the two aggregate parent rows themselves. This ensures the pill resolves to
    // real browsable businesses per city (the Fine Dining cuisines were empty in practice;
    // the real dining businesses live in the Food & Drink leaf categories). Slug list is
    // exposed to the frontend so filterCity resolves the parent pill to the full dining set.
    let dining_slugs: Vec<String> = category_pills
        .iter()
        .filter(|c| {
            let g = c.group_name.as_deref().unwrap_or("");
            (g == "Fine Dining" || g == "Food & Drink")
                && c.slug != "fine-dining"
                && c.slug != "food-drink"
        })
        .map(|c| c.slug.clone())
        .collect();

    // Aggregate business count across all dining leaf categories for this city.
    let dining_count: i64 = if dining_slugs.is_empty() {
        0
    } else {
        let cnt: i64 = sqlx::query_scalar(
            r#"SELECT COUNT(*) FROM businesses b
               JOIN directory_categories c ON c.id = b.category_id
               WHERE b.directory_id = $1 AND b.is_active = true
                 AND c.slug = ANY($2)
                 AND ($3::text[] IS NULL OR TRIM(REGEXP_REPLACE(LOWER(SPLIT_PART(TRIM(b.city), ',', 1)), '[^[:alnum:]]+', ' ', 'g')) = ANY($3))"#,
        )
        .bind(dir_id)
        .bind(&dining_slugs)
        .bind(town_filter.clone())
        .fetch_one(&s.db)
        .await
        .unwrap_or(0);
        cnt
    };

    // Remove raw dining parent rows (fine-dining / food-drink) that the pills query may have
    // returned so they don't render as dead pills; the synthetic "Places to Eat" pill below
    // replaces them.
    category_pills
        .retain(|c| c.slug != "fine-dining" && c.slug != "food-drink" && c.slug != "dining");

    // Insert the synthetic "Places to Eat" pill as the #1 pinned pill. It aggregates every
    // dining leaf category in this city (Fine Dining cuisines + Food & Drink children) so
    // users can find places to eat (every type) in one click on any city page.
    category_pills.insert(
        0,
        CategoryPill {
            id: Uuid::nil(),
            name: "Places to Eat".to_string(),
            slug: "dining".to_string(),
            business_count: dining_count,
            icon: Some("🍽️".to_string()),
            group_name: Some("Dining".to_string()),
        },
    );

    // ??? Phase 4: Spotlights for this directory
    let spotlights = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            String,
            Option<String>,
            Option<String>,
            Option<f64>,
            Option<i32>,
            Option<String>,
            i32,
            Option<bool>,
            Uuid,
        ),
    >(
        r#"SELECT sl.id, b.name, b.slug, b.description,
                  dc.name as category,
                  b.rating, b.review_count,
                  sl.badge_text, sl.slot_position, sl.featured,
                  b.id AS business_id
           FROM sponsored_listings sl
           JOIN businesses b ON b.id = sl.business_id
           LEFT JOIN directory_categories dc ON dc.id = b.category_id
           WHERE sl.directory_id = $1
             AND sl.is_active = true
             AND sl.start_date <= CURRENT_DATE
             AND sl.end_date >= CURRENT_DATE
           ORDER BY sl.slot_position ASC, sl.featured DESC"#,
    )
    .bind(dir_id)
    .fetch_all(&s.db)
    .await
    .unwrap_or_default();

    let city_spotlight_business_ids: Vec<Uuid> = spotlights.iter().map(|t| t.10).collect();
    let city_spotlight_pictures = resolve_card_pictures(&s.db, &city_spotlight_business_ids).await;

    let spotlight_list: Vec<Value> = spotlights
        .into_iter()
        .map(
            |(id, name, slug, desc, cat, rating, rv_count, badge, pos, featured, business_id)| {
                json!({
                    "id": id,
                    "name": name,
                    "slug": slug,
                    "description": desc,
                    "category": cat,
                    "rating": rating,
                    "review_count": rv_count,
                    "badge_text": badge,
                    "slot_position": pos,
                    "featured": featured.unwrap_or(false),
                    "image_url": city_spotlight_pictures.get(&business_id).cloned().flatten(),
                })
            },
        )
        .collect();

    // Top-rated businesses in this city (card B90 — top-rated lists): only listings with a
    // real review history, ranked by rating then review volume. Reuses the same columns the
    // city grid already sorts on, so the strip never contradicts the list below it.
    let top_rated_rows = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            String,
            Option<String>,
            Option<f64>,
            Option<i32>,
            Option<String>,
            Option<String>,
        ),
    >(
        r#"SELECT b.id, b.name, b.slug, b.city, b.rating, b.review_count,
                  dc.name as category, dc.slug as category_slug
           FROM businesses b
           LEFT JOIN directory_categories dc ON dc.id = b.category_id
           WHERE b.directory_id = $1 AND b.is_active = true
             AND COALESCE(b.is_franchise, false) = false
             AND ($2::text[] IS NULL OR TRIM(REGEXP_REPLACE(LOWER(SPLIT_PART(TRIM(b.city), ',', 1)), '[^[:alnum:]]+', ' ', 'g')) = ANY($2))
             AND b.rating IS NOT NULL AND b.review_count > 0
           ORDER BY b.rating DESC, b.review_count DESC
           LIMIT 8"#,
    )
    .bind(dir_id)
    .bind(town_filter)
    .fetch_all(&s.db)
    .await
    .unwrap_or_default();

    let city_top_rated_ids: Vec<Uuid> = top_rated_rows.iter().map(|t| t.0).collect();
    let city_top_rated_pictures = resolve_card_pictures(&s.db, &city_top_rated_ids).await;

    let top_rated_list: Vec<Value> = top_rated_rows
        .into_iter()
        .map(|(id, name, slug, city, rating, rv, cat, cat_slug)| {
            json!({
                "id": id,
                "name": name,
                "slug": slug,
                "city": city,
                "rating": rating,
                "review_count": rv,
                "category": cat,
                "category_slug": cat_slug,
                "image_url": city_top_rated_pictures.get(&id).cloned().flatten(),
            })
        })
        .collect();

    Ok(Json(DirectoryHomepageData {
        directory: DirectorySummary {
            id: dir_id,
            name: dir_name,
            slug: dir_slug,
            description: dir_desc,
            city: dir_city,
            business_count: biz_count,
            image_url: None,
            guarantee,
            cost_guides,
            notices,
            headquarters,
        },
        stats: DirectoryStats {
            total_businesses: biz_count,
            total_reviews,
            total_deals,
            total_events,
        },
        featured_businesses: featured,
        local_towns,
        home_town,
        top_rated: top_rated_list,
        recent_reviews: review_cards,
        active_deals: deal_cards,
        upcoming_events: event_cards,
        categories: category_pills,
        dining_slugs,
        spotlights: Some(spotlight_list),
    }))
}

/// One business detail, from EITHER source table, normalised to ONE shape.
///
/// The detail page and the SPA both read these fields FLAT off the response root, so the
/// normalisation happens here instead of leaking a nested object into the contract.
struct BizDetail {
    id: Uuid,
    name: String,
    slug: String,
    description: Option<String>,
    phone: Option<String>,
    website: Option<String>,
    address: Option<String>,
    city: Option<String>,
    state: Option<String>,
    zip: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    rating: Option<f64>,
    review_count: i32,
    category_id: Option<Uuid>,
    /// Only the legacy `business_listings` source carries a text category.
    category_name: Option<String>,
    images: Vec<String>,
    logo_url: Option<String>,
    cover_url: Option<String>,
    claimed: bool,
    verified: bool,
    /// Angie's List-style trust badges (card B90): operator-verified trade licence / insurance.
    /// Both are public.
    licensed: bool,
    insured: bool,
    /// Neighbourhood granularity (card B90, Nextdoor-style): operator-set suburb/community,
    /// public on the listing. None for `business_listings` rows (a different UUID space).
    neighbourhood: Option<String>,
    /// The `businesses.id` this listing maps to. Equal to `id` for a `businesses` row; the
    /// linked business for a `business_listings` card (NULL only if the link is broken).
    /// Walk Score caching is keyed by this value so both detail paths read ONE cached row.
    business_id: Option<Uuid>,
    /// TRUE when the row came from `business_listings` (a different UUID space).
    is_listing: bool,
    /// Ecosystem widgets (work-queue "ECOSYSTEM WIDGETS"): the operator turned the CoreSwift
    /// booking calendar widget on for this business. FALSE for `business_listings` rows.
    booking_widget_enabled: bool,
    /// Ecosystem widgets (work-queue "ECOSYSTEM WIDGETS", increment 2): the operator turned the
    /// IncentiveSwift campaign widget on for this business. FALSE for `business_listings` rows.
    incentive_widget_enabled: bool,
    /// The business's IncentiveSwift campaign slug (its external id there). None when unset.
    incentive_campaign_slug: Option<String>,
    /// Booking checkout embed (work-queue "BOOKING CHECKOUT"): iframe URL or embed snippet the
    /// owner pasted so a visitor pays inline after the booking calendar. None for listing rows.
    booking_checkout_url: Option<String>,
    /// 'after' (pay once confirmed) or 'at_booking' (pay up-front). None for listing rows.
    booking_charge_timing: Option<String>,
}

/// Where uploaded business images actually live (the container mounts this path at the
/// SAME path — see the docker mount for /opt/swift/www/zaarhub.com/uploads).
const UPLOADS_ROOT: &str = "/opt/swift/www/zaarhub.com/uploads";

/// TRUE only for a photo reference the browser can really load.
///
/// The `images` column holds THREE different things and only some of them are URLs:
/// absolute `http(s)://` uploads, root-relative `/uploads/...` paths, and Google Places photo
/// RESOURCE NAMES (`places/ChIJ.../photos/AWC...`) which are not fetchable URLs at all — an
/// `<img src>` on one is a guaranteed broken image. A dead photo is worse than no photo, so a
/// root-relative path counts only when the file is on disk.
pub(crate) fn photo_is_renderable(url: &str) -> bool {
    let u = url.trim();
    if u.starts_with("http://") || u.starts_with("https://") {
        return true;
    }
    match u.strip_prefix("/uploads/") {
        Some(rel) if !rel.is_empty() && !rel.contains("..") => {
            std::path::Path::new(UPLOADS_ROOT).join(rel).is_file()
        }
        _ => false,
    }
}

/// Accepts both shapes a photos column takes in this database: `["url", ...]` and
/// `[{"url": ...}, ...]`, and keeps only references that will actually render.
///
/// Three kinds of reference live in that column and they render differently (2026-11-12):
///   * an absolute/`/uploads` URL — kept as-is, but only when it really loads
///     (`photo_is_renderable`);
///   * a Google Places photo RESOURCE NAME (`places/…/photos/…`) — not a URL, so it is rewritten
///     to this app's own `/api/v1/place-photo/<business>/<index>` proxy. Before this, those were
///     dropped and 3,883 listings showed "No photos yet" while their photo was in the database;
///   * anything else — dropped. Nothing is ever invented or substituted.
///
/// `MAX_PROXIED_PHOTOS` caps the second kind, because each one is a billed Google call on a cold
/// view. The index passed to the proxy is the reference's real position in the array.
pub(crate) fn image_urls(bid: Uuid, v: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut proxied = 0usize;
    if let Some(arr) = v.as_array() {
        for (idx, item) in arr.iter().enumerate() {
            let Some(u) = image_ref(item) else { continue };
            if photo_is_renderable(u) {
                if !out.iter().any(|seen| seen == u) {
                    out.push(u.to_string());
                }
            } else if crate::handlers::place_photos::is_place_photo_name(u)
                && crate::handlers::place_photos::within_budget(proxied)
            {
                let src = crate::handlers::place_photos::proxy_path(bid, idx);
                if !out.contains(&src) {
                    out.push(src);
                    proxied += 1;
                }
            }
        }
    }
    out
}

/// The reference one `images` entry holds: a plain string, or the `url` / `photo_reference`
/// field of an object entry. `None` for anything else (never invented).
fn image_ref(item: &Value) -> Option<&str> {
    match item {
        Value::String(s) => Some(s.as_str()),
        Value::Object(o) => o
            .get("url")
            .or_else(|| o.get("photo_reference"))
            .and_then(|u| u.as_str()),
        _ => None,
    }
}

/// How many Google place-photo PROXIES one list response may hand out to COLD photos.
///
/// A proxied card photo is a billed Google call on a cold view, and one city list carries up to
/// 1,200 cards, so the billed path is spent only on the first cards that have nothing free to
/// show (an owner upload, a real URL, a logo, a cover). Cards after that keep the letter avatar
/// they had before. One pageful of populated cards; worst case ~24 calls per response.
///
/// Since the photo cache landed this is a COLD-MISS budget only: a card whose photo is already on
/// disk (`photo_cache::is_warm`) is served with no Google call and spends none of it, so a warm
/// city page can show a picture on every card while still paying nothing.
pub(crate) const CARD_PHOTO_PROXY_BUDGET: usize = 24;

/// The picture for a business CARD (city list, search results, homepage rows).
///
/// `businesses.images` holds the owner's uploads and, for imported listings, Google Places photo
/// RESOURCE NAMES. The list cards used to read only `logo_url`/`cover_url`, so a listing whose
/// only picture was an owner upload rendered a card with no picture — while the owner portal
/// promised "it becomes the main image on your public listing".
///
/// The order is deliberate: a reference that costs nothing to serve wins (the owner's own
/// upload, a real logo/cover), and a Google place photo — not a URL, billed per cold view — is the
/// last resort, through this app's own proxy and inside `proxy_budget` for the WHOLE response. A
/// Places resource name therefore never reaches an `<img src>`, and when nothing renders the card
/// keeps its letter avatar rather than showing a broken image.
pub(crate) fn card_image(
    bid: Uuid,
    images: &Value,
    logo: Option<&str>,
    cover: Option<&str>,
    proxy_budget: &mut usize,
) -> Option<String> {
    let arr = images.as_array();
    // 1. The owner's OWN picture. A claimed listing is auto-enriched from Google Places at claim
    //    time (`fetch_business_images_on_claim`, appended AFTER existing photos), so the owner's
    //    upload is not always `images[0]` — and the portal promises the owner's picture is the
    //    main one. A `/uploads/...` file this app stores and serves therefore wins.
    if let Some(arr) = arr {
        for item in arr {
            if let Some(u) = image_ref(item) {
                if u.trim().starts_with("/uploads/") && photo_is_renderable(u) {
                    return Some(u.to_string());
                }
            }
        }
    }
    // 2. A real logo / cover (the card's old source; unchanged for listings that have one).
    for free in [logo, cover].into_iter().flatten() {
        if photo_is_renderable(free) {
            return Some(free.to_string());
        }
    }
    let arr = arr?;
    // 3. Any other reference the browser can load without a billed call (an imported URL).
    for item in arr {
        if let Some(u) = image_ref(item) {
            if photo_is_renderable(u) {
                return Some(u.to_string());
            }
        }
    }
    // 4. A Google place photo, via the proxy. The photo cache changes the arithmetic here: a photo
    //    already in the disk cache costs NOTHING to serve (no Google call), so it spends none of
    //    the response's cold-miss budget — a warm city page can therefore show every card's
    //    picture. Only a COLD photo spends budget.
    for (idx, item) in arr.iter().enumerate() {
        let Some(u) = image_ref(item) else { continue };
        if !crate::handlers::place_photos::is_place_photo_name(u)
            || !crate::handlers::place_photos::within_budget(idx)
        {
            continue;
        }
        if !crate::handlers::photo_cache::is_warm(u) {
            if *proxy_budget == 0 {
                return None;
            }
            *proxy_budget -= 1;
        }
        return Some(crate::handlers::place_photos::proxy_path(bid, idx));
    }
    None
}

/// Resolve the card picture for a batch of businesses in ONE pass. The homepage spotlights +
/// top-rated rows used to return no image field at all, so the mobile app (which reads `image_url`)
/// rendered letter tiles for every business. Same rule as the city-page cards (`card_image`).
async fn resolve_card_pictures(db: &sqlx::PgPool, ids: &[Uuid]) -> HashMap<Uuid, Option<String>> {
    let mut card_sources: HashMap<Uuid, (Value, Option<String>, Option<String>)> = HashMap::new();
    if !ids.is_empty() {
        let pic_rows = sqlx::query(
            "SELECT id, images, logo_url, cover_url FROM businesses WHERE id = ANY($1)",
        )
        .bind(ids)
        .fetch_all(db)
        .await
        .unwrap_or_default();
        for r in &pic_rows {
            let Ok(bid) = r.try_get::<Uuid, _>("id") else {
                continue;
            };
            card_sources.insert(
                bid,
                (
                    r.try_get::<Option<Value>, _>("images")
                        .ok()
                        .flatten()
                        .unwrap_or(Value::Null),
                    r.try_get::<Option<String>, _>("logo_url").ok().flatten(),
                    r.try_get::<Option<String>, _>("cover_url").ok().flatten(),
                ),
            );
        }
    }
    let mut proxy_budget = CARD_PHOTO_PROXY_BUDGET;
    let mut pictures: HashMap<Uuid, Option<String>> = HashMap::new();
    for id in ids {
        let (images, logo, cover) =
            card_sources
                .get(id)
                .cloned()
                .unwrap_or((Value::Null, None, None));
        let pic = card_image(
            *id,
            &images,
            logo.as_deref(),
            cover.as_deref(),
            &mut proxy_budget,
        );
        pictures.insert(*id, pic);
    }
    pictures
}

/// The position of the stored reference `card_image` would send to the Google photo proxy.
///
/// Same predicate and same ceiling as `card_image` step 4 (a Google photo NAME at an index inside
/// `MAX_PROXIED_PHOTOS`). The photo warm-up uses this so it warms exactly the picture a card will
/// ask for — warming a different index of the same listing would be paid for and never shown.
pub(crate) fn card_place_photo_index(images: &Value) -> Option<usize> {
    images
        .as_array()?
        .iter()
        .enumerate()
        .find_map(|(idx, item)| {
            let u = image_ref(item)?;
            if crate::handlers::place_photos::is_place_photo_name(u)
                && crate::handlers::place_photos::within_budget(idx)
            {
                Some(idx)
            } else {
                None
            }
        })
}

/// GET /api/v1/zaarhub/business/:slug/:id — business detail page
pub async fn get_business_detail(
    State(s): State<AppState>,
    Path((slug, id)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    // Directory slug resolution. When the caller has no directory slug (the public
    // business-detail page passes the placeholder "z"), resolve the directory from the
    // business id itself instead of 404ing.
    let dir_id: Uuid = match sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM directories WHERE slug = $1",
    )
    .bind(&slug)
    .fetch_optional(&s.db)
    .await?
    {
        Some(id) => id,
        None => {
            let bid = Uuid::parse_str(&id)
                .map_err(|_| AppError::NotFound(format!("Directory '{}' not found", slug)))?;
            sqlx::query_scalar::<_, Uuid>(
                "SELECT d.id FROM directories d JOIN businesses b ON b.directory_id = d.id WHERE b.id = $1 LIMIT 1",
            )
            .bind(bid)
            .fetch_optional(&s.db)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Directory '{}' not found", slug)))?
        }
    };

    // Try UUID lookup first, then slug. Columns are read BY NAME (never as a positional
    // tuple): a positional tuple shifts every field onto the wrong column when one is added,
    // which is exactly how a `name` ends up rendering as somebody's phone number.
    let brow = if let Ok(bid) = Uuid::parse_str(&id) {
        sqlx::query(
            r#"SELECT b.id, b.name, b.slug, b.description, b.phone, b.website, b.address,
                      b.city, b.state, b.zip,
                      COALESCE(b.latitude, b.lat)  AS latitude,
                      COALESCE(b.longitude, b.lng) AS longitude,
                      b.rating, b.review_count, b.category_id,
                      b.images, b.logo_url, b.cover_url, b.claimed, b.verified,
                      b.licensed, b.insured, b.neighbourhood,
                      COALESCE(b.booking_widget_enabled, false) AS booking_widget_enabled,
                      COALESCE(b.incentive_widget_enabled, false) AS incentive_widget_enabled,
                      b.incentive_campaign_slug AS incentive_campaign_slug,
                      b.booking_checkout_url AS booking_checkout_url,
                      COALESCE(b.booking_charge_timing, 'after') AS booking_charge_timing
               FROM businesses b
               WHERE b.id = $1 AND b.directory_id = $2 AND b.is_active = true
                 AND COALESCE(b.status, 'active') NOT IN ('draft', 'prospect')"#,
        )
        .bind(bid)
        .bind(dir_id)
        .fetch_optional(&s.db)
        .await?
    } else {
        sqlx::query(
            r#"SELECT b.id, b.name, b.slug, b.description, b.phone, b.website, b.address,
                      b.city, b.state, b.zip,
                      COALESCE(b.latitude, b.lat)  AS latitude,
                      COALESCE(b.longitude, b.lng) AS longitude,
                      b.rating, b.review_count, b.category_id,
                      b.images, b.logo_url, b.cover_url, b.claimed, b.verified,
                      b.licensed, b.insured, b.neighbourhood,
                      COALESCE(b.booking_widget_enabled, false) AS booking_widget_enabled,
                      COALESCE(b.incentive_widget_enabled, false) AS incentive_widget_enabled,
                      b.incentive_campaign_slug AS incentive_campaign_slug,
                      b.booking_checkout_url AS booking_checkout_url,
                      COALESCE(b.booking_charge_timing, 'after') AS booking_charge_timing
               FROM businesses b
               WHERE b.slug = $1 AND b.directory_id = $2 AND b.is_active = true
                 AND COALESCE(b.status, 'active') NOT IN ('draft', 'prospect')"#,
        )
        .bind(&id)
        .bind(dir_id)
        .fetch_optional(&s.db)
        .await?
    };

    // The business cards on city pages are built from the `business_listings` table, whose IDs
    // live in a different UUID space than `businesses`. When a card is clicked, the SPA routes
    // here with a `business_listings.id`, so fall back to that table before 404.
    let biz: BizDetail = if let Some(r) = brow {
        BizDetail {
            id: r.try_get("id")?,
            name: r.try_get("name")?,
            slug: r.try_get("slug")?,
            description: r.try_get("description")?,
            phone: r.try_get("phone")?,
            website: r.try_get("website")?,
            address: r.try_get("address")?,
            city: r.try_get("city")?,
            state: r.try_get("state")?,
            zip: r.try_get("zip")?,
            latitude: r.try_get("latitude")?,
            longitude: r.try_get("longitude")?,
            rating: r.try_get("rating")?,
            review_count: r.try_get::<Option<i32>, _>("review_count")?.unwrap_or(0),
            category_id: r.try_get("category_id")?,
            category_name: None,
            images: image_urls(
                r.try_get::<Uuid, _>("id")?,
                &r.try_get::<Option<Value>, _>("images")?
                    .unwrap_or(Value::Null),
            ),
            logo_url: r.try_get("logo_url")?,
            cover_url: r.try_get("cover_url")?,
            claimed: r.try_get::<Option<bool>, _>("claimed")?.unwrap_or(false),
            verified: r.try_get::<Option<bool>, _>("verified")?.unwrap_or(false),
            licensed: r.try_get::<Option<bool>, _>("licensed")?.unwrap_or(false),
            insured: r.try_get::<Option<bool>, _>("insured")?.unwrap_or(false),
            neighbourhood: r.try_get("neighbourhood")?,
            business_id: Some(r.try_get("id")?),
            is_listing: false,
            booking_widget_enabled: r
                .try_get::<Option<bool>, _>("booking_widget_enabled")?
                .unwrap_or(false),
            incentive_widget_enabled: r
                .try_get::<Option<bool>, _>("incentive_widget_enabled")?
                .unwrap_or(false),
            incentive_campaign_slug: r.try_get("incentive_campaign_slug")?,
            booking_checkout_url: r.try_get("booking_checkout_url")?,
            booking_charge_timing: r.try_get("booking_charge_timing")?,
        }
    } else if let Ok(bid) = Uuid::parse_str(&id) {
        let r = sqlx::query(
            r#"SELECT bl.id, bl.business_id, bl.business_name, bl.category, bl.description, bl.phone,
                      bl.website, bl.address, cp.city_name, cp.state, bl.rating,
                      bl.review_count, bl.coordinates_lat, bl.coordinates_lng,
                      bl.logo_url, bl.cover_image_url, bl.is_claimed
               FROM business_listings bl
               JOIN city_pages cp ON bl.city_page_id = cp.id
               WHERE bl.id = $1 AND cp.city_slug = $2
                 AND NOT EXISTS (
                     SELECT 1 FROM businesses b2
                      WHERE b2.id = bl.business_id
                        AND (COALESCE(b2.is_active, true) = false
                             OR COALESCE(b2.status, 'active') IN ('draft', 'prospect'))
                 )"#,
        )
        .bind(bid)
        .bind(&slug)
        .fetch_optional(&s.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Business not found".to_string()))?;

        let listing_logo: Option<String> = r.try_get("logo_url")?;
        let listing_cover: Option<String> = r.try_get("cover_image_url")?;
        let mut listing_images: Vec<String> = Vec::new();
        for u in [listing_logo.clone(), listing_cover.clone()]
            .into_iter()
            .flatten()
        {
            if photo_is_renderable(&u) && !listing_images.contains(&u) {
                listing_images.push(u);
            }
        }

        BizDetail {
            id: r.try_get("id")?,
            name: r.try_get("business_name")?,
            slug: slug.clone(),
            description: r.try_get("description")?,
            phone: r.try_get("phone")?,
            website: r.try_get("website")?,
            address: r.try_get("address")?,
            city: r.try_get("city_name")?,
            state: r.try_get("state")?,
            zip: None,
            latitude: r.try_get("coordinates_lat")?,
            longitude: r.try_get("coordinates_lng")?,
            rating: r.try_get("rating")?,
            review_count: r.try_get::<Option<i32>, _>("review_count")?.unwrap_or(0),
            category_id: None,
            category_name: r.try_get("category")?,
            images: listing_images,
            logo_url: listing_logo,
            cover_url: listing_cover,
            claimed: r.try_get::<Option<bool>, _>("is_claimed")?.unwrap_or(false),
            verified: false,
            licensed: false,
            insured: false,
            neighbourhood: None,
            business_id: r.try_get("business_id")?,
            is_listing: true,
            booking_widget_enabled: false,
            incentive_widget_enabled: false,
            incentive_campaign_slug: None,
            booking_checkout_url: None,
            booking_charge_timing: None,
        }
    } else {
        return Err(AppError::NotFound("Business not found".to_string()));
    };

    // Category name: `businesses` stores a category_id, a legacy listing stores the text.
    let category_name: Option<String> = match biz.category_id {
        Some(cat_id) => sqlx::query_scalar("SELECT name FROM directory_categories WHERE id = $1")
            .bind(cat_id)
            .fetch_optional(&s.db)
            .await?
            .flatten(),
        None => biz.category_name.clone(),
    };

    // Get directory name + REAL slug. The public listing page requests the placeholder
    // slug "z" (the directory is resolved from the business id above), so echoing the
    // request path segment back as directory_slug leaked "z" to the client and produced
    // dead absolute links (e.g. /book/z/<id>). Return the directory's own slug instead.
    let (dir_name, dir_slug): (String, String) =
        sqlx::query_as("SELECT name, slug FROM directories WHERE id = $1")
            .bind(dir_id)
            .fetch_one(&s.db)
            .await
            .unwrap_or_else(|_| (String::new(), String::new()));

    // Get recent reviews for this business
    let reviews = sqlx::query_as::<
        _,
        (
            Uuid,
            Option<String>,
            i32,
            Option<String>,
            Option<DateTime<Utc>>,
            bool,
        ),
    >(
        r#"SELECT id, reviewer_name, rating, content, created_at, COALESCE(is_verified, false) AS is_verified
           FROM reviews
           WHERE business_id = $1 AND status = 'approved'
           ORDER BY created_at DESC
           LIMIT 10"#,
    )
    .bind(biz.id)
    .fetch_all(&s.db)
    .await?;

    let review_list: Vec<Value> = reviews
        .into_iter()
        .map(|(id, reviewer, rating, content, ts, verified)| {
            json!({
                "id": id,
                "reviewer_name": reviewer,
                "rating": rating,
                "content": content,
                "created_at": ts,
                "is_verified": verified,
            })
        })
        .collect();

    // Get active deals for this business
    let deals = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<i32>,
            Option<DateTime<Utc>>,
        ),
    >(
        r#"SELECT id, title, description, deal_price, original_price, discount_percent, end_date
           FROM deals
           WHERE business_id = $1 AND status = 'active'
             AND (start_date IS NULL OR start_date <= NOW())
             AND (end_date IS NULL OR end_date >= NOW())
           ORDER BY created_at DESC"#,
    )
    .bind(biz.id)
    .fetch_all(&s.db)
    .await?;

    let deal_list: Vec<Value> = deals
        .into_iter()
        .map(
            |(id, title, desc, deal_price, orig_price, discount, end_date)| {
                json!({
                    "id": id, "title": title, "description": desc,
                    "deal_price": deal_price, "original_price": orig_price,
                    "discount_percent": discount, "end_date": end_date,
                })
            },
        )
        .collect();

    // Claimed if the businesses row says so OR a claim record exists (the claim table is the
    // older path and both are live).
    let is_claimed: bool = biz.claimed
        || sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM claimed_businesses WHERE business_id = $1)",
        )
        .bind(biz.id)
        .fetch_one(&s.db)
        .await
        .unwrap_or(false);

    // Hours. The previous query selected a `hours` COLUMN from business_meta, which has never
    // existed on that table (its payload lives in `meta_data`), so it errored on EVERY request
    // and `.ok()` swallowed it: a dead query that cost a round trip and served nothing.
    let hours: Option<Value> = sqlx::query_scalar::<_, Option<Value>>(
        r#"SELECT COALESCE(meta_data->'hours', meta_data->'opening_hours')
           FROM business_meta
           WHERE business_id = $1
             AND (meta_data ? 'hours' OR meta_data ? 'opening_hours')
           LIMIT 1"#,
    )
    .bind(biz.id)
    .fetch_optional(&s.db)
    .await?
    .flatten();

    // "Typical response time" indicator (card B90, Thumbtack-style): the operator-set plain-English
    // note ("usually responds within an hour") stored in business_meta.meta_data->'response_time'.
    // Absent/null means the listing simply omits the badge — never a placeholder.
    let response_time: Option<String> = sqlx::query_scalar(
        r#"SELECT meta_data->>'response_time' FROM business_meta
           WHERE business_id = $1 AND meta_data ? 'response_time' LIMIT 1"#,
    )
    .bind(biz.id)
    .fetch_optional(&s.db)
    .await?
    .flatten();

    // Photos: the stored `images` array, plus a cover image if one is set. Never a placeholder
    // image — an empty list is what tells the page to hide the gallery block entirely.
    let mut photos: Vec<String> = biz.images.clone();
    if let Some(cover) = biz.cover_url.clone() {
        if photo_is_renderable(&cover) && !photos.contains(&cover) {
            photos.push(cover);
        }
    }
    let image_url = photos.first().cloned();

    // "Recommended nearby" (card B90, "recommend a business"): same city + same directory, with
    // businesses in the SAME category surfaced first (Angie's-List-style relevant pros), then the
    // best-rated. `$4` is the current business's category_id and may be NULL for a legacy listing;
    // `(b.category_id = $4)` is then NULL for every row, so `NULLS LAST` neutralises the key and
    // the rating tiebreak decides. Empty means "hide the block" — the page never shows an empty shell.
    let nearby: Vec<Value> = if let Some(city) = biz.city.as_deref() {
        let rows = sqlx::query(
            r#"SELECT b.id, b.name, b.slug, b.rating, b.review_count, c.name AS category
               FROM businesses b
               LEFT JOIN directory_categories c ON c.id = b.category_id
               WHERE b.directory_id = $1
                 AND b.is_active = true
                 AND b.id <> $2
                 AND b.city = $3
               ORDER BY (b.category_id = $4) DESC NULLS LAST,
                        b.rating DESC NULLS LAST,
                        b.review_count DESC,
                        b.name ASC
               LIMIT 6"#,
        )
        .bind(dir_id)
        .bind(biz.id)
        .bind(city)
        .bind(biz.category_id)
        .fetch_all(&s.db)
        .await?;

        rows.iter()
            .map(|r| {
                json!({
                    "id": r.try_get::<Uuid, _>("id").ok(),
                    "name": r.try_get::<String, _>("name").ok(),
                    "slug": r.try_get::<String, _>("slug").ok(),
                    "rating": r.try_get::<Option<f64>, _>("rating").ok().flatten(),
                    "review_count": r.try_get::<Option<i32>, _>("review_count").ok().flatten(),
                    "category": r.try_get::<Option<String>, _>("category").ok().flatten(),
                })
            })
            .collect()
    } else {
        Vec::new()
    };

    // Walk Score / Bike Score — READ ONLY from the quarterly cache. A page view never calls
    // the vendor. (None, None) means the listing has not been scored yet or its directory has
    // no walkscore key; the page then renders nothing at all.
    let (walk_score, bike_score) = match biz.business_id {
        Some(bid) => crate::walk_scores::cached_for_business(&s.db, bid).await?,
        None => (None, None),
    };

    // Review PROVENANCE. `businesses.review_count`/`rating` are a COMBINATION of the listing's
    // imported public-listing aggregate (migration 171: `imported_review_count`/`imported_rating`)
    // plus our own approved rows. Presenting the aggregate as if it were ZaarHub's own reviews is
    // what made the page contradict itself: a listing with 199 imported reviews and none of ours
    // showed "199 reviews" in the header and "ZaarHub Reviews (0)" in the panel. Both halves are
    // exposed so the page can NAME the source (card W23: one row for the Google/public-listing
    // aggregate, one row for our own community reviews). `community_rating` is the average of the
    // approved rows, computed here because the `reviews` list below is capped at 10 — averaging a
    // truncated list would print a number that is not the real average. The sub-selects are safe
    // on the `business_listings` fallback path too (no matching row -> NULL -> 0/NULL).
    let (zaarhub_review_count, community_rating, imported_review_count, imported_rating): (
        i64,
        Option<f64>,
        i32,
        Option<f64>,
    ) = sqlx::query_as(
        r#"SELECT (SELECT COUNT(*) FROM reviews WHERE business_id = $1 AND status = 'approved'),
                  (SELECT AVG(rating)::double precision FROM reviews WHERE business_id = $1 AND status = 'approved'),
                  COALESCE((SELECT imported_review_count FROM businesses WHERE id = $1), 0),
                  (SELECT imported_rating FROM businesses WHERE id = $1)"#,
    )
    .bind(biz.id)
    .fetch_one(&s.db)
    .await?;

    // ZaarCash loyalty + subscription tier (t_42476493): the mobile app badges enrolled
    // businesses and shows the plan multiplier. Enrich by the business's OWN directory so a
    // legacy `business_listings` fallback (a different UUID space) still resolves correctly.
    let enrich_bid = biz.business_id.unwrap_or(biz.id);
    let business_dir: Uuid =
        sqlx::query_scalar("SELECT directory_id FROM businesses WHERE id = $1")
            .bind(enrich_bid)
            .fetch_optional(&s.db)
            .await?
            .unwrap_or(dir_id);
    let (loyalty_set, tier_map) = loyalty_tier_maps(&s.db, &[enrich_bid]).await?;
    let loyalty = loyalty_set.contains(&(business_dir, enrich_bid));
    let (tier_name, loyalty_multiplier) = tier_map
        .get(&enrich_bid)
        .map(|(n, m)| (Some(n.clone()), Some(*m)))
        .unwrap_or((None, None));

    // ONE FLAT shape. This is the contract every consumer reads (`bizData.name`, `b.name`), so
    // the business fields sit at the TOP LEVEL next to deals / reviews / hours — there is no
    // nested `business` object any more. `lat`/`lng` are aliases of latitude/longitude because
    // the database itself carries both column pairs and callers used one each.
    Ok(Json(json!({
        "id": biz.id,
        "name": biz.name,
        "slug": biz.slug,
        "description": biz.description,
        "phone": biz.phone,
        "website": biz.website,
        "address": biz.address,
        "city": biz.city,
        "state": biz.state,
        "zip": biz.zip,
        "latitude": biz.latitude,
        "longitude": biz.longitude,
        "lat": biz.latitude,
        "lng": biz.longitude,
        // Cached Walk Score / Bike Score. Integers only — no vendor verdict, link or branding.
        "walk_score": walk_score,
        "bike_score": bike_score,
        "rating": biz.rating,
        "review_count": biz.review_count,
        // Split so the page can label where the rating came from (see the query above).
        "zaarhub_review_count": zaarhub_review_count,
        "community_rating": community_rating,
        "imported_review_count": imported_review_count,
        "imported_rating": imported_rating,
        "category_name": category_name.clone(),
        "category": category_name,
        // Exposed so the visitor tracker can tag demand events with the business's
        // category (the demand dataset groups by category; without the id every row
        // fell into "Uncategorized").
        "category_id": biz.category_id,
        "is_claimed": is_claimed,
        "is_verified": biz.verified,
        "licensed": biz.licensed,
        "insured": biz.insured,
        "neighbourhood": biz.neighbourhood,
        // Ecosystem widgets: CoreSwift booking calendar switch (off = no widget, no empty box).
        "booking_widget_enabled": biz.booking_widget_enabled,
        // Ecosystem widgets increment 2: IncentiveSwift campaign widget (off/blank slug = none).
        "incentive_widget_enabled": biz.incentive_widget_enabled,
        "incentive_campaign_slug": biz.incentive_campaign_slug,
        // Booking checkout (work-queue "BOOKING CHECKOUT"): inline payment embed after the calendar.
        "booking_checkout_url": biz.booking_checkout_url,
        "booking_charge_timing": biz.booking_charge_timing,
        "source": if biz.is_listing { "listing" } else { "business" },
        "images": photos.clone(),
        "photos": photos,
        "image_url": image_url,
        "logo_url": biz.logo_url,
        "cover_url": biz.cover_url,
        "directory_name": dir_name,
        "directory_id": dir_id,
        "directory_slug": if dir_slug.is_empty() { slug.clone() } else { dir_slug },
        "loyalty": loyalty,
        "tier_name": tier_name,
        "loyalty_multiplier": loyalty_multiplier,
        "reviews": review_list,
        "deals": deal_list,
        "hours": hours,
        "response_time": response_time,
        "nearby": nearby,
    })))
}

// ── Standalone ZaarHub API routes ───────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct PaginationQuery {
    pub city: Option<String>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

/// GET /api/v1/zaarhub/deals — featured deals across zaarhub directories
pub async fn list_featured_deals(
    State(s): State<AppState>,
    Query(query): Query<PaginationQuery>,
) -> ApiResult<Json<Value>> {
    let page = query.page.unwrap_or(1).max(1);
    let limit = query.limit.unwrap_or(20).min(100);
    let offset = (page - 1) * limit;

    // Statement text is a compile-time literal; the optional city filter is appended as a bind,
    // so nothing is assembled at run time (class-14 paydown, kanban t_3d273da1).
    const DEALS_PREDICATE: &str = r#"FROM deals de
           JOIN businesses b ON b.id = de.business_id
           JOIN directories d ON d.id = de.directory_id
           LEFT JOIN directory_categories dc ON dc.id = b.category_id
           WHERE de.status = 'active'
             AND de.zaarhub_featured = true
             AND (de.start_date IS NULL OR de.start_date <= NOW())
             AND (de.end_date IS NULL OR de.end_date >= NOW())
             AND COALESCE((d.zaarhub_config->>'show_deals')::boolean, true) = true
             AND (d.zaarhub_config->>'network_visible')::boolean = true"#;
    const DEALS_COLUMNS: &str = r#"SELECT de.id, de.title, de.description, de.deal_price, de.original_price,
                  de.discount_percent, de.image_url, b.name as biz_name, b.slug as biz_slug,
                  d.slug as dir_slug, d.city as dir_city, de.end_date, de.zaarhub_featured,
                  dc.name as business_category, dc.slug as business_category_slug
           "#;

    let mut count_qb = sqlx::QueryBuilder::<sqlx::Postgres>::new("SELECT COUNT(*) ");
    count_qb.push(DEALS_PREDICATE);
    let mut data_qb = sqlx::QueryBuilder::<sqlx::Postgres>::new(DEALS_COLUMNS);
    data_qb.push(DEALS_PREDICATE);
    if let Some(ref city) = query.city {
        count_qb.push(" AND d.slug = ").push_bind(city.clone());
        data_qb.push(" AND d.slug = ").push_bind(city.clone());
    }

    // Count total
    let total: i64 = count_qb
        .build_query_scalar::<i64>()
        .fetch_one(&s.db)
        .await
        .unwrap_or(0);

    // Fetch page
    data_qb
        .push("\n           ORDER BY de.created_at DESC\n           LIMIT ")
        .push_bind(limit)
        .push(" OFFSET ")
        .push_bind(offset);

    let deals: Vec<(
        Uuid,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<i32>,
        Option<String>,
        String,
        String,
        String,
        Option<String>,
        Option<DateTime<Utc>>,
        Option<bool>,
        Option<String>,
        Option<String>,
    )> = data_qb.build_query_as().fetch_all(&s.db).await?;

    let deal_list: Vec<Value> = deals
        .into_iter()
        .map(
            |(
                id,
                title,
                desc,
                deal_price,
                orig_price,
                discount,
                img,
                biz_name,
                biz_slug,
                dir_slug,
                dir_city,
                end_date,
                featured,
                biz_cat,
                biz_cat_slug,
            )| {
                json!({
                    "id": id,
                    "title": title,
                    "description": desc,
                    "deal_price": deal_price,
                    "original_price": orig_price,
                    "discount_percent": discount,
                    "image_url": img,
                    "business_name": biz_name,
                    "business_slug": biz_slug,
                    "directory_slug": dir_slug,
                    "directory_city": dir_city,
                    "end_date": end_date,
                    "featured": featured,
                    "business_category": biz_cat,
                    "business_category_slug": biz_cat_slug,
                })
            },
        )
        .collect();

    Ok(Json(json!({
        "deals": deal_list,
        "total": total,
        "page": page,
        "limit": limit,
    })))
}

/// GET /api/v1/zaarhub/events — featured events across zaarhub directories
pub async fn list_featured_events(
    State(s): State<AppState>,
    Query(query): Query<PaginationQuery>,
) -> ApiResult<Json<Value>> {
    let page = query.page.unwrap_or(1).max(1);
    let limit = query.limit.unwrap_or(20).min(100);
    let offset = (page - 1) * limit;

    // Statement text is a compile-time literal; the optional city filter is appended as a bind,
    // so nothing is assembled at run time (class-14 paydown, kanban t_3d273da1).
    const EVENTS_PREDICATE: &str = r#"FROM community_events e
           LEFT JOIN businesses b ON b.id = e.business_id
           JOIN directories d ON d.id = e.directory_id
           WHERE e.status = 'active'
             AND e.zaarhub_featured = true
             AND (e.event_date >= NOW() - INTERVAL '1 day')
             AND COALESCE((d.zaarhub_config->>'show_events')::boolean, true) = true
             AND (d.zaarhub_config->>'network_visible')::boolean = true"#;
    const EVENTS_COLUMNS: &str = r#"SELECT e.id, e.title, e.description, e.event_date, e.location,
                  e.image_url, b.name as biz_name, b.slug as biz_slug,
                  d.slug as dir_slug, d.city as dir_city,
                  (SELECT COUNT(*) FROM event_rsvps r WHERE r.event_id = e.id) as rsvp_count
           "#;

    let mut count_qb = sqlx::QueryBuilder::<sqlx::Postgres>::new("SELECT COUNT(*) ");
    count_qb.push(EVENTS_PREDICATE);
    let mut data_qb = sqlx::QueryBuilder::<sqlx::Postgres>::new(EVENTS_COLUMNS);
    data_qb.push(EVENTS_PREDICATE);
    if let Some(ref city) = query.city {
        count_qb.push(" AND d.slug = ").push_bind(city.clone());
        data_qb.push(" AND d.slug = ").push_bind(city.clone());
    }

    // Count total
    let total: i64 = count_qb
        .build_query_scalar::<i64>()
        .fetch_one(&s.db)
        .await
        .unwrap_or(0);

    // Fetch page
    data_qb
        .push("\n           ORDER BY e.event_date ASC\n           LIMIT ")
        .push_bind(limit)
        .push(" OFFSET ")
        .push_bind(offset);

    let events: Vec<(
        Uuid,
        String,
        Option<String>,
        Option<DateTime<Utc>>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        String,
        Option<String>,
        Option<i64>,
    )> = data_qb.build_query_as().fetch_all(&s.db).await?;

    let event_list: Vec<Value> = events
        .into_iter()
        .map(
            |(
                id,
                title,
                desc,
                event_date,
                location,
                img,
                biz_name,
                biz_slug,
                dir_slug,
                dir_city,
                rsvp_count,
            )| {
                json!({
                    "id": id,
                    "title": title,
                    "description": desc,
                    "event_date": event_date,
                    "location": location,
                    "image_url": img,
                    "business_name": biz_name,
                    "business_slug": biz_slug,
                    "directory_slug": dir_slug,
                    "directory_city": dir_city,
                    "rsvp_count": rsvp_count,
                })
            },
        )
        .collect();

    Ok(Json(json!({
        "events": event_list,
        "total": total,
        "page": page,
        "limit": limit,
    })))
}

#[derive(Debug, Deserialize)]
pub struct ToggleFeaturedRequest {
    /// "deal" or "event"
    #[serde(rename = "type")]
    pub item_type: String,
    pub featured: bool,
}

/// POST /api/v1/spotlight/:id/feature — toggle zaarhub_featured on a deal or event
pub async fn toggle_spotlight_featured(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<ToggleFeaturedRequest>,
) -> ApiResult<Json<Value>> {
    match body.item_type.as_str() {
        "deal" => {
            let existing = sqlx::query_as::<_, (Uuid, String, Option<bool>)>(
                "SELECT id, title, zaarhub_featured FROM deals WHERE id = $1",
            )
            .bind(id)
            .fetch_optional(&s.db)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Deal '{}' not found", id)))?;

            sqlx::query("UPDATE deals SET zaarhub_featured = $1, updated_at = NOW() WHERE id = $2")
                .bind(body.featured)
                .bind(existing.0)
                .execute(&s.db)
                .await?;

            Ok(Json(json!({
                "id": existing.0,
                "title": existing.1,
                "type": "deal",
                "featured": body.featured,
            })))
        }
        "event" => {
            let existing = sqlx::query_as::<_, (Uuid, String, Option<bool>)>(
                "SELECT id, title, zaarhub_featured FROM community_events WHERE id = $1",
            )
            .bind(id)
            .fetch_optional(&s.db)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Event '{}' not found", id)))?;

            sqlx::query(
                "UPDATE community_events SET zaarhub_featured = $1, updated_at = NOW() WHERE id = $2"
            )
            .bind(body.featured)
            .bind(existing.0)
            .execute(&s.db)
            .await?;

            Ok(Json(json!({
                "id": existing.0,
                "title": existing.1,
                "type": "event",
                "featured": body.featured,
            })))
        }
        other => Err(AppError::BadRequest(format!(
            "Invalid type '{}'. Must be 'deal' or 'event'",
            other
        ))),
    }
}

// ── Public city blog listing ────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CityBlogQuery {
    /// Page size; defaulted and clamped server-side so the feed cannot be over-pulled.
    pub limit: Option<i64>,
}

/// GET /api/v1/zaarhub/cities/:slug/blog-posts — PUBLIC blog listing for a city.
///
/// Backs the city blog list view. Resolves the city by slug exactly like the other
/// public zaarhub city routes and 404s for an unknown slug rather than answering an
/// empty 200. Returns ONLY published posts — both the `published` flag and the
/// `status` enum must say published, and a future `scheduled_at` is excluded so a
/// not-yet-live post can never leak early. Drafts, pending-review and archived rows
/// are never selected.
pub async fn list_city_blog_posts(
    State(s): State<AppState>,
    Path(slug): Path<String>,
    Query(query): Query<CityBlogQuery>,
) -> ApiResult<Json<Value>> {
    let dir = sqlx::query_as::<_, (Uuid, String, String)>(
        "SELECT id, name, slug FROM directories WHERE slug = $1",
    )
    .bind(&slug)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("City '{}' not found", slug)))?;

    let (dir_id, dir_name, dir_slug) = dir;
    let limit = query.limit.unwrap_or(20).clamp(1, 50);

    let rows = sqlx::query_as::<
        _,
        (
            Uuid,
            Option<String>,
            String,
            Option<String>,
            Option<DateTime<Utc>>,
            Option<DateTime<Utc>>,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
        ),
    >(
        // Sponsored/SEO articles (`business_articles`) are published city content too —
        // the RSS feed and sitemap already carry them, so the city blog view/feed must
        // list them as well or a visitor can never browse to one.
        r#"SELECT id, slug, title, excerpt, scheduled_at, created_at,
                  featured_image_url, author_name, blog_category, source_type
           FROM (
             SELECT bp.id, bp.slug, bp.title, bp.excerpt, bp.scheduled_at, bp.created_at,
                    bp.featured_image_url, bp.author_name, bp.blog_category,
                    'blog'::text AS source_type
             FROM blog_posts bp
             WHERE bp.directory_id = $1
               AND bp.published = true
               AND bp.status = 'published'
               AND (bp.scheduled_at IS NULL OR bp.scheduled_at <= NOW())
             UNION ALL
             SELECT ba.id, ba.slug, ba.title, ba.meta_description, NULL::timestamptz,
                    ba.created_at, NULL::text,
                    (SELECT b.name FROM businesses b WHERE b.id = ba.business_id),
                    ba.keyword, 'article'::text
             FROM business_articles ba
             WHERE ba.directory_id = $1 AND ba.status = 'published'
           ) u
           ORDER BY COALESCE(scheduled_at, created_at) DESC
           LIMIT $2"#,
    )
    .bind(dir_id)
    .bind(limit)
    .fetch_all(&s.db)
    .await?;

    let posts: Vec<Value> = rows
        .into_iter()
        .map(
            |(
                id,
                post_slug,
                title,
                excerpt,
                scheduled_at,
                created_at,
                image,
                author,
                category,
                source_type,
            )| {
                let date = scheduled_at.or(created_at);
                let post_slug = post_slug.unwrap_or_default();
                let url = if source_type == "article" {
                    format!("/{}/articles/{}", dir_slug, post_slug)
                } else {
                    format!("/api/v1/d/{}/blog/{}", dir_slug, post_slug)
                };
                json!({
                    "id": id,
                    "slug": post_slug,
                    "title": title,
                    "excerpt": excerpt,
                    "date": date,
                    "url": url,
                    "featured_image_url": image,
                    "author_name": author,
                    "category": category,
                    "type": source_type,
                })
            },
        )
        .collect();

    let count = posts.len();
    Ok(Json(json!({
        "city": { "slug": dir_slug, "name": dir_name },
        "count": count,
        "posts": posts,
    })))
}

#[cfg(test)]
mod card_image_tests {
    //! The card thumbnail rule (kanban t_d08ceaa8): an owner upload must reach the card, a
    //! Google Places photo resource name must never reach an `<img src>`, and a listing with no
    //! picture at all must keep its letter avatar (no invented image).
    use super::*;

    fn bid() -> Uuid {
        Uuid::parse_str("11111111-2222-3333-4444-555555555555").unwrap()
    }

    #[test]
    fn owner_upload_becomes_the_card_image() {
        let images = json!([
            "/uploads/businesses/x/photo_1.png",
            "https://cdn.example/p.png"
        ]);
        let mut budget = CARD_PHOTO_PROXY_BUDGET;
        // The /uploads path only renders when the file really exists on disk, so this db row
        // resolves to the second (absolute) reference; what matters is that `images` is read at
        // all — the old card read logo/cover only and answered None here.
        assert_eq!(
            card_image(bid(), &images, None, None, &mut budget).as_deref(),
            Some("https://cdn.example/p.png")
        );
        assert_eq!(
            budget, CARD_PHOTO_PROXY_BUDGET,
            "a free photo costs no budget"
        );
    }

    #[test]
    fn missing_upload_file_is_not_offered() {
        let images = json!(["/uploads/businesses/definitely-not-here/photo_1.png"]);
        let mut budget = CARD_PHOTO_PROXY_BUDGET;
        assert_eq!(card_image(bid(), &images, None, None, &mut budget), None);
    }

    #[test]
    fn logo_and_cover_keep_their_precedence() {
        let images = json!(["https://cdn.example/owner-upload.png"]);
        let mut budget = CARD_PHOTO_PROXY_BUDGET;
        assert_eq!(
            card_image(
                bid(),
                &images,
                Some("https://cdn.example/logo.png"),
                Some("https://cdn.example/cover.png"),
                &mut budget
            )
            .as_deref(),
            Some("https://cdn.example/logo.png")
        );
        let mut budget = CARD_PHOTO_PROXY_BUDGET;
        assert_eq!(
            card_image(
                bid(),
                &images,
                None,
                Some("https://cdn.example/cover.png"),
                &mut budget
            )
            .as_deref(),
            Some("https://cdn.example/cover.png")
        );
    }

    #[test]
    fn places_resource_name_goes_through_the_proxy_and_spends_the_budget() {
        let images = json!(["places/ChIJabc/photos/AWCxyz"]);
        let mut budget = CARD_PHOTO_PROXY_BUDGET;
        let pic = card_image(bid(), &images, None, None, &mut budget);
        assert_eq!(pic, Some(format!("/api/v1/place-photo/{}/0", bid())));
        assert_eq!(budget, CARD_PHOTO_PROXY_BUDGET - 1);

        // Exhausted budget: the card falls back to the letter avatar instead of billing Google.
        let mut spent = 0usize;
        assert_eq!(card_image(bid(), &images, None, None, &mut spent), None);
    }

    #[test]
    fn the_owners_own_upload_wins_over_an_imported_photo() {
        // A claimed listing is enriched from Google Places at claim time and that photo sits
        // FIRST in `images`, so "images[0]" would hand the card the import instead of the
        // owner's picture. The owner's own file must win — even over a logo.
        let rel = format!(
            "businesses/probe-card-image-{}/photo.png",
            std::process::id()
        );
        let path = std::path::Path::new(UPLOADS_ROOT).join(&rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"png-bytes").unwrap();
        let owned = format!("/uploads/{rel}");
        let images = json!([
            "https://maps.googleapis.com/maps/api/place/photo?x=1",
            owned
        ]);
        let mut budget = CARD_PHOTO_PROXY_BUDGET;
        assert_eq!(
            card_image(
                bid(),
                &images,
                Some("https://cdn.example/logo.png"),
                None,
                &mut budget
            )
            .as_deref(),
            Some(owned.as_str())
        );
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(path.parent().unwrap());
    }

    #[test]
    fn object_entries_and_nothing_at_all() {
        let mut budget = CARD_PHOTO_PROXY_BUDGET;
        assert_eq!(
            card_image(
                bid(),
                &json!([{ "url": "https://cdn.example/a.png" }]),
                None,
                None,
                &mut budget
            )
            .as_deref(),
            Some("https://cdn.example/a.png")
        );
        let mut budget = CARD_PHOTO_PROXY_BUDGET;
        assert_eq!(
            card_image(bid(), &Value::Null, None, None, &mut budget),
            None
        );
        assert_eq!(card_image(bid(), &json!([]), None, None, &mut budget), None);
        // A reference type nothing understands is dropped, never rendered.
        assert_eq!(
            card_image(bid(), &json!(["garbage"]), None, None, &mut budget),
            None
        );
    }

    #[test]
    fn card_place_photo_index_matches_what_card_image_proxies() {
        let id = bid();
        let images = json!([
            "https://cdn.example/own.jpg",
            "places/ChIJa/photos/AWCfirst"
        ]);
        // The URL ahead of it is free, so the card does not use the proxy at all.
        let mut budget = usize::MAX;
        assert_eq!(
            card_image(id, &images, None, None, &mut budget),
            Some("https://cdn.example/own.jpg".to_string())
        );
        assert_eq!(card_place_photo_index(&images), Some(1));

        // No free reference: the card proxies the place photo and the index is the SAME one.
        let images = json!([
            "places/ChIJa/photos/AWCfirst",
            "places/ChIJa/photos/AWCsecond"
        ]);
        let mut budget = usize::MAX;
        assert_eq!(
            card_image(id, &images, None, None, &mut budget),
            Some(format!("/api/v1/place-photo/{id}/0"))
        );
        assert_eq!(card_place_photo_index(&images), Some(0));
        // A legacy `photo_reference` OBJECT is read the same way `card_image` reads it.
        assert_eq!(
            card_place_photo_index(&json!([{"photo_reference": "places/x/photos/y"}])),
            Some(0)
        );
        // Past the proxy ceiling there is nothing for the warm-up to fetch.
        let far = json!([
            "places/x/photos/a",
            "places/x/photos/b",
            "places/x/photos/c",
            "places/x/photos/d"
        ]);
        assert_eq!(card_place_photo_index(&far), Some(0));
        assert_eq!(card_place_photo_index(&json!([])), None);
    }
}
