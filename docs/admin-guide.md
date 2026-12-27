# Admin Guide — ZaarHub Multi-Directory Platform

## Canonical admin surface — there is exactly ONE admin shell

Recorded 2026-10-03 under kanban **t_75eafc33**; updated 2026-12-02 under **t_3d52de1a**.

**Current entry point (2026-12-02):** `https://zaarhub.com/admin/` — and the same shell answers
`/admin`, `/admin/login` and `/admin-panel`. It is the split console: `frontend/admin/index.html`
(one shell: nav, router, session, theme, toasts) plus 23 module files under
`frontend/admin/modules/`. The shell carries its own login screen. The legacy static
"Clearinghouse Admin" console that used to be served at `/admin/` from
`nginx/www-admin/multidirectory/` is deleted (files, nginx alias and its publisher); see
`docs/console-split-verdicts-2026-12-02.md`.

### Controls added to the console on 2026-12-02 (t_3d52de1a)

Every one of these had a live backend route and no operator control before this pass:

| Screen | Control | Route |
|---|---|---|
| Businesses | 📢 Ads on a business row | `GET /businesses/:id/ads` |
| Businesses | 🧾 Services: edit (Save) / Delete per row | `GET /services?business_id`, `PUT/DELETE /services/:id` |
| Businesses | B2B requests (RFQs) card: Open a request | `GET /b2b/rfqs`, `GET /b2b/rfqs/:id` |
| Businesses | Supplier row Open → detail | `GET /admin/b2b/suppliers/:id` (+ status POST) |
| Directory Events | Event provider feeds: Save / Delete | `PUT/DELETE /admin/directories/:dir/event-providers/:id` |
| Blog features | Business facts: Edit | `PUT /admin/business-facts/:id` |
| Blog features | Internal links: Remove an existing link | `DELETE /blog/internal-links/:post/:target` |
| Blog features | Community posts tab: Open a post | `GET /community/posts`, `GET /community/posts/:id` |
| Ad Revenue | Sponsored Listings: Pause / Activate / Delete | `PUT/DELETE /monetization/sponsored-listings/:id` |
| Plan Subscriptions | Save / Remove now call the canonical route | `PUT/DELETE /monetization/subscriptions/:id` |
| Content research page | Rename / Delete a topic | `PUT/DELETE /research/topics/:id` |
| Buyer's B2B marketplace | Open one of my orders | `GET /b2b/orders/:id` |

Shell transport: `core.js` now defines the full `apiGet/apiPost/apiPut/apiPatch/apiDelete` family.
Before this pass only `apiGet`/`apiFetch` existed, so the folded module controls that called
`apiPost`/`apiPut`/`apiDelete` threw `ReferenceError` on click.

## Historical file map (pre-split, kept for readers of old commits)


| URL | File | Status |
|---|---|---|
| `/admin-panel`, `/admin-panel.html` | `frontend/admin-panel.html` | **THE admin shell.** Carries its own sign-in form and stores the JWT under `md_admin_token`. Every fleet guide points here. |
| `/admin-ops.html` | `frontend/admin-ops.html` | Operator console, reads `md_admin_token`. Same canonical family. |
| `/zaarhub-admin.html` | `frontend/zaarhub-admin.html` | Branding / legal / editor's picks, reads `md_admin_token`. Same canonical family. |
| `/pricing-admin.html` | `frontend/pricing-admin.html` | Pricing console; reads `md_admin_token` first. Same canonical family. |
| `/admin-dashboard.html` | `frontend/admin-dashboard.html` | **RETIRED 2026-10-03.** Was a *second* console (own sidebar: dashboard/directories/listings/users/settings/sponsored/notifications) reached only from `/admin-login.html`. Now a redirect stub to `/admin-panel`. |
| `/admin-login.html` | `frontend/admin-login.html` | **RETIRED 2026-10-03.** Was a *second* sign-in form that stored the JWT under `ws_dir_token` and then sent the user to `/admin-dashboard.html`. Now a redirect stub to `/admin-panel`. |

**Why the two files are redirect stubs and not deleted:** an unknown top-level path in this app is answered
with the SPA (HTTP **200**, ~190 KB of `text/html`) — a soft-404. Deleting the files would make an old
bookmark silently serve the directory homepage instead of reaching a login form. The stub keeps the URL
landing on the real panel. Both names stay in `src/handlers/subfolder.rs` `RESERVED_TOP_LEVEL` because the
URLs are still served (`is-sweep.sh` precedent for the sibling app was delete + a 301 at the edge; here the
app itself serves the path, so the redirect lives in the file).

**`ws_dir_token` is NOT legacy-only.** `frontend/login.html` (the general user login) and
`frontend/zaarhub-offer.html` use it. Do not remove it from any page. The admin JWT is `md_admin_token`.

## Quick Reference

| Page | Path | What it does |
|---|---|---|
| Dashboard | `/` | Overview of all directories |
| Directories | `/directories` | Create/manage directories, set feature toggles |
| Listings | `/listings` | All business listings across directories |
| Categories | `/categories` | Category management |
| API Keys | `/apikeys` | Configure keys for Google Places, BrightLocal, etc. |
| Monetization | `/monetization` | Plan tiers, subscriptions, grandfathered pricing |
| Deals | `/deals` | Manage deals, view redemptions |

## Feature Toggles (per directory)

Controls what features a directory has:
```json
{"deals": true, "blogging": true, "community_posts": true, "b2b_marketplace": false, "visitor_accounts": true, "onboarding_survey": true}
```

## API Keys

Required for data import and AI features:
- **Google Places** — business search and import
- **BrightLocal / Yext / Uberall** — data enrichment
- **OpenAI / DeepSeek** — AI article generation
- **Mailgun / SendGrid** — email delivery

## Data Import

Single tool at Settings → API Keys. Select source, type (Businesses or Suppliers), location, keyword. Results deduplicate and merge automatically.

## Franchise Blocklist

**Location:** Admin Sidebar → Connections & Developers → 🚫 Franchise Blocklist

Chain and franchise names excluded from public listings across the whole platform — the "no big chains" guardrail. Add a name and it is blocked immediately (no code release); it applies to every city. A single word matches a whole word only (so `mobil` never blocks "Mobile Grooming"); a phrase like `burger king` matches as a substring.

- Type a chain name and press **＋ Add to blocklist** — it takes effect at once.
- A flagged chain is hidden from the city page, search and the app. Existing listings were already cleaned; adding a name here stops future ones from appearing.
- Press **🗑 Remove** to un-block a name.

API endpoints:
- `GET /api/v1/admin/franchise-blocklist` — list all terms
- `POST /api/v1/admin/franchise-blocklist` — add a term (`{"term": "starbucks"}`)
- `DELETE /api/v1/admin/franchise-blocklist?term=starbucks` — remove a term

## City Requests

**Location:** Admin Sidebar → City Requests (🏗️ icon)

Visitors can submit city name + email to request their city be added. The admin panel shows all requests ranked by vote count:
- **Pending** — gray badge, has "Mark Added" action button
- **Added** — green badge, shows processed date
- Click "Mark Added" on any pending request to mark the city as launched
- Useful for prioritizing which new markets to open

API endpoints:
- `GET /api/v1/admin/directories/:id/city-requests` — list all requests for a directory
- `POST /api/v1/admin/directories/:id/city-requests/:request_id/mark-added` — mark as added

## Visitor Bookmarks / Saved Places

Visitors can bookmark businesses (heart icon on listing pages).
- Bookmark count displayed on each business listing (`GET /api/v1/bookmarks/count/:business_id`)
- Visitors view/manage bookmarks at `/saved-places`
- Bookmarks require a visitor account (free signup)
- No admin action needed — fully visitor-driven

## Blogging System

**Location:** Admin Sidebar → Blogging (📝 icon)

The blogging system now has a tabbed accordion with four sections:

### Posts Tab (📝)
- Create, edit, delete blog posts
- Each post can target a directory/network
- Published posts appear on directory landing pages and in RSS/sitemap feeds

### Q&A Automation Tab (❓)

Automatically generate SEO-optimized Q&A content from seed keywords.

**Fetch Keywords:** Enter seed keywords (comma-separated), select source (AI Generated, AnswerThePublic, or DataForSEO), and a Directory ID. The system generates 50+ common questions people search for related to those keywords using your configured AI provider.

**Keyword Pool:** Filter by Directory ID, Status (unused/drafted), and Source. Shows the accumulated keyword bank.

**Generate Posts:** Pick N unused keywords (max 20), specify the target Directory ID. The system writes full 800-word blog posts using AI, stores them as drafts, and marks the keywords as "drafted".

**Newsletter Digest:** Creates a weekly roundup HTML newsletter from the latest published Q&A posts. Option to send immediately or schedule weekly (configures day/time per directory).

### Trapdoors Tab (🔲)
For configuring trapdoor keywords and landing pages for SEO capture. (Feature in development — placeholder shown.)

### SEO Tab (🔍)
Quick links to:
- **Google News Sitemap** — auto-populated from last 48 hours of published posts. One per directory in the network. Zero admin touch.
- **RSS Feed** — last 50 published posts. One per directory.
- **Articles Sitemap** — all published articles via lastmod.
- **Related Articles** — auto-displayed at bottom of blog posts within the same directory.

### Search Source Dropdown

The Search page now includes a source dropdown (All, Web, Blog, Q&A, News) at the top. Results include source badges and route through the output engine. 

### Integration Center (🔑)

The Integrations page now has two sections:
1. **CTA Button Config** — per-business action buttons (Booking, Campaign, SMS) — existing behavior unchanged
2. **API Integrations** — configure API keys for:
   - **AnswerThePublic** — API key for keyword discovery
   - **DataForSEO** — Login + API key for competitor keyword data
   - **AI Provider** — API key + model selection (gpt-4o-mini, deepseek-chat, etc.) for content generation

API keys are stored encrypted in the `integration_configs` table and masked in the UI (showing only last 4 chars).

## Micro-Polls

**Location:** Admin Sidebar → Polls

Create one-question polls for your directory. Visitors vote and see live results.

### Creating a Poll
1. Click **Add Poll** from the Polls page
2. Enter the question (e.g. "What type of event should we host this month?")
3. Add options (click + to add rows, ✕ to remove)
4. Set an optional end date — polls auto-close
5. Choose the directory — poll appears as a sidebar widget on that directory's listing pages

### Management
- **Active** polls show with vote counts and percentage bars
- **Close Poll** button to end voting early
- **Closed** polls are read-only — results visible but no new votes
- Each visitor votes once per poll; they can change their vote anytime

### API Reference

| Endpoint | Auth | Purpose |
|---|---|---|
| `POST /api/v1/polls` | Admin JWT | Create poll |
| `GET /api/v1/polls?directory_id=X&status=active` | Public | List polls |
| `GET /api/v1/polls/:id` | Public | Get poll with results |
| `POST /api/v1/polls/:id/vote` | Visitor JWT | Cast/change vote |
| `POST /api/v1/polls/:id/close` | Admin JWT | Close poll |

Polls are visible to all visitors — no login required to see the question and results. Voting requires a free visitor account.

## Neighborhood Feed

**URL:** `zaarhub.com/feed` (visitor JWT required)

A personalized homepage for visitors that aggregates:
- Their bookmarked businesses
- Upcoming events they've RSVP'd to
- Active polls in their directory
- Business suggestions based on bookmarked categories + survey answers

The feed is fully automated — no admin setup needed. Visitors see it when logged in.

API: `GET /api/v1/feed` returns full JSON structure for custom frontends.

## Deal Management

Deals have visual templates (classic, modern, bold, minimal), countdown timers, customizable CTA buttons and colors, gallery images, and rotation scheduling. Deal pages at `zaarhub.com/deals/{id}`.

## Supplier Portal

Separate back office at `zaarhub.com/supplier/` for distributors, wholesalers, farms, and associations. See the Supplier Guide.

## Guides

All guides available at `zaarhub.com/guides/`.

## Loyalty Programme (ZaarCash)

ZaarCash 💎 is ZaarHub's own loyalty currency — **native to the MultiDirectory platform**, not a third-party service. Members (`visitor_accounts`) earn and spend it across every city in the network, and new cities join the same programme automatically. Only businesses that **sign up** to the loyalty programme participate — they show the ZaarCash 💎 badge.

The rules ZaarHub currently runs:

- **Earn:** 1 ZaarCash per $1.00 of earnable spend at any participating business
- **Value:** 100 ZaarCash = $1.00 (1 ZaarCash = 1¢)
- **Redemption cap:** at most 10% of a bill may be paid with ZaarCash
- **Minimum:** a member must bank at least 100 ZaarCash before redeeming
- **Free items:** free or fully discounted items earn nothing — only the paid subtotal earns
- **Network-wide:** earned and spent in every ZaarHub city

**Every one of those numbers is a per-programme setting, not a constant.** Edit them in the admin panel's **⭐ Loyalty Programmes** card: the earn rate (ZaarCash per $1 spent), the redemption cap %, the minimum balance to redeem, whether free items earn nothing, and the currency's name and icon — plus the per-check-in, per-visit and per-redemption rates. A programme can be scoped to one directory or a whole network (ZaarHub runs one network-wide programme), so another directory could call its currency something else and run different numbers — same code, different settings. Programme API: `GET/POST /api/v1/directories/:slug/loyalty/programs`, `PUT/DELETE .../:program_id`.

## Cross-Platform Tag Sync

### Overview
When a user signs up or submits a survey in MultiDirectory, their role and preference tags propagate to CoreSwift CRM (contact management, newsletter segmentation). A legacy tag-sync leg to the IncentiveSwift loyalty endpoint was retired when loyalty went native; CoreSwift remains the active sync target.

### Tag Naming Convention (ZaarHub)
Newsletter tags follow the format `{city-code}-zh-newsletter`:

| City | Code | Tag |
|---|---|---|
| Apopka | ap | `ap-zh-newsletter` |
| Boca Raton | br | `br-zh-newsletter` |
| Hollywood | hw | `hw-zh-newsletter` |
| Lake Nona | ln | `ln-zh-newsletter` |
| Palm Bay | pb | `pb-zh-newsletter` |
| Palm Coast | pc | `pc-zh-newsletter` |
| Pompano Beach | pp | `pp-zh-newsletter` |
| St. Cloud | sc | `sc-zh-newsletter` |
| St. Petersburg | sp | `sp-zh-newsletter` |
| Winter Garden | wg | `wg-zh-newsletter` |

### How It Works
1. **Survey submission triggers sync** — `public_submit_survey` processes visitor answers, generates granular tags (e.g. `Co-op`, `Farmer`) and newsletter tags (`pc-zh-newsletter`), then calls `fire_tag_sync()`.
2. **Standalone newsletter signup triggers sync** — `POST /directories/:slug/subscribers` adds the `Subscriber` + `{code}-zh-newsletter` tags.
3. **Supplier classification** — Dropdown values map to granular tags:
   - "Farmer / Grower" → `Farmer`
   - "Wholesale Distributor" → `Wholesale Distributor`
   - "Manufacturer / Factory Producer" → `Manufacturer`
   - "Trade Association / Co-op" → `Co-op`
   - "Food Hub / Aggregator" → `Food Hub`
   - "Artisan / Specialty Craft Producer" → `Artisan`
   - "Importer / Exporter" → `Importer / Exporter`
   - "Logistics & Freight Provider" → `Logistics Provider`
   - "Raw Material Supplier" → `Raw Material Supplier`
4. **CoreSwift** (active) — Contact created/updated via `push_newsletter_signup` and tag sync.
5. **CoreSwift list membership** — Contact created via `push_newsletter_signup` with city tag from `_city_tags` table, plus tag sync via `/api/v1/webhooks/cross-app/tag-sync`.

### Manual Testing
```bash
# Test newsletter signup API (tags flow to CoreSwift CRM via tag-sync)
curl -X POST http://localhost:3001/api/v1/directories/palm-coast/subscribers \
  -H "Content-Type: application/json" \
  -d '{"email": "test@example.com", "name": "Test User"}'

# Check CoreSwift tags
docker exec swift-postgres-1 psql -U swift -d coreswift \
  -c "SELECT c.email, t.name FROM tag_assignments ta JOIN tags t ON t.id = ta.tag_id JOIN contacts c ON c.id = ta.entity_id WHERE c.email = 'test@example.com';"
```

### Tags Created on All Platforms
`Business`, `Association`, `Farm`, `Wholesaler`, `Distributor`, `Sponsor`, `Subscriber`, `Customer`, `Supplier`, and all granular supplier tags + city newsletter tags.

### Known Limitations
- CoreSwift list-by-name requires JWT — use `coreswift_list_id` (resolved UUID) for list membership
- Tags are comma-separated in IncentiveSwift `notes2` column (no dedicated join table)
