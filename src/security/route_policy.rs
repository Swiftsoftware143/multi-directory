//! Default-deny routing for Multi-Directory (kanban t_8bfbbf7f).
//!
//! # The rule
//!
//! **A mounted route is PRIVATE unless it appears in [`PUBLIC_ROUTES`].**
//!
//! Before this module the policy was a ~210-line inline `is_public` predicate inside
//! `routes::auth_guard`: it could only be read by whoever scrolled to the middle of a 3,800-line
//! file, nothing tested it, and each clause was a *path test* rather than a statement about a
//! route. It also carried clauses that no route matched (dead policy is policy nobody trusts) and
//! several clauses broad enough to cover routes that must never be anonymous.
//!
//! This module is the committed list. `auth_guard` (mounted on every `/api/v1` route) and the
//! outer SSR router both ask it; a route that is not on the list must present a credential.
//!
//! # Where the list came from (measured 2026-10-06, commit 5c915cd)
//!
//! The census is mechanical, not editorial: 652 mounted `.route(..)` calls were extracted from
//! `src/routes.rs` (634 inside `nest("/api/v1", ..)`, 18 on the outer SSR router), every route
//! was classified by transcribing the old predicate clause for clause, and the result was
//! cross-checked against a live anonymous GET sweep of the running binary
//! (`/opt/swift/audits/t_8bfbbf7f/anon-before.json`: 374 GET legs, 86 answering an anonymous
//! caller 200). 163 of the 865 method legs were public; 13 of them are **not** public here:
//!
//! ```text
//! POST /spotlight/:id/feature                     anonymous write of a commercial placement flag
//!                                                 (`zaarhub::toggle_spotlight_featured` reads no
//!                                                 credential at all; no caller in the front-end)
//! POST /pipeline/ingest                           anonymous bulk INSERT/UPDATE of businesses
//!                                                 into any directory (`pipeline::pipeline_ingest`
//!                                                 reads no credential; `admin-ops.html` sends a
//!                                                 bearer token with every call)
//! POST /businesses/:id/images                     anonymous base64 file upload onto ANY business
//!                                                 (`upload_business_images` never checks the
//!                                                 caller; `business-portal.html` sends a token)
//! POST /directories/:slug/subscribers/import      anonymous bulk newsletter INSERT into any
//!                                                 directory (admin-panel action)
//! POST /bookings/:id/status                       the handler already requires a session
//! POST /bookings/:id/cancel                       the handler already requires a session
//! POST /events/:id/edit                           the handler already requires a session
//! GET  /zaarhub/claims/:visitor_id                the handler already requires the owner
//! GET  /b2b/rfqs/my                               supplier-scoped
//! GET  /b2b/rfqs/:id/messages                     "private to the poster and its bidders, so
//!                                                 they sit behind auth_guard" (src/routes.rs) --
//!                                                 the old public clause defeated that guard
//! GET  /b2b/rfqs/:id/bids                         bidders only
//! GET  /b2b/products/my                           supplier-scoped
//! GET  /b2b/products/export                       supplier-scoped
//! ```
//!
//! The last nine change nothing observable for an anonymous caller (the handlers refuse them
//! today, measured: they answer 401); they become middleware-private so a handler refactor can
//! never quietly expose them. The first four were answering anonymous callers 200 or 4xx-only-on-
//! bad-input and are the actual behaviour change this card ships.
//!
//! Dead clauses dropped: the old predicate's `/api/v1/public/`, `/api/v1/places/*` and
//! `/api/v1/zaarhub/*` entries can never match (axum's `nest` strips the prefix, proved live from
//! the container log -- `AUTH_GUARD: path=/health`), and `/notifications/` was a prefix with no
//! route under it. They are gone rather than carried forward: a clause with no route is a clause
//! that will one day be a hole.
//!
//! # Adding a route
//!
//! Leave it out of [`PUBLIC_ROUTES`] and it is private. Do NOT add an entry unless the route must
//! answer a caller with no credential -- and then add a test leg for it in this module's test
//! block so the decision is recorded with its reason.
//!
//! # Matching
//!
//! Templates use axum's spelling: `:param` matches exactly one non-empty segment, `*rest`
//! matches a non-empty remainder. Matching is per SEGMENT, so `/play/:id` accepts
//! `/play/anything` but not `/play/a/b`. A `GET` entry also admits `HEAD` (axum answers HEAD from
//! a `get(..)` handler, and monitors use it).

use axum::http::{HeaderMap, Method};

/// One committed allowlist entry: `(method, axum path template, why)`. Keeping the reason in the
/// list is deliberate -- an entry whose reason cannot be stated is an entry that should not be
/// there. The method is `"GET"`, `"POST"`, `"PUT"`, `"DELETE"`, `"PATCH"`, or `"*"` for any.
pub type PublicRoute = (&'static str, &'static str, &'static str);

fn entry_matches(method: &Method, path: &str, entry: &PublicRoute) -> bool {
    let (m, template, _why) = *entry;
    let method_ok = m == "*"
        || m == method.as_str()
        // axum answers HEAD from a `get(..)` handler, and monitors use it.
        || (m == "GET" && method == Method::HEAD);
    method_ok && template_matches(template, path)
}

/// Routes the internal-key arm admits: a sibling service or cron presents the fleet's shared key
/// instead of a session. Everything here is still refused an anonymous caller.
pub const INTERNAL_KEY_PATHS: &[&str] = &["/cron/"];

/// The header `routes::cron_internal_key_ok` reads.
pub const INTERNAL_KEY_HEADER: &str = "x-internal-key";

/// Routes that may be reached with NO credential at all.
pub const PUBLIC_ROUTES: &[PublicRoute] = &[
    // --- /ads --------------------------------------------------------
    ("GET", "/ads/active/:directory_id", "ads"),
    // --- /place-photo ------------------------------------------------
    // A listing's photo, when the stored reference is a Google photo NAME that no browser can
    // load directly. Anonymous by design: it is an image on a public listing page, and a
    // logged-out visitor (and a crawler) must be able to fetch it. It only ever serves a picture
    // already published with a LIVE listing — an unpublished row answers 404.
    (
        "GET",
        "/place-photo/:business_id/:index",
        "public-listing-photo",
    ),
    // Aggregate photo-cache counters (hits, misses, billed Google calls, bytes on disk). Numbers
    // only: no keys, no image bytes, no listing data. Anonymous so an external check can measure
    // the cache's effect (the per-image `X-Photo-Cache` header carries the per-request verdict).
    ("GET", "/place-photo/cache-stats", "photo-cache-stats"),
    // --- /api-keys ---------------------------------------------------
    // The endpoint's own credential IS the API key (read from the Authorization header), so it
    // cannot also require a session JWT — that made it uncallable (401 for every caller). The
    // hash-only lookup below means only the full key verifies; the prefix alone never does.
    ("POST", "/api-keys/verify", "api-key-verify"),
    // --- /admin/mcp --------------------------------------------------
    // The MCP door's OWN credential IS the bearer API key (md_…), resolved per-call by the door.
    // The door is its own boundary — it answers 401 with the JSON-RPC code — so it cannot also sit
    // behind auth_guard's session JWT (which would turn every door call into a session 401).
    ("POST", "/admin/mcp", "mcp-door"),
    // --- /articles ---------------------------------------------------
    // The public READ of a business/sponsored article, promised by the served help page
    // ("GET /api/v1/articles/:slug — Serve article publicly"). Anonymous by design: it is a
    // published SEO page, and it canonicalises to the one public url per record.
    ("GET", "/articles/:slug", "public-article"),
    // --- /auth -------------------------------------------------------
    ("GET", "/auth/linked-accounts", "linked-accounts"),
    ("POST", "/auth/forgot-password", "auth"),
    ("POST", "/auth/login", "auth"),
    ("POST", "/auth/register", "auth"),
    ("POST", "/auth/business-register", "auth"),
    ("POST", "/auth/reset-password", "auth"),
    ("POST", "/auth/set-password", "auth"),
    // Fleet single sign-on (kanban t_c0c153f8): the handler itself requires the nginx-verified
    // X-SSO-Email header (401 without it), so listing it public only lets the request reach the
    // check — an anonymous caller gets 401 from the handler, not a token.
    ("POST", "/auth/sso", "sso"),
    ("POST", "/auth/switch-role", "switch-role"),
    // --- /b2b --------------------------------------------------------
    ("GET", "/b2b/co-op/deals/active", "coop-deals"),
    ("GET", "/b2b/co-op/groups", "coop-groups"),
    ("GET", "/b2b/co-op/groups/:id", "coop-group-id"),
    ("GET", "/b2b/discover", "b2b-discover"),
    ("GET", "/b2b/leads/available", "b2b-leads"),
    ("GET", "/b2b/marketplace", "b2b-marketplace"),
    ("GET", "/b2b/products", "b2b-products"),
    ("GET", "/b2b/products/:id", "b2b-product-id"),
    ("GET", "/b2b/rfqs", "rfq-list"),
    ("GET", "/b2b/rfqs/:id", "rfq-id"),
    ("GET", "/b2b/rfqs/stats", "rfq-stats"),
    ("GET", "/b2b/suppliers", "b2b-suppliers"),
    ("GET", "/b2b/suppliers/:id/detail", "b2b-supplier-detail"),
    ("POST", "/b2b/register", "b2b-register"),
    // --- /blog -------------------------------------------------------
    ("GET", "/blog/internal-links/suggestions", "suggestions"),
    // --- /book -------------------------------------------------------
    ("GET", "/book/:slug/:business_id", "booking-page"),
    // --- /campaign (IncentiveSwift widget) ---------------------------
    ("GET", "/campaign/:slug/:business_id", "campaign-widget"),
    // --- /bookings ---------------------------------------------------
    ("POST", "/bookings", "booking-create"),
    // --- /business-articles ------------------------------------------
    ("POST", "/business-articles/:id/track", "article-track"),
    // --- /businesses -------------------------------------------------
    ("GET", "/businesses/:id/questions", "business-questions"),
    ("GET", "/businesses/:id/reviews", "business-reviews"),
    ("POST", "/businesses/:id/claim", "business-claim"),
    ("POST", "/businesses/:id/questions", "business-questions"),
    ("POST", "/businesses/:id/report", "business-report"),
    // --- /categories -------------------------------------------------
    ("GET", "/categories", "listings"),
    // --- /checkout ---------------------------------------------------
    ("GET", "/checkout/session/:id", "checkout-session"),
    // --- /city-requests ----------------------------------------------
    ("GET", "/city-requests", "city-requests"),
    ("POST", "/city-requests", "city-requests"),
    // --- /claims -----------------------------------------------------
    ("GET", "/claims/verify/:token", "claim-verify"),
    // --- /community --------------------------------------------------
    ("GET", "/community/posts", "community-read"),
    ("GET", "/community/posts/:id", "community-read-id"),
    // --- /coop-hub ---------------------------------------------------
    ("GET", "/coop-hub", "outer-ssr"),
    ("GET", "/coop-hub/", "outer-ssr"),
    // --- /d ----------------------------------------------------------
    ("GET", "/d/:slug/blog", "d-prefix"),
    ("GET", "/d/:slug/blog/:post_slug", "d-prefix"),
    // --- /deals ------------------------------------------------------
    ("GET", "/deals", "deals-list"),
    ("GET", "/deals/:id", "deal-detail"),
    ("GET", "/deals/:id/page", "deal-page"),
    ("GET", "/deals/featured", "deals-featured"),
    ("GET", "/deals/redemptions/code/:code", "deal-code-lookup"),
    ("POST", "/deals/:id/claim", "deal-claim"),
    ("POST", "/deals/:id/redeem", "deal-redeem"),
    // --- /directories ------------------------------------------------
    ("GET", "/directories/:id/features", "ends-features"),
    ("GET", "/directories/:id/topics/suggestions", "suggestions"),
    (
        "GET",
        "/directories/:slug/businesses",
        "public-city-business-list",
    ),
    // The reward shelf a shopper sees BEFORE signing in — the directory's own reward ladder
    // (dining / hotel savings / complimentary stays) with point prices. Public so a crawler and a
    // logged-out visitor can see what the city offers; it never exposes any member's wallet.
    (
        "GET",
        "/directories/:slug/loyalty/rewards/public",
        "public-loyalty-reward-shelf",
    ),
    // The official product visual behind a shelf reward (kanban t_e46b735d). The public rewards
    // shelf emits this path as image_url; a logged-out shopper must be able to load the art.
    (
        "GET",
        "/loyalty/reward-bank/items/:item_id/image",
        "public-loyalty-reward-bank-item-image",
    ),
    // The official visual behind a Home category tile (kanban t_95473540 follow-on). The category
    // list emits this path as image_url; a logged-out shopper must be able to load the art.
    ("GET", "/category-image/:slug", "public-category-image"),
    // The directory's ACTIVE enrolled loyalty businesses (id/name/slug/multiplier) for the
    // ZaarHub app + website to badge listings without N detail calls. Public read only — no
    // member wallet, no business secret, just the enrolment flag + tier multiplier (t_42476493).
    (
        "GET",
        "/directories/:slug/loyalty/businesses/public",
        "public-loyalty-business-list",
    ),
    // The hyperlocal community feed — published posts + events + deals a resident (and a crawler)
    // reads before signing in. Moderation-first: only published rows surface; no author contact
    // detail is exposed.
    (
        "GET",
        "/directories/:slug/community/feed",
        "public-community-feed",
    ),
    (
        "GET",
        "/directories/:slug/businesses/:business_id/reviews",
        "public-business-reviews",
    ),
    (
        "GET",
        "/directories/:slug/businesses/:business_id/available-slots",
        "available-slots",
    ),
    (
        "GET",
        "/directories/:slug/businesses/suggestions",
        "suggestions",
    ),
    (
        "POST",
        "/directories/:slug/businesses/:business_id/book",
        "booking-create",
    ),
    (
        "POST",
        "/directories/:slug/subscribers",
        "newsletter-signup",
    ),
    (
        "POST",
        "/directories/:slug/subscribers/:id/unsubscribe",
        "newsletter-signup",
    ),
    ("POST", "/directories/newsletter", "newsletter-signup"),
    // The branding row is public presentation data (colours, fonts, logo/favicon urls,
    // meta templates) -- nothing an admin typed as a secret. It was already served to
    // visitors: `branding_injector` writes these values into the HTML of every
    // directory-scoped page. The sector landing pages (`/templates/<sector>.html?slug=…`)
    // pick their directory from the QUERY string, so the path-based injector never fires
    // for them; they fetch this endpoint instead and used to get 401 (dead call, brand
    // colours silently never applied). The directory ROW (`GET /directories/:slug`, which
    // carries `google_maps_api_key` and the AI/CoreSwift wiring) stays private.
    (
        "GET",
        "/directories/:slug/branding",
        "directory-branding-public",
    ),
    // --- /directory --------------------------------------------------
    (
        "GET",
        "/directory/:slug/businesses",
        "public-city-business-list",
    ),
    // --- /events -----------------------------------------------------
    ("GET", "/events", "events-list"),
    ("GET", "/events/:id", "events-id"),
    ("POST", "/events/:id/cancel", "events-cancel"),
    ("POST", "/events/:id/rsvp", "events-rsvp"),
    // --- /events-page ------------------------------------------------
    ("GET", "/events-page", "events-page"),
    // --- /feed -------------------------------------------------------
    ("GET", "/feed", "feed"),
    // --- /feed-page --------------------------------------------------
    ("GET", "/feed-page", "feed-page"),
    // --- /health -----------------------------------------------------
    ("GET", "/health", "health"),
    // --- /homepage ---------------------------------------------------
    ("GET", "/homepage/config", "homepage-config"),
    // --- /indexnow-key.txt -------------------------------------------
    // B142 — the IndexNow ownership key file, served at the host ROOT (IndexNow
    // refuses a nested keyLocation). Fetched unauthenticated by the engine; returns
    // 404 when no key is set, so it can expose nothing but the public key.
    ("GET", "/indexnow-key.txt", "indexnow-key"),
    // --- /l ----------------------------------------------------------
    ("GET", "/l/:short_code", "outer-ssr"),
    // --- /lead-exchange ----------------------------------------------
    ("GET", "/lead-exchange", "outer-ssr"),
    ("GET", "/lead-exchange/", "outer-ssr"),
    // --- /legal ------------------------------------------------------
    ("GET", "/legal/:slug", "outer-ssr"),
    // --- /listing-invites --------------------------------------------
    ("GET", "/listing-invites/:token", "listing-invite-token"),
    (
        "POST",
        "/listing-invites/:token/complete",
        "listing-invite-token",
    ),
    // --- /listings ---------------------------------------------------
    ("GET", "/listings", "listings"),
    // --- /loyalty ----------------------------------------------------
    ("GET", "/loyalty/messaging", "loyalty-messaging"),
    // --- /messages ---------------------------------------------------
    ("POST", "/messages/:business_id", "guest-message"),
    // --- /my-bookings ------------------------------------------------
    ("GET", "/my-bookings", "my-bookings"),
    // --- /newsroom ----------------------------------------------------
    // The ZaarHub PR newsroom. Index twins + release permalinks are public SEO pages a crawler
    // (and a logged-out visitor) must read anonymously. Phase 1 renders the UNAPPROVED draft
    // preview only (red banner, noindex); nothing is published or distributed — the approval
    // gates live in the database, not in the renderer.
    ("GET", "/newsroom", "newsroom"),
    ("GET", "/newsroom/", "newsroom"),
    ("GET", "/newsroom.html", "newsroom"),
    ("GET", "/newsroom/:slug", "newsroom"),
    ("GET", "/newsroom/:slug/", "newsroom"),
    // --- /notifications ----------------------------------------------
    ("GET", "/notifications/:directory_id", "notifications"),
    // --- /p ----------------------------------------------------------
    ("GET", "/p/:slug", "outer-ssr"),
    // --- /places -----------------------------------------------------
    ("GET", "/places/autocomplete", "places"),
    ("GET", "/places/details", "places"),
    // --- /polls ------------------------------------------------------
    ("GET", "/polls", "polls-list"),
    ("GET", "/polls/:id", "polls-id"),
    ("POST", "/polls/:id/close", "poll-close"),
    ("POST", "/polls/:id/vote", "poll-vote"),
    // --- /pricing ----------------------------------------------------
    ("GET", "/pricing/public", "pricing"),
    // --- /programmatic-pages -----------------------------------------
    (
        "POST",
        "/programmatic-pages/:page_id/track",
        "programmatic-track",
    ),
    // --- /public -----------------------------------------------------
    ("GET", "/public/:slug", "public-prefix"),
    ("GET", "/public/:slug/:business_id", "public-prefix"),
    (
        "GET",
        "/public/directories/:slug/articles.xml",
        "public-prefix",
    ),
    (
        "GET",
        "/public/directories/:slug/blog/feed.xml",
        "public-prefix",
    ),
    (
        "GET",
        "/public/directories/:slug/news-sitemap.xml",
        "public-prefix",
    ),
    ("GET", "/public/directories/:slug/survey", "public-prefix"),
    ("GET", "/public/homepage", "public-prefix"),
    ("GET", "/public/og/:page_type/:page_id", "outer-ssr"),
    ("GET", "/public/onboarding", "public-prefix"),
    (
        "POST",
        "/public/directories/:slug/survey/respond",
        "public-prefix",
    ),
    // --- /quotes -----------------------------------------------------
    ("POST", "/quotes/broadcast", "multi-quote"),
    // --- /reviews ----------------------------------------------------
    ("GET", "/reviews", "reviews-read"),
    ("GET", "/reviews/stats/:business_id", "reviews-stats"),
    // --- /register ----------------------------------------------------
    // The network newsletter signup surface (public SSR page; not a redirect). Its form
    // posts to the same global endpoint as the city pages' footer form.
    ("GET", "/register", "outer-ssr"),
    ("GET", "/register/", "outer-ssr"),
    // --- /rfq-marketplace --------------------------------------------
    ("GET", "/rfq-marketplace", "outer-ssr"),
    ("GET", "/rfq-marketplace/", "outer-ssr"),
    // --- /robots.txt -------------------------------------------------
    ("GET", "/robots.txt", "outer-ssr"),
    // --- /saved-places -----------------------------------------------
    ("GET", "/saved-places", "saved-places"),
    // --- /scraper ----------------------------------------------------
    ("GET", "/scraper/providers", "scraper-providers"),
    // --- /search -----------------------------------------------------
    ("GET", "/search", "listings"),
    // --- /:slug/blog/feed.xml ----------------------------------------
    // The blog RSS feed, served at the pretty `<origin>/<dir-slug>/blog/feed.xml`
    // url the feed itself advertises (channel link + atom self). Public: it is an
    // RSS document, the same content the `/public/directories/:slug/blog/feed.xml`
    // arm serves (added 2026-10-10; the pretty path used to 404 as a "missing asset").
    ("GET", "/:slug/blog/feed.xml", "outer-ssr"),
    // --- /feeds/<slug>.xml -------------------------------------------
    // Ten public RSS 2.0 feeds, one per ZaarHub publication (kanban t_f199b266).
    // Postly Auto Post polls these to publish each issue to the newsletter's Facebook
    // Page. Public by design: Letterman publishes no outbound feed, so this IS the
    // publication's feed url. Read-only, no credential, no row a caller can influence.
    ("GET", "/feeds/:file", "outer-ssr"),
    // --- /sitemap.xml (index + child sections, SEO gap 4) ------------
    ("GET", "/sitemap.xml", "outer-ssr"),
    ("GET", "/sitemap-static.xml", "outer-ssr"),
    ("GET", "/sitemap-cities.xml", "outer-ssr"),
    ("GET", "/sitemap-categories.xml", "outer-ssr"),
    ("GET", "/sitemap-businesses.xml", "outer-ssr"),
    ("GET", "/sitemap-articles.xml", "outer-ssr"),
    // --- /spotlight --------------------------------------------------
    ("GET", "/spotlight/:directory_id", "spotlight"),
    // --- /games -------------------------------------------------------
    // Daily puzzles (ZaarHub app add-on): anonymous neighbors play with a guest_id in the body,
    // so these are public and the handlers read the optional visitor token themselves.
    ("POST", "/games/visit", "games-guest"),
    ("POST", "/games/start", "games-guest"),
    ("POST", "/games/attempts/:id/hint", "games-guest"),
    ("POST", "/games/attempts/:id/finish", "games-guest"),
    ("GET", "/games/leaderboard", "games-guest"),
    ("POST", "/games/save-streak", "games-guest"),
    // --- /submissions ------------------------------------------------
    ("POST", "/submissions", "public-submission"),
    // --- /subscriptions ----------------------------------------------
    ("GET", "/subscriptions/features", "plans"),
    ("GET", "/subscriptions/plans", "plans"),
    // --- /uploads ----------------------------------------------------
    ("GET", "/uploads/*path", "outer-ssr"),
    // --- /visitor ----------------------------------------------------
    ("GET", "/visitor/favorites", "favorites"),
    (
        "GET",
        "/visitor/favorites/check/:business_id",
        "favorites-check",
    ),
    ("GET", "/visitor/follows", "follows"),
    (
        "GET",
        "/visitor/follows/check/:business_id",
        "follows-check",
    ),
    ("GET", "/visitor/recommendations", "rec-list"),
    (
        "GET",
        "/visitor/recommendations/check/:business_id",
        "rec-check",
    ),
    (
        "POST",
        "/visitor/favorites/:business_id",
        "favorites-toggle",
    ),
    ("POST", "/visitor/follows/:business_id", "follows-toggle"),
    ("POST", "/visitor/login", "visitor-auth"),
    ("POST", "/visitor/recommendations/:business_id", "rec-post"),
    ("POST", "/visitor/register", "visitor-auth"),
    // --- /visitors ---------------------------------------------------
    ("POST", "/visitors/event", "visitor-beacon"),
    ("POST", "/visitors/page-view", "visitor-beacon"),
    ("POST", "/visitors/session/:id/end", "visitor-session-end"),
    ("POST", "/visitors/track", "visitor-beacon"),
    // --- /webhooks ---------------------------------------------------
    ("POST", "/webhooks/paypal", "payment-webhook"),
    ("POST", "/webhooks/stripe", "payment-webhook"),
    // CoreSwift's outbound `job.status_changed` webhook — the directory SUBSCRIBES to
    // CoreSwift's dispatch events, so this inbound receiver must answer an anonymous
    // caller (CoreSwift posts, it carries no directory session). Machine-only: the
    // "Best of" tab never calls it; it is the registered webhook URL.
    (
        "POST",
        "/webhooks/coreswift/job-status-changed",
        "coreswift-dispatch-webhook",
    ),
    // --- /zaarhub ----------------------------------------------------
    ("GET", "/zaarhub", "outer-ssr"),
    ("GET", "/zaarhub/:slug", "outer-ssr"),
    ("GET", "/zaarhub/:slug/:id", "outer-ssr"),
    ("GET", "/zaarhub/activity", "zaarhub-public"),
    ("GET", "/zaarhub/analytics/categories", "zaarhub-public"),
    ("GET", "/zaarhub/analytics/cities", "zaarhub-public"),
    ("GET", "/zaarhub/analytics/claims", "zaarhub-public"),
    ("GET", "/zaarhub/analytics/offers", "zaarhub-public"),
    ("GET", "/zaarhub/analytics/overview", "zaarhub-public"),
    ("GET", "/zaarhub/business/:slug/:id", "zaarhub-public"),
    ("GET", "/zaarhub/categories", "zaarhub-public"),
    ("GET", "/zaarhub/cities", "zaarhub-public"),
    ("GET", "/zaarhub/company", "zaarhub-public"),
    ("GET", "/zaarhub/cities/:slug", "zaarhub-public"),
    ("GET", "/zaarhub/cities/:slug/blog-posts", "zaarhub-public"),
    ("GET", "/zaarhub/cities/:slug/listings", "zaarhub-public"),
    ("GET", "/zaarhub/deals", "zaarhub-public"),
    ("GET", "/zaarhub/editors-picks", "zaarhub-public"),
    ("GET", "/zaarhub/events", "zaarhub-public"),
    ("GET", "/zaarhub/homepage", "zaarhub-public"),
    ("GET", "/zaarhub/listings/:id", "zaarhub-public"),
    ("GET", "/zaarhub/listings/:id/offers", "zaarhub-public"),
    ("GET", "/zaarhub/offers/:id", "zaarhub-public"),
    ("GET", "/zaarhub/search", "zaarhub-public"),
    ("POST", "/zaarhub/offers/:id/claim", "zaarhub-public"),
    // Per-account Legal Library — resolved legal text for the point-of-use pop-up. Public so an
    // anonymous visitor (and a crawler) can read a directory's published privacy/terms/listing
    // rules without a credential; the handler serves published text only.
    ("GET", "/zaarhub/legal/resolved", "zaarhub-public"),
    // --- /zaarhub-robots.txt -----------------------------------------
    ("GET", "/zaarhub-robots.txt", "outer-ssr"),
    // --- /zaarhub-sitemap.xml ----------------------------------------
    ("GET", "/zaarhub-sitemap.xml", "outer-ssr"),
];

/// Templates that must stay PRIVATE even though a broader [`PUBLIC_ROUTES`] template also matches
/// them. Checked BEFORE the public list, so an entry here always wins.
///
/// A committed list of *templates* has one failure mode a list of concrete routes does not: a
/// `:param` can swallow a path that was meant to be private. Measured while making this module --
/// `GET /zaarhub/:slug/:id` (the public SSR listing page) also matches `GET /zaarhub/admin/legal`
/// and `GET /zaarhub/claims/:visitor_id`; `GET /b2b/rfqs/:id` also matches `GET /b2b/rfqs/my`; and
/// `GET /b2b/products/:id` (the public catalogue) also matches `GET /b2b/products/my` and
/// `GET /b2b/products/export`. The old inline predicate dodged the first of those with
/// `!path.contains("/admin/")`; the committed list says it out loud instead, where it can be
/// tested.
///
/// These entries can only ever REMOVE a path from the public set, so a mistake here refuses a
/// caller the handler would have refused anyway -- it cannot expose anything. An entry is a
/// `(method, template, why)` triple, exactly like [`PUBLIC_ROUTES`]; `"*"` means any method.
pub const RESERVED_PRIVATE: &[PublicRoute] = &[
    (
        "*",
        "/zaarhub/admin/*rest",
        "the ZaarHub /admin/ namespace is never anonymous (T6)",
    ),
    (
        "GET",
        "/zaarhub/claims/:visitor_id",
        "a visitor's own claims; the handler owner-checks",
    ),
    ("GET", "/b2b/rfqs/my", "supplier-scoped"),
    ("GET", "/b2b/products/my", "supplier-scoped"),
    ("GET", "/b2b/products/export", "supplier-scoped"),
];

/// True when `method path` is public in its own right (`headers` only matter for the internal-key
/// arm). A path that is public here is NOT authorisation: `auth_guard` still hands the request to
/// the handler, which scopes the rows it returns.
///
/// `auth_guard` runs on BOTH routers. Inside the `/api/v1` nest axum's `StripPrefix` has already
/// removed the prefix (proved live: the guard logs `path=/health`), while the outer router sees
/// the full `/api/v1/...` path for anything nested. Accepting both spellings is what lets ONE
/// committed list serve both mounts.
pub fn is_public(method: &Method, path: &str, headers: &HeaderMap) -> bool {
    let path = path.strip_prefix("/api/v1").unwrap_or(path);
    if INTERNAL_KEY_PATHS.iter().any(|p| path.starts_with(p)) {
        return headers.contains_key(INTERNAL_KEY_HEADER);
    }
    // A path reserved as private wins over any public template that would otherwise match it.
    if RESERVED_PRIVATE
        .iter()
        .any(|r| entry_matches(method, path, r))
    {
        return false;
    }
    PUBLIC_ROUTES.iter().any(|r| entry_matches(method, path, r))
}

/// Segment-wise template match. `:param` is one non-empty segment; `*rest` the non-empty
/// remainder. A trailing empty segment is significant, so `/coop-hub` and `/coop-hub/` are
/// different templates -- exactly as axum treats them.
fn template_matches(template: &str, path: &str) -> bool {
    let mut tpl = template.split('/');
    let mut seg = path.split('/');
    loop {
        match (tpl.next(), seg.next()) {
            (None, None) => return true,
            (Some(t), Some(s)) => {
                if let Some(_rest) = t.strip_prefix('*') {
                    return !s.is_empty();
                }
                if t.starts_with(':') {
                    if s.is_empty() {
                        return false;
                    }
                } else if t != s {
                    return false;
                }
            }
            _ => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pub_route(method: &str, path: &str) -> bool {
        is_public(
            &Method::from_bytes(method.as_bytes()).unwrap(),
            path,
            &HeaderMap::new(),
        )
    }

    fn count_where(why: &str) -> usize {
        PUBLIC_ROUTES.iter().filter(|r| r.2 == why).count()
    }

    // ── the rule itself ────────────────────────────────────────────────────────────────────────
    #[test]
    fn private_by_default() {
        // Not on the list -> private, including the routes this card narrowed.
        for (m, p) in [
            ("POST", "/spotlight/123/feature"),
            ("POST", "/pipeline/ingest"),
            ("POST", "/businesses/123/images"),
            ("POST", "/directories/x/subscribers/import"),
            ("POST", "/bookings/123/status"),
            ("POST", "/bookings/123/cancel"),
            ("POST", "/events/123/edit"),
            ("GET", "/zaarhub/claims/123"),
            ("GET", "/b2b/rfqs/my"),
            ("GET", "/b2b/rfqs/123/messages"),
            ("GET", "/b2b/rfqs/123/bids"),
            ("GET", "/b2b/products/my"),
            ("GET", "/b2b/products/export"),
            // A route nobody has written yet.
            ("POST", "/admin/totally-new-route"),
            ("GET", "/admin/members"),
        ] {
            assert!(!pub_route(m, p), "{} {} must be private", m, p);
        }
    }

    #[test]
    fn public_routes_answer() {
        // The outer router sees the full path; the nest sees it stripped. Both spellings match.
        for p in ["/health", "/api/v1/health"] {
            assert!(pub_route("GET", p), "{} must be public", p);
        }
        // The outer SSR router's public pages (guarded by this same list).
        for p in [
            "/zaarhub/winter-garden",
            "/legal/terms",
            "/sitemap.xml",
            "/robots.txt",
            "/rfq-marketplace",
            "/coop-hub",
            "/lead-exchange",
            "/uploads/a.png",
            "/p/trap-door",
            "/l/abc123",
            "/zaarhub-sitemap.xml",
            "/newsroom",
            "/newsroom/",
            "/newsroom.html",
            "/newsroom/zaarhub-city-directories-florida",
            "/newsroom/zaarhub-city-directories-florida/",
            "/directories/palm-bay/businesses/12345678-1234-1234-1234-123456789012/reviews",
            "/zaarhub/legal/resolved",
            "/directories/palm-bay/loyalty/businesses/public",
        ] {
            assert!(pub_route("GET", p), "{} must be public", p);
        }
        // Anonymous writes that stay anonymous by design.
        for (m, p) in [
            ("POST", "/visitors/track"),
            ("POST", "/submissions"),
            ("POST", "/webhooks/stripe"),
            ("POST", "/messages/123"),
            ("POST", "/visitor/register"),
            ("GET", "/visitor/favorites/check/123"),
        ] {
            assert!(pub_route(m, p), "{} {} must stay public", m, p);
        }
        // A guarded router must not be widened by the prefix form.
        assert!(!pub_route("GET", "/api/v1/admin/members"));
        assert!(!pub_route("POST", "/api/v1/pipeline/ingest"));
        // ...and the moderated review queue must stay private while the public listing route
        // (approved reviews only, reviewer email stripped) is readable by a signed-out visitor.
        // `GET /reviews` itself stays public, but the handler forces status=approved for an
        // untrusted caller (see list_reviews), so a pending queue is never served anonymously.
        assert!(!pub_route("POST", "/reviews"));
    }

    #[test]
    fn method_is_part_of_the_decision() {
        assert!(pub_route("GET", "/directories/winter-garden/businesses"));
        assert!(!pub_route("POST", "/directories/winter-garden/businesses"));
        assert!(pub_route("POST", "/submissions"));
        assert!(!pub_route("GET", "/submissions"));
        assert!(!pub_route("PUT", "/health"));
    }

    #[test]
    fn head_follows_get() {
        assert!(pub_route("HEAD", "/health"));
        assert!(pub_route("GET", "/health"));
        assert!(!pub_route("HEAD", "/admin/members"));
    }

    #[test]
    fn segments_not_prefixes() {
        // `:param` is exactly one segment: `/zaarhub/:slug` is the city page, and
        // `/zaarhub/:slug/:id` (the listing page) is a DIFFERENT template -- the two-segment
        // template does not swallow the three-segment path.
        assert!(pub_route("GET", "/zaarhub/winter-garden"));
        assert!(pub_route("GET", "/zaarhub/winter-garden/1234"));
        assert!(!pub_route("GET", "/zaarhub/winter-garden/1234/deeper"));
        // ...and a template never matches a longer path.
        assert!(pub_route("GET", "/deals"));
        assert!(pub_route("GET", "/deals/abc"));
        assert!(!pub_route("GET", "/deals/abc/deeper"));
        // trailing slashes are distinct templates
        assert!(pub_route("GET", "/coop-hub"));
        assert!(pub_route("GET", "/coop-hub/"));
        assert!(!pub_route("GET", "/coop-hub/extra"));
    }

    #[test]
    fn internal_key_arm() {
        let mut h = HeaderMap::new();
        assert!(!is_public(&Method::GET, "/cron/content-queue-worker", &h));
        h.insert(INTERNAL_KEY_HEADER, "x".parse().unwrap());
        assert!(is_public(&Method::GET, "/cron/content-queue-worker", &h));
        // the key arm covers /cron/ only — it cannot open anything else
        assert!(!is_public(&Method::POST, "/pipeline/ingest", &h));
    }

    /// The route templates `src/routes.rs` mounts, read from the source at compile time. A route
    /// joining or leaving the router changes this set, which is what makes the parity test below
    /// fail loudly instead of the allowlist silently rotting. (The IncentiveSwift precedent reads
    /// `main.rs`; Multi-Directory mounts its router in `routes.rs`.)
    fn mounted_routes() -> Vec<String> {
        const SRC: &str = include_str!("../routes.rs");
        let bytes = SRC.as_bytes();
        let needle = b".route(";
        let mut out = Vec::new();
        let mut i = 0usize;
        while i + needle.len() <= bytes.len() {
            if &bytes[i..i + needle.len()] == needle {
                let mut j = i + needle.len();
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'"' {
                    let mut k = j + 1;
                    while k < bytes.len() && bytes[k] != b'"' {
                        k += 1;
                    }
                    out.push(SRC[j + 1..k].to_string());
                }
                i = j;
            } else {
                i += 1;
            }
        }
        out
    }

    /// Every committed template must name a route the router really mounts. A typo, or an entry
    /// left behind after a route is renamed, is a live hole the moment some other route takes that
    /// path -- so it fails here instead.
    #[test]
    fn every_entry_names_a_mounted_route() {
        let mounted = mounted_routes();
        assert!(
            mounted.len() > 600,
            "route census found only {} routes -- the extractor is broken, not the allowlist",
            mounted.len()
        );
        for entry in PUBLIC_ROUTES {
            assert!(
                mounted.iter().any(|m| m == entry.1),
                "PUBLIC_ROUTES entry {:?} is not a mounted route",
                entry.1
            );
        }
        for entry in RESERVED_PRIVATE {
            if entry.1.contains('*') {
                // A synthetic prefix pattern ("/zaarhub/admin/*rest"), not a mounted path.
                continue;
            }
            assert!(
                mounted.iter().any(|m| m == entry.1),
                "RESERVED_PRIVATE entry {:?} is not a mounted route",
                entry.1
            );
        }
    }

    /// A reserved-private path beats any broader public template, and the templates it shadows
    /// still serve their real public paths.
    #[test]
    fn reserved_private_beats_a_broad_public_template() {
        // Control arm: the templates these entries shadow are still public.
        for p in [
            "/zaarhub/winter-garden/1234",
            "/zaarhub/analytics/overview",
            "/zaarhub/cities/atlanta",
            "/zaarhub/listings/abc",
            "/b2b/rfqs/abc",
            "/b2b/products/abc",
        ] {
            assert!(pub_route("GET", p), "{p} must stay public");
        }
        // Each of these is matched by one of the templates above and must still be private.
        for (m, p) in [
            ("GET", "/zaarhub/admin/legal"),
            ("POST", "/zaarhub/admin/legal"),
            ("GET", "/zaarhub/admin/config"),
            ("GET", "/zaarhub/admin/merge-fields"),
            ("GET", "/zaarhub/admin/places/search"),
            ("GET", "/zaarhub/admin/provider-keys/google-places"),
            ("GET", "/api/v1/zaarhub/admin/legal"),
            ("GET", "/zaarhub/claims/00000000"),
            ("GET", "/b2b/rfqs/my"),
            ("GET", "/b2b/products/my"),
            ("GET", "/b2b/products/export"),
        ] {
            assert!(!pub_route(m, p), "{} {} must stay private", m, p);
        }
        for r in RESERVED_PRIVATE {
            assert!(!r.2.trim().is_empty(), "{} {} has no reason", r.0, r.1);
        }
    }

    #[test]
    fn the_narrowed_four_are_absent_by_motivation() {
        // 4 anonymous writers + 9 in-handler-auth tightenings == 13 legs off the list.
        let narrowed = count_where("narrowed");
        assert_eq!(
            narrowed, 0,
            "narrowed legs must not appear in PUBLIC_ROUTES"
        );
    }

    #[test]
    fn every_entry_has_a_reason() {
        assert!(!PUBLIC_ROUTES.is_empty());
        for r in PUBLIC_ROUTES {
            assert!(!r.2.trim().is_empty(), "{} {} has no reason", r.0, r.1);
            assert!(r.1.starts_with('/'), "{} is not a path template", r.1);
            assert!(
                r.1.split('/').all(|s| !s.contains(' ')),
                "{} has whitespace",
                r.1
            );
        }
        // The count is the measured census result minus the 13 narrowed legs, plus the
        // B142 IndexNow key file (a public root path), plus the B187 api-key verify
        // endpoint (POST /api-keys/verify, made callable), plus the pretty blog RSS
        // (GET /:slug/blog/feed.xml, so the feed's own advertised self url serves), plus
        // the public article read (GET /articles/:slug, the address the served help page
        // promises), plus the public directory branding read
        // (GET /directories/:slug/branding, the sector landing pages' brand colours --
        // presentation data only, the directory row itself stays private); if this
        // changes, the census wants a look.
        // plus the public business review list (GET /directories/:slug/businesses/:id/reviews —
        // the endpoint guide.html documents; approved rows only, reviewer address stripped);
        // plus its listing-scoped twin (GET /businesses/:id/reviews, the call
        // business-detail.html makes FIRST and used to 404 into a fallback); if this changes,
        // the census wants a look.
        // plus the site-wide company identity (GET /zaarhub/company — site name, headquarters
        // city+state, contact email/phone; the footer on every page renders it, presentation
        // data only); if this changes, the census wants a look.
        // plus the listing photo proxy (GET /place-photo/:business_id/:index — the hero/gallery
        // <img> on a public listing carries no token, so the route must answer anonymously; it
        // serves only published photos of an active listing and 404s everything else).
        // plus the photo-cache aggregate stats (GET /place-photo/cache-stats — hits/misses/billed
        // Google calls/bytes only, no keys or image bytes; anonymous so an external check can
        // measure the cache without a credential).
        // plus the sitemap section children (GET /sitemap-{static,cities,categories,businesses,articles}.xml —
        // the five segmented <urlset> documents the sitemap index names; SEO gap 4).
        // plus the MCP door (POST /admin/mcp — the door is its own credential boundary, kanban
        // t_6a165e41, so it cannot sit behind auth_guard's session JWT).
        // minus 4 dead routes deleted in 909df28 (bookmarks GET/POST ×3 + zaarhub/featured): the
        // routes were removed, so their allowlist entries went with them and the count drops 175→171.
        // plus the publication RSS feeds (GET /feeds/:file — ten public feeds, one per ZaarHub
        // publication, read-only and cache-backed; kanban t_f199b266).
        // plus the set-password door (POST /auth/set-password — the single-use link a signup/join
        // emails; it must answer an anonymous caller who has only the emailed token).
        // plus the fleet SSO exchange (POST /auth/sso — the handler requires the nginx-verified
        // X-SSO-Email header and answers 401 without it; kanban t_c0c153f8).
        // plus the legal-library resolved read (GET /zaarhub/legal/resolved — the point-of-use
        // pop-up reads a directory's published privacy/terms/listing rules anonymously; the
        // business-level /zaarhub/legal/business/:id override was removed 2026-12-30 — dead).
        // plus the public loyalty reward shelf (GET /directories/:slug/loyalty/rewards/public —
        // the reward ladder a logged-out shopper sees; no member wallet is exposed).
        // plus the public community feed (GET /directories/:slug/community/feed — published
        // neighbourhood posts/events/deals a resident reads before signing in).
        // plus the daily-puzzles games routes (6 of the 7 /games/* doors — guest-capable, the
        // handlers read the optional visitor token; PUT /games/leaderboard/me stays private).
        // plus the public loyalty business list (GET /directories/:slug/loyalty/businesses/public —
        // the directory's active enrolled businesses for app/website listing badges; t_42476493).
        // plus the public reward-bank item image (GET /loyalty/reward-bank/items/:item_id/image —
        // the official product visual behind a shelf reward; kanban t_e46b735d).
        // plus the public category image (GET /category-image/:slug — the official visual behind
        // a Home category tile; one source for website + app).
        // plus the PR newsroom (GET /newsroom[.html|/] and /newsroom/:slug[/] — the ZaarHub
        // newsroom index twins + release permalinks; public SEO pages, phase-1 UNAPPROVED draft
        // preview only, the approval gate lives in the database).
        // plus the business claim-onboarding door (POST /auth/business-register — the anonymous
        // business sign-up: no password, mints a no-credential account + emails the one-time
        // set-password link; the website match auto-claims or leaves it pending manual approval).
        assert_eq!(
            PUBLIC_ROUTES.len(),
            195,
            "allowlist size moved off the measured 177 (+1 public community feed, +6 games routes, +1 public loyalty business list, +1 reward-bank item image, +1 category image, +2 register page, +1 business register; -1 removed the dead /zaarhub/legal/business/:id; +1 CoreSwift dispatch job.status_changed webhook)"
        );
    }
}
