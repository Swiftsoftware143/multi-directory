//! In-memory sliding-window rate limiting for the public authentication and write surfaces.
//!
//! Why this exists: the public login/register/forgot/reset routes and the anonymous write
//! routes (claim a listing, submit an enquiry, request a city, guest messaging, the onboarding
//! survey) answer a stranger with no credential. A single IP can hammer them forever —
//! password-guessing `/auth/login`, or flooding `/submissions` and `/businesses/:id/claim` to
//! farm spam leads into CoreSwift. This module puts a ceiling on both.
//!
//! Design
//! ------
//! * Sliding window per key (`category:ip`), not a fixed window, so a burst that straddles a
//!   window boundary is still counted (a fixed window resets the clock and lets 2×max through).
//! * In-memory. The app is a single process behind nginx (one instance, one nginx upstream),
//!   so a shared `HashMap` is the correct scope — and it means no DB round-trip on the hottest
//!   path. A restart clears it, which is acceptable: the goal is to blunt an ongoing flood, not
//!   to keep forensic history.
//! * The client identity is the IP, resolved the same way the visitor beacon already does:
//!   first hop of `X-Forwarded-For` → `X-Real-IP` → the socket peer. Behind nginx the peer is
//!   always `127.0.0.1`, so the headers are what matter (see `zaarhub.com` server block).
//! * Two tiers: a TIGHT window for authentication (credential guessing is cheap and the damage
//!   is account takeover), a LOOSER window for public writes (a human fills a form slowly; a
//!   bot does not).
//!
//! Memory bound: keys whose window has fully elapsed are pruned lazily on a sweep counter, so
//!   the map tracks live traffic, not every IP the app has ever seen.

use std::collections::{HashMap, VecDeque};
use std::net::SocketAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Request};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

/// Authentication tier: allow this many attempts per IP per window.
const LOGIN_MAX: usize = 10;
const LOGIN_WINDOW: Duration = Duration::from_secs(300);

/// Public write tier: allow this many submissions per IP per window.
const PUBLIC_MAX: usize = 30;
const PUBLIC_WINDOW: Duration = Duration::from_secs(60);

/// Sweep stale keys once every this many checks, so the map does not grow without bound.
const SWEEP_EVERY: u64 = 512;

struct RateLimiter {
    /// key (`tier:ip`) -> ordered timestamps of accepted requests (oldest first).
    buckets: Mutex<HashMap<String, VecDeque<Instant>>>,
    /// Monotonic check counter; a sweep runs every `SWEEP_EVERY` checks.
    checks: Mutex<u64>,
}

impl RateLimiter {
    fn new() -> Self {
        Self {
            buckets: Mutex::new(HashMap::new()),
            checks: Mutex::new(0),
        }
    }

    /// Record this request and answer whether it is within the limit.
    ///
    /// Never panics on a poisoned mutex (the app is built with `panic = "abort"`, so a poisoned
    /// lock means another task already aborted the process — recovering it here would only
    /// continue a doomed world).
    fn allow(&self, key: &str, max: usize, window: Duration) -> bool {
        let now = Instant::now();
        let mut buckets = match self.buckets.lock() {
            Ok(g) => g,
            Err(_) => return false, // fail closed: refuse rather than allow a flood
        };
        {
            let mut checks = match self.checks.lock() {
                Ok(c) => c,
                Err(_) => return false,
            };
            *checks += 1;
            if *checks % SWEEP_EVERY == 0 {
                buckets.retain(|_, q| q.back().is_some_and(|t| now.duration_since(*t) < window));
            }
        }
        let q = buckets.entry(key.to_string()).or_default();
        while q.front().is_some_and(|t| now.duration_since(*t) > window) {
            q.pop_front();
        }
        if q.len() >= max {
            return false;
        }
        q.push_back(now);
        true
    }
}

// Process-wide limiter (single instance behind nginx).
//
// `HashMap::new`/`VecDeque::new` are not `const fn` on the pinned toolchain, so the limiter is
// `lazy_static` (the same idiom as `ad_fulfillment`, `coreswift`, `submissions` …). One instance
// per process is the correct scope — the app is a single binary behind one nginx upstream.
lazy_static::lazy_static! {
    static ref LIMITER: RateLimiter = RateLimiter::new();
}

/// The client IP, mirroring `probe_harness::client_ip`: first hop of `X-Forwarded-For` →
/// `X-Real-IP` → the socket peer address.
fn client_ip(req: &Request) -> String {
    let headers = req.headers();
    if let Some(v) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        if let Some(first) = v.split(',').next() {
            let first = first.trim();
            if !first.is_empty() {
                return first.to_string();
            }
        }
    }
    if let Some(v) = headers.get("x-real-ip").and_then(|v| v.to_str().ok()) {
        let v = v.trim();
        if !v.is_empty() {
            return v.to_string();
        }
    }
    req.extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0.ip().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

fn too_many() -> Response {
    (
        StatusCode::TOO_MANY_REQUESTS,
        "Too many requests. Please try again later.",
    )
        .into_response()
}

/// Tight window for credential-guessing surfaces (`/auth/login`, `/auth/register`,
/// `/auth/forgot-password`, `/auth/reset-password`, `/auth/switch-role`, `/b2b/register`,
/// `/visitor/login`, `/visitor/register`).
pub async fn login_rate_limit(req: Request, next: Next) -> Response {
    let ip = client_ip(&req);
    let key = format!("auth:{ip}");
    if !LIMITER.allow(&key, LOGIN_MAX, LOGIN_WINDOW) {
        return too_many();
    }
    next.run(req).await
}

/// Looser window for anonymous form submits (`/submissions`, `/businesses/:id/claim`,
/// `/city-requests`, `/messages/:business_id`, the onboarding survey response).
pub async fn public_write_rate_limit(req: Request, next: Next) -> Response {
    let ip = client_ip(&req);
    let key = format!("public:{ip}");
    if !LIMITER.allow(&key, PUBLIC_MAX, PUBLIC_WINDOW) {
        return too_many();
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sliding_window_counts_across_boundaries() {
        let l = RateLimiter::new();
        // 3 requests, all allowed (max 3).
        assert!(l.allow("t:a", 3, Duration::from_secs(60)));
        assert!(l.allow("t:a", 3, Duration::from_secs(60)));
        assert!(l.allow("t:a", 3, Duration::from_secs(60)));
        // 4th is refused.
        assert!(!l.allow("t:a", 3, Duration::from_secs(60)));
    }

    #[test]
    fn distinct_keys_are_independent() {
        let l = RateLimiter::new();
        assert!(l.allow("t:a", 1, Duration::from_secs(60)));
        assert!(!l.allow("t:a", 1, Duration::from_secs(60)));
        assert!(l.allow("t:b", 1, Duration::from_secs(60)));
    }

    #[test]
    fn elapsed_window_reopens_the_key() {
        let l = RateLimiter::new();
        assert!(l.allow("t:a", 1, Duration::from_millis(1)));
        assert!(!l.allow("t:a", 1, Duration::from_millis(1)));
        std::thread::sleep(Duration::from_millis(5));
        assert!(l.allow("t:a", 1, Duration::from_millis(1)));
    }
}
