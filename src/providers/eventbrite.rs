//! Eventbrite provider implementation.
//!
//! Eventbrite retired the public `GET /v3/events/search/` endpoint in December 2019.
//! This provider uses the newer `POST /v3/destination/search/` endpoint instead, which
//! returns events scoped to "Who's On First" place IDs.

use async_trait::async_trait;
use serde::Deserialize;

use super::{EventProvider, ProviderConfig, RawEvent};

const EVENTBRITE_API_BASE: &str = "https://www.eventbriteapi.com/v3";

/// The Eventbrite provider — stateless, constructed once.
pub struct EventbriteProvider;

// ── destination/search response shapes ───────────────────────────────────────

#[derive(Debug, Deserialize)]
struct DestinationResponse {
    events: DestinationEvents,
}

#[derive(Debug, Deserialize)]
struct DestinationEvents {
    pagination: DestinationPagination,
    results: Vec<DestinationEvent>,
}

#[derive(Debug, Deserialize)]
struct DestinationPagination {
    #[allow(dead_code)]
    object_count: i32,
    continuation: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DestinationEvent {
    id: String,
    name: String,
    summary: Option<String>,
    full_description: Option<String>,
    start_date: Option<String>,
    start_time: Option<String>,
    end_date: Option<String>,
    end_time: Option<String>,
    timezone: Option<String>,
    url: Option<String>,
    #[allow(dead_code)]
    image_id: Option<String>,
    locations: Vec<DestinationLocation>,
    tags: Vec<DestinationTag>,
    #[allow(dead_code)]
    is_cancelled: Option<bool>,
    #[allow(dead_code)]
    is_online_event: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct DestinationLocation {
    #[serde(rename = "type")]
    loc_type: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct DestinationTag {
    display_name: String,
    prefix: String,
}

// ── Who's On First place mapping ─────────────────────────────────────────────
// destination/search scopes by WOF place IDs. A locality ID is the city; the state
// ID is a broad fallback when a city has no known locality ID.

fn city_wof_id(city: &str) -> Option<&'static str> {
    match city.to_lowercase().as_str() {
        "orlando" => Some("85933091"),
        "st. petersburg" => Some("85931833"),
        "boca raton" => Some("85932083"),
        "hollywood" => Some("85932381"),
        "apopka" => Some("85933133"),
        "palm bay" => Some("85932925"),
        "palm coast" => Some("85933013"),
        "pompano beach" => Some("85932289"),
        "st. cloud" => Some("85932591"),
        "winter garden" => Some("85933081"),
        // Lake Nona is a neighbourhood of Orlando (no WOF locality of its own) — use Orange County.
        "lake nona" => Some("102085847"),
        _ => None,
    }
}

fn state_wof_id(state: Option<&str>) -> Option<&'static str> {
    match state.map(|s| s.to_uppercase()).as_deref() {
        Some("FL") => Some("85688651"),
        _ => None,
    }
}

/// Map an IANA timezone name to a fixed UTC offset. DST is ignored (off by one hour
/// in summer) — acceptable for a directory events feed.
fn tz_offset(tz: Option<&str>) -> &'static str {
    match tz {
        Some("America/New_York") => "-05:00",
        Some("America/Chicago") => "-06:00",
        Some("America/Denver") => "-07:00",
        Some("America/Los_Angeles") => "-08:00",
        Some("America/Phoenix") => "-07:00",
        _ => "Z",
    }
}

/// Combine a YYYY-MM-DD date and HH:MM time into an RFC3339 timestamp.
fn combine_datetime(date: Option<&str>, time: Option<&str>, tz: Option<&str>) -> Option<String> {
    let date = date?;
    let time = match time {
        Some(t) if t.matches(':').count() >= 2 => t.to_string(),
        Some(t) => format!("{t}:00"),
        None => "00:00:00".to_string(),
    };
    Some(format!("{date}T{time}{}", tz_offset(tz)))
}

// ── Implementation ────────────────────────────────────────────────────────────

#[async_trait]
impl EventProvider for EventbriteProvider {
    async fn test_connection(&self, api_key: &str) -> Result<bool, String> {
        let client = reqwest::Client::new();
        let resp = client
            .get(format!("{}/users/me/", EVENTBRITE_API_BASE))
            .header("Authorization", format!("Bearer {api_key}"))
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {e}"))?;

        if resp.status().is_success() {
            Ok(true)
        } else {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            Err(format!("Eventbrite API returned {status}: {body}"))
        }
    }

    async fn fetch_events(&self, config: &ProviderConfig) -> Result<Vec<RawEvent>, String> {
        let place = city_wof_id(&config.city)
            .or_else(|| state_wof_id(config.state.as_deref()))
            .ok_or_else(|| {
                format!(
                    "No Who's On First place ID for {} {}",
                    config.city,
                    config.state.as_deref().unwrap_or("")
                )
            })?;

        let client = reqwest::Client::new();
        let mut all_raw: Vec<RawEvent> = Vec::new();
        let mut continuation: Option<String> = None;

        // A city can have thousands of future events; a few pages is plenty for a directory.
        for _page in 0..3 {
            let body = serde_json::json!({
                "event_search": {
                    "dates": "current_future",
                    "dedup": true,
                    "places": [place],
                    "page_size": 50,
                    "continuation": continuation,
                }
            });

            let resp = client
                .post(format!("{}/destination/search/", EVENTBRITE_API_BASE))
                .header("Authorization", format!("Bearer {}", config.api_key))
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("HTTP request failed: {e}"))?;

            let status = resp.status();
            if !status.is_success() {
                let b = resp.text().await.unwrap_or_default();
                return Err(format!("Eventbrite API returned {status}: {b}"));
            }

            let parsed: DestinationResponse = resp
                .json()
                .await
                .map_err(|e| format!("Failed to parse Eventbrite response: {e}"))?;

            let results = parsed.events.results;
            all_raw.extend(map_events(results));

            continuation = parsed.events.pagination.continuation;
            if continuation.is_none() {
                break;
            }
        }

        Ok(all_raw)
    }
}

/// Map a batch of Eventbrite destination events into our normalized RawEvent format.
fn map_events(events: Vec<DestinationEvent>) -> Vec<RawEvent> {
    events.into_iter().map(map_one).collect()
}

fn map_one(e: DestinationEvent) -> RawEvent {
    let city = e
        .locations
        .iter()
        .find(|l| l.loc_type == "locality")
        .map(|l| l.name.clone())
        .or_else(|| {
            e.locations
                .iter()
                .find(|l| l.loc_type == "county")
                .map(|l| l.name.clone())
        });

    let state = e
        .locations
        .iter()
        .find(|l| l.loc_type == "region")
        .map(|l| l.name.clone());

    let category = e
        .tags
        .iter()
        .find(|t| t.prefix == "EventbriteCategory")
        .map(|t| t.display_name.clone())
        .or_else(|| e.tags.first().map(|t| t.display_name.clone()));

    let description = e
        .summary
        .filter(|s| !s.is_empty())
        .or(e.full_description.filter(|s| !s.is_empty()));

    RawEvent {
        source_id: e.id,
        title: e.name,
        description,
        start_time: combine_datetime(
            e.start_date.as_deref(),
            e.start_time.as_deref(),
            e.timezone.as_deref(),
        )
        .unwrap_or_else(|| "2099-01-01T00:00:00Z".to_string()),
        end_time: combine_datetime(
            e.end_date.as_deref(),
            e.end_time.as_deref(),
            e.timezone.as_deref(),
        ),
        venue_name: None,
        venue_address: None,
        venue_city: city,
        venue_state: state,
        url: e.url,
        image_url: None,
        is_free: false,
        price_text: None,
        category,
        organizer_name: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loc(loc_type: &str, name: &str) -> DestinationLocation {
        DestinationLocation {
            loc_type: loc_type.to_string(),
            name: name.to_string(),
        }
    }

    fn tag(prefix: &str, name: &str) -> DestinationTag {
        DestinationTag {
            display_name: name.to_string(),
            prefix: prefix.to_string(),
        }
    }

    /// combine_datetime builds a valid RFC3339 timestamp with a fixed offset.
    #[test]
    fn test_combine_datetime() {
        assert_eq!(
            combine_datetime(Some("2027-03-04"), Some("10:00"), Some("America/New_York")),
            Some("2027-03-04T10:00:00-05:00".to_string())
        );
        assert_eq!(
            combine_datetime(
                Some("2027-03-04"),
                Some("10:30:00"),
                Some("America/New_York")
            ),
            Some("2027-03-04T10:30:00-05:00".to_string())
        );
        assert_eq!(combine_datetime(None, Some("10:00"), None), None);
    }

    /// map_one extracts title, city, state, category and description.
    #[test]
    fn test_map_one() {
        let e = DestinationEvent {
            id: "1990505810462".into(),
            name: "Alabaster Women's Conference 2027".into(),
            summary: Some("Join us in Orlando, FL".into()),
            full_description: None,
            start_date: Some("2027-03-04".into()),
            start_time: Some("10:00".into()),
            end_date: Some("2027-03-05".into()),
            end_time: Some("22:00".into()),
            timezone: Some("America/New_York".into()),
            url: Some("https://www.eventbrite.com/e/evt".into()),
            image_id: None,
            locations: vec![
                loc("continent", "North America"),
                loc("country", "United States"),
                loc("region", "Florida"),
                loc("county", "Orange"),
                loc("locality", "Orlando"),
            ],
            tags: vec![tag("EventbriteCategory", "Religion & Spirituality")],
            is_cancelled: None,
            is_online_event: None,
        };

        let raw = map_one(e);

        assert_eq!(raw.source_id, "1990505810462");
        assert_eq!(raw.title, "Alabaster Women's Conference 2027");
        assert_eq!(raw.description.as_deref(), Some("Join us in Orlando, FL"));
        assert_eq!(raw.start_time, "2027-03-04T10:00:00-05:00");
        assert_eq!(raw.end_time.as_deref(), Some("2027-03-05T22:00:00-05:00"));
        assert_eq!(raw.venue_city.as_deref(), Some("Orlando"));
        assert_eq!(raw.venue_state.as_deref(), Some("Florida"));
        assert_eq!(raw.category.as_deref(), Some("Religion & Spirituality"));
        assert_eq!(raw.url.as_deref(), Some("https://www.eventbrite.com/e/evt"));
    }
}
