# Operator console split — route verdicts (2026-12-02)

The console is ONE shell (`frontend/admin/index.html`: nav, router, session, theme, toasts) plus
23 module files under `frontend/admin/modules/`. This file records what the fleet census says about
the operator console AFTER the split, gives every remaining unwired backend point a verdict, and
records the follow-up pass that wired the 14 real gaps (kanban t_3d52de1a).

Instrument: `python3 /opt/swift/fleet/endpoint-ui-census.py multi-directory --json` (v4, fleet commit
`f15c204`). v4 exists because a split console calls the shell's shared `apiGet/apiPut/apiFetch`
transport instead of `fetch()`, and the helper's base lives in another file — v3 saw no call site in
any module.

| measurement | pre-split `717e5c2` | post-split HEAD | after t_3d52de1a |
|---|---|---|---|
| routes | 730 | 730 | 730 |
| with a console caller | 665 | 665 | **680** |
| **no console caller** | **49** | **49** | **34** |
| routes lost / gained | — | none / none | none / none |

The split neither lost nor invented a caller. The follow-up pass wired 14 real gaps and left the
22 NOT-A-ROUTE and 6 MACHINE-EXEMPT points alone; the 7 operator-API-console points stay reachable
through the raw endpoint screen (`operator.js`). (Census re-run at `3a49d20`: 680 wired / 34 unwired.)

## The 14 wired in t_3d52de1a (each has a served control and a real call site)

| route | control (module) |
|---|---|
| `/admin/b2b/suppliers/:id` | supplier row **Open** → detail panel, now through the shell transport (`businesses.js`) |
| `/b2b/rfqs/:id` | new **B2B requests (RFQs)** card: list + per-row **Open** (`businesses.js`) |
| `/b2b/orders/:id` | **Open** per order row in the buyer's My Orders overlay (`frontend/b2b-marketplace.html`; the route is buyer/supplier-scoped, so the buyer's own page is its consumer) |
| `/businesses/:business_id/ads` | **📢 Ads** button on every business row (`businesses.js`) |
| `/services/:id` | **🧾 Services** button → edit (**Save**, PUT) and **Delete** (DELETE) per service row (`businesses.js`) |
| `/admin/business-facts/:id` | facts rows gain **Edit** (PUT) beside **Delete** (DELETE) (`blog.js`) |
| `/admin/directories/:directory_id/event-providers/:provider_id` | new **Event provider feeds** card: Save (PUT) / Delete (DELETE) per feed (`settings.js`) |
| `/blog/aeo/score/:id` | **Re-score** now calls the shell transport (`blog.js`) |
| `/blog/decay/refresh/:id` | **Refresh** now calls the shell transport (`blog.js`) |
| `/blog/internal-links/:post_id/:target_id` | **Remove an existing link** card (DELETE) (`blog.js`) |
| `/community/posts/:id` | new **🗣️ Community posts** tab: list + **Open** the record (`blog.js`) |
| `/monetization/sponsored-listings/:id` | new **Sponsored Listings** card: Pause/Activate (PUT) and Delete (`ads.js`) |
| `/monetization/subscriptions/:id` | Plan Subscriptions Save/Remove now target the canonical route (`plans.js`) |
| `/research/topics/:id` | **Rename** (PUT) and **Delete** (DELETE) per topic on the content-research page (`frontend/content-research.html`) |

Transport defect found and fixed on the way: the split defined only `apiGet`/`apiFetch`, while the
folded modules called `apiPost`/`apiPut`/`apiPatch`/`apiDelete`. Every one of those write controls
threw `ReferenceError` at click time even though the census counted the call site. The full family is
now defined once in `core.js` (t_3d52de1a).

Two backend defects the live proof found on the way (both fixed at `3a49d20`):

* **`GET /services?business_id=` answered 500 for every caller.** `service_catalog::list_services`
  bound `business_id`/`directory_id` as TEXT against `uuid` columns, so Postgres refused the
  comparison (`operator does not exist: uuid = text`). Bound as `Uuid`; the panel also read `.data`
  while the API answers `{ services }`, so it now accepts both.
* **`POST /research/topics` from the content-research page answered 422 every time.** The page posted
  no `directory_id`, which the API requires (`content_topics.directory_id` is NOT NULL), so the
  page's own "+ Add" could never create a topic. The page now has a directory picker, refuses with
  "Pick a directory first" when none is chosen, and sends `directory_id`.

Deployment note for anyone re-running this proof: `zaarhub.com` sits behind Cloudflare and the app's
JS is served with `cache-control: max-age=14400`, so after a deploy the public host can still answer
the OLD module (`cf-cache-status: HIT`) while loopback `127.0.0.1:8089` already serves HEAD. Purge the
zone cache (`POST /zones/<id>/purge_cache {"purge_everything":true}`) before proving served bytes, or
the proof measures the edge's cache rather than the deploy. The proof also normalises the app's own
canonical/tracking injection and Cloudflare's insights beacon before hashing HTML — those are by
design, not staleness.

## Verdicts for the remaining 34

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

No route was deleted to move any of these numbers.

## ONE operator entry point (t_3d52de1a, part 2)

`/admin/` used to answer 200 from a SECOND, legacy static "Clearinghouse Admin" console (36 KB, its
own `md_clearinghouse_token`, own nav, own views) aliased by nginx to
`www-admin/multidirectory/index.html`. It is retired:

* the app serves the split shell at `/admin`, `/admin/` and `/admin/login` (same
  `frontend/admin/index.html` as `/admin-panel`; the shell carries its own login screen);
* `location /admin/` in `sites/multi-directory.conf` is now a proxy like `location /`, and
  `location = /admin/login` is a proxy that still carries the `X-Robots-Tag: noindex` header;
* `location = /admin/mcp` is unchanged (its own credential boundary);
* the four static files are deleted from `nginx/www-admin/multidirectory/`, from this repo's
  `www-admin/` mirror, and from the frontends repo; `bin/publish-multidirectory-frontend.sh` is
  retired with them.

`/guides/*` role gating is app-side and untouched.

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
