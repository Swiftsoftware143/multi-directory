//! Public RSS 2.0 feeds for the ten ZaarHub publications (kanban t_f199b266).
//!
//! WHY THIS EXISTS
//!   Postly Auto Post needs a public RSS/Atom URL per publication so each issue of a
//!   newsletter can be posted to that newsletter's Facebook Page. Letterman publishes
//!   no outbound feed (`/rss`, `/feed`, `/atom.xml` all 404 on every publication domain;
//!   its API `rss-feed` domain is inbound-only), so the feed has to be ours.
//!
//! WHAT IT SERVES
//!   `GET https://zaarhub.com/feeds/<slug>.xml` — RSS 2.0, newest 25 articles first,
//!   built from the publication's own public sitemap `https://<slug>.com/articles.xml`
//!   plus each article page's og:title / og:description / og:image. No Letterman
//!   credential is needed and nothing private is read.
//!
//! FAILURE MODEL
//!   The 15-minute refresh runs in the BACKGROUND: a request is answered from the cache
//!   immediately and a stale cache only schedules a rebuild. When Letterman is down the
//!   previously rendered feed keeps being served (`source_ok = false`), never a 5xx —
//!   Postly's polling must never see the publication as "feed gone". Only a slug that
//!   has never been built successfully answers 503, with a sentence.
//!
//! COST MODEL
//!   Article metadata is cached per URL for 7 days (`rss_article_meta`), so a routine
//!   refresh fetches the small sitemap and only the articles published since the last
//!   rebuild — not 25 pages × 400 KB every 15 minutes.

use crate::AppState;
use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;
use tracing::warn;

/// How long a rendered feed is served before a background rebuild is scheduled.
/// Postly polls at most every 15 minutes; matching that cadence means no request
/// ever waits on Letterman after the first build.
const REFRESH_INTERVAL_SECS: i64 = 15 * 60;

/// Items in each feed (spec: 25 newest, newest first).
const MAX_ITEMS: usize = 25;

/// Cached article metadata is re-fetched after this many days. Titles/descriptions of a
/// published article do not change; this bound only exists so a corrected headline
/// eventually reaches the feed.
const META_TTL_DAYS: i64 = 7;

/// Concurrent article-page fetches per rebuild. Small on purpose: this origin is shared
/// with the directory, and the sitemap already tells us how few pages are new.
const FETCH_CONCURRENCY: usize = 6;

/// Per-request ceiling for the sitemap and for each article page.
const SITEMAP_TIMEOUT: Duration = Duration::from_secs(12);
const ARTICLE_TIMEOUT: Duration = Duration::from_secs(10);

const SELF_BASE: &str = "https://zaarhub.com/feeds";

/// One publication: the feed slug, the domain that hosts it, and the display name.
pub struct Publication {
    pub slug: &'static str,
    pub site: &'static str,
    pub name: &'static str,
}

/// The ten publications, exactly as mapped on card t_b0bcc41a.
pub const PUBLICATIONS: &[Publication] = &[
    Publication {
        slug: "baybreezebulletin",
        site: "baybreezebulletin.com",
        name: "Bay Breeze Bulletin",
    },
    Publication {
        slug: "bocaluxeledger",
        site: "bocaluxeledger.com",
        name: "Boca Luxe Ledger",
    },
    Publication {
        slug: "palmbaypulse",
        site: "palmbaypulse.com",
        name: "Palm Bay Pulse",
    },
    Publication {
        slug: "palmcoastinsider",
        site: "palmcoastinsider.com",
        name: "Palm Coast Insider",
    },
    Publication {
        slug: "lakenonaunpacked",
        site: "lakenonaunpacked.com",
        name: "Lake Nona Unpacked",
    },
    Publication {
        slug: "rootedinwintergarden",
        site: "rootedinwintergarden.com",
        name: "Rooted in Winter Garden",
    },
    Publication {
        slug: "rootedinapopka",
        site: "rootedinapopka.com",
        name: "Rooted in Apopka",
    },
    Publication {
        slug: "pompanosheartbeat",
        site: "pompanosheartbeat.com",
        name: "Pompano's Heartbeat",
    },
    Publication {
        slug: "stcloudpulse",
        site: "stcloudpulse.com",
        name: "St. Cloud Pulse",
    },
    Publication {
        slug: "broadwalkbeat",
        site: "broadwalkbeat.com",
        name: "Broadwalk Beat",
    },
];

fn find_publication(slug: &str) -> Option<&'static Publication> {
    PUBLICATIONS.iter().find(|p| p.slug == slug)
}

/// Slugs with a rebuild in flight in THIS process. A poll storm on a stale feed must
/// schedule one rebuild, not one per request.
fn refresh_slots() -> &'static Mutex<std::collections::HashSet<&'static str>> {
    static SLOTS: std::sync::OnceLock<Mutex<std::collections::HashSet<&'static str>>> =
        std::sync::OnceLock::new();
    SLOTS.get_or_init(|| Mutex::new(std::collections::HashSet::new()))
}

/// `GET /feeds/<slug>.xml` — public, no credential.
pub async fn serve_feed(State(s): State<AppState>, Path(file): Path<String>) -> Response {
    let Some(slug) = file.strip_suffix(".xml") else {
        return not_found();
    };
    let Some(publication) = find_publication(slug) else {
        return not_found();
    };

    match load_cache(&s.db, publication.slug).await {
        Ok(Some((xml, refreshed_at))) => {
            let age = Utc::now().signed_duration_since(refreshed_at).num_seconds();
            if age >= REFRESH_INTERVAL_SECS {
                spawn_refresh(s.service_db.clone(), publication);
            }
            feed_response(xml, refreshed_at)
        }
        Ok(None) => {
            // First ever request for this feed: build it now rather than answer 503,
            // so a cold deploy needs no separate warm-up step.
            match refresh(&s.db, publication).await {
                Ok(()) => match load_cache(&s.db, publication.slug).await {
                    Ok(Some((xml, refreshed_at))) => feed_response(xml, refreshed_at),
                    _ => unavailable(publication),
                },
                Err(e) => {
                    warn!(slug = publication.slug, error = %e, "RSS feed build failed and no cached copy exists");
                    unavailable(publication)
                }
            }
        }
        Err(e) => {
            warn!(slug = publication.slug, error = %e, "RSS feed cache read failed");
            internal_error()
        }
    }
}

/// Schedule a rebuild without holding the request open. No-op when one is already running.
fn spawn_refresh(db: PgPool, publication: &'static Publication) {
    {
        let mut slots = match refresh_slots().lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if !slots.insert(publication.slug) {
            return;
        }
    }
    tokio::spawn(async move {
        let result = refresh(&db, publication).await;
        if let Err(e) = result {
            warn!(slug = publication.slug, error = %e, "background RSS feed refresh failed; serving last good copy");
        }
        let mut slots = match refresh_slots().lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        slots.remove(publication.slug);
    });
}

/// Start the periodic rebuild (kanban zaarhub-feeds-watch, 2026-12-07): every
/// REFRESH_INTERVAL_SECS, rebuild EVERY publication in the background, whether or not anyone polls
/// it. The per-request path above only schedules a rebuild when a poll arrives on a stale cache, so
/// a feed nobody polls freezes forever while still answering 200 — measured: 9 of 10 publications
/// untouched for 13.5 hours because nothing polled them. One pass runs immediately on boot, so a
/// deploy also warms every feed.
pub fn start_feed_refresh_cron(db: PgPool) {
    tokio::spawn(async move {
        let period = std::time::Duration::from_secs(REFRESH_INTERVAL_SECS as u64);
        loop {
            for publication in PUBLICATIONS.iter() {
                spawn_refresh(db.clone(), publication);
            }
            tokio::time::sleep(period).await;
        }
    });
}

async fn load_cache(
    db: &PgPool,
    slug: &str,
) -> Result<Option<(String, DateTime<Utc>)>, sqlx::Error> {
    sqlx::query_as::<_, (String, DateTime<Utc>)>(
        "SELECT xml, refreshed_at FROM rss_feed_cache WHERE slug = $1",
    )
    .bind(slug)
    .fetch_optional(db)
    .await
}

/// Rebuild one publication's feed and store it. On failure the previous copy stays and
/// is marked stale (`source_ok = false`) so the next poll retries after the interval.
async fn refresh(db: &PgPool, publication: &'static Publication) -> Result<(), String> {
    match build_feed(db, publication).await {
        Ok((xml, items, newest)) => {
            sqlx::query(
                r#"
                INSERT INTO rss_feed_cache
                    (slug, xml, item_count, newest_pub_date, refreshed_at, last_good_at, source_ok)
                VALUES ($1, $2, $3, $4, now(), now(), true)
                ON CONFLICT (slug) DO UPDATE SET
                    xml = EXCLUDED.xml,
                    item_count = EXCLUDED.item_count,
                    newest_pub_date = EXCLUDED.newest_pub_date,
                    refreshed_at = now(),
                    last_good_at = now(),
                    source_ok = true
                "#,
            )
            .bind(publication.slug)
            .bind(&xml)
            .bind(items as i32)
            .bind(newest)
            .execute(db)
            .await
            .map_err(|e| format!("cache write failed: {e}"))?;
            Ok(())
        }
        Err(e) => {
            let _ = sqlx::query(
                "UPDATE rss_feed_cache SET refreshed_at = now(), source_ok = false WHERE slug = $1",
            )
            .bind(publication.slug)
            .execute(db)
            .await;
            Err(e)
        }
    }
}

/// One article taken from the publication sitemap.
struct SitemapEntry {
    url: String,
    lastmod: DateTime<Utc>,
}

/// Article metadata used to render one item.
struct ArticleMeta {
    title: String,
    description: String,
    image_url: Option<String>,
}

async fn build_feed(
    db: &PgPool,
    publication: &'static Publication,
) -> Result<(String, usize, Option<DateTime<Utc>>), String> {
    let client = reqwest::Client::builder()
        .timeout(ARTICLE_TIMEOUT)
        .user_agent("ZaarHubFeed/1.0 (+https://zaarhub.com/feeds)")
        .build()
        .map_err(|e| format!("http client: {e}"))?;

    let sitemap_url = format!("https://{}/articles.xml", publication.site);
    let sitemap = client
        .get(&sitemap_url)
        .timeout(SITEMAP_TIMEOUT)
        .send()
        .await
        .map_err(|e| format!("sitemap fetch {sitemap_url}: {e}"))?
        .error_for_status()
        .map_err(|e| format!("sitemap status {sitemap_url}: {e}"))?
        .text()
        .await
        .map_err(|e| format!("sitemap body {sitemap_url}: {e}"))?;

    let mut entries = parse_sitemap(&sitemap);
    if entries.is_empty() {
        return Err(format!("sitemap {sitemap_url} listed no articles"));
    }
    entries.sort_by_key(|e| std::cmp::Reverse(e.lastmod));
    entries.truncate(MAX_ITEMS);

    let urls: Vec<String> = entries.iter().map(|e| e.url.clone()).collect();
    let mut cached = cached_meta(db, &urls).await?;

    // Fetch only the articles we do not already know. Page fetches are bounded and
    // concurrent so a 10-item rebuild costs seconds, not minutes.
    let missing: Vec<String> = urls
        .iter()
        .filter(|u| !cached.contains_key(*u))
        .cloned()
        .collect();

    let fetched = fetch_meta(&client, missing).await;
    let mut rows: Vec<(String, ArticleMeta)> = Vec::new();
    for (url, meta) in fetched {
        store_meta(db, &url, &meta).await?;
        rows.push((url, meta));
    }
    for (url, meta) in rows {
        cached.insert(url, meta);
    }

    let now_rfc2822 = Utc::now().format("%a, %d %b %Y %H:%M:%S %z").to_string();
    let self_url = format!("{SELF_BASE}/{}.xml", publication.slug);
    let site = format!("https://{}/", publication.site);

    let mut xml = String::with_capacity(16 * 1024);
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<rss version=\"2.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\" xmlns:media=\"http://search.yahoo.com/mrss/\">\n");
    xml.push_str("<channel>\n");
    xml.push_str(&format!("  <title>{}</title>\n", esc_xml(publication.name)));
    xml.push_str(&format!("  <link>{}</link>\n", esc_xml(&site)));
    xml.push_str(&format!(
        "  <description>{}</description>\n",
        esc_xml(&format!("Latest articles from {}", publication.name))
    ));
    xml.push_str("  <language>en-us</language>\n");
    xml.push_str(&format!(
        "  <lastBuildDate>{}</lastBuildDate>\n",
        now_rfc2822
    ));
    xml.push_str("  <ttl>15</ttl>\n");
    xml.push_str(&format!(
        "  <atom:link href=\"{}\" rel=\"self\" type=\"application/rss+xml\"/>\n",
        esc_xml(&self_url)
    ));

    let mut newest: Option<DateTime<Utc>> = None;
    let mut items = 0usize;
    for entry in &entries {
        let meta = match cached.get(&entry.url) {
            Some(m) => m,
            None => continue, // page fetch failed and nothing cached: skip rather than render an empty item
        };
        if newest.is_none() {
            newest = Some(entry.lastmod);
        }
        let pub_date = entry.lastmod.format("%a, %d %b %Y %H:%M:%S %z").to_string();
        xml.push_str("  <item>\n");
        xml.push_str(&format!("    <title>{}</title>\n", esc_xml(&meta.title)));
        xml.push_str(&format!("    <link>{}</link>\n", esc_xml(&entry.url)));
        xml.push_str(&format!(
            "    <guid isPermaLink=\"true\">{}</guid>\n",
            esc_xml(&entry.url)
        ));
        xml.push_str(&format!("    <pubDate>{}</pubDate>\n", pub_date));
        if !meta.description.is_empty() {
            xml.push_str(&format!(
                "    <description>{}</description>\n",
                esc_xml(&meta.description)
            ));
        }
        if let Some(image) = &meta.image_url {
            xml.push_str(&format!(
                "    <enclosure url=\"{}\" type=\"image/jpeg\" length=\"0\"/>\n",
                esc_xml(image)
            ));
            xml.push_str(&format!(
                "    <media:content url=\"{}\" medium=\"image\"/>\n",
                esc_xml(image)
            ));
        }
        xml.push_str("  </item>\n");
        items += 1;
    }
    xml.push_str("</channel>\n");
    xml.push_str("</rss>\n");

    if items == 0 {
        return Err(format!(
            "no article metadata could be read for {}",
            publication.slug
        ));
    }
    Ok((xml, items, newest))
}

/// The sitemap is a flat `<url><loc>…</loc><lastmod>…</lastmod></url>` list. A missing
/// `lastmod` is tolerated by using the previous entry's date, never by dropping the
/// article (an undated article is still an article).
fn parse_sitemap(xml: &str) -> Vec<SitemapEntry> {
    let mut out = Vec::new();
    let mut cursor = 0usize;
    let mut previous: Option<DateTime<Utc>> = None;
    while let Some(pos) = xml[cursor..].find("<url>") {
        let start = cursor + pos + "<url>".len();
        let end = match xml[start..].find("</url>") {
            Some(e) => start + e,
            None => break,
        };
        let block = &xml[start..end];
        if let Some(loc) = text_of(block, "loc") {
            let lastmod = parse_lastmod(block)
                .or_else(|| lastmod_timestamp(block))
                .or(previous);
            if let Some(lastmod) = lastmod {
                previous = Some(lastmod);
                out.push(SitemapEntry {
                    url: decode_entities(loc.trim()),
                    lastmod,
                });
            }
        }
        cursor = end + "</url>".len();
    }
    out
}

/// Parse `<lastmod>`, which the publication sitemaps switched from RFC3339 to bare
/// `YYYY-MM-DD` on 2026-12-13. A bare date resolves to UTC midnight of that day so the
/// entry keeps its date instead of failing `parse_from_rfc3339` and emptying the feed.
fn parse_lastmod(block: &str) -> Option<DateTime<Utc>> {
    let raw = text_of(block, "lastmod")?;
    let raw = raw.trim();
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
        .or_else(|| {
            NaiveDate::parse_from_str(raw, "%Y-%m-%d")
                .ok()
                .and_then(|d| d.and_hms_opt(0, 0, 0))
                .map(|ndt| ndt.and_utc())
        })
}

/// Fall back to `<lastmodtimestamp>` (epoch milliseconds) when `<lastmod>` is missing or
/// unparseable, so an entry is never dropped for lack of a parseable date.
fn lastmod_timestamp(block: &str) -> Option<DateTime<Utc>> {
    let raw = text_of(block, "lastmodtimestamp")?;
    let ms: i64 = raw.trim().parse().ok()?;
    DateTime::from_timestamp_millis(ms)
}

fn text_of(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = block.find(&open)? + open.len();
    let end = block[start..].find(&close)? + start;
    Some(block[start..end].to_string())
}

async fn cached_meta(db: &PgPool, urls: &[String]) -> Result<HashMap<String, ArticleMeta>, String> {
    if urls.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, (String, String, String, Option<String>)>(
        r#"
        SELECT url, title, description, image_url
        FROM rss_article_meta
        WHERE url = ANY($1)
          AND fetched_at > now() - make_interval(days => $2)
        "#,
    )
    .bind(urls)
    .bind(META_TTL_DAYS as i32)
    .fetch_all(db)
    .await
    .map_err(|e| format!("article meta cache read: {e}"))?;

    Ok(rows
        .into_iter()
        .map(|(url, title, description, image_url)| {
            (
                url,
                ArticleMeta {
                    title,
                    description,
                    image_url,
                },
            )
        })
        .collect())
}

async fn store_meta(db: &PgPool, url: &str, meta: &ArticleMeta) -> Result<(), String> {
    sqlx::query(
        r#"
        INSERT INTO rss_article_meta (url, title, description, image_url, fetched_at)
        VALUES ($1, $2, $3, $4, now())
        ON CONFLICT (url) DO UPDATE SET
            title = EXCLUDED.title,
            description = EXCLUDED.description,
            image_url = EXCLUDED.image_url,
            fetched_at = now()
        "#,
    )
    .bind(url)
    .bind(&meta.title)
    .bind(&meta.description)
    .bind(&meta.image_url)
    .execute(db)
    .await
    .map_err(|e| format!("article meta write: {e}"))?;
    Ok(())
}

/// Fetch `urls` with a fixed concurrency ceiling and keep whatever comes back. A page
/// whose og: tags cannot be read still yields an item (title derived from its URL), so
/// one broken page never shrinks the feed below the acceptance floor.
async fn fetch_meta(client: &reqwest::Client, urls: Vec<String>) -> Vec<(String, ArticleMeta)> {
    let mut out = Vec::new();
    let mut iter = urls.into_iter();
    let mut tasks = tokio::task::JoinSet::new();

    loop {
        while tasks.len() < FETCH_CONCURRENCY {
            let Some(url) = iter.next() else { break };
            let client = client.clone();
            tasks.spawn(async move {
                let meta = fetch_one(&client, &url).await;
                (url, meta)
            });
        }
        if tasks.is_empty() {
            break;
        }
        match tasks.join_next().await {
            Some(Ok((url, Some(meta)))) => out.push((url, meta)),
            Some(Ok((url, None))) => {
                warn!(url = %url, "article page could not be read; using the url as its title");
                out.push((
                    url.clone(),
                    ArticleMeta {
                        title: title_from_url(&url),
                        description: String::new(),
                        image_url: None,
                    },
                ));
            }
            Some(Err(e)) => warn!(error = %e, "article fetch task failed"),
            None => break,
        }
    }
    out
}

async fn fetch_one(client: &reqwest::Client, url: &str) -> Option<ArticleMeta> {
    let body = client
        .get(url)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .await
        .ok()?;

    let title = meta_content(&body, "og:title")
        .or_else(|| html_title(&body))
        .unwrap_or_else(|| title_from_url(url));
    let description = meta_content(&body, "og:description").unwrap_or_default();
    let image_url = meta_content(&body, "og:image");
    Some(ArticleMeta {
        title,
        description,
        image_url,
    })
}

/// Read `<meta property="og:…" content="…">` (or the `name=` spelling). Attribute order
/// is not assumed and either quote style is accepted.
fn meta_content(html: &str, key: &str) -> Option<String> {
    let mut cursor = 0usize;
    while let Some(pos) = html[cursor..].find("<meta") {
        let start = cursor + pos;
        let end = start + html[start..].find('>')?;
        let tag = &html[start..end];
        let keyed = [
            format!("property=\"{key}\""),
            format!("property='{key}'"),
            format!("name=\"{key}\""),
            format!("name='{key}'"),
        ]
        .iter()
        .any(|needle| tag.contains(needle.as_str()));
        if keyed {
            if let Some(content) = attr_value(tag, "content") {
                let decoded = decode_entities(&content).trim().to_string();
                if !decoded.is_empty() {
                    return Some(decoded);
                }
            }
        }
        cursor = end + 1;
    }
    None
}

fn attr_value(tag: &str, name: &str) -> Option<String> {
    for quote in ['"', '\''] {
        let needle = format!("{name}={quote}");
        if let Some(pos) = tag.find(&needle) {
            let start = pos + needle.len();
            if let Some(end) = tag[start..].find(quote) {
                return Some(tag[start..start + end].to_string());
            }
        }
    }
    None
}

fn html_title(html: &str) -> Option<String> {
    let start = html.find("<title>")? + "<title>".len();
    let end = html[start..].find("</title>")? + start;
    let title = decode_entities(html[start..end].trim());
    if title.is_empty() {
        None
    } else {
        Some(title)
    }
}

fn title_from_url(url: &str) -> String {
    let slug = url.trim_end_matches('/').rsplit('/').next().unwrap_or(url);
    let words: Vec<String> = slug
        .split('-')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect();
    if words.is_empty() {
        url.to_string()
    } else {
        words.join(" ")
    }
}

/// HTML entities arrive already decoded-in-HTML; XML only knows the five predefined
/// names, so decode to plain text and let `esc_xml` re-escape on the way out.
fn decode_entities(s: &str) -> String {
    let mut out = s
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&#8217;", "\u{2019}")
        .replace("&#8216;", "\u{2018}")
        .replace("&#8211;", "\u{2013}")
        .replace("&#8212;", "\u{2014}")
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&");
    // A stray newline/tab inside an attribute is whitespace, not content.
    out = out.replace(['\n', '\r', '\t'], " ");
    out
}

fn esc_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn feed_response(xml: String, refreshed_at: DateTime<Utc>) -> Response {
    let last_modified = refreshed_at.format("%a, %d %b %Y %H:%M:%S GMT").to_string();
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                "application/rss+xml; charset=utf-8".to_string(),
            ),
            (header::CACHE_CONTROL, "public, max-age=900".to_string()),
            (header::LAST_MODIFIED, last_modified),
        ],
        xml,
    )
        .into_response()
}

fn not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        "Unknown feed. Available feeds: https://zaarhub.com/feeds/<slug>.xml\n",
    )
        .into_response()
}

fn unavailable(publication: &Publication) -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        format!(
            "The {} feed has not been built yet and {} is not answering. Retry shortly.\n",
            publication.name, publication.site
        ),
    )
        .into_response()
}

fn internal_error() -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        "Feed temporarily unavailable.\n",
    )
        .into_response()
}
