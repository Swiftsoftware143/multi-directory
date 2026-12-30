/* Shell runtime: the ONLY thing core adds. Modules inject their own screens + code. */
window.MDAdmin = window.MDAdmin || {};
window.MDAdmin._q = [];
window.MDAdmin.queue = function (fn) { window.MDAdmin._q.push(fn); };
window.MDAdmin.run = function () {
  while (window.MDAdmin._q.length) { try { window.MDAdmin._q.shift()(); } catch (e) { console.error('module init failed:', e); } }
};
document.addEventListener('click', function (ev) {
  var b = ev.target.closest ? ev.target.closest('.md-guide-t') : null;
  if (!b) return;
  var body = b.parentNode.querySelector('.md-guide-b');
  var open = body.hasAttribute('hidden');
  if (open) body.removeAttribute('hidden'); else body.setAttribute('hidden', '');
  b.setAttribute('aria-expanded', open ? 'true' : 'false');
  var c = b.querySelector('.md-guide-c'); if (c) c.textContent = open ? 'hide' : 'show';
});
window.MDAdmin.inject = function (name, html, host) {
  var target = document.getElementById(host === 'tail' ? 'modules-tail' : 'modules-main');
  if (!target) return;
  var wrap = document.createElement('div');
  wrap.className = 'md-module md-module-' + name;
  wrap.setAttribute('data-module', name);
  var g = (window.MDAdmin.guides || {})[name];
  if (g && document.querySelector('.md-guide[data-module="' + name + '"]')) g = null;
  var gHtml = g ? ('<div class="md-guide" data-module="' + name + '"><button type="button" class="md-guide-t" aria-expanded="false">📘 How this screen works <span class="md-guide-c">show</span></button><div class="md-guide-b" hidden>' +
      '<p>' + g.about + '</p><ol>' + g.steps.map(function (s) { return '<li>' + s + '</li>'; }).join('') + '</ol>' +
      '<p><a href="/guides/admin-guide.html#mod-' + name + '" target="_blank" rel="noopener">Full guide for this screen →</a></p></div></div>') : '';
  wrap.innerHTML = gHtml + html;
  target.appendChild(wrap);
};
window.MDAdmin.guides = {"directories": {"about": "Create and manage every directory: a city inside a network, or a standalone directory on its own domain. Stats at the top are the whole platform.", "steps": ["Press \uff0b Create Directory, choose network-city or standalone, and save.", "Open a directory card to edit its details, status and root domain.", "Sell / activate a directory to the operator account with the activation control."]}, "businesses": {"about": "Every listing and every claimed business in one list, filterable by claim state and lifecycle. Deals and the B2B supplier view live here too.", "steps": ["Pick Show = claimed / unclaimed and Lifecycle, then press Load.", "Open a row to edit hours, review the record or change its owner.", "Use the B2B toggles and the Suppliers section for the second front.", "Deals sits just below: flip Featured or ZaarHub to spotlight a deal, and press Renew 30 days when its run dates have passed.", "On any row, press \ud83d\udce2 Ads to see that business\u2019s ad creatives and \ud83e\uddfe Services to edit or delete its bookable services. The B2B requests card below the suppliers lists RFQs \u2014 Open one to read its budget, deadline and bids."]}, "trust": {"about": "The guarantee copy, cost guides and per-directory local notices shown on the public site.", "steps": ["Choose the directory (or the network default).", "Edit the guarantee wording and save.", "Add a cost-guide row or a local notice; it appears on that directory's public pages."]}, "api-keys": {"about": "Provider API keys (payment, email, maps, telephony) and the per-directory API keys used by the MCP door.", "steps": ["Pick a provider, type a name and paste the key, then Save.", "Press Test to prove the key with the provider before you rely on it.", "Set one key as Default; per-directory keys are managed further down the screen."]}, "settings": {"about": "The one identity record every merge field reads, plus subdomains, networks and per-directory events.", "steps": ["Pick the directory in the scope bar.", "Fill the Directory Details record once; blank values inherit from the network.", "Add a domain or subdomain and press Verify; create or brand a network above.", "In Event provider feeds pick a directory, Load feeds, then Save a re-pointed feed (city, state, radius) or Delete it."]}, "plans": {"about": "Plan tiers, whose subscription is on which tier, and the Stripe/PayPal credentials that actually charge.", "steps": ["Edit a tier's price and limits, then Save.", "Assign a business to a tier in Plan Subscriptions \u2014 each row there has Save and Remove.", "Save the Stripe/PayPal keys in Payment Gateways; the receiver URL shown is the one providers call."]}, "email": {"about": "SMTP/email identity, templates, campaigns, subscribers and audience lists.", "steps": ["Save the sending identity in Email / SMTP and press Test send.", "Build a template, then a campaign that uses it.", "Subscribers and Audience Lists hold the recipients."]}, "analytics": {"about": "Demand curves, rollups and exports, plus the call log and tracking numbers.", "steps": ["Pick a date range and directory scope, then Load.", "Use Export for the raw rows.", "Calls shows per-directory and platform call logs; numbers are provisioned by the provider."]}, "ads": {"about": "The six standard ad slots per directory, their earnings and creatives, sponsor bookings, and reader polls.", "steps": ["Pick a directory to see its ad zones and set price/status.", "Load revenue and creatives for the slots sold.", "Approve a booking or close a poll from its row.", "The Sponsored Listings card lists every paid slot: Pause, Activate or Delete a sponsorship from its row."]}, "operator": {"about": "Sign in AS a customer to reproduce a support issue (1-hour scoped token), and edit the legal pages and site configuration.", "steps": ["Press Refresh in Support Sessions and pick a customer to enter.", "Edit legal pages per directory and save.", "Site Config holds the public site's single-row settings."]}, "webhooks": {"about": "Operator API keys and webhooks, the CoreSwift connection per network/directory, and entity sync.", "steps": ["Create an API key and copy it once (it is not shown again).", "Add a webhook URL and secret; deliveries and failures are listed below.", "Link CoreSwift from Connection; the link is probed before it saves."]}, "seo": {"about": "Sitemaps, search-engine submission, services/locations, programmatic pages, topics, blog templates, newsletters, landing pages and sponsored articles.", "steps": ["Load the sitemap configuration and regenerate after a content change.", "Submit the sitemap to the search engines.", "Use the SEO & Content families to create programmatic pages and templates."]}, "loyalty": {"about": "Earning rates (points per redemption / check-in / visit), tiers, badges and the loyalty messaging rules.", "steps": ["Pick the directory and set the earning rates, then Save.", "Add tiers and badges.", "ZaarCash Messaging controls the messages sent on each trigger."]}, "branding": {"about": "The homepage sections, featured listings and the site's own branding copy.", "steps": ["Pick the scope (network or directory).", "Toggle and order the homepage sections.", "Add featured listings and save; the public homepage updates."]}, "rewards": {"about": "The referral programme and the reward granted at signup.", "steps": ["Set the referral reward and save.", "Choose the signup reward and its conditions.", "Verify or reject a pending reward claim from its row."]}, "transfers": {"about": "Move a listing or directory to another owner with an explicit fee and audit trail.", "steps": ["Press \uff0b New transfer and pick host, target and fee.", "The recipient accepts or declines.", "Every step is listed in the audit table below."]}, "data": {"about": "Enrichment cycles, the Places/Yelp lookup and verification queue, and the complete per-entity export.", "steps": ["Run an enrichment cycle or schedule its cadence.", "Look a business up and send it to the verification queue.", "Use Complete Export to download every entity as CSV/JSON."]}, "submissions": {"about": "Businesses the public submitted for listing, and the reviews waiting for moderation.", "steps": ["Open the Submission Queue and review one row at a time.", "Approve to publish or reject with a reason.", "Reviews shows every pending review; approve or reject it."]}, "cities": {"about": "Satellite towns under a directory, and every per-city dataset in one filterable list.", "steps": ["Pick the network/city scope in the context bar.", "Add a satellite town and approve it to make its page live.", "Network Management lists counts and entities for the chosen scope."]}, "categories": {"about": "The template_categories taxonomy used by listings and the onboarding questionnaire.", "steps": ["Load the industry list.", "Add or rename a category and save.", "Reorder or delete a category that is not in use."]}, "responses": {"about": "Build the questionnaire a business fills in, and read every answer it produced.", "steps": ["Switch to the Builder tab and add questions.", "Publish a draft when it is ready.", "Responses lists submissions; open one to read the answers."]}, "blog": {"about": "Content-decay detection, internal-link suggestions, AEO scores, schema markup, publishing guardrails and business facts for the blog.", "steps": ["Pick the directory and run a check.", "Review the suggestions and apply the ones you want.", "Guardrails set the editorial rules every post must pass.", "Business facts rows have Edit and Delete; the Internal Links tab has a Remove-an-existing-link card; the Community posts tab opens any published community post."]}, "suppliers": {"about": "Internal-only supplier sourcing: search, save a prospect, track outreach and convert to a live supplier.", "steps": ["Search the enrichment source by category and city.", "Save a candidate as an internal prospect (never public).", "Convert it to a live supplier when it agrees \u2014 the same record, never a duplicate."]}};
window.MDAdmin.guides["tracked-links"] = {"about": "Short, trackable links with UTM tags and click analytics — the demand-analytics 'automatic tracking' surface. Create a link, share its /l/ short URL on any directory's public domain, then read back clicks, referrers and devices here.", "steps": ["Enter a name and destination URL, add optional UTM tags, then press ＋ Create link.", "Copy the /l/ short link shown and use it in your marketing.", "Press 📈 Stats on any link to read its clicks, top referrers and device breakdown.", "Press ✏️ Edit to change or pause a link, 🗑 Delete to remove it and its click history."]};
window.MDAdmin.guides["library"] = {"about": "The Legal tab holds each directory's privacy policy, terms of service and listing rules, stored once. A listing or deal inherits the directory default; editing the default updates every item still pointing at it, with no redeploy. A blank body falls back to the network default.", "steps": ["Pick the directory from the drop-down — its three documents load.", "Press ✏️ Edit on a document, set the title, body and optional acknowledgement line, then Save.", "The version increments and every listing or deal still pointing at the default now shows the new text."]};
window.MDAdmin.guides["loyalty-bank"] = {"about": "The ZaarCash loyalty programme. Choose the mode once (ZaarHub runs the Reward Bank — businesses only track points, the directory pays rewards). The Reward Bank is the inventory; Loyalty Rewards is the per-directory shelf where you set each reward's point price; badges are uploaded per tier.", "steps": ["Set the loyalty mode for a directory — this is locked in, not a casual switch.", "In the Reward Bank, verify each certificate exists in your member account before it goes live.", "On the Loyalty Rewards shelf, pick bank items and set the point price each costs in this directory.", "Upload the directory's three badges, then use the Businesses and Customers lists to watch who earns and redeems."]};
window.MDAdmin.guides["franchise-blocklist"] = {"about": "Chain and franchise names excluded from public listings across the whole platform - the no-big-chains guardrail. Adding a name blocks it immediately (no code release) and applies to every city. A single word matches a whole word only (so 'mobil' never blocks 'Mobile Grooming'); a phrase like 'burger king' matches as a substring.", "steps": ["Type a chain name and press + Add to blocklist - it takes effect at once.", "A flagged chain is hidden from the city page, search and the app; the existing listings were already cleaned, so adding a name here stops future ones from appearing.", "Press Remove to un-block a name."]};
/* Core: session, API, theme, toasts, nav — the only things the shell owns. */
var API_BASE = '/api/v1';

var token = localStorage.getItem('md_admin_token') || null;

var user = JSON.parse(localStorage.getItem('md_admin_user') || 'null');

var loginPage = document.getElementById('login-page');

var dashPage = document.getElementById('dashboard-page');

var loginForm = document.getElementById('login-form');

var loginError = document.getElementById('login-error');

var loginSubmit = document.getElementById('login-submit');

var loginSpinner = document.getElementById('login-spinner');

var loginText = document.getElementById('login-text');

var headerUser = document.getElementById('header-user');

var signoutBtn = document.getElementById('signout-btn');

// Theme (fleet rule 2026-12-15): the day/night toggle lives on PUBLIC pages only —
// not in this console, and never in the sidebar. The <head> boot script already set
// data-theme before any paint (no flash) from a stored choice or prefers-color-scheme.


var toast = document.getElementById('toast');

var toastMsg = document.getElementById('toast-msg');

function apiFetch(method, path, body) {
      var headers = { 'Content-Type': 'application/json' };
      var authToken = token || localStorage.getItem('md_admin_token');
      if (authToken) headers['Authorization'] = 'Bearer ' + authToken;
      var opts = { method: method, headers: headers };
      if (body) opts.body = JSON.stringify(body);
      return fetch(API_BASE + path, opts).then(function (res) {
        if (res.status === 204) return null;
        return res.json().then(function (data) {
          if (!res.ok) {
            // AppError serialises as {"error":true,"message":"<text>","code":N}: the human text is
            // in `message`, and `error` is only a boolean flag. Reading `error` first threw
            // Error(true) and hid every server message (e.g. a refused placeholder) from the panel.
            var msg = (typeof data.message === 'string' && data.message) ||
                      (typeof data.error === 'string' && data.error) ||
                      ('Request failed (' + res.status + ')');
            throw new Error(msg);
          }
          return data;
        });
      });
    }

function apiGet(path) { return apiFetch('GET', path); }

// t_3d52de1a — the rest of the transport family. The split folded module code that calls
// apiPost/apiPut/apiPatch/apiDelete, but only apiGet/apiFetch existed in the shell, so every
// write control in those modules threw "apiPut is not defined" at runtime while the census
// (which reads the call site statically) counted it as wired. Defined here, once.
function apiPost(path, body) { return apiFetch('POST', path, body); }

function apiPut(path, body) { return apiFetch('PUT', path, body); }

function apiPatch(path, body) { return apiFetch('PATCH', path, body); }

function apiDelete(path) { return apiFetch('DELETE', path); }

MDAdmin.queue(function () {
window.__pgLoad = loadPaymentGateways;
});

MDAdmin.queue(function () {
window.__pgSave = pgSave;
});

MDAdmin.queue(function () {
window.__pgDelete = pgDelete;
});

MDAdmin.queue(function () {
window.__pgTypeChanged = pgTypeChanged;
});

MDAdmin.queue(function () {
// ── Console nav (fleet rule 2026-12-15, corrected 2026-12-15) ─────────────────
// Level switcher: the platform operator (super_admin) sees [Network | Directory];
// everyone else never sees the toggle and stays on the Directory level
// (network-level routes stay refused server-side by operator_guard regardless of
// what the menu shows).
var __isSuperAdmin = !!(user && user.role === 'super_admin');
var switcher = document.getElementById('mode-switcher');
var netNav = document.getElementById('nav-network');
var dirNav = document.getElementById('nav-directory');

function __mdSetMode(mode) {
  if (switcher) {
    switcher.querySelectorAll('button').forEach(function (b) {
      b.classList.toggle('active', b.getAttribute('data-mode') === mode);
    });
  }
  if (netNav) netNav.classList.toggle('hidden', mode !== 'network');
  if (dirNav) dirNav.classList.toggle('hidden', mode !== 'directory');
}
window.__mdSetMode = __mdSetMode;

if (switcher) {
  if (__isSuperAdmin) {
    switcher.style.display = 'flex';
    switcher.addEventListener('click', function (ev) {
      var b = ev.target.closest ? ev.target.closest('button[data-mode]') : null;
      if (!b) return;
      __mdSetMode(b.getAttribute('data-mode'));
    });
  } else {
    switcher.style.display = 'none';
  }
}
__mdSetMode(__isSuperAdmin ? 'network' : 'directory');

// Accordion: collapsed by default; the group holding the active section is open.
function __mdOpenGroup(name) {
  document.querySelectorAll('#admin-nav .nav-group').forEach(function (g) {
    var open = g.getAttribute('data-group') === name;
    g.classList.toggle('open', open);
    var body = g.querySelector('.nav-group-body');
    if (body) body.classList.toggle('hidden', !open);
  });
}
window.__mdOpenGroup = __mdOpenGroup;

document.querySelectorAll('#admin-nav .nav-group').forEach(function (g) {
  var head = g.querySelector('.nav-group-head');
  if (!head) return;
  head.addEventListener('click', function () {
    var name = g.getAttribute('data-group');
    var wasOpen = g.classList.contains('open');
    document.querySelectorAll('#admin-nav .nav-group').forEach(function (x) {
      x.classList.remove('open');
      var b = x.querySelector('.nav-group-body');
      if (b) b.classList.add('hidden');
    });
    if (!wasOpen) __mdOpenGroup(name);
  });
});

// Clicking any tab scrolls the page to the TOP, then the section into view, and
// the accordion group owning that section becomes the open (active) group.
document.addEventListener('click', function (ev) {
  var a = ev.target.closest ? ev.target.closest('#admin-nav a[href^="#"]') : null;
  if (!a) return;
  var target = document.querySelector(a.getAttribute('href'));
  if (!target) return;
  ev.preventDefault();
  window.scrollTo({ top: 0, behavior: 'auto' });
  target.scrollIntoView({ behavior: 'smooth', block: 'start' });
  document.querySelectorAll('#admin-nav a').forEach(function (x) { x.classList.remove('active'); });
  a.classList.add('active');
  var group = a.closest('.nav-group');
  if (group) __mdOpenGroup(group.getAttribute('data-group'));
});
});

var toastTimer;

function showToast(msg, type) {
      toastMsg.textContent = msg;
      toast.className = 'toast ' + (type || '') + ' show';
      clearTimeout(toastTimer);
      toastTimer = setTimeout(function () { toast.classList.remove('show'); }, 3000);
    }

function setAuth(t, u) {
      token = t;
      user = u;
      __mdSsoDone = true;
      localStorage.setItem('md_admin_token', t);
      localStorage.setItem('md_admin_user', JSON.stringify(u));
      headerUser.textContent = u.email || u.name || 'User';
    }

function clearAuth() {
      token = null;
      user = null;
      localStorage.removeItem('md_admin_token');
      localStorage.removeItem('md_admin_user');
    }

// Fleet single sign-on (kanban t_c0c153f8): nginx verified the shared mcontrol.fyi session for
// this request and forwards the identity; trade it for this console's own token.
//
// Several admin modules run their FIRST fetch at script load (blog's AEO report + decay scan,
// operator's legal pages, analytics, branding, loyalty, plans …) — before boot.js got to run the
// exchange. Those requests left without an Authorization header and 401'd at boot (measured: 14
// 401s in Chromium). GATE: the exchange starts at shell load and `window.fetch` holds every
// /api/ call until it settles, then injects the fresh bearer token if the caller built its
// headers before the token existed. Public calls just see the ~100 ms wait; with no fleet
// session the gate resolves "not signed in" and boot.js shows the login form as before.
var __mdSsoDone = !!(token || (function () { try { return localStorage.getItem('md_admin_token'); } catch (e) { return null; } })());
var __mdNativeFetch = window.fetch.bind(window);
var __mdSsoPromise = null;

function mdSsoExchange() {
      if (__mdSsoPromise) return __mdSsoPromise;
      __mdSsoPromise = __mdNativeFetch(API_BASE + '/auth/sso', {
        method: 'POST', headers: { 'Content-Type': 'application/json' }
      }).then(function (res) {
        if (!res.ok) throw new Error('sso ' + res.status);
        return res.json();
      }).then(function (data) {
        setAuth(data.token || data.access_token, data.user || {});
        return true;
      }).catch(function () { return false; });
      return __mdSsoPromise;
    }

if (!__mdSsoDone) mdSsoExchange();
window.fetch = function (input, init) {
      var url = typeof input === 'string' ? input : ((input && input.url) || '');
      var wait = (!__mdSsoDone && __mdSsoPromise && url.indexOf('/auth/sso') === -1)
        ? __mdSsoPromise
        : Promise.resolve();
      return wait.then(function () {
        // A few modules build header-less fetches (branding's own wrapper only matches URLs that
        // START with /api/v1, which the subfolder rewrite turns into /directory/api/v1) — add the
        // console token whenever the call goes to the API and no Authorization is present.
        var tok = token;
        try { tok = tok || localStorage.getItem('md_admin_token'); } catch (e) {}
        if (tok && url.indexOf('/api/v1') !== -1) {
          var nh = Object.assign({}, init || {});
          var h = nh.headers;
          var has = h ? ((typeof h.has === 'function') ? h.has('Authorization')
            : Object.keys(h).some(function (k) { return k.toLowerCase() === 'authorization'; })) : false;
          if (!has) {
            if (h && typeof Headers !== 'undefined' && h instanceof Headers) {
              var hh = new Headers(h);
              hh.set('Authorization', 'Bearer ' + tok);
              nh.headers = hh;
            } else {
              var ho = {};
              if (h) Object.keys(h).forEach(function (k) { ho[k] = h[k]; });
              ho['Authorization'] = 'Bearer ' + tok;
              nh.headers = ho;
            }
            init = nh;
          }
        }
        return __mdNativeFetch(input, init);
      });
    };
window.mdSsoExchange = mdSsoExchange;

function trySsoLogin() {
      return mdSsoExchange().then(function (ok) {
        if (ok) showDashboard();
        return ok;
      });
    }

function showLogin() {
      loginPage.classList.remove('hidden');
      dashPage.classList.add('hidden');
    }

function showDashboard() {
      loginPage.classList.add('hidden');
      dashPage.classList.remove('hidden');
      headerUser.textContent = user ? (user.email || user.name || 'User') : 'User';
      if (window.MDContextBar) window.MDContextBar.init({ mount: '#dashboard-page', after: '.header' });
      loadDirectories();
      // 📊 Platform dashboard stats (B91/B117 gap #6) — reviews + domain mappings from the
      // operator-guarded /dashboard/stats endpoint that nothing called before.
      loadPlatformStats();
      loadProviderKeys();
      loadEmailServiceStatus();
      loadEmailSettingsDirectories();
      // Re-scope the email picker when the console switches network/city, so the card always shows
      // the right mail identity (network-wide on a network scope).
      document.addEventListener('md-context-change', function () { loadEmailSettingsDirectories(); });
      ddInit();
      loadAdZones();
      loadSubmissions();
      // ⭐ Reviews moderation (card B123) — the approve/reject routes had no caller.
      loadReviewModeration();
      // Round 8: the three capabilities that had a live backend and no UI.
      // loadEmailTemplates() also populates the campaign template picker, so run it first.
      loadEmailTemplates();
      loadEmailCampaigns();
      loadScraperProviders();
      // 🧩 API Access & Webhooks (B91/B117 gap #4) — operator-only api_keys + webhooks UI.
      loadApiAccess();
      // 🔌 CoreSwift Connection (B67 / B91/B117 gap #5) — link ONE CoreSwift account per
      // network or directory. The handlers/routes existed with no panel control until now.
      loadCoreSwiftConnection();
      // 📰 Sponsored & SEO Articles (B91/B117 gap #2) — the article engine's operator surface.
      window.__artLoad();
      // 🗺 Sitemap config (priority / change frequency / auto-generate + regenerate).
      loadSitemapConfigs();
      // 🏘 Satellite towns (W30) — one tab per town; approval is what makes a town page live.
      loadSatelliteTowns();
      // 🔎 Search-engine submission (B91/B117 gap #10) — ping/schedule the sitemap.
      loadSubmission();
      // Round 11 / T1: demand analytics card (filters, matrix, chart, exports).
      loadDemandAnalytics();
      // 🔗 Tracked Links (t_2bfb4cc2): short/UTM links + click analytics — the backend CRUD and
      // public /l/ redirect had no purpose-built screen until now.
      loadTrackedLinks();
      // Round 11 / T3: clearinghouse settlement card (settings, preview, run, statements).
      loadClearinghouse();
      // Round 11 / T2: ownership transfers card (create, list, accept/decline, audit).
      loadTransfers();
      // Round 11 / T4: enrichment cycle card (cadence, provider, run now, logs).
      loadDataEnrichment();
      // 🧪 Data Company (B91/B117 gap #9): Places/Yelp lookup, verification queue, bulk export.
      loadDataCompany();
      // Loyalty programme rates (points per redemption / check-in / visit) — native earning.
      loadLoyaltyPrograms();
      // 🏭 Industry taxonomy — the template_categories list, editable with no SQL.
      icLoad();
      // B65: the onboarding questionnaire builder + responses view.
      obInit();
      // ⭐ Best of — CoreSwift dispatch doors (Builds' lane): 15 niches, subcontractors,
      // dispatch queue. Loaded last so the directory picker reflects the settled scope.
      if (typeof loadDispatchBestOf === 'function') loadDispatchBestOf();
      // 🧩 SEO & content families (t_f3d857e1): services/locations, programmatic pages,
      // topics/authors, seo settings+schema+fallbacks, repurpose/internal links,
      // blog templates + generation, newsletters, landing pages.
      scInit();
    }

MDAdmin.queue(function () {
loginForm.addEventListener('submit', function (e) {
      e.preventDefault();
      loginError.classList.add('hidden');
      loginSubmit.disabled = true;
      loginSpinner.classList.remove('hidden');
      loginText.textContent = 'Signing in...';

      var email = document.getElementById('login-email').value;
      var password = document.getElementById('login-password').value;

      apiPost('/auth/login', { email: email, password: password })
        .then(function (data) {
          setAuth(data.token || data.access_token, data.user || { email: email });
          showToast('Signed in successfully', 'success');
          showDashboard();
        })
        .catch(function (err) {
          loginError.textContent = err.message || 'Invalid credentials. Please try again.';
          loginError.classList.remove('hidden');
        })
        .finally(function () {
          loginSubmit.disabled = false;
          loginSpinner.classList.add('hidden');
          loginText.textContent = 'Sign In';
        });
    });
});

MDAdmin.queue(function () {
signoutBtn.addEventListener('click', function () {
      clearAuth();
      showToast('Signed out', 'success');
      showLogin();
    });
});

function ctxRenderGrid() {
      if (typeof renderDirectories !== 'function') return;
      // The directory GALLERY always lists every directory (standalone + network members)
      // so we can see and pick between them. The context bar scopes the per-directory
      // modules below; it never hides directories from the gallery.
      var full = (typeof directories !== 'undefined' && directories.length)
        ? directories
        : ((window.MDContextBar && window.MDContextBar.state) ? window.MDContextBar.state.dirs : []);
      renderDirectories(full);
    }
