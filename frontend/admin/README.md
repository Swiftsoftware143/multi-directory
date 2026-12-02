# Admin console — shell + one module per area

`/admin-panel` serves `index.html` from this directory. The shell owns only: the session
(`core.js` adds `MDAdmin`), the nav, the router (in-page anchors), the theme toggle and the toast.

Everything else is a module in `modules/`:

| file | screen |
|---|---|
| `directories.js` | directories, platform stats, create/edit/sell |
| `businesses.js` | listings + claimed businesses, opening hours, deals, B2B suppliers |
| `trust.js` | guarantee, cost guides, local notices |
| `api-keys.js` | provider keys + per-directory API keys (MCP door) |
| `settings.js` | directory details, domains, networks, directory events |
| `plans.js` | plan tiers, subscriptions, payment gateways, clearinghouse, pricing admin |
| `email.js` | email/SMTP, templates, campaigns, subscribers, audience, scraper providers |
| `analytics.js` | demand analytics, calls, ZaarHub analytics |
| `ads.js` | ad zones, revenue, bookings, polls |
| `operator.js` | support sessions, legal pages, site config, the raw operator console |
| `webhooks.js` | API access + webhooks, CoreSwift connection and entity sync |
| `seo.js` | sitemaps, search-engine submission, SEO/content families, articles |
| `loyalty.js` | loyalty programmes and ZaarCash messaging |
| `branding.js` | homepage, and the folded Branding / Company / Populate screen |
| `rewards.js` | referrals and signup rewards |
| `transfers.js` | ownership transfers |
| `data.js` | data enrichment, data company, complete export |
| `submissions.js` | submission queue, reviews moderation |
| `cities.js` | satellite towns, network management |
| `categories.js` | industries / template categories |
| `responses.js` | onboarding questionnaires and their responses |
| `suppliers.js` | supplier prospecting |
| `blog.js` | blog features (decay, links, AEO, schema, guardrails, facts) |

## The module contract

A module file is a classic script (so its top-level `function`/`var` declarations stay global and
behave exactly like the single-file IIFE they came from) that starts with:

```js
MDAdmin.inject('businesses', '<div class="feature-card">…</div>', 'main');
```

* `MDAdmin.inject(name, html, host)` appends the module's own screens into `#modules-main`
  (inside the dashboard) or `#modules-tail` (below it) and prepends the module's inline
  `📘 How this screen works` guide.
* Code that must run after injection is wrapped by the build as
  `MDAdmin.queue(function () { … })` and executed by `MDAdmin.run()` in `boot.js` after every
  module has injected. Function and `var` declarations stay at top level, which is what keeps
  cross-module calls (`showDashboard()` calls each area's loader) working.
* `core.js` holds session/API/theme/toast/nav plus `MDAdmin.guides` (the inline guide text).
  `boot.js` runs the queued initialisers and then decides login vs dashboard.

## Adding / removing an area

* **Remove**: delete `modules/<name>.js` and its line in the nav inside `index.html`. No other file
  changes — that is the isolation test.
* **Add**: drop `modules/<name>.js` in, add `<script src="/admin-panel/modules/<name>.js"></script>`
  before `boot.js`, add the nav entry and a `MDAdmin.guides` entry in `core.js`.

## Size rule

Every module file stays **≤150 KB** (largest today: `seo.js`, ~109 KB). If an area outgrows that,
split it along the next natural boundary (e.g. `seo.js` → `seo.js` + `content.js`) rather than
growing the file.

## Proof instrument

```
python3 /opt/swift/fleet/endpoint-ui-census.py Multi-Directory --json
```

`no_console_caller` must not rise after a split. The census reads this directory recursively, so a
module file counts as a console caller exactly like the old inline script did.
