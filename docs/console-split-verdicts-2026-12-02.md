# Operator console split — route verdicts (2026-12-02, kanban t_c3fc54f9)

The console is now ONE shell (`frontend/admin/index.html`: nav, router, session, theme, toasts) plus
23 module files under `frontend/admin/modules/`. This file records what the fleet census says about
the operator console AFTER the split, and gives every remaining unwired backend point a verdict, so
nothing is quietly dropped and nothing is "wired" by pretending.

Instrument: `python3 /opt/swift/fleet/endpoint-ui-census.py multi-directory --json` (v4, fleet commit
`f15c204`). v4 exists because a split console calls the shell's shared `apiGet/apiPut/apiFetch`
transport instead of `fetch()`, and the helper's base lives in another file — v3 saw no call site in
any module.

| measurement | pre-split `717e5c2` | post-split HEAD |
|---|---|---|
| routes | 730 | 730 |
| with a console caller | 665 | 665 |
| **no console caller** | **49** | **49** |
| routes lost / gained | — | none / none |

So the split neither lost nor invented a caller: the same 49 points are unreached before and after.

## Verdicts for the 49

**NOT-A-ROUTE (22)** — public feeds, sitemaps, public pages and static file service. No operator UI
is supposed to exist; they are produced for crawlers, readers or the browser, not for an operator.

`/:slug/blog/feed.xml` · `/api/v1/d/blog/{}` · `/api/v1/d/{}/blog/{}` · `/api/v1/feed-page` ·
`/feed-page` · `/events-page` · `/my-bookings` · `/d/:slug/blog/:post_slug` ·
`/public/directories/:slug/articles.xml` · `/public/directories/:slug/blog/feed.xml` ·
`/public/directories/:slug/news-sitemap.xml` · `/sitemap-articles.xml` · `/sitemap-businesses.xml` ·
`/sitemap-categories.xml` · `/sitemap-cities.xml` · `/sitemap-static.xml` · `/zaarhub-robots.txt` ·
`/zaarhub-sitemap.xml` · `/zaarhub/:slug/:id` · `/zaarhub/business/:slug/:id` · `/l/:short_code` ·
`/uploads/*path`

**MACHINE-EXEMPT (6)** — a named consumer outside the operator console.

| route | consumer |
|---|---|
| `/checkout/session/:id` | public checkout status page (customer's browser) |
| `/deals/redemptions/:rid/use` | customer redemption (portal / QR), never the operator |
| `/directories/:slug/businesses/:business_id/available-slots` | visitor booking calendar |
| `/export/entity/:kind/:id` | "Complete Export" download link (a file the browser fetches) |
| `/place-photo/cache-stats` | ops metric read by the cache probe |
| `/zaarhub/admin/google-refresh/run` | OAuth token refresh runner (cron) |

**WIRED-VIA-OPERATOR-API-CONSOLE (7)** — reachable today from the operator's raw API console screen
(`operator.js`, which renders a form per endpoint and issues the request). The census cannot credit
a path it never sees as a literal call.

`/admin/tag-rules/:id` · `/admin/tracked-links/:id` · `/admin/tracked-links/stats/:id` ·
`/blog/schema/generate/:id` · `/monetization/notifications/:id` · `/phone-numbers/:id` ·
`/schedules/:id`

**WIRE (14)** — a list screen exists and the per-item control does not. These are real gaps and are
carded separately rather than closed by relabelling them.

| route | owning module today |
|---|---|
| `/admin/b2b/suppliers/:id` | `businesses.js` (B2B suppliers) |
| `/admin/business-facts/:id` | `blog.js` (business facts) |
| `/admin/directories/:directory_id/event-providers/:provider_id` | `settings.js` (directory events) |
| `/b2b/orders/:id` | `businesses.js` (B2B orders) |
| `/b2b/rfqs/:id` | `businesses.js` (B2B requests) |
| `/blog/aeo/score/:id` | `blog.js` |
| `/blog/decay/refresh/:id` | `blog.js` |
| `/blog/internal-links/:post_id/:target_id` | `blog.js` |
| `/businesses/:business_id/ads` | `businesses.js` (ads per business) |
| `/community/posts/:id` | no module yet — decide public-only or a community screen |
| `/monetization/sponsored-listings/:id` | `ads.js` (monetization) |
| `/monetization/subscriptions/:id` | `plans.js` (monetization) |
| `/research/topics/:id` | `seo.js` (content research) |
| `/services/:id` | `branding.js` / `seo.js` (services & locations) |

No route was deleted to move any of these numbers.

## Proving the split

`scripts/console-modules-proof.js` (run with `NODE_PATH=/usr/lib/node_modules node
scripts/console-modules-proof.js`) checks, against the running service:

1. parity with the pre-split monolith: all 65 section ids and all 56 nav anchors survive;
2. signed-in Chromium: 23 modules inject, every anchor resolves, every module renders its inline
   "How this screen works" guide linked to its own admin-guide section, deep links open their screen,
   the five folded sibling admin URLs 302 to their module, zero page errors;
3. isolation on throwaway copies: deleting one module file plus its nav line removes exactly that
   feature and nothing else;
4. served bytes: the shell and all 23 modules answer 200 from the app origin and hash-match the repo.
