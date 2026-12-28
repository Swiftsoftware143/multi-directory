/* Module: businesses — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("businesses", "      <!-- B2B Feature Toggles -->\n      <div class=\"feature-card\" id=\"b2b-features-section\">\n        <h3>B2B Feature Toggles</h3>\n        <p class=\"feature-subtitle\">Enable or disable B2B marketplace features globally (uses first active directory's config).</p>\n        <div class=\"feature-grid\">\n          <div class=\"feature-item\">\n            <div class=\"feature-label\">\n              B2B Marketplace\n              <small>Product browsing, supplier detail pages</small>\n            </div>\n            <label class=\"toggle-switch\">\n              <input type=\"checkbox\" id=\"toggle-b2b-marketplace\" checked>\n              <span class=\"toggle-slider\"></span>\n            </label>\n          </div>\n          <div class=\"feature-item\">\n            <div class=\"feature-label\">\n              B2B Orders\n              <small>Product CRUD, orders, supplier stats, import/export</small>\n            </div>\n            <label class=\"toggle-switch\">\n              <input type=\"checkbox\" id=\"toggle-b2b-orders\" checked>\n              <span class=\"toggle-slider\"></span>\n            </label>\n          </div>\n          <div class=\"feature-item\">\n            <div class=\"feature-label\">\n              B2B Messages\n              <small>Business-to-business messaging</small>\n            </div>\n            <label class=\"toggle-switch\">\n              <input type=\"checkbox\" id=\"toggle-b2b-messages\" checked>\n              <span class=\"toggle-slider\"></span>\n            </label>\n          </div>\n          <div class=\"feature-item\">\n            <div class=\"feature-label\">\n              B2B Supplier Discovery\n              <small>Supplier search/filter, delivery area matching</small>\n            </div>\n            <label class=\"toggle-switch\">\n              <input type=\"checkbox\" id=\"toggle-b2b-discover\" checked>\n              <span class=\"toggle-slider\"></span>\n            </label>\n          </div>\n        </div>\n        <div class=\"feature-save-row\">\n          <button class=\"btn btn-accent btn-save\" id=\"save-b2b-features\">\n            <span id=\"save-b2b-text\">Save B2B Toggles</span>\n          </button>\n          <span class=\"feature-status\" id=\"b2b-save-status\">\u2713 Saved</span>\n        </div>\n      </div>\n\n      <!-- \ud83c\udf81 Deals (card B91 / B117 gap #7) \u2014 src/handlers/deals.rs carries a full CRUD API\n           (create/update/claim/redeem) and the public featured feed (/deals/featured), yet the\n           admin panel had NO control over a single deal: which are live and which two flags put\n           one in the spotlight (featured = this directory's featured feed; zaarhub_featured = the\n           network-wide spotlight on the homepage). Businesses set these from their own portal; the\n           operator could not. This is that control. -->\n      <div class=\"feature-card\" id=\"deals-section\">\n        <h3>\ud83c\udf81 Deals\n          <span class=\"pk-badge pk-missing\" id=\"dl-badge\" style=\"float:right\">loading\u2026</span>\n        </h3>\n        <p class=\"feature-subtitle\">Every deal across all directories. Flip the two spotlight flags here \u2014 <b>Featured</b> puts a deal in its directory's featured feed (<code>/deals/featured</code>); <b>ZaarHub</b> lifts it into the network-wide spotlight on the homepage. Operator-only; changes take effect immediately. <b>Runs</b> is the deal's own dates \u2014 a deal only reaches a shopper while those dates cover today, so an expired deal needs <b>Renew 30 days</b> before any flag does anything.</p>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:10px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:1;min-width:220px\">Filter\n            <input class=\"pk-input\" id=\"dl-q\" placeholder=\"Filter by deal title\u2026\" oninput=\"window.__dlRender()\"></label>\n          <label style=\"font-size:.75rem;display:flex;align-items:center;gap:6px\"><input type=\"checkbox\" id=\"dl-only-featured\" onchange=\"window.__dlRender()\"> only spotlighted</label>\n          <button class=\"btn btn-ghost btn-sm\" onclick=\"window.__dlLoad()\">\u21bb Refresh</button>\n        </div>\n        <div id=\"dl-list\"></div>\n        <div class=\"feature-status\" id=\"dl-status\"></div>\n      </div>", 'main');
MDAdmin.inject("businesses", "  <!-- ===== Businesses: directory listings AND claimed businesses in ONE tab (kanban B73) =====\n       David (2026-09-29): one list of the business listings AND the businesses that\n       claimed their listing, told apart and filterable, with the record's CoreSwift\n       sync state once the CRM is connected. -->\n  <div style=\"max-width:1200px;margin:24px auto;padding:0 24px\">\n    <div class=\"feature-card\" id=\"businesses-section\">\n      <h3>\ud83c\udfe2 Businesses</h3>\n      <p class=\"feature-subtitle\">Every business listing <b>and</b> every claimed business in one place. Filter <b>claimed</b> vs <b>unclaimed</b>, scope by network/city in the context bar above, and see each record's CoreSwift sync state.</p>\n      <div class=\"pk-controls\" style=\"margin:10px 0;display:flex;flex-wrap:wrap;gap:10px;align-items:flex-end\">\n        <div class=\"em-field\"><label>Show</label>\n          <select id=\"bz-claim\">\n            <option value=\"all\">All businesses</option>\n            <option value=\"claimed\">Claimed \u2014 owner controls the record</option>\n            <option value=\"unclaimed\">Unclaimed \u2014 directory listing</option>\n          </select>\n        </div>\n        <div class=\"em-field\"><label>Type</label>\n          <select id=\"bz-kind\">\n            <option value=\"all\">Business owners + suppliers</option>\n            <option value=\"owner\">Business owners only</option>\n            <option value=\"supplier\">Suppliers only</option>\n          </select>\n        </div>\n        <div class=\"em-field\"><label>Lifecycle</label>\n          <select id=\"bz-lifecycle\">\n            <option value=\"all\">All (published + hidden)</option>\n            <option value=\"active\">Published only</option>\n            <option value=\"hidden\">Hidden \u2014 drafts + prospects</option>\n            <option value=\"draft\">Drafts</option>\n            <option value=\"prospect\">Prospects</option>\n          </select>\n        </div>\n        <div class=\"em-field\"><label>Search</label>\n          <input id=\"bz-q\" placeholder=\"business or owner name, owner email\u2026\">\n        </div>\n        <button class=\"btn btn-accent btn-sm\" type=\"button\" id=\"bz-load\">Load</button>\n        <span class=\"feature-status\" id=\"bz-status\"></span>\n      </div>\n      <p class=\"feature-subtitle\" id=\"bz-summary\">\u2014</p>\n      <div id=\"bz-rows\" style=\"overflow:auto\"></div>\n      <!-- Card B90 availability indicator: weekly-hours editor (operator, no SQL). \"Open now\"\n           on the public listing is computed in this timezone. -->\n      <div id=\"bz-hours-modal\" style=\"display:none;position:fixed;inset:0;background:rgba(0,0,0,.5);z-index:9999;align-items:center;justify-content:center\">\n        <div class=\"feature-card\" style=\"background:#fff;max-width:560px;width:100%;max-height:90vh;overflow:auto;margin:24px\">\n          <h3>\ud83d\udd50 Opening hours <span id=\"bz-hours-who\" style=\"font-weight:400;opacity:.7\"></span></h3>\n          <p class=\"feature-subtitle\">Set the days this business is open. The listing shows a live <b>Open now / Closed</b> badge to visitors, and the weekly schedule below it. Leave a day unchecked to mark it closed.</p>\n          <div class=\"em-field\"><label>Time zone</label>\n            <input id=\"bz-hours-tz\" value=\"America/New_York\" placeholder=\"America/New_York\">\n            <small style=\"opacity:.7\">Used only to work out \u201cOpen now\u201d. Keep <b>America/New_York</b> unless the business is in another time zone.</small>\n          </div>\n          <table style=\"width:100%;border-collapse:collapse;margin-top:12px\" id=\"bz-hours-table\"></table>\n          <div style=\"display:flex;gap:8px;justify-content:flex-end;margin-top:16px;flex-wrap:wrap\">\n            <button class=\"btn btn-ghost btn-sm\" type=\"button\" data-hours-cancel>Cancel</button>\n            <button class=\"btn btn-ghost btn-sm\" type=\"button\" data-hours-clear>Clear hours</button>\n            <button class=\"btn btn-accent btn-sm\" type=\"button\" data-hours-save>Save hours</button>\n          </div>\n          <span class=\"feature-status\" id=\"bz-hours-status\"></span>\n        </div>\n      </div>\n    </div>\n\n    <!-- Card B90 response-time indicator: operator-set \"typically responds\" note (no SQL). -->\n    <div id=\"bz-rt-modal\" style=\"display:none;position:fixed;inset:0;background:rgba(0,0,0,.5);z-index:9999;align-items:center;justify-content:center\">\n      <div class=\"feature-card\" style=\"background:#fff;max-width:520px;width:100%;margin:24px\">\n        <h3>\u26a1 Typical response time <span id=\"bz-rt-who\" style=\"font-weight:400;opacity:.7\"></span></h3>\n        <p class=\"feature-subtitle\">A short, plain-English note shown to visitors on the listing, for example <b>usually responds within an hour</b>. Press \u201cClear\u201d to remove the badge.</p>\n        <div class=\"em-field\"><label>Response time</label>\n          <input id=\"bz-rt-value\" maxlength=\"120\" placeholder=\"usually responds within an hour\">\n          <small style=\"opacity:.7\">120 characters or fewer. Shown on the listing as \u201c\u26a1 Typically responds \u2026\u201d.</small>\n        </div>\n        <div style=\"display:flex;gap:8px;justify-content:flex-end;margin-top:16px;flex-wrap:wrap\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" data-rt-cancel>Cancel</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" data-rt-clear>Clear</button>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" data-rt-save>Save</button>\n        </div>\n        <span class=\"feature-status\" id=\"bz-rt-status\"></span>\n      </div>\n    </div>\n\n    <!-- Satellite cities (t_5306e167): a paid business's home + satellite/secondary-office cities.\n         Auto by default (written when a subscription activates); this panel edits by exception. -->\n    <div id=\"bz-cities-modal\" style=\"display:none;position:fixed;inset:0;background:rgba(0,0,0,.5);z-index:9999;align-items:center;justify-content:center\">\n      <div class=\"feature-card\" style=\"background:#fff;max-width:560px;width:100%;margin:24px\">\n        <h3>\ud83c\udf06 Cities <span id=\"bz-cities-who\" style=\"font-weight:400;opacity:.7\"></span></h3>\n        <p class=\"feature-subtitle\">Home city + the cities this business appears in. <b>Satellite</b> = the plan's marketing reach (capped). A <b>secondary office</b> is a real branch \u2014 it never counts against the cap and is never removed by lapse. Written automatically when a subscription goes active; add or remove individual cities here by exception.</p>\n        <div id=\"bz-cities-plan\" style=\"font-size:.8rem;margin-bottom:10px\"></div>\n        <div id=\"bz-cities-list\" style=\"max-height:260px;overflow:auto;margin-bottom:10px\"></div>\n        <div style=\"display:flex;gap:8px;align-items:center;flex-wrap:wrap;border-top:1px solid #eee;padding-top:10px\">\n          <select id=\"bz-cities-add-dir\" style=\"flex:1;min-width:170px\"></select>\n          <select id=\"bz-cities-add-type\" style=\"width:170px\">\n            <option value=\"satellite\">Satellite (plan)</option>\n            <option value=\"secondary_office\">Secondary office (real)</option>\n          </select>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" data-cities-add>+ Add</button>\n        </div>\n        <div style=\"display:flex;gap:8px;justify-content:flex-end;margin-top:12px\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" data-cities-close>Close</button>\n        </div>\n        <span class=\"feature-status\" id=\"bz-cities-status\"></span>\n      </div>\n    </div>\n\n    <!-- \ud83c\udfec Suppliers / B2B (kanban B51) \u2014 the second front, visible and moderatable.\n         Suppliers are businesses tagged with a supplier business_type (farm / distributor /\n         wholesaler / manufacturer / association / supplier). This is visibility + moderation\n         ONLY \u2014 no sourcing (suppliers self-register), per David 2026-09-22. -->\n    <div class=\"feature-card\" id=\"b2b-admin-section\">\n      <h3>\ud83c\udfec Suppliers / B2B\n        <span class=\"pk-badge pk-missing\" id=\"sb-badge\" style=\"float:right\">loading\u2026</span>\n      </h3>\n      <p class=\"feature-subtitle\">The <b>second front</b>: businesses that signed up for B2B. See who participates with their product and order volume, open one for its products and orders, and moderate \u2014 <b>suspend</b> a supplier or <b>remove</b> a product. Sourcing is deliberately not here: suppliers arrive by self-registration, so consent holds.</p>\n      <div class=\"pk-controls\" style=\"margin:10px 0;display:flex;flex-wrap:wrap;gap:10px;align-items:flex-end\">\n        <div class=\"em-field\"><label>Show</label>\n          <select id=\"sb-status\">\n            <option value=\"all\">All suppliers</option>\n            <option value=\"active\">Active</option>\n            <option value=\"suspended\">Suspended</option>\n          </select>\n        </div>\n        <div class=\"em-field\"><label>Type</label>\n          <select id=\"sb-type\">\n            <option value=\"\">All types</option>\n            <option value=\"farm\">Farm</option>\n            <option value=\"distributor\">Distributor</option>\n            <option value=\"wholesaler\">Wholesaler</option>\n            <option value=\"manufacturer\">Manufacturer</option>\n            <option value=\"association\">Association</option>\n            <option value=\"supplier\">Supplier</option>\n          </select>\n        </div>\n        <div class=\"em-field\"><label>Search</label>\n          <input id=\"sb-q\" placeholder=\"supplier name\u2026\">\n        </div>\n        <button class=\"btn btn-accent btn-sm\" type=\"button\" id=\"sb-load\">Load</button>\n        <span class=\"feature-status\" id=\"sb-status-line\"></span>\n      </div>\n      <p class=\"feature-subtitle\" id=\"sb-summary\">\u2014</p>\n      <div id=\"sb-rows\" style=\"overflow:auto\"></div>\n\n      <div id=\"sb-detail\" class=\"hidden\" style=\"margin-top:16px;border-top:1px solid var(--border,#1e2a3a);padding-top:14px\"></div>\n\n      <div style=\"margin-top:18px;border-top:1px solid var(--border,#1e2a3a);padding-top:14px\">\n        <label style=\"font-size:.82rem;font-weight:600;display:block\">\ud83d\udce5 Shared-lead queue\n          <span class=\"feature-status\" id=\"sl-status\" style=\"float:right\"></span>\n        </label>\n        <p class=\"feature-subtitle\" style=\"margin:4px 0 8px\">Leads businesses have shared with the network. Visibility for the operator; claiming stays in the supplier portal.</p>\n        <div class=\"pk-controls\" style=\"margin:6px 0 10px;display:flex;gap:10px;align-items:flex-end\">\n          <div class=\"em-field\"><label>Status</label>\n            <select id=\"sl-filter\">\n              <option value=\"all\">All</option>\n              <option value=\"available\">Available</option>\n              <option value=\"claimed\">Claimed</option>\n              <option value=\"expired\">Expired</option>\n            </select>\n          </div>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" id=\"sl-load\">Load leads</button>\n        </div>\n        <div id=\"sl-rows\" style=\"overflow:auto\"></div>\n      </div>\n    </div>\n  </div>", 'tail');

MDAdmin.queue(function () {
window.__mdOpenActivateModal = mdOpenActivateModal;
});

var b2bToggles = {
      'b2b_marketplace': document.getElementById('toggle-b2b-marketplace'),
      'b2b_orders': document.getElementById('toggle-b2b-orders'),
      'b2b_messages': document.getElementById('toggle-b2b-messages'),
      'b2b_discover': document.getElementById('toggle-b2b-discover')
    };

function loadB2bFeatures() {
      // Get first active directory's ID from the loaded directories
      var activeDir = null;
      if (Array.isArray(directories)) {
        for (var i = 0; i < directories.length; i++) {
          if (directories[i].is_active !== false) {
            activeDir = directories[i];
            break;
          }
        }
      }
      if (!activeDir || !activeDir.id) return;

      apiGet('/directories/' + activeDir.id + '/features')
        .then(function (data) {
          var fc = data.feature_config || {};
          Object.keys(b2bToggles).forEach(function (key) {
            var enabled = fc[key] !== undefined ? fc[key] : true;
            b2bToggles[key].checked = enabled;
          });
        })
        .catch(function () {});
    }

MDAdmin.queue(function () {
document.getElementById('save-b2b-features').addEventListener('click', function () {
      var activeDir = null;
      if (Array.isArray(directories)) {
        for (var i = 0; i < directories.length; i++) {
          if (directories[i].is_active !== false) {
            activeDir = directories[i];
            break;
          }
        }
      }
      if (!activeDir || !activeDir.id) {
        showToast('No active directory found. Create a directory first.', 'error');
        return;
      }

      // Build feature_config JSON
      var featureConfig = {};
      Object.keys(b2bToggles).forEach(function (key) {
        featureConfig[key] = b2bToggles[key].checked;
      });

      var btn = document.getElementById('save-b2b-features');
      var text = document.getElementById('save-b2b-text');
      var status = document.getElementById('b2b-save-status');
      btn.disabled = true;
      text.textContent = 'Saving...';
      status.classList.remove('show');

      apiFetch('PUT', '/directories/' + activeDir.id + '/features', { feature_config: featureConfig })
        .then(function (data) {
          showToast('B2B feature toggles saved successfully', 'success');
          status.classList.add('show');
          setTimeout(function () { status.classList.remove('show'); }, 3000);
        })
        .catch(function (err) {
          showToast('Failed to save: ' + (err.message || 'Unknown error'), 'error');
        })
        .finally(function () {
          btn.disabled = false;
          text.textContent = 'Save B2B Toggles';
        });
    });
});

  /* ============================================================
     Businesses card (kanban B73) — the business LISTINGS and the
     CLAIMED businesses in one tab, filterable by claim state, each
     row carrying its CoreSwift sync state. Reads the scope from the
     persistent context bar (MDContextBar).
     ============================================================ */
  (function () {
    var API = '/api/v1';
    function tok() { try { return localStorage.getItem('md_admin_token'); } catch (e) { return null; } }
    function esc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
      });
    }
    function postApi(path) {
      var h = { 'Content-Type': 'application/json' };
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      return fetch(API + path, { method: 'POST', headers: h }).then(function (r) {
        return r.json().then(function (d) {
          if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
          return d;
        });
      });
    }
    function api(path) {
      var h = { 'Content-Type': 'application/json' };
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      return fetch(API + path, { headers: h }).then(function (r) {
        return r.json().then(function (d) {
          if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
          return d;
        });
      });
    }
    function qs(o) {
      var parts = [];
      Object.keys(o).forEach(function (k) {
        if (o[k] != null && o[k] !== '') parts.push(encodeURIComponent(k) + '=' + encodeURIComponent(o[k]));
      });
      return parts.length ? '?' + parts.join('&') : '';
    }
    function scopeParams() {
      var p = {};
      var sc = (window.MDContextBar && window.MDContextBar.scope()) || 'all:';
      if (sc.indexOf('net:') === 0) p.network_id = sc.slice(4);
      else if (sc.indexOf('dir:') === 0) p.directory_id = sc.slice(4);
      return p;
    }
    var SYNC_LABEL = { synced: 'synced', pending: 'pending', error: 'error',
                       not_configured: 'not connected', not_synced: 'not synced' };

    // Card B90 availability indicator: per-row hours cache + the row currently open in the editor.
    var bizHoursCache = {};
    // A one-shot note for #bz-status: set before load(), applied when the refreshed list lands so
    // the reload's own "Loading…"/blank never wipes the outcome the operator must read.
    var bzNote = null;
    // Card B90 response-time indicator: per-row note cache + the row open in the editor.
    var bizRtCache = {};
    var hoursEditing = null;
    var HOURS_DAYS = [['mon', 'Monday'], ['tue', 'Tuesday'], ['wed', 'Wednesday'], ['thu', 'Thursday'], ['fri', 'Friday'], ['sat', 'Saturday'], ['sun', 'Sunday']];

    function load() {
      var el = document.getElementById('bz-rows');
      if (!el) return;
      var p = scopeParams();
      p.claim = document.getElementById('bz-claim').value;
      p.status = document.getElementById('bz-lifecycle').value;
      p.kind = document.getElementById('bz-kind').value;
      var q = document.getElementById('bz-q').value.trim(); if (q) p.q = q;
      p.per_page = 100;
      document.getElementById('bz-status').textContent = 'Loading…';
      api('/admin/businesses' + qs(p)).then(function (d) {
        var c = d.counts || {};
        var conn = d.coreswift_connected
          ? 'CoreSwift: <b>connected</b> — push individual records or a whole directory from the <a href="#entity-sync-section">🔗 CoreSwift Sync</a> section.'
          : 'CoreSwift: <b>not connected</b> — records stay "not synced" until a connection is set up.';
        document.getElementById('bz-summary').innerHTML =
          (c.all || 0) + ' businesses — ' + (c.claimed || 0) + ' claimed, ' +
          (c.unclaimed || 0) + ' unclaimed; ' + (c.published || 0) + ' published, ' +
          (c.drafts || 0) + ' draft, ' + (c.prospects || 0) + ' prospect across the scope. ' + conn;
        var rows = d.rows || [];
        var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.82rem">' +
          '<thead><tr><th>Business</th><th>City</th><th>Directory</th><th>Status</th>' +
          '<th>Owner / account</th><th>Rating</th><th>CoreSwift</th><th></th></tr></thead><tbody>';
        if (!rows.length) html += '<tr><td colspan="8" style="opacity:.6">No businesses in this scope.</td></tr>';
        rows.forEach(function (r) {
          var badge = r.claimed ? '<span class="badge">claimed</span>'
                    : (r.verified ? '<span class="badge">verified</span>' : 'listed');
          // Supplier sign-ups carry a business_type (farm / distributor / wholesaler / …) while a
          // regular business owner is 'local'. Show it so the approval queue is self-explanatory.
          var typeBadge = (r.type && r.type !== 'local')
            ? '<span class="badge" style="background:#6b21a8">' + esc(r.type) + ' supplier</span>'
            : '';
          var lifecycle = String(r.lifecycle || 'active').toLowerCase();
          var isHidden = lifecycle === 'draft' || lifecycle === 'prospect' || r.is_active === false;
          var lcBadge = lifecycle === 'draft'
            ? '<span class="badge" style="background:#7a5c00">draft — hidden</span>'
            : (lifecycle === 'prospect'
              ? '<span class="badge" style="background:#0b5c6b">prospect — hidden</span>'
              : '<span class="badge" style="background:#1b5e20">published</span>');
          var owner = r.owner_name || r.owner_email || '';
          if (r.has_account && !owner) owner = 'linked account';
          if (!r.has_account) owner = '—';
          var sync = '<span class="badge">' + esc(SYNC_LABEL[r.sync_status] || r.sync_status) + '</span>' +
            (r.sync_last_pushed_at ? ' <span style="opacity:.6">' + esc(String(r.sync_last_pushed_at).slice(0, 10)) + '</span>' : '');
          var view = (!isHidden && r.directory_slug)
            ? '<a class="btn btn-ghost btn-sm" target="_blank" rel="noopener" href="/' +
              esc(r.directory_slug) + '/businesses/' + esc(r.slug) + '">View</a>'
            : '';
          var toggle = isHidden
            ? '<button class="btn btn-accent btn-sm" type="button" data-lc-publish="' + esc(r.id) +
              '" data-lc-dir="' + esc(r.directory_slug || '') + '">Publish</button>'
            : '<button class="btn btn-ghost btn-sm" type="button" data-lc-hide="' + esc(r.id) +
              '" data-lc-dir="' + esc(r.directory_slug || '') + '">Hide as draft</button>';
          // Card B82: hand this record to its supplier — mint a one-time completion link.
          var invite = '<button class="btn btn-ghost btn-sm" type="button" data-invite="' +
            esc(r.id) + '" data-invite-name="' + esc(r.name || '') + '">Invite</button>';
          // Card B90: Angie's List-style trust badges (licensed / insured), operator-set.
          var trustBadges = (r.licensed ? '<span class="badge" title="Trade licence verified">🛡 Licensed</span> ' : '') +
                            (r.insured ? '<span class="badge" title="Insurance verified">🛡 Insured</span>' : '');
          // A claim whose email domain did not match the listing waits here for a human: the
          // emailed link only confirms the claimant's address, so ownership is granted by this
          // button (or the claim is dropped and the listing freed) — never by the link alone.
          var claimBadge = (r.claim_id && !r.claim_approved)
            ? '<span class="badge" style="background:#7a4a00">owner pending review</span>'
            : (r.claim_id && r.claim_approved
              ? '<span class="badge" style="background:#1b5e20">owner approved</span>' : '');
          var claimBtns = (r.claim_id && !r.claim_approved)
            ? '<button class="btn btn-accent btn-sm" type="button" data-claim-approve="' +
              esc(r.claim_id) + '" data-claim-biz="' + esc(r.name || '') + '">✔ Approve owner</button> ' +
              '<button class="btn btn-ghost btn-sm" type="button" data-claim-reject="' +
              esc(r.claim_id) + '" data-claim-biz="' + esc(r.name || '') + '">✖ Reject claim</button> '
            : '';
          var trustBtns = '<button class="btn btn-ghost btn-sm" type="button" data-trust="licensed" data-trust-val="' +
              (r.licensed ? 'false' : 'true') + '" data-trust-id="' + esc(r.id) + '" data-trust-dir="' +
              esc(r.directory_slug || '') + '">' + (r.licensed ? '− Licensed' : '+ Licensed') + '</button> ' +
            '<button class="btn btn-ghost btn-sm" type="button" data-trust="insured" data-trust-val="' +
              (r.insured ? 'false' : 'true') + '" data-trust-id="' + esc(r.id) + '" data-trust-dir="' +
              esc(r.directory_slug || '') + '">' + (r.insured ? '− Insured' : '+ Insured') + '</button>';
          // Ecosystem widgets (work-queue "ECOSYSTEM WIDGETS"): flip the CoreSwift booking
          // calendar widget per business. On = the public listing embeds the booking form.
          var bookingWidgetBtn = '<button class="btn btn-ghost btn-sm" type="button" data-booking-toggle="' +
              esc(r.id) + '" data-booking-val="' + (r.booking_widget_enabled ? 'false' : 'true') +
              '" data-booking-dir="' + esc(r.directory_slug || '') + '">' +
              (r.booking_widget_enabled ? '− 📅 Booking widget' : '+ 📅 Booking widget') + '</button>';
          // Ecosystem widgets increment 2: flip the IncentiveSwift campaign widget per business.
          // On = prompt for the business's IncentiveSwift campaign slug, then embed it on the
          // public listing. Off = no widget, no empty box.
          var incentiveWidgetBtn = '<button class="btn btn-ghost btn-sm" type="button" data-incentive-toggle="' +
              esc(r.id) + '" data-incentive-val="' + (r.incentive_widget_enabled ? 'false' : 'true') +
              '" data-incentive-dir="' + esc(r.directory_slug || '') +
              '" data-incentive-slug="' + esc(r.incentive_campaign_slug || '') + '">' +
              (r.incentive_widget_enabled ? '− 🎁 Offer widget' : '+ 🎁 Offer widget') + '</button>';
          // Booking checkout (work-queue "BOOKING CHECKOUT"): operator sets the owner's inline
          // payment embed. Checkmark when already set; the prompt shows the current value.
          var checkoutBtn = '<button class="btn btn-ghost btn-sm" type="button" data-checkout-open="' +
              esc(r.id) + '" data-checkout-dir="' + esc(r.directory_slug || '') +
              '" data-checkout-name="' + esc(r.name || '') +
              '" data-checkout-url="' + esc(r.booking_checkout_url || '') +
              '" data-checkout-timing="' + esc(r.booking_charge_timing || 'after') + '">' +
              (r.booking_checkout_url ? '💳 Checkout ✓' : '💳 Checkout') + '</button>';
          var rating = (r.review_count ? (Number(r.rating).toFixed(1) + ' (' + r.review_count + ')') : '—');
          // Card B90 availability indicator: operator-set weekly opening hours ("Open now").
          bizHoursCache[r.id] = (r.hours && typeof r.hours === 'object') ? r.hours : null;
          bizRtCache[r.id] = r.response_time || '';
          var hoursBtn = '<button class="btn btn-ghost btn-sm" type="button" data-hours-open="' + esc(r.id) +
            '" data-hours-dir="' + esc(r.directory_slug || '') + '" data-hours-name="' + esc(r.name || '') +
            '">🕐 Hours</button>';
          var responseBtn = '<button class="btn btn-ghost btn-sm" type="button" data-rt-open="' + esc(r.id) +
            '" data-rt-dir="' + esc(r.directory_slug || '') + '" data-rt-name="' + esc(r.name || '') +
            '">⚡ Response</button>';
          // Card B90 neighbourhood granularity (Nextdoor-style): the suburb/community WITHIN
          // the city this business sits in, operator-set.
          var nbBtn = '<button class="btn btn-ghost btn-sm" type="button" data-nb-open="' + esc(r.id) +
            '" data-nb-dir="' + esc(r.directory_slug || '') + '" data-nb-name="' + esc(r.name || '') +
            '" data-nb-val="' + esc(r.neighbourhood || '') + '">🏘 Neighbourhood</button>';
          // Work-queue line 86/90 (admin-side export): operator downloads a business's page-links
          // spreadsheet from the admin console (same CSV the owner fetches in their back office).
          var pageLinksBtn = '<button class="btn btn-ghost btn-sm" type="button" data-page-links="' +
            esc(r.id) + '" data-page-links-name="' + esc(r.name || '') + '">📄 Page links</button>';
          // Satellite cities (t_5306e167): a paid business's home + satellite/secondary-office
          // cities. Opens the "Cities" panel where an employee can add/remove individual cities.
          var citiesBtn = '<button class="btn btn-ghost btn-sm" type="button" data-cities-open="' +
            esc(r.id) + '" data-cities-name="' + esc(r.name || '') + '">🌆 Cities</button>';
          // t_3d52de1a — the two per-business detail reads that had a route and no control:
          // GET /businesses/:id/ads (the ads this business submitted) and GET /services?business_id
          // (its bookable service catalogue), the latter with an edit/delete per row.
          var adsBtn = '<button class="btn btn-ghost btn-sm" type="button" data-ads-open="' +
            esc(r.id) + '" data-ads-name="' + esc(r.name || '') + '">📢 Ads</button>';
          var svcBtn = '<button class="btn btn-ghost btn-sm" type="button" data-svc-open="' +
            esc(r.id) + '" data-svc-name="' + esc(r.name || '') + '">🧾 Services</button>';
          html += '<tr><td><b>' + esc(r.name) + '</b></td>' +
            '<td>' + esc(r.city || '') + (r.state ? ', ' + esc(r.state) : '') +
              (r.neighbourhood ? ' · 🏘 ' + esc(r.neighbourhood) : '') + '</td>' +
            '<td>' + esc(r.directory_name || '') + '</td>' +
            '<td>' + badge + ' ' + lcBadge + ' ' + typeBadge + ' ' + claimBadge + ' ' + trustBadges + '</td>' +
            '<td>' + esc(owner) + '</td>' +
            '<td>' + rating + '</td>' +
            '<td>' + sync + '</td>' +
            '<td>' + claimBtns + view + ' ' + toggle + ' ' + invite + ' ' + trustBtns + ' ' + hoursBtn + ' ' + responseBtn + ' ' + nbBtn + ' ' + bookingWidgetBtn + ' ' + incentiveWidgetBtn + ' ' + checkoutBtn + ' ' + pageLinksBtn + ' ' + citiesBtn + ' ' + adsBtn + ' ' + svcBtn + '</td></tr>';
        });
        html += '</tbody></table>';
        el.innerHTML = html;
        var sEl = document.getElementById('bz-status');
        if (bzNote) {
          if (bzNote.html) sEl.innerHTML = bzNote.html; else sEl.textContent = bzNote.text;
          bzNote = null;
        } else {
          sEl.textContent = '';
        }
      }).catch(function (e) {
        document.getElementById('bz-status').textContent = 'Failed: ' + e.message;
      });
    }

    function setLifecycle(id, dir, status) {
      var h = { 'Content-Type': 'application/json' };
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      document.getElementById('bz-status').textContent = 'Saving…';
      fetch(API + '/directories/' + encodeURIComponent(dir) + '/businesses/' + encodeURIComponent(id), {
        method: 'PUT', headers: h, body: JSON.stringify({ status: status })
      }).then(function (r) {
        return r.json().then(function (d) {
          if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
          return d;
        });
      }).then(function () { load(); })
        .catch(function (e) { document.getElementById('bz-status').textContent = 'Failed: ' + e.message; });
    }

    // Card B82: mint a one-time "complete your listing" link for this business and hand it
    // to the operator to forward. The supplier opens it and ADOPTS this same record.
    function mintInvite(id, name) {
      var st = document.getElementById('bz-status');
      st.textContent = 'Creating invite link…';
      var h = { 'Content-Type': 'application/json' };
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      fetch(API + '/admin/businesses/' + encodeURIComponent(id) + '/listing-invite', {
        method: 'POST', headers: h, body: JSON.stringify({})
      }).then(function (r) {
        return r.json().then(function (d) {
          if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
          return d;
        });
      }).then(function (d) {
        st.textContent = '';
        var link = d.url || d.path;
        try { if (navigator.clipboard) navigator.clipboard.writeText(link); } catch (e) {}
        window.prompt('Invite link for "' + name + '" (valid ' + d.expires_in_days +
          ' days). Copied to clipboard — send it to the supplier:', link);
      }).catch(function (e) { st.textContent = 'Invite failed: ' + e.message; });
    }

    // Card B90 neighbourhood granularity (Nextdoor-style): operator sets the suburb/community
    // WITHIN the city. A blank input CLEARS it (the API stores NULL); cancelling does nothing.
    function setNeighbourhood(id, dir, name, current) {
      var val = window.prompt('Neighbourhood for "' + name + '" within its city\n(e.g. "Palm Bay West"). Leave blank to clear:', current || '');
      if (val === null) return; // cancelled — leave untouched
      var h = { 'Content-Type': 'application/json' };
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      document.getElementById('bz-status').textContent = 'Saving neighbourhood…';
      fetch(API + '/directories/' + encodeURIComponent(dir) + '/businesses/' + encodeURIComponent(id), {
        method: 'PUT', headers: h, body: JSON.stringify({ neighbourhood: val })
      }).then(function (r) {
        return r.json().then(function (d) { if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status)); return d; });
      }).then(function () { load(); })
        .catch(function (e) { document.getElementById('bz-status').textContent = 'Failed: ' + e.message; });
    }

    // Card B90: flip an operator-set trust badge (licensed / insured) on a listing.
    function setTrust(id, dir, field, val) {
      var h = { 'Content-Type': 'application/json' };
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      var body = {}; body[field] = (val === 'true' || val === true);
      document.getElementById('bz-status').textContent = 'Saving trust badge…';
      fetch(API + '/directories/' + encodeURIComponent(dir) + '/businesses/' + encodeURIComponent(id), {
        method: 'PUT', headers: h, body: JSON.stringify(body)
      }).then(function (r) {
        return r.json().then(function (d) {
          if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
          return d;
        });
      }).then(function () { load(); })
        .catch(function (e) { document.getElementById('bz-status').textContent = 'Failed: ' + e.message; });
    }

    // Ecosystem widgets: flip the CoreSwift booking calendar widget for one business.
    // PUT {booking_widget_enabled: bool} on the same update route the trust badges use.
    function setBookingWidget(id, dir, val) {
      var h = { 'Content-Type': 'application/json' };
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      var on = (val === 'true' || val === true);
      document.getElementById('bz-status').textContent = (on ? 'Enabling' : 'Disabling') + ' booking widget…';
      fetch(API + '/directories/' + encodeURIComponent(dir) + '/businesses/' + encodeURIComponent(id), {
        method: 'PUT', headers: h, body: JSON.stringify({ booking_widget_enabled: on })
      }).then(function (r) {
        return r.json().then(function (d) {
          if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
          return d;
        });
      }).then(function () { load(); })
        .catch(function (e) { document.getElementById('bz-status').textContent = 'Failed: ' + e.message; });
    }

    // Ecosystem widgets increment 2: flip the IncentiveSwift campaign widget for one business.
    // PUT {incentive_widget_enabled: bool, incentive_campaign_slug?: string} on the update route.
    // Enabling prompts for the business's IncentiveSwift campaign slug (its external id there);
    // disabling just turns the widget off and leaves the slug stored.
    function setIncentiveWidget(id, dir, val, currentSlug) {
      var h = { 'Content-Type': 'application/json' };
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      var on = (val === 'true' || val === true);
      var body = { incentive_widget_enabled: on };
      if (on) {
        var slug = window.prompt('IncentiveSwift campaign slug for this business:', currentSlug || '');
        if (slug === null) return;              // cancelled — do nothing
        slug = (slug || '').trim();
        if (!slug) { window.alert('A campaign slug is required to enable the offer widget.'); return; }
        body.incentive_campaign_slug = slug;
      }
      document.getElementById('bz-status').textContent = (on ? 'Enabling' : 'Disabling') + ' offer widget…';
      fetch(API + '/directories/' + encodeURIComponent(dir) + '/businesses/' + encodeURIComponent(id), {
        method: 'PUT', headers: h, body: JSON.stringify(body)
      }).then(function (r) {
        return r.json().then(function (d) {
          if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
          return d;
        });
      }).then(function () { load(); })
        .catch(function (e) { document.getElementById('bz-status').textContent = 'Failed: ' + e.message; });
    }

    // Booking checkout (work-queue "BOOKING CHECKOUT"): operator sets the owner's inline payment
    // embed (iframe URL or embed snippet) and when it surfaces. A blank URL removes it; cancelling
    // the URL prompt does nothing.
    function setBookingCheckout(id, dir, name, currentUrl, currentTiming) {
      var url = window.prompt('Booking checkout for "' + name + '"\nPaste the checkout URL or embed code (Stripe / Square / PayPal, etc.).\nLeave blank to REMOVE the checkout.', currentUrl || '');
      if (url === null) return; // cancelled — leave untouched
      url = (url || '').trim();
      var timing = 'after';
      if (url) {
        var t = window.prompt('When should they pay?\n  after      = pay once the booking is confirmed\n  at_booking = pay up-front to book (consultant-style)', currentTiming || 'after');
        if (t === null) return; // cancelled
        t = (t || '').trim();
        timing = (t === 'at_booking') ? 'at_booking' : 'after';
      }
      var h = { 'Content-Type': 'application/json' };
      var tk = tok(); if (tk) h['Authorization'] = 'Bearer ' + tk;
      document.getElementById('bz-status').textContent = 'Saving booking checkout…';
      fetch(API + '/directories/' + encodeURIComponent(dir) + '/businesses/' + encodeURIComponent(id), {
        method: 'PUT', headers: h, body: JSON.stringify({ booking_checkout_url: url, booking_charge_timing: timing })
      }).then(function (r) {
        return r.json().then(function (d) { if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status)); return d; });
      }).then(function () { load(); })
        .catch(function (e) { document.getElementById('bz-status').textContent = 'Failed: ' + e.message; });
    }

    // Card B90 availability indicator: open/close the weekly-hours editor for one business.
    function openHoursEditor(id, dir, name) {
      hoursEditing = { id: id, dir: dir };
      var cur = bizHoursCache[id] || null;
      document.getElementById('bz-hours-who').textContent = name ? ('“' + name + '”') : '';
      document.getElementById('bz-hours-tz').value = (cur && cur.tz) ? cur.tz : 'America/New_York';
      document.getElementById('bz-hours-table').innerHTML = HOURS_DAYS.map(function (d) {
        var v = cur ? cur[d[0]] : null;
        var has = !!(v && v.open && v.close);
        var open = has ? v.open : '09:00';
        var close = has ? v.close : '17:00';
        return '<tr data-day="' + d[0] + '">' +
          '<td style="padding:6px 8px 6px 0;white-space:nowrap">' + d[1] + '</td>' +
          '<td style="padding:4px 4px"><input type="time" class="bz-h-open" value="' + open + '"' + (has ? '' : ' disabled') + '></td>' +
          '<td style="padding:4px 4px"><input type="time" class="bz-h-close" value="' + close + '"' + (has ? '' : ' disabled') + '></td>' +
          '<td style="padding:4px 0;text-align:right;white-space:nowrap"><label style="font-size:.8rem"><input type="checkbox" class="bz-h-closed"' + (has ? '' : ' checked') + '> Closed</label></td>' +
          '</tr>';
      }).join('');
      Array.prototype.forEach.call(document.querySelectorAll('#bz-hours-table .bz-h-closed'), function (cb) {
        cb.onchange = function () {
          var tr = cb.closest('tr');
          tr.querySelector('.bz-h-open').disabled = cb.checked;
          tr.querySelector('.bz-h-close').disabled = cb.checked;
        };
      });
      document.getElementById('bz-hours-status').textContent = '';
      document.getElementById('bz-hours-modal').style.display = 'flex';
    }
    function closeHoursEditor() { document.getElementById('bz-hours-modal').style.display = 'none'; hoursEditing = null; }

    // Card B90 response-time indicator: open/close the "typically responds" editor for one business.
    var rtEditing = null;
    function openResponseEditor(id, dir, name) {
      rtEditing = { id: id, dir: dir };
      document.getElementById('bz-rt-who').textContent = name ? ('“' + name + '”') : '';
      document.getElementById('bz-rt-value').value = bizRtCache[id] || '';
      document.getElementById('bz-rt-status').textContent = '';
      document.getElementById('bz-rt-modal').style.display = 'flex';
    }
    function closeResponseEditor() { document.getElementById('bz-rt-modal').style.display = 'none'; rtEditing = null; }

    // Satellite cities (t_5306e167): open/close the "Cities" panel for one business.
    var citiesEditing = null;
    function openCities(id, name) {
      citiesEditing = id;
      document.getElementById('bz-cities-who').textContent = name ? ('“' + name + '”') : '';
      document.getElementById('bz-cities-status').textContent = '';
      document.getElementById('bz-cities-list').innerHTML = 'Loading…';
      document.getElementById('bz-cities-modal').style.display = 'flex';
      var dd = document.getElementById('bz-cities-add-dir');
      dd.innerHTML = '<option value="">Loading cities…</option>';
      api('/directories').then(function (res) {
        var list = Array.isArray(res) ? res : (res.directories || res.data || []);
        dd.innerHTML = '<option value="">Select a city…</option>' + list.map(function (d) {
          return '<option value="' + esc(d.id) + '">' + esc(d.name || d.slug) + ' (' + esc(d.slug) + ')</option>';
        }).join('');
      }).catch(function () { dd.innerHTML = '<option value="">(could not load)</option>'; });
      renderCities();
    }
    function closeCities() { document.getElementById('bz-cities-modal').style.display = 'none'; citiesEditing = null; }
    function renderCities() {
      if (!citiesEditing) return;
      var id = citiesEditing;
      api('/admin/businesses/' + encodeURIComponent(id) + '/placements').then(function (d) {
        document.getElementById('bz-cities-plan').innerHTML =
          'Plan: <b>' + esc(d.plan || 'Listed') + '</b> · satellite cap <b>' + d.satellite_used + '/' + d.satellite_cap +
          '</b> · home: <b>' + esc(d.home_slug || '') + '</b>';
        var rows = d.placements || [];
        var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.82rem">' +
          '<thead><tr><th>City</th><th>Type</th><th></th></tr></thead><tbody>';
        html += '<tr><td><b>' + esc(d.home_slug || '') + '</b></td><td><span class="badge">home</span></td><td></td></tr>';
        rows.forEach(function (p) {
          var badge = p.placement_type === 'secondary_office'
            ? '<span class="badge" style="background:#0b5c6b">secondary office</span>'
            : '<span class="badge">satellite</span>';
          html += '<tr><td>' + esc(p.name || p.slug) + '</td><td>' + badge + '</td>' +
            '<td style="text-align:right"><button class="btn btn-ghost btn-sm" type="button" data-city-remove="' +
            esc(p.directory_id) + '">✖</button></td></tr>';
        });
        if (!rows.length) html += '<tr><td colspan="3" style="opacity:.6">No satellite or secondary-office cities.</td></tr>';
        html += '</tbody></table>';
        document.getElementById('bz-cities-list').innerHTML = html;
        document.getElementById('bz-cities-status').textContent = '';
      }).catch(function (e) {
        document.getElementById('bz-cities-status').textContent = 'Failed: ' + e.message;
      });
    }
    function citiesAdd() {
      if (!citiesEditing) return;
      var dir = document.getElementById('bz-cities-add-dir').value;
      var type = document.getElementById('bz-cities-add-type').value;
      if (!dir) { document.getElementById('bz-cities-status').textContent = 'Pick a city first.'; return; }
      var h = { 'Content-Type': 'application/json' };
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      document.getElementById('bz-cities-status').textContent = 'Adding…';
      fetch(API + '/admin/businesses/' + encodeURIComponent(citiesEditing) + '/placements', {
        method: 'POST', headers: h, body: JSON.stringify({ directory_id: dir, placement_type: type })
      }).then(function (r) {
        return r.json().then(function (d) { if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status)); return d; });
      }).then(function () { renderCities(); })
        .catch(function (e) { document.getElementById('bz-cities-status').textContent = 'Failed: ' + e.message; });
    }
    function citiesRemove(dirId) {
      if (!citiesEditing) return;
      var h = {};
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      document.getElementById('bz-cities-status').textContent = 'Removing…';
      fetch(API + '/admin/businesses/' + encodeURIComponent(citiesEditing) + '/placements/' + encodeURIComponent(dirId), {
        method: 'DELETE', headers: h
      }).then(function (r) {
        if (!r.ok) return r.json().then(function (d) { throw new Error((d && d.message) || ('HTTP ' + r.status)); });
        return {};
      }).then(function () { renderCities(); })
        .catch(function (e) { document.getElementById('bz-cities-status').textContent = 'Failed: ' + e.message; });
    }
    function saveResponse(clear) {
      if (!rtEditing) return;
      var st = document.getElementById('bz-rt-status');
      st.textContent = clear ? 'Clearing…' : 'Saving…';
      var h = { 'Content-Type': 'application/json' };
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      var val = clear ? '' : (document.getElementById('bz-rt-value').value || '').trim();
      fetch(API + '/directories/' + encodeURIComponent(rtEditing.dir) + '/businesses/' + encodeURIComponent(rtEditing.id), {
        method: 'PUT', headers: h, body: JSON.stringify({ response_time: val })
      }).then(function (r) {
        return r.json().then(function (d) { if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status)); return d; });
      }).then(function () { closeResponseEditor(); load(); })
        .catch(function (e) { st.textContent = 'Failed: ' + e.message; });
    }
    // A closed day is stored as JSON null; an open day as {open,close}.
    function collectHours() {
      var out = { tz: (document.getElementById('bz-hours-tz').value || '').trim() || 'America/New_York' };
      Array.prototype.forEach.call(document.querySelectorAll('#bz-hours-table tr[data-day]'), function (tr) {
        var day = tr.getAttribute('data-day');
        if (tr.querySelector('.bz-h-closed').checked) { out[day] = null; }
        else { out[day] = { open: tr.querySelector('.bz-h-open').value, close: tr.querySelector('.bz-h-close').value }; }
      });
      return out;
    }
    function saveHours(clear) {
      if (!hoursEditing) return;
      var st = document.getElementById('bz-hours-status');
      st.textContent = clear ? 'Clearing…' : 'Saving…';
      var h = { 'Content-Type': 'application/json' };
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      var body = { hours: clear ? null : collectHours() };
      fetch(API + '/directories/' + encodeURIComponent(hoursEditing.dir) + '/businesses/' + encodeURIComponent(hoursEditing.id), {
        method: 'PUT', headers: h, body: JSON.stringify(body)
      }).then(function (r) {
        return r.json().then(function (d) { if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status)); return d; });
      }).then(function () { closeHoursEditor(); load(); })
        .catch(function (e) { st.textContent = 'Failed: ' + e.message; });
    }

    // Publish (promote a hidden record) / Hide (demote a published one) — one field, card B81.
    document.addEventListener('click', function (ev) {
      if (!ev.target || !ev.target.closest) return;
      var ho = ev.target.closest('[data-hours-open]');
      if (ho) { openHoursEditor(ho.getAttribute('data-hours-open'), ho.getAttribute('data-hours-dir'), ho.getAttribute('data-hours-name')); return; }
      if (ev.target.closest('[data-hours-cancel]')) { closeHoursEditor(); return; }
      if (ev.target.closest('[data-hours-clear]')) { saveHours(true); return; }
      if (ev.target.closest('[data-hours-save]')) { saveHours(false); return; }
      var ro = ev.target.closest('[data-rt-open]');
      if (ro) { openResponseEditor(ro.getAttribute('data-rt-open'), ro.getAttribute('data-rt-dir'), ro.getAttribute('data-rt-name')); return; }
      if (ev.target.closest('[data-rt-cancel]')) { closeResponseEditor(); return; }
      if (ev.target.closest('[data-rt-clear]')) { saveResponse(true); return; }
      if (ev.target.closest('[data-rt-save]')) { saveResponse(false); return; }
      if (ev.target.closest('[data-cities-add]')) { citiesAdd(); return; }
      if (ev.target.closest('[data-cities-close]')) { closeCities(); return; }
      var crm = ev.target.closest('[data-city-remove]');
      if (crm) { citiesRemove(crm.getAttribute('data-city-remove')); return; }
      var pub = ev.target.closest('[data-lc-publish]');
      if (pub) { setLifecycle(pub.getAttribute('data-lc-publish'), pub.getAttribute('data-lc-dir'), 'active'); return; }
      var hide = ev.target.closest('[data-lc-hide]');
      if (hide) { setLifecycle(hide.getAttribute('data-lc-hide'), hide.getAttribute('data-lc-dir'), 'draft'); return; }
      var inv = ev.target.closest('[data-invite]');
      if (inv) { mintInvite(inv.getAttribute('data-invite'), inv.getAttribute('data-invite-name')); return; }
      var tr = ev.target.closest('[data-trust]');
      if (tr) { setTrust(tr.getAttribute('data-trust-id'), tr.getAttribute('data-trust-dir'), tr.getAttribute('data-trust'), tr.getAttribute('data-trust-val')); return; }
      var bw = ev.target.closest('[data-booking-toggle]');
      if (bw) { setBookingWidget(bw.getAttribute('data-booking-toggle'), bw.getAttribute('data-booking-dir'), bw.getAttribute('data-booking-val')); return; }
      var iw = ev.target.closest('[data-incentive-toggle]');
      if (iw) { setIncentiveWidget(iw.getAttribute('data-incentive-toggle'), iw.getAttribute('data-incentive-dir'), iw.getAttribute('data-incentive-val'), iw.getAttribute('data-incentive-slug')); return; }
      var nb = ev.target.closest('[data-nb-open]');
      if (nb) { setNeighbourhood(nb.getAttribute('data-nb-open'), nb.getAttribute('data-nb-dir'), nb.getAttribute('data-nb-name'), nb.getAttribute('data-nb-val')); return; }
      var ck = ev.target.closest('[data-checkout-open]');
      if (ck) { setBookingCheckout(ck.getAttribute('data-checkout-open'), ck.getAttribute('data-checkout-dir'), ck.getAttribute('data-checkout-name'), ck.getAttribute('data-checkout-url'), ck.getAttribute('data-checkout-timing')); return; }
      var pl = ev.target.closest('[data-page-links]');
      if (pl) { downloadPageLinks(pl.getAttribute('data-page-links'), pl.getAttribute('data-page-links-name')); return; }
      var ct = ev.target.closest('[data-cities-open]');
      if (ct) { openCities(ct.getAttribute('data-cities-open'), ct.getAttribute('data-cities-name')); return; }
      var ao = ev.target.closest('[data-ads-open]');
      if (ao) { openBizAds(ao.getAttribute('data-ads-open'), ao.getAttribute('data-ads-name')); return; }
      var so = ev.target.closest('[data-svc-open]');
      if (so) { openBizServices(so.getAttribute('data-svc-open'), so.getAttribute('data-svc-name')); return; }
      if (ev.target.closest('[data-bz-panel-close]')) { closeBizPanel(); return; }
      var se = ev.target.closest('[data-svc-save]');
      if (se) { saveBizService(se.getAttribute('data-svc-save')); return; }
      var sd = ev.target.closest('[data-svc-del]');
      if (sd) { deleteBizService(sd.getAttribute('data-svc-del')); return; }
      var ca = ev.target.closest('[data-claim-approve]');
      if (ca) { decideClaim(ca.getAttribute('data-claim-approve'), 'approve', ca.getAttribute('data-claim-biz')); return; }
      var cr = ev.target.closest('[data-claim-reject]');
      if (cr) { decideClaim(cr.getAttribute('data-claim-reject'), 'reject', cr.getAttribute('data-claim-biz')); return; }
    });

    // ── t_3d52de1a: per-business detail panels ─────────────────────────────
    // Two reads that existed with no operator control: GET /businesses/:id/ads (the ads a
    // business submitted) and GET /services?business_id (its bookable service catalogue),
    // the latter with edit (PUT /services/:id) and delete (DELETE /services/:id) per row.
    function bizPanelBox() {
      var p = document.getElementById('bz-sub-panel');
      if (!p) {
        p = document.createElement('div');
        p.id = 'bz-sub-panel';
        p.className = 'feature-card';
        p.style.margin = '10px 0';
        var anchor = document.getElementById('bz-rows');
        if (anchor && anchor.parentNode) anchor.parentNode.insertBefore(p, anchor);
        else {
          var sec = document.getElementById('businesses-section');
          if (sec) sec.appendChild(p);
        }
      }
      p.style.display = '';
      return p;
    }
    function closeBizPanel() {
      var p = document.getElementById('bz-sub-panel');
      if (p) { p.innerHTML = ''; p.style.display = 'none'; }
    }
    function openBizAds(id, name) {
      var p = bizPanelBox();
      p.innerHTML = '<h4 style="margin:0 0 6px">📢 Ads — ' + esc(name || '') +
        ' <button class="btn btn-ghost btn-sm" type="button" data-bz-panel-close>Close</button></h4>' +
        '<p class="feature-subtitle">Loading…</p>';
      apiGet('/businesses/' + encodeURIComponent(id) + '/ads').then(function (d) {
        var ads = Array.isArray(d) ? d : ((d && d.ads) || []);
        var h = '<h4 style="margin:0 0 6px">📢 Ads — ' + esc(name || '') +
          ' <button class="btn btn-ghost btn-sm" type="button" data-bz-panel-close>Close</button></h4>';
        if (!ads.length) {
          h += '<p class="feature-subtitle">This business has no ad creatives on file.</p>';
        } else {
          h += '<p class="feature-subtitle">Every creative this business submitted, with its editorial state and the zone it runs in.</p>' +
            '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.8rem"><thead><tr>' +
            '<th>Creative</th><th>Zone</th><th>Size</th><th>State</th><th>Submitted</th><th>Link</th></tr></thead><tbody>';
          ads.forEach(function (a) {
            var state = (a.status || '') + (a.is_active ? ' · active' : ' · inactive');
            h += '<tr><td><b>' + esc(a.name || '') + '</b>' +
              (a.rejection_reason ? '<div style="opacity:.7">' + esc(a.rejection_reason) + '</div>' : '') + '</td>' +
              '<td>' + esc(a.zone_name || a.zone_key || '—') + '</td>' +
              '<td>' + (a.width || '') + '×' + (a.height || '') + '</td>' +
              '<td>' + esc(state) + '</td>' +
              '<td>' + esc(String(a.created_at || '').slice(0, 10)) + '</td>' +
              '<td>' + (a.target_url ? '<a href="' + esc(a.target_url) + '" target="_blank" rel="noopener">open</a>' : '—') + '</td></tr>';
          });
          h += '</tbody></table>';
        }
        p.innerHTML = h;
      }).catch(function (e) {
        p.innerHTML = '<h4>📢 Ads — ' + esc(name || '') +
          ' <button class="btn btn-ghost btn-sm" type="button" data-bz-panel-close>Close</button></h4>' +
          '<p class="feature-subtitle">Could not load ads: ' + esc(e.message) + '</p>';
      });
    }
    function loadBizServices(id, name) {
      var p = bizPanelBox();
      p.innerHTML = '<h4 style="margin:0 0 6px">🧾 Services — ' + esc(name || '') +
        ' <button class="btn btn-ghost btn-sm" type="button" data-bz-panel-close>Close</button></h4>' +
        '<p class="feature-subtitle">Loading…</p>';
      apiGet('/services?business_id=' + encodeURIComponent(id) + '&active_only=false').then(function (list) {
        // The API answers { success, services }; older callers read `.data`, so accept both.
        var rows = Array.isArray(list) ? list : ((list && (list.services || list.data)) || []);
        var h = '<h4 style="margin:0 0 6px">🧾 Services — ' + esc(name || '') +
          ' <button class="btn btn-ghost btn-sm" type="button" data-bz-panel-close>Close</button></h4>';
        if (!rows.length) {
          h += '<p class="feature-subtitle">This business lists no bookable services yet. A service is what a visitor picks on its booking calendar.</p>';
        } else {
          h += '<p class="feature-subtitle">The bookable catalogue: edit a row and press Save, or delete one. Changes take effect on the public listing immediately.</p>' +
            '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.8rem"><thead><tr>' +
            '<th>Name</th><th>Price</th><th>Currency</th><th>Minutes</th><th>Active</th><th></th></tr></thead><tbody>';
          rows.forEach(function (s) {
            h += '<tr data-svc-row="' + esc(s.id) + '">' +
              '<td><input class="pk-input" data-svc-field="name" value="' + esc(s.name || '') + '" style="min-width:160px"></td>' +
              '<td><input class="pk-input" data-svc-field="price" value="' + esc(s.price == null ? '' : String(s.price)) + '" style="width:90px" placeholder="0.00"></td>' +
              '<td><input class="pk-input" data-svc-field="currency" value="' + esc(s.currency || 'USD') + '" style="width:70px"></td>' +
              '<td><input class="pk-input" data-svc-field="duration_minutes" type="number" min="0" value="' + esc(s.durationMinutes == null ? '' : String(s.durationMinutes)) + '" style="width:80px"></td>' +
              '<td style="text-align:center"><input type="checkbox" data-svc-field="is_active"' + (s.isActive ? ' checked' : '') + '></td>' +
              '<td><button class="btn btn-accent btn-sm" type="button" data-svc-save="' + esc(s.id) + '">Save</button> ' +
              '<button class="btn btn-ghost btn-sm" type="button" data-svc-del="' + esc(s.id) + '">Delete</button></td></tr>';
          });
          h += '</tbody></table>';
        }
        h += '<div class="feature-status" id="bz-svc-status"></div>';
        p.innerHTML = h;
      }).catch(function (e) {
        p.innerHTML = '<h4>🧾 Services — ' + esc(name || '') +
          ' <button class="btn btn-ghost btn-sm" type="button" data-bz-panel-close>Close</button></h4>' +
          '<p class="feature-subtitle">Could not load services: ' + esc(e.message) + '</p>';
      });
    }
    var bizSvcTarget = { id: null, name: '' };
    function openBizServices(id, name) {
      bizSvcTarget = { id: id, name: name || '' };
      loadBizServices(id, name);
    }
    function svcStatus(msg, ok) {
      var s = document.getElementById('bz-svc-status');
      if (!s) return;
      s.textContent = msg || '';
      s.style.color = ok ? 'var(--ok,#3ddc97)' : 'var(--warn,#ffb454)';
    }
    function saveBizService(id) {
      var row = document.querySelector('[data-svc-row="' + id + '"]');
      if (!row) return;
      var val = function (k) { var el = row.querySelector('[data-svc-field="' + k + '"]'); return el ? el.value : ''; };
      var priceRaw = String(val('price')).trim();
      var durRaw = String(val('duration_minutes')).trim();
      var body = {
        name: val('name'),
        price: priceRaw === '' ? null : Number(priceRaw),
        currency: val('currency') || 'USD',
        duration_minutes: durRaw === '' ? null : parseInt(durRaw, 10),
        is_active: !!row.querySelector('[data-svc-field="is_active"]').checked
      };
      svcStatus('Saving…', true);
      apiPut('/services/' + encodeURIComponent(id), body).then(function () {
        svcStatus('Saved', true);
        showToast('Service saved');
      }).catch(function (e) { svcStatus('Save failed: ' + e.message, false); });
    }
    function deleteBizService(id) {
      if (!confirm('Delete this service? Programmatic pages and bookings already made are not removed.')) return;
      svcStatus('Deleting…', true);
      apiDelete('/services/' + encodeURIComponent(id)).then(function () {
        showToast('Service deleted');
        if (bizSvcTarget.id) loadBizServices(bizSvcTarget.id, bizSvcTarget.name);
      }).catch(function (e) { svcStatus('Delete failed: ' + e.message, false); });
    }

    // Work-queue line 86/90 (admin-side export): download a business's page-links spreadsheet from
    // the admin console. Reuses the owner-scoped endpoint, which also authorizes super_admin (any
    // business) and a directory owner (their own directory) via can_moderate.
    function downloadPageLinks(id, name) {
      var st = document.getElementById('bz-status');
      if (st) st.textContent = 'Downloading page-links report' + (name ? ' for ' + name : '') + '…';
      var h = {};
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      fetch(API + '/portal/business/' + encodeURIComponent(id) + '/page-links.csv', { headers: h })
        .then(function (r) {
          if (!r.ok) {
            return r.json().catch(function () { return {}; }).then(function (d) {
              throw new Error((d && d.message) || ('HTTP ' + r.status));
            });
          }
          return r.blob().then(function (blob) {
            var cd = r.headers.get('Content-Disposition') || '';
            var m = cd.match(/filename="?([^";]+)"?/);
            var a = document.createElement('a');
            a.href = URL.createObjectURL(blob);
            a.download = m ? m[1] : 'page-links.csv';
            document.body.appendChild(a);
            a.click();
            a.remove();
            URL.revokeObjectURL(a.href);
            if (st) st.textContent = '';
          });
        })
        .catch(function (e) { if (st) st.textContent = 'Failed: ' + e.message; });
    }

    function decideClaim(id, action, biz) {
      var msg = action === 'approve'
        ? 'Approve ownership of "' + biz + '"? The claimant becomes the owner, the listing is published and they are emailed their sign-in details.'
        : 'Reject this ownership claim on "' + biz + '"? The listing is freed so its real owner can claim it, and the claimant is told the claim was not verified.';
      if (!window.confirm(msg)) return;
      var st = document.getElementById('bz-status');
      if (st) st.textContent = (action === 'approve' ? 'Approving…' : 'Rejecting…');
      postApi('/admin/claims/' + encodeURIComponent(id) + '/' + action).then(function (r) {
        r = r || {};
        // The screen must say what really happened: an approval whose sign-in email failed leaves
        // the owner locked out, so the operator is handed the temporary password to pass on.
        // The note is queued for the reload that follows, which would otherwise blank it.
        if (action === 'approve') {
          if (r.email_sent === false) {
            bzNote = { html: 'Approved, but the approval email could NOT be sent to ' +
              esc(r.owner_email || 'the owner') + '. Ask the owner to use “Forgot password” on the business portal.' };
          } else {
            bzNote = { text: (r.setup_email_sent
              ? 'Approved. A one-time set-password link was emailed to ' + (r.owner_email || 'the owner') + '.'
              : 'Approved — the owner can sign in with their existing password.') };
          }
        } else {
          bzNote = { text: r.email_sent === false
            ? 'Claim rejected and the listing is free again — but the claimant could NOT be emailed.'
            : 'Claim rejected, the listing is free again, and the claimant has been told.' };
        }
        load();
      }).catch(function (e) {
        // A refusal has to survive the reload the operator is about to get: the status line is
        // replaced by the table, so the reason (e.g. "this claim's email address cannot be used
        // to sign in — nothing was changed") goes into the note card instead of vanishing.
        if (st) st.textContent = 'Failed';
        bzNote = { html: esc(action === 'approve' ? 'Could not approve: ' : 'Could not reject: ') +
          esc(e.message || 'no reason given.') };
        load();
      });
    }

    function bzReload() { if (!document.getElementById('bz-rows')) return; load(); }

    document.addEventListener('md-context-change', bzReload);
    document.addEventListener('DOMContentLoaded', function () {
      var b = document.getElementById('bz-load');
      if (!b) return;
      b.addEventListener('click', load);
      document.getElementById('bz-claim').addEventListener('change', load);
      document.getElementById('bz-lifecycle').addEventListener('change', load);
      document.getElementById('bz-q').addEventListener('keydown', function (e) { if (e.key === 'Enter') load(); });
      setTimeout(bzReload, 600);
    });
    if (document.readyState === 'complete' || document.readyState === 'interactive') setTimeout(bzReload, 600);
  })();

  // ===== Suppliers / B2B admin section (kanban B51) =====
  // Visibility + moderation over the second front. Self-contained so it never collides with
  // the other panel IIFEs' scoped helpers.
  (function () {
    var API = '/api/v1';
    function tok() { try { return localStorage.getItem('md_admin_token'); } catch (e) { return null; } }
    function esc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
      });
    }
    function req(method, path, body) {
      var h = { 'Content-Type': 'application/json' };
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      var o = { method: method, headers: h };
      if (body) o.body = JSON.stringify(body);
      return fetch(API + path, o).then(function (r) {
        if (r.status === 204) return null;
        return r.json().then(function (d) {
          if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
          return d;
        });
      });
    }
    function get(p) { return req('GET', p); }
    function post(p, b) { return req('POST', p, b); }
    function qs(o) {
      var parts = [];
      Object.keys(o).forEach(function (k) {
        if (o[k] != null && o[k] !== '') parts.push(encodeURIComponent(k) + '=' + encodeURIComponent(o[k]));
      });
      return parts.length ? '?' + parts.join('&') : '';
    }
    function scopeParams() {
      var p = {};
      var sc = (window.MDContextBar && window.MDContextBar.scope && window.MDContextBar.scope()) || 'all:';
      if (sc.indexOf('net:') === 0) p.network_id = sc.slice(4);
      else if (sc.indexOf('dir:') === 0) p.directory_id = sc.slice(4);
      return p;
    }
    function money(v) {
      if (v == null || v === '') return '—';
      var n = Number(v);
      return isNaN(n) ? esc(String(v)) : '$' + n.toFixed(2);
    }
    function setLine(el, msg, ok) {
      var e = document.getElementById(el); if (!e) return;
      e.textContent = msg || '';
      e.style.color = ok ? 'var(--ok,#3ddc97)' : 'var(--warn,#ffb454)';
    }

    function loadSuppliers() {
      var el = document.getElementById('sb-rows'); if (!el) return;
      var p = scopeParams();
      var st = document.getElementById('sb-status').value; if (st && st !== 'all') p.status = st;
      var ty = document.getElementById('sb-type').value; if (ty) p.type = ty;
      var q = document.getElementById('sb-q').value.trim(); if (q) p.q = q;
      p.per_page = 100;
      setLine('sb-status-line', 'Loading…', true);
      apiGet('/admin/b2b/suppliers' + qs(p)).then(function (d) {
        var c = d.counts || {};
        var badge = document.getElementById('sb-badge');
        if (badge) { badge.textContent = (c.all || 0) + ' suppliers'; badge.className = 'pk-badge ' + ((c.all || 0) ? 'pk-set' : 'pk-missing'); }
        document.getElementById('sb-summary').innerHTML =
          '<b>' + (d.total || 0) + '</b> shown — ' + (c.active || 0) + ' active, ' + (c.suspended || 0) + ' suspended in this scope.';
        var rows = d.rows || [];
        var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.82rem">' +
          '<thead><tr><th>Supplier</th><th>Type</th><th>City</th><th>Directory</th><th>Products</th><th>Orders</th><th>Volume</th><th>Rating</th><th>State</th><th></th></tr></thead><tbody>';
        if (!rows.length) html += '<tr><td colspan="10" style="opacity:.6">No suppliers in this scope yet.</td></tr>';
        rows.forEach(function (r) {
          var ses = r.is_active ? '<span class="badge">active</span>' : '<span class="badge">suspended</span>';
          html += '<tr><td><b>' + esc(r.name) + '</b></td>' +
            '<td>' + esc(r.type) + '</td>' +
            '<td>' + esc(r.city || '') + (r.state ? ', ' + esc(r.state) : '') + '</td>' +
            '<td>' + esc(r.directory_name || '') + '</td>' +
            '<td>' + (r.product_count || 0) + '</td>' +
            '<td>' + (r.order_count || 0) + '</td>' +
            '<td>' + money(r.order_volume) + '</td>' +
            '<td>' + (r.review_count ? Number(r.rating).toFixed(1) + ' (' + r.review_count + ')' : '—') + '</td>' +
            '<td>' + ses + '</td>' +
            '<td><button class="btn btn-ghost btn-sm" type="button" data-sb="' + esc(r.id) + '">Open</button></td></tr>';
        });
        html += '</tbody></table>';
        el.innerHTML = html;
        Array.prototype.forEach.call(el.querySelectorAll('[data-sb]'), function (b) {
          b.addEventListener('click', function () { openSupplier(b.getAttribute('data-sb')); });
        });
        setLine('sb-status-line', '', true);
      }).catch(function (e) { setLine('sb-status-line', 'Failed: ' + e.message, false); });
    }

    function openSupplier(id) {
      var box = document.getElementById('sb-detail'); if (!box) return;
      box.classList.remove('hidden');
      box.innerHTML = '<p class="feature-subtitle">Loading supplier…</p>';
      var p = scopeParams();
      apiGet('/admin/b2b/suppliers/' + encodeURIComponent(id) + qs(p)).then(function (d) {
        var s = d.supplier || {};
        var prods = d.products || [];
        var orders = d.orders || [];
        var html = '<h4 style="margin:0 0 6px">' + esc(s.name) + ' <span class="badge">' + esc(s.type) + '</span> ' +
          (s.is_active ? '<span class="badge">active</span>' : '<span class="badge">suspended</span>') + '</h4>' +
          '<p class="feature-subtitle" style="margin:0 0 8px">' + esc(s.city || '') + (s.state ? ', ' + esc(s.state) : '') +
          (s.website ? ' · <a href="' + esc(s.website) + '" target="_blank" rel="noopener">website</a>' : '') +
          (s.phone ? ' · ' + esc(s.phone) : '') + (s.email ? ' · ' + esc(s.email) : '') + '</p>' +
          '<div class="pk-controls" style="margin:8px 0">' +
          '<button class="btn btn-' + (s.is_active ? 'danger' : 'accent') + ' btn-sm" type="button" id="sb-toggle">' +
          (s.is_active ? '🚫 Suspend supplier' : '✅ Reinstate supplier') + '</button>' +
          '<button class="btn btn-ghost btn-sm" type="button" id="sb-close">Close</button>' +
          '<span class="feature-status" id="sb-detail-status"></span></div>';

        html += '<div style="font-weight:600;font-size:.84rem;margin:12px 0 6px">Products (' + prods.length + ')</div>' +
          '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.8rem"><thead><tr><th>Product</th><th>Category</th><th>Price</th><th>Unit</th><th>Min</th><th>State</th><th></th></tr></thead><tbody>';
        if (!prods.length) html += '<tr><td colspan="7" style="opacity:.6">No products.</td></tr>';
        prods.forEach(function (pr) {
          html += '<tr><td>' + esc(pr.name) + '</td><td>' + esc(pr.category || '') + '</td><td>' + money(pr.price) + '</td><td>' + esc(pr.unit || '') + '</td><td>' + (pr.min_order == null ? '' : pr.min_order) + '</td>' +
            '<td>' + (pr.is_active ? '<span class="badge">active</span>' : '<span class="badge">removed</span>') + '</td>' +
            '<td><button class="btn btn-ghost btn-sm" type="button" data-prod="' + esc(pr.id) + '" data-on="' + (pr.is_active ? '0' : '1') + '">' + (pr.is_active ? 'Remove' : 'Approve') + '</button></td></tr>';
        });
        html += '</tbody></table>';

        html += '<div style="font-weight:600;font-size:.84rem;margin:14px 0 6px">Recent orders (' + orders.length + ')</div>' +
          '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.8rem"><thead><tr><th>Buyer</th><th>Product</th><th>Qty</th><th>Total</th><th>Status</th><th>Date</th></tr></thead><tbody>';
        if (!orders.length) html += '<tr><td colspan="6" style="opacity:.6">No orders yet.</td></tr>';
        orders.forEach(function (o) {
          html += '<tr><td>' + esc(o.buyer_name || '') + '</td><td>' + esc(o.product_name || '') + '</td><td>' + (o.quantity == null ? '' : o.quantity) + '</td><td>' + money(o.total_amount) + '</td><td>' + esc(o.status) + '</td><td>' + esc(String(o.created_at || '').slice(0, 10)) + '</td></tr>';
        });
        html += '</tbody></table>';
        box.innerHTML = html;

        document.getElementById('sb-close').addEventListener('click', function () { box.classList.add('hidden'); box.innerHTML = ''; });
        document.getElementById('sb-toggle').addEventListener('click', function () {
          var want = !s.is_active;
          setLine('sb-detail-status', want ? 'Reinstating…' : 'Suspending…', true);
          var body = scopeParams(); body.is_active = want;
          apiPost('/admin/b2b/suppliers/' + encodeURIComponent(id) + '/status', body)
            .then(function () { setLine('sb-detail-status', want ? 'Reinstated' : 'Suspended', true); loadSuppliers(); openSupplier(id); })
            .catch(function (e) { setLine('sb-detail-status', 'Failed: ' + e.message, false); });
        });
        Array.prototype.forEach.call(box.querySelectorAll('[data-prod]'), function (b) {
          b.addEventListener('click', function () {
            var pid = b.getAttribute('data-prod');
            var on = b.getAttribute('data-on') === '1';
            setLine('sb-detail-status', on ? 'Approving…' : 'Removing…', true);
            var body = scopeParams(); body.is_active = on;
            apiPost('/admin/b2b/products/' + encodeURIComponent(pid) + '/status', body)
              .then(function () { setLine('sb-detail-status', on ? 'Product approved' : 'Product removed', true); openSupplier(id); })
              .catch(function (e) { setLine('sb-detail-status', 'Failed: ' + e.message, false); });
          });
        });
      }).catch(function (e) {
        box.innerHTML = '<p class="feature-subtitle">Could not load supplier: ' + esc(e.message) + '</p>';
      });
    }

    function loadLeads() {
      var el = document.getElementById('sl-rows'); if (!el) return;
      var p = scopeParams();
      var st = document.getElementById('sl-filter').value; if (st && st !== 'all') p.status = st;
      p.per_page = 100;
      setLine('sl-status', 'Loading…', true);
      apiGet('/admin/b2b/leads' + qs(p)).then(function (d) {
        var rows = d.rows || [];
        var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.8rem">' +
          '<thead><tr><th>Title</th><th>Category</th><th>Location</th><th>Value</th><th>Posted by</th><th>Status</th><th>Claimed by</th><th>Date</th></tr></thead><tbody>';
        if (!rows.length) html += '<tr><td colspan="8" style="opacity:.6">No shared leads in this scope.</td></tr>';
        rows.forEach(function (l) {
          html += '<tr><td><b>' + esc(l.title) + '</b></td><td>' + esc(l.category || '') + '</td><td>' + esc(l.location || '') + '</td><td>' + money(l.estimated_value) + '</td><td>' + esc(l.poster_name || '') + '</td><td>' + esc(l.status) + '</td><td>' + esc(l.claimed_by_name || '—') + '</td><td>' + esc(String(l.created_at || '').slice(0, 10)) + '</td></tr>';
        });
        html += '</tbody></table>';
        el.innerHTML = html;
        setLine('sl-status', (d.total || 0) + ' leads', true);
      }).catch(function (e) { setLine('sl-status', 'Failed: ' + e.message, false); });
    }

    // t_3d52de1a — B2B requests (RFQs). The list read existed with no operator screen at all,
    // and GET /b2b/rfqs/:id (a public read) had no caller anywhere. One card: list, then open a
    // row to read the full request and its bid count.
    function initRfqCard() {
      var sec = document.getElementById('b2b-admin-section');
      if (!sec || document.getElementById('rfq-admin-section')) return;
      var card = document.createElement('div');
      card.className = 'feature-card';
      card.id = 'rfq-admin-section';
      card.innerHTML =
        '<h3>📨 B2B requests (RFQs)</h3>' +
        '<p class="feature-subtitle">Every open request for quote a business has posted. Open a row to read the full request, its budget, deadline and bid count — the same record a supplier sees.</p>' +
        '<div class="pk-controls" style="margin-bottom:10px">' +
        '<button class="btn btn-ghost btn-sm" type="button" id="rfq-load">↻ Refresh</button>' +
        '<span class="feature-status" id="rfq-line"></span></div>' +
        '<div id="rfq-rows"></div><div id="rfq-detail" class="hidden" style="margin-top:10px"></div>';
      sec.parentNode.insertBefore(card, sec.nextSibling);
      var b = document.getElementById('rfq-load');
      if (b) b.addEventListener('click', loadRfqs);
      loadRfqs();
    }

    function loadRfqs() {
      var el = document.getElementById('rfq-rows');
      if (!el) return;
      setLine('rfq-line', 'Loading…', true);
      apiGet('/b2b/rfqs?per_page=50').then(function (d) {
        var rows = (d && d.rfqs) || [];
        var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.82rem">' +
          '<thead><tr><th>Request</th><th>Category</th><th>Budget</th><th>Deadline</th><th>Bids</th><th>Status</th><th></th></tr></thead><tbody>';
        if (!rows.length) html += '<tr><td colspan="7" style="opacity:.6">No requests posted yet.</td></tr>';
        rows.forEach(function (r) {
          var budget = (r.budget_min != null || r.budget_max != null)
            ? (money(r.budget_min) + ' – ' + money(r.budget_max)) : '—';
          html += '<tr><td><b>' + esc(r.title) + '</b></td>' +
            '<td>' + esc(r.category || '') + '</td>' +
            '<td>' + budget + '</td>' +
            '<td>' + esc(String(r.deadline || '').slice(0, 10)) + '</td>' +
            '<td>' + (r.bid_count || 0) + '</td>' +
            '<td>' + esc(r.status || '') + '</td>' +
            '<td><button class="btn btn-ghost btn-sm" type="button" data-rfq="' + esc(r.id) + '">Open</button></td></tr>';
        });
        html += '</tbody></table>';
        el.innerHTML = html;
        Array.prototype.forEach.call(el.querySelectorAll('[data-rfq]'), function (b) {
          b.addEventListener('click', function () { openRfq(b.getAttribute('data-rfq')); });
        });
        setLine('rfq-line', rows.length + ' request' + (rows.length === 1 ? '' : 's'), true);
      }).catch(function (e) { setLine('rfq-line', 'Failed: ' + e.message, false); });
    }

    function openRfq(id) {
      var box = document.getElementById('rfq-detail');
      if (!box) return;
      box.classList.remove('hidden');
      box.innerHTML = '<p class="feature-subtitle">Loading request…</p>';
      apiGet('/b2b/rfqs/' + encodeURIComponent(id)).then(function (d) {
        var r = (d && d.rfq) || {};
        box.innerHTML = '<div class="feature-card">' +
          '<h4 style="margin:0 0 6px">' + esc(r.title || '') +
          ' <span class="badge">' + esc(r.status || '') + '</span>' +
          ' <span class="badge">' + esc(r.urgency || 'standard') + '</span>' +
          ' <button class="btn btn-ghost btn-sm" type="button" id="rfq-close">Close</button></h4>' +
          '<p class="feature-subtitle" style="margin:0 0 8px">' +
          'Category: ' + esc(r.category || '—') + ' · Qty: ' + esc(String(r.quantity == null ? '—' : r.quantity)) +
          ' · Budget: ' + money(r.budget_min) + ' – ' + money(r.budget_max) +
          ' · Deadline: ' + esc(String(r.deadline || '—').slice(0, 10)) +
          ' · Bids: ' + (r.bid_count || 0) + '</p>' +
          '<p style="white-space:pre-wrap;font-size:.85rem">' + esc(r.description || '') + '</p>' +
          (r.delivery_location ? '<p class="feature-subtitle">Delivery: ' + esc(r.delivery_location) + '</p>' : '') +
          '</div>';
        var c = document.getElementById('rfq-close');
        if (c) c.addEventListener('click', function () { box.classList.add('hidden'); box.innerHTML = ''; });
      }).catch(function (e) {
        box.innerHTML = '<p class="feature-subtitle">Could not load request: ' + esc(e.message) + '</p>';
      });
    }

    function init() {
      if (!document.getElementById('b2b-admin-section')) return;
      initRfqCard();
      var load = document.getElementById('sb-load');
      if (load) load.addEventListener('click', loadSuppliers);
      var sl = document.getElementById('sl-load');
      if (sl) sl.addEventListener('click', loadLeads);
      var q = document.getElementById('sb-q');
      if (q) q.addEventListener('keydown', function (e) { if (e.key === 'Enter') loadSuppliers(); });
      document.addEventListener('md-context-change', function () { loadSuppliers(); loadLeads(); });
      setTimeout(function () { if (document.getElementById('sb-rows')) loadSuppliers(); }, 700);
    }
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init);
    else init();
  })();

  /* ============================================================
     🎁 Deals (card B91 / B117 gap #7) — operator control of the deals subsystem.
     GET  /deals            list every deal (deals::list_deals)
     PUT  /deals/:id        partial update (deals::update_deal) — flip featured / zaarhub_featured
     ============================================================ */
  (function () {
    var API = '/api/v1';
    var DEALS = [];
    function tok() { try { return localStorage.getItem('md_admin_token'); } catch (e) { return null; } }
    function esc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
      });
    }
    function req(method, path, body) {
      var h = {}; var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      if (body != null) h['Content-Type'] = 'application/json';
      return fetch(API + path, { method: method, headers: h, body: body != null ? JSON.stringify(body) : undefined })
        .then(function (r) {
          return r.text().then(function (txt) {
            var d = null; try { d = txt ? JSON.parse(txt) : null; } catch (e) {}
            if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
            return d;
          });
        });
    }
    function dirName(id) {
      if (!id) return '';
      var dirs = (window.MDContextBar && window.MDContextBar.dirsForScope && window.MDContextBar.dirsForScope()) || [];
      for (var i = 0; i < dirs.length; i++) if (String(dirs[i].id) === String(id)) return dirs[i].name || dirs[i].slug || id;
      return String(id).slice(0, 8) + '…';
    }
    function byId(id) {
      for (var i = 0; i < DEALS.length; i++) if (String(DEALS[i].id) === String(id)) return DEALS[i];
      return null;
    }
    /* Validity — a deal only reaches a shopper while its dates are current. The public
       homepage feed and the directory deals feed both filter on start_date/end_date, so a
       deal that ended last month can be flagged featured and STILL never appear anywhere.
       Before this, the operator saw status "active", pressed Feature, got "Saved." and no
       deal ever showed up on the site (measured 2026-11-11: 21 deals, all ended by 22 Oct). */
    function day(iso) {
      if (!iso) return '';
      var t = new Date(iso); if (isNaN(t.getTime())) return '';
      return t.toLocaleDateString(undefined, { day: 'numeric', month: 'short', year: 'numeric' });
    }
    function validity(d) {
      var now = Date.now();
      var s = d.start_date ? new Date(d.start_date).getTime() : null;
      var e = d.end_date ? new Date(d.end_date).getTime() : null;
      if (d.status && d.status !== 'active') return { cls: 'off', text: 'not active (' + d.status + ')' };
      if (s && !isNaN(s) && s > now) return { cls: 'future', text: 'starts ' + day(d.start_date) };
      if (e && !isNaN(e) && e < now) return { cls: 'expired', text: 'ended ' + day(d.end_date) };
      if (e && !isNaN(e)) return { cls: 'live', text: 'live until ' + day(d.end_date) };
      return { cls: 'live', text: 'live, open-ended' };
    }
    function isLive(d) { return validity(d).cls === 'live'; }
    function render() {
      var el = document.getElementById('dl-list'); if (!el) return;
      var q = (document.getElementById('dl-q').value || '').trim().toLowerCase();
      var onlyF = document.getElementById('dl-only-featured').checked;
      var rows = DEALS.filter(function (d) {
        if (onlyF && !d.featured && !d.zaarhub_featured) return false;
        if (q && String(d.title || '').toLowerCase().indexOf(q) === -1) return false;
        return true;
      });
      var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.82rem">' +
        '<thead><tr><th>Deal</th><th>Directory</th><th>Status</th><th>Runs</th><th>Featured</th><th>ZaarHub</th><th></th></tr></thead><tbody>';
      if (!rows.length) html += '<tr><td colspan="7" style="opacity:.6">No deals' + (q || onlyF ? ' match this filter' : ' yet') + '.</td></tr>';
      rows.forEach(function (d) {
        var v = validity(d);
        var vColor = v.cls === 'live' ? '#16a34a' : (v.cls === 'expired' ? '#dc2626' : '#b45309');
        html += '<tr><td><b>' + esc(d.title) + '</b></td>' +
          '<td>' + esc(dirName(d.directory_id) || '—') + '</td>' +
          '<td>' + esc(d.status || '') + '</td>' +
          '<td><span style="color:' + vColor + ';font-weight:600">' + esc(v.text) + '</span></td>' +
          '<td>' + (d.featured ? '<span class="badge">featured</span>' : '<span style="opacity:.5">—</span>') + '</td>' +
          '<td>' + (d.zaarhub_featured ? '<span class="badge">zaarhub</span>' : '<span style="opacity:.5">—</span>') + '</td>' +
          '<td><button class="btn btn-ghost btn-sm" type="button" data-dl-feat="' + esc(d.id) + '">' +
            (d.featured ? 'Unfeature' : 'Feature') + '</button> ' +
          '<button class="btn btn-ghost btn-sm" type="button" data-dl-zh="' + esc(d.id) + '">' +
            (d.zaarhub_featured ? 'Remove from ZaarHub' : 'ZaarHub') + '</button>' +
          (isLive(d) ? '' : ' <button class="btn btn-sm" type="button" data-dl-renew="' + esc(d.id) + '" title="Extend this deal 30 days from today and make it active">Renew 30 days</button>') +
          '</td></tr>';
      });
      html += '</tbody></table>';
      el.innerHTML = html;
      var badge = document.getElementById('dl-badge');
      if (badge) {
        var liveN = DEALS.filter(isLive).length;
        badge.textContent = DEALS.length + ' deal' + (DEALS.length === 1 ? '' : 's') + ' · ' + liveN + ' live';
        badge.className = 'pk-badge ' + (liveN ? 'pk-ok' : 'pk-missing');
        badge.title = liveN ? (liveN + ' deal(s) can appear on the site now') : 'No deal is currently within its run dates, so the Deals page is empty for shoppers';
      }
    }
    function load() {
      if (!document.getElementById('dl-list')) return;
      document.getElementById('dl-status').textContent = 'Loading…';
      req('GET', '/deals').then(function (d) {
        DEALS = Array.isArray(d) ? d : (d && d.deals) || [];
        render();
        document.getElementById('dl-status').textContent = '';
      }).catch(function (e) { document.getElementById('dl-status').textContent = 'Failed: ' + e.message; });
    }
    function toggle(id, field, val) {
      document.getElementById('dl-status').textContent = 'Saving…';
      var body = {}; body[field] = val;
      req('PUT', '/deals/' + encodeURIComponent(id), body).then(function (d) {
        var cur = byId(id);
        if (cur && d) { cur.featured = d.featured; cur.zaarhub_featured = d.zaarhub_featured; }
        render();
        var warn = '';
        if (cur && val) {
          var v = validity(cur);
          if (v.cls === 'expired') warn = 'Saved — but this deal ' + v.text + ', so it will NOT appear on the site. Press Renew 30 days to put it live.';
          else if (v.cls === 'future') warn = 'Saved — but this deal ' + v.text + ', so it is not on the site yet.';
          else if (v.cls === 'off') warn = 'Saved — but this deal is ' + v.text + ', so it will not appear on the site.';
        }
        document.getElementById('dl-status').textContent = warn || 'Saved.';
        setTimeout(function () { var s = document.getElementById('dl-status'); if (s && s.textContent === 'Saved.') s.textContent = ''; }, 2500);
      }).catch(function (e) { document.getElementById('dl-status').textContent = 'Failed: ' + e.message; });
    }
    /* Renew — a deal that has run out stops appearing everywhere (both public feeds filter on
       end_date), so the operator needs a way back without touching a database. Extends 30 days
       from today and makes it active; the flags are left exactly as they were. */
    function renew(id) {
      var cur = byId(id);
      var end = new Date(Date.now() + 30 * 86400000);
      document.getElementById('dl-status').textContent = 'Renewing…';
      req('PUT', '/deals/' + encodeURIComponent(id), { end_date: end.toISOString(), status: 'active' }).then(function (d) {
        if (cur) {
          cur.end_date = (d && d.end_date) || end.toISOString();
          cur.status = (d && d.status) || 'active';
          if (d) { cur.featured = d.featured; cur.zaarhub_featured = d.zaarhub_featured; }
        }
        render();
        var stillOff = cur && !(cur.featured || cur.zaarhub_featured);
        document.getElementById('dl-status').textContent = 'Renewed — runs until ' + day((cur && cur.end_date) || end.toISOString()) + '.' +
          (stillOff ? ' Now press Feature or ZaarHub to spotlight it.' : ' It is on the site now.');
      }).catch(function (e) { document.getElementById('dl-status').textContent = 'Failed: ' + e.message; });
    }
    window.__dlLoad = load;
    window.__dlRender = render;
    document.addEventListener('DOMContentLoaded', function () {
      var list = document.getElementById('dl-list'); if (!list) return;
      list.addEventListener('click', function (ev) {
        var f = ev.target.closest('[data-dl-feat]');
        if (f) { var c1 = byId(f.getAttribute('data-dl-feat')); toggle(f.getAttribute('data-dl-feat'), 'featured', !(c1 && c1.featured)); return; }
        var z = ev.target.closest('[data-dl-zh]');
        if (z) { var c2 = byId(z.getAttribute('data-dl-zh')); toggle(z.getAttribute('data-dl-zh'), 'zaarhub_featured', !(c2 && c2.zaarhub_featured)); return; }
        var rn = ev.target.closest('[data-dl-renew]');
        if (rn) { renew(rn.getAttribute('data-dl-renew')); return; }
      });
      document.addEventListener('md-context-change', load);
      setTimeout(load, 800);
    });
  })();
