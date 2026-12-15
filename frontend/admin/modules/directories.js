/* Module: directories — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("directories", "      <div class=\"dashboard-header\" id=\"sec-directories\">\n        <div>\n          <h1>Directories</h1>\n          <p class=\"subtitle\">Every directory you&#39;ve created — standalone and network members. Click one to open it.</p>\n        </div>\n      </div>\n\n      <!-- Stats -->\n      <div class=\"stats-row\">\n        <div class=\"stat-card\">\n          <div class=\"stat-value\" id=\"stat-total\">\u2014</div>\n          <div class=\"stat-label\">Total Directories</div>\n        </div>\n        <div class=\"stat-card\">\n          <div class=\"stat-value\" id=\"stat-active\">\u2014</div>\n          <div class=\"stat-label\">Active</div>\n        </div>\n        <div class=\"stat-card\">\n          <div class=\"stat-value\" id=\"stat-businesses\">\u2014</div>\n          <div class=\"stat-label\">Total Businesses</div>\n        </div>\n        <!-- B91 / B117 gap #6: platform dashboard stats. GET /dashboard/stats (admin::dashboard_stats)\n             existed and was called by nobody; reviews + domain mappings are not derivable from the\n             directory list, so they come from the endpoint. A failure leaves the honest \"\u2014\". -->\n        <div class=\"stat-card\">\n          <div class=\"stat-value\" id=\"stat-reviews\">\u2014</div>\n          <div class=\"stat-label\">Reviews</div>\n        </div>\n        <div class=\"stat-card\">\n          <div class=\"stat-value\" id=\"stat-domains\">\u2014</div>\n          <div class=\"stat-label\">Domain Mappings</div>\n        </div>\n      </div>\n\n      <!-- ===== Directories: create and manage every directory (kanban t_26639554) =====\n           MD's only job is to CREATE directories and decide, for each one, whether it is a CITY\n           inside a network (a folder on the network's own domain, e.g. zaarhub.com/palm-bay) or a\n           STANDALONE directory on its own domain. The API could do all of it \u2014 POST/PUT/DELETE\n           /api/v1/directories \u2014 but the console had no control, so a directory could only be made\n           with SQL: a capability that exists only as an endpoint is a defect (David's rule).\n           Every call is operator-scoped server-side: create and delete are the platform\n           operator's alone, edit is the operator or the directory's owning tenant. A refused call\n           shows the server's own words \u2014 never a fabricated success. -->\n      <div class=\"feature-card\" id=\"directories-section\">\n        <h3>\ud83d\udcc1 Directories</h3>\n        <p class=\"feature-subtitle\">Every directory in one list. Create one and choose where it lives: <b>inside a network</b> \u2014 a city at <code>network-domain/city</code> \u2014 or <b>standalone</b> on its own domain. Edit its name, status and contact details here; a directory that still holds records refuses to be deleted and says what is holding it.</p>\n        <div class=\"pk-controls\" style=\"margin:10px 0\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" id=\"dr-new\">\uff0b New directory</button>\n          <button class=\"btn btn-sm\" type=\"button\" id=\"dr-refresh\">Refresh</button>\n          <span class=\"feature-status\" id=\"dr-status\"></span>\n        </div>\n        <p class=\"feature-subtitle\" id=\"dr-summary\" style=\"margin:0 0 8px;opacity:.8\">\u2014</p>\n        <div id=\"dr-rows\" style=\"overflow:auto\"></div>\n\n        <div id=\"dr-editor\" style=\"display:none;margin-top:14px;border-top:1px dashed var(--border,#1e3a5f);padding-top:12px\">\n          <h4 id=\"dr-editor-title\" style=\"margin:0 0 8px\">New directory</h4>\n          <div class=\"em-grid\">\n            <div class=\"em-field\"><label>Name</label><input id=\"dr-name\" placeholder=\"Palm Bay Bazaar\"></div>\n            <div class=\"em-field\"><label>Slug</label><input id=\"dr-slug\" placeholder=\"palm-bay\"><span class=\"pg-field-help\">lower-case, unique; this is the city URL inside a network. Blank = derived from the name.</span></div>\n            <div id=\"dr-place-fields\">\n              <div class=\"em-field\"><label>Where it lives</label>\n                <select id=\"dr-mode\">\n                  <option value=\"connect\">Inside a network \u2014 a city at network-domain/city</option>\n                  <option value=\"standalone\">Standalone \u2014 its own domain</option>\n                </select>\n              </div>\n              <div class=\"em-field\"><label>Network</label><select id=\"dr-network\"><option value=\"\">\u2014 pick a network \u2014</option></select></div>\n              <div class=\"em-field\"><label>Own domain (standalone only)</label><input id=\"dr-domain\" placeholder=\"example.com\"><span class=\"pg-field-help\">Bare domain, no scheme and no path. Ignored when the directory joins a network.</span></div>\n            </div>\n            <div class=\"em-field\" id=\"dr-place-note\" style=\"display:none;grid-column:1/-1\">\n              <label>Where it lives</label>\n              <div class=\"pg-field-help\" id=\"dr-place-text\" style=\"padding:6px 0\">\u2014</div>\n            </div>\n            <div class=\"em-field\"><label>Status</label>\n              <select id=\"dr-status-sel\"><option value=\"draft\">draft \u2014 hidden from the public</option><option value=\"active\">active \u2014 live</option><option value=\"inactive\">inactive</option><option value=\"suspended\">suspended</option></select>\n            </div>\n            <div class=\"em-field\"><label>City</label><input id=\"dr-city\" placeholder=\"Palm Bay\"></div>\n            <div class=\"em-field\"><label>State</label><input id=\"dr-state\" placeholder=\"FL\"></div>\n            <div class=\"em-field\"><label>Region</label><input id=\"dr-region\" placeholder=\"Southeast\"></div>\n            <div class=\"em-field\"><label>Country</label><input id=\"dr-country\" placeholder=\"United States\"></div>\n            <div class=\"em-field\"><label>Support email</label><input id=\"dr-support\" placeholder=\"support@\u2026\"></div>\n            <div class=\"em-field\" style=\"grid-column:1/-1\"><label>Description</label><input id=\"dr-desc\" placeholder=\"What this directory is about\"></div>\n          </div>\n          <div class=\"pk-controls\" style=\"margin-top:10px\">\n            <button class=\"btn btn-accent btn-sm\" type=\"button\" id=\"dr-save\">Save directory</button>\n            <button class=\"btn btn-sm\" type=\"button\" id=\"dr-cancel\">Cancel</button>\n            <span class=\"feature-status\" id=\"dr-editor-status\"></span>\n          </div>\n        </div>\n      </div>\n\n      <!-- Provider API Keys -->\n      <style>\n        .pk-row{border:1px solid var(--border,#1e3a5f);border-radius:10px;padding:12px 14px;margin-bottom:10px;background:rgba(255,255,255,.02)}\n        .pk-head{margin-bottom:8px}\n        .pk-title{font-weight:600;font-size:.95rem;display:flex;align-items:center;gap:8px}\n        .pk-desc{font-size:.8rem;color:var(--text-muted,#8aa0b8);margin-top:2px}\n        .pk-desc code{font-family:monospace;background:rgba(255,255,255,.06);padding:1px 5px;border-radius:4px}\n        .pk-badge{font-size:.7rem;padding:2px 8px;border-radius:99px;font-weight:600;text-transform:uppercase;letter-spacing:.04em}\n        .pk-ok{background:rgba(34,197,94,.15);color:#22c55e}\n        .pk-missing{background:rgba(148,163,184,.15);color:#94a3b8}\n        .pk-def{background:rgba(59,130,246,.18);color:#60a5fa}\n        .pk-controls{display:flex;flex-wrap:wrap;gap:8px;align-items:center}\n        .pk-input{flex:1 1 240px;min-width:200px;padding:8px 10px;border-radius:8px;border:1px solid var(--border,#1e3a5f);background:rgba(0,0,0,.25);color:inherit;font-family:monospace;font-size:.85rem}\n        /* U1 \u2014 one line per SAVED key (named keys) */\n        .pk-keylines{margin:6px 0 10px}\n        .pk-keyline{display:flex;flex-wrap:wrap;gap:8px;align-items:center;padding:7px 9px;border:1px solid var(--border,#1e3a5f);border-radius:8px;background:rgba(0,0,0,.18);margin-bottom:6px}\n        .pk-keyname{font-weight:600;font-size:.82rem;color:var(--text-primary,#e6edf5)}\n        .pk-keyline code{font-family:monospace;font-size:.78rem;color:var(--text-muted,#8aa0b8)}\n        .pk-keyline .spacer{flex:1}\n        .pk-guide{font-size:.75rem;font-weight:600;color:var(--accent,#8bd3ff);text-decoration:none;white-space:nowrap}\n        .pk-guide:hover{text-decoration:underline}\n        .pk-addrow{border-top:1px dashed var(--border,#1e3a5f);padding-top:10px;margin-top:4px}\n        .em-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:10px}\n        .em-field label{display:block;font-size:.72rem;font-weight:700;text-transform:uppercase;letter-spacing:.04em;color:var(--text-muted,#8aa0b8);margin-bottom:4px}\n        .em-field input,.em-field select{width:100%;padding:8px 10px;border-radius:8px;border:1px solid var(--border,#1e3a5f);background:rgba(0,0,0,.25);color:inherit;font-size:.85rem}\n        .em-out{display:none;margin-top:10px;padding:10px 12px;border-radius:8px;border:1px solid var(--border,#1e3a5f);background:rgba(0,0,0,.25);font-family:monospace;font-size:.78rem;white-space:pre-wrap;word-break:break-word}\n        .em-out.show{display:block}\n        .pg-field-help{display:block;font-size:.7rem;color:var(--text-muted,#8aa0b8);margin-top:4px}\n        .em-ok{border-color:rgba(34,197,94,.5)!important}\n        .em-bad{border-color:rgba(248,113,113,.5)!important}\n        /* B65 \u2014 onboarding questionnaire builder: tabs, question cards, responses */\n        .ob-tabs{display:flex;gap:8px;margin:14px 0 0;border-bottom:1px solid var(--border,#1e3a5f)}\n        .ob-tab{appearance:none;background:none;border:none;border-bottom:2px solid transparent;color:var(--text-muted,#8aa0b8);font-size:.88rem;font-weight:600;padding:10px 14px;cursor:pointer}\n        .ob-tab:hover{color:var(--text-primary,#e6edf5)}\n        .ob-tab.on{color:var(--accent,#8bd3ff);border-bottom-color:var(--accent,#8bd3ff)}\n        .ob-q{border:1px solid var(--border,#1e3a5f);border-radius:8px;padding:12px;margin-bottom:10px;background:rgba(0,0,0,.18)}\n        .ob-q-head{display:flex;flex-wrap:wrap;gap:8px;align-items:center;margin-bottom:8px}\n        .ob-q-num{font-weight:700;font-size:.78rem;color:var(--text-muted,#8aa0b8);min-width:26px}\n        .ob-q textarea,.ob-q input[type=text],.ob-q input[type=number],.ob-q select{width:100%;padding:8px 10px;border-radius:8px;border:1px solid var(--border,#1e3a5f);background:rgba(0,0,0,.25);color:inherit;font-size:.85rem;font-family:inherit}\n        .ob-row{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:10px}\n        .ob-lbl{display:block;font-size:.72rem;font-weight:700;text-transform:uppercase;letter-spacing:.04em;color:var(--text-muted,#8aa0b8);margin-bottom:4px}\n        .ob-resp{border:1px solid var(--border,#1e3a5f);border-radius:8px;padding:12px;margin-bottom:10px;background:rgba(0,0,0,.18)}\n        .ob-resp table{width:100%;border-collapse:collapse;font-size:.82rem}\n        .ob-resp td{padding:4px 6px;border-bottom:1px dashed var(--border,#1e3a5f);vertical-align:top}\n        .ob-resp td:first-child{color:var(--text-muted,#8aa0b8);width:38%}\n        .ob-tag{display:inline-block;font-size:.7rem;padding:2px 8px;border-radius:99px;background:rgba(148,163,184,.15);color:#94a3b8;margin:0 4px 4px 0}\n      </style>\n\n      <!-- Directory Cards -->\n      <div class=\"section-label\">All Directories</div>\n      <div id=\"directory-grid\" class=\"directory-grid\">\n        <div class=\"loading-state\" id=\"dir-loading\">\n          <span class=\"spinner\"></span> Loading directories...\n        </div>\n      </div>\n      <div id=\"dir-empty\" class=\"empty-state hidden\">\n        <svg width=\"48\" height=\"48\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" style=\"color:var(--text-tertiary);\">\n          <path d=\"M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z\"/>\n        </svg>\n        <h3>No directories yet</h3>\n        <p>Create your first directory to get started.</p>\n      </div>\n      <div id=\"dir-error\" class=\"form-error hidden\" style=\"margin-top:12px;\"></div>", 'main');

var directories = [];

var dirGrid = document.getElementById('directory-grid');

var dirLoading = document.getElementById('dir-loading');

var dirEmpty = document.getElementById('dir-empty');

var dirError = document.getElementById('dir-error');

MDAdmin.queue(function () {
document.addEventListener('md-context-change', function () { ctxRenderGrid(); });
});

function loadDirectories() {
      dirGrid.innerHTML = '';
      dirGrid.appendChild(dirLoading);
      dirLoading.classList.remove('hidden');
      dirEmpty.classList.add('hidden');
      dirError.classList.add('hidden');

      apiGet('/directories')
        .then(function (data) {
          directories = data.data || data || [];
          if (!Array.isArray(directories)) directories = [];
          if (window.MDContextBar) window.MDContextBar.setDirectories(directories);
          ctxRenderGrid();
          if (window.__rvmodFillDirs) window.__rvmodFillDirs();
          loadB2bFeatures();
          loadGuarantee();
          loadCostGuides();
          loadNotices();
          loadAdZones();
          // kanban t_14927725: ad revenue + sponsor creatives are directory-scoped too.
          loadAdRevenue();
          // t_afaddbda: ad bookings are directory-scoped the same way (backend live, no caller).
          loadBookings();
          // t_afaddbda: polls are directory-scoped the same way (backend live, no caller).
          loadPolls();
          // Feature 1/2 (2026-09-29): the key-scope and domain panels are directory-scoped, so
          // their pickers can only be filled once the directory list exists.
          window.__mdFillDirectorySelects();
          // Round 11 / T3: the clearinghouse selector is built from this list, so it
          // must load after the directories arrive (not before, when it would be empty).
          loadClearinghouse();
          // Round 11 / T2 + T4: transfers + enrichment are directory-scoped the same way.
          loadTransfers();
          loadDataEnrichment();
          // 🧪 Data Company directory pickers need the directory list, so refill once it is here.
          loadDataCompany();
        })
        .catch(function (err) {
          dirLoading.classList.add('hidden');
          dirError.textContent = 'Failed to load directories: ' + (err.message || 'Unknown error');
          dirError.classList.remove('hidden');
        });
    }

function mdNetworkLabel(dir) {
      if (!dir || !dir.network_id) return '\u{1F3DD}\uFE0F Standalone';
      var n = '';
      try {
        if (window.MDContextBar && window.MDContextBar.networkName) n = window.MDContextBar.networkName(dir.network_id);
      } catch (e) {}
      n = n || ('network ' + String(dir.network_id).slice(0, 8));
      return '\u{1F310} ' + n;
    }

function renderDirectories(dirs) {
      dirLoading.classList.add('hidden');
      dirGrid.innerHTML = '';

      if (dirs.length === 0) {
        dirEmpty.classList.remove('hidden');
        updateStats(0, 0, 0);
        return;
      }

      var totalBusinesses = 0;
      var activeCount = 0;

      dirs.forEach(function (dir) {
        var bc = dir.business_count || dir.businesses_count || 0;
        totalBusinesses += (typeof bc === 'number' ? bc : 0);
        var status = dir.status || dir.is_active !== false ? 'active' : 'inactive';
        if (status === 'active') activeCount++;

        var card = document.createElement('a');
        card.className = 'dir-card';
        card.href = '/admin/' + (dir.slug || dir.id || '');
        card.setAttribute('target', '_self');

        var statusClass = status === 'active' ? 'badge-active' : status === 'pending' ? 'badge-pending' : 'badge-inactive';
        var statusLabel = status.charAt(0).toUpperCase() + status.slice(1);

        card.innerHTML =
          '<div class="dir-card-header">' +
            '<span class="dir-card-name">' + escapeHtml(dir.name || 'Unnamed') + '</span>' +
            (dir.is_primary ? '<span class="badge" style="background:rgba(245,158,11,.18);color:#fbbf24" title="This is the network\u2019s primary directory">\u2605 Primary</span>' : '') +
            '<span class="badge ' + statusClass + '">' + statusLabel + '</span>' +
          '</div>' +
          '<div class="dir-card-slug">' + escapeHtml(dir.slug || '') + '</div>' +
          '<div class="dir-card-meta">' +
            (dir.city ? '<span><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 10c0 7-9 13-9 13s-9-6-9-13a9 9 0 0118 0z"/><circle cx="12" cy="10" r="3"/></svg>' + escapeHtml(dir.city) + '</span>' : '') +
            '<span><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="7" width="20" height="14" rx="2"/><path d="M16 21V5a2 2 0 00-2-2h-4a2 2 0 00-2 2v16"/></svg>' + bc + ' businesses</span>' +
            '<span>' + mdNetworkLabel(dir) + '</span>' +
          '</div>';

        // B120 — the sale handover control (platform operator only). An ACTIVATED directory shows
        // a "Sold" state instead: its buyer owns it and its public identity is unchanged.
        if (user && user.role === 'super_admin') {
          var actions = document.createElement('span');
          actions.className = 'dir-card-actions';
          actions.style.cssText = 'display:block;margin-top:10px';
          if (dir.owner_id) {
            actions.innerHTML = '<span class="badge" style="background:rgba(56,189,248,.15);color:#38bdf8">🔑 Activated — owned by a buyer</span>';
          } else {
            var sell = document.createElement('span');
            sell.className = 'btn btn-sm btn-primary';
            sell.textContent = 'Sell / activate';
            sell.setAttribute('role', 'button');
            sell.style.cssText = 'display:inline-block;cursor:pointer';
            sell.onclick = function (e) { e.preventDefault(); e.stopPropagation(); mdOpenActivateModal(dir); };
            actions.appendChild(sell);
          }
          card.appendChild(actions);
        }

        // B97 — the network's PRIMARY directory is an explicit, admin-settable choice, never the
        // created_at convention. A city of a network can be marked primary; a standalone
        // directory has no network to lead, so the control is not offered.
        if (dir.network_id && !dir.is_primary) {
          var pa = document.createElement('span');
          pa.className = 'dir-card-actions';
          pa.style.cssText = 'display:block;margin-top:10px';
          var pmk = document.createElement('span');
          pmk.className = 'btn btn-sm btn-ghost';
          pmk.textContent = '\u2605 Make primary for this network';
          pmk.setAttribute('role', 'button');
          pmk.style.cssText = 'display:inline-block;cursor:pointer';
          pmk.onclick = function (e) { e.preventDefault(); e.stopPropagation(); mdMakePrimary(dir); };
          pa.appendChild(pmk);
          card.appendChild(pa);
        }

        dirGrid.appendChild(card);
      });

      updateStats(dirs.length, activeCount, totalBusinesses);
    }

var MD_PLATFORM_STATS = null;

function updateStats(total, active, businesses) {
      // ONE source per tile: when the stats endpoint answered, its numbers win for ALL five tiles,
      // so "Total Directories" can never mean the network in the context bar while "Reviews" means
      // the whole platform. Falls back to the list only when the endpoint did not answer.
      var s = MD_PLATFORM_STATS;
      document.getElementById('stat-total').textContent =
        (s && s.total_directories != null) ? s.total_directories : total;
      document.getElementById('stat-active').textContent =
        (s && s.active_directories != null) ? s.active_directories : active;
      var biz = (s && s.total_businesses != null) ? s.total_businesses : businesses;
      document.getElementById('stat-businesses').textContent = biz;
    }

function loadPlatformStats() {
      // The platform view is operator-only (all accounts' data); a customer's dashboard reads its
      // OWN numbers from /me/dashboard-stats, so the tiles fill instead of sitting on "—".
      var isOp = !!(user && user.role === 'super_admin');
      apiGet(isOp ? '/dashboard/stats' : '/me/dashboard-stats').then(function (s) {
        if (!s) return;
        MD_PLATFORM_STATS = s;
        var tt = document.getElementById('stat-total'); if (tt && s.total_directories != null) tt.textContent = s.total_directories;
        var ac = document.getElementById('stat-active'); if (ac && s.active_directories != null) ac.textContent = s.active_directories;
        var rv = document.getElementById('stat-reviews'); if (rv) rv.textContent = (s.total_reviews == null ? '—' : s.total_reviews);
        var dm = document.getElementById('stat-domains'); if (dm) dm.textContent = (s.total_domains == null ? '—' : s.total_domains);
        var bz = document.getElementById('stat-businesses'); if (bz && s.total_businesses != null) bz.textContent = s.total_businesses;
      }).catch(function () { /* leave the honest — */ });
    }

function escapeHtml(str) {
      var div = document.createElement('div');
      div.textContent = str;
      return div.innerHTML;
    }

var MD_PUBLIC_SUPPORT_EMAIL = 'support@zaarhub.com';

function mdEsc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
      });
    }

function mdMakePrimary(dir) {
      if (!dir || !dir.id) { showToast('Pick a directory first', 'error'); return; }
      apiPost('/directories/' + dir.id + '/primary', {})
        .then(function () {
          showToast('\u201c' + (dir.name || 'Directory') + '\u201d is now the network\u2019s primary directory', 'success');
          loadDirectories();
          if (window.MDContextBar) window.MDContextBar.refresh();
        })
        .catch(function (err) {
          showToast('Could not set primary: ' + (err.message || 'Unknown error'), 'error');
        });
    }

function mdOpenActivateModal(dir) {
      if (!dir || !dir.slug) { showToast('Pick a directory first', 'error'); return; }
      if (dir.owner_id) {
        showToast('This directory is already activated — it has its own admin account.', 'error');
        return;
      }
      var old = document.getElementById('md-activate-overlay');
      if (old) old.remove();
      var overlay = document.createElement('div');
      overlay.id = 'md-activate-overlay';
      overlay.style.cssText = 'position:fixed;inset:0;background:rgba(2,6,23,.72);z-index:9999;display:flex;align-items:center;justify-content:center;padding:16px';
      var place = (dir.city || '') + (dir.state ? ((dir.city ? ', ' : '') + dir.state) : '');
      overlay.innerHTML =
        '<div style="width:100%;max-width:540px;background:var(--bg-card,#0f172a);border:1px solid var(--border,#1e293b);border-radius:14px;padding:22px;color:var(--text,#e2e8f0);max-height:90vh;overflow:auto">' +
          '<h3 style="margin:0 0 4px;font-size:1.15rem">Sell / activate &ldquo;' + mdEsc(dir.name) + '&rdquo;</h3>' +
          '<p style="margin:0 0 14px;font-size:.85rem;color:var(--text-secondary,#94a3b8)">Creates the buyer&rsquo;s own login and hands them this ONE directory. The public directory identity does not change.</p>' +
          '<div style="background:rgba(148,163,184,.08);border:1px solid var(--border,#1e293b);border-radius:10px;padding:10px 12px;margin-bottom:14px;font-size:.82rem">' +
            '<div style="font-weight:600;margin-bottom:4px">Directory identity &mdash; public, unchanged</div>' +
            '<div>' + mdEsc(dir.name) + (place ? ' &middot; ' + mdEsc(place) : '') + '</div>' +
            '<div>Public support email: <b>' + mdEsc(MD_PUBLIC_SUPPORT_EMAIL) + '</b> &mdash; the login below is separate</div>' +
          '</div>' +
          '<div style="font-weight:600;margin-bottom:6px;font-size:.85rem">Buyer admin account &mdash; private login</div>' +
          '<input id="md-act-name" class="pk-input" placeholder="Buyer name" style="width:100%;margin-bottom:8px">' +
          '<input id="md-act-email" class="pk-input" type="email" placeholder="Buyer login email (not the public support email)" style="width:100%;margin-bottom:8px">' +
          '<input id="md-act-pass" class="pk-input" type="password" placeholder="Password (at least 8 characters)" style="width:100%;margin-bottom:8px">' +
          '<input id="md-act-tenant" class="pk-input" placeholder="Organisation / tenant name (optional)" style="width:100%;margin-bottom:12px">' +
          '<div id="md-act-msg" style="font-size:.82rem;margin-bottom:10px;color:var(--text-secondary,#94a3b8)"></div>' +
          '<div style="display:flex;gap:8px;justify-content:flex-end">' +
            '<button type="button" class="btn btn-ghost" id="md-act-cancel">Cancel</button>' +
            '<button type="button" class="btn btn-primary" id="md-act-submit">Activate directory</button>' +
          '</div>' +
        '</div>';
      document.body.appendChild(overlay);
      document.getElementById('md-act-cancel').onclick = function () { overlay.remove(); };
      overlay.addEventListener('click', function (e) { if (e.target === overlay) overlay.remove(); });
      document.getElementById('md-act-submit').onclick = function () { mdSubmitActivation(dir, overlay); };
    }

function mdSubmitActivation(dir, overlay) {
      var name = (document.getElementById('md-act-name').value || '').trim();
      var email = (document.getElementById('md-act-email').value || '').trim();
      var pass = document.getElementById('md-act-pass').value || '';
      var tenant = (document.getElementById('md-act-tenant').value || '').trim();
      var msg = document.getElementById('md-act-msg');
      var btn = document.getElementById('md-act-submit');
      if (!name || !email || !pass) {
        msg.style.color = '#fca5a5';
        msg.textContent = 'Name, login email and password are all required.';
        return;
      }
      if (pass.length < 8) {
        msg.style.color = '#fca5a5';
        msg.textContent = 'Password must be at least 8 characters.';
        return;
      }
      btn.disabled = true;
      btn.textContent = 'Activating…';
      msg.style.color = 'var(--text-secondary,#94a3b8)';
      msg.textContent = 'Creating the buyer account and transferring ownership…';
      var body = { owner_name: name, owner_email: email, owner_password: pass };
      if (tenant) body.tenant_name = tenant;
      apiPost('/zaarhub/admin/directories/' + encodeURIComponent(dir.slug) + '/activate', body)
        .then(function (r) {
          overlay.remove();
          var who = (r && r.owner && r.owner.email) ? r.owner.email : email;
          showToast('“' + dir.name + '” activated for ' + who + '. They log in separately and see only this directory.', 'success');
          loadDirectories();
        })
        .catch(function (err) {
          btn.disabled = false;
          btn.textContent = 'Activate directory';
          msg.style.color = '#fca5a5';
          msg.textContent = err.message || 'Activation failed.';
        });
    }

  /* ============================================================
     Directories card (kanban t_26639554) — create, edit and delete a
     directory from the console, and decide where each one lives: a CITY
     inside a network (network-domain/city) or STANDALONE on its own
     domain. The API existed (POST/PUT/DELETE /api/v1/directories) but the
     console had no control, so a directory could only be created with SQL.
     Server-side scoping: create + delete are the platform operator's alone,
     edit is the operator or the directory's owning tenant. A refusal is
     shown with the server's own words, never a fabricated success.
     ============================================================ */
  (function () {
    var API = '/api/v1';
    var dirs = [];
    var nets = [];
    var editingSlug = null;

    function tok() { try { return localStorage.getItem('md_admin_token'); } catch (e) { return null; } }
    function esc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
      });
    }
    function api(method, path, body) {
      var h = { 'Content-Type': 'application/json' };
      var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      var opts = { method: method, headers: h };
      if (body) opts.body = JSON.stringify(body);
      return fetch(API + path, opts).then(function (r) {
        return r.text().then(function (txt) {
          var d = null;
          try { d = txt ? JSON.parse(txt) : null; } catch (e) { /* non-JSON */ }
          if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
          return d;
        });
      });
    }
    function setv(el, v) { var e = document.getElementById(el); if (e) e.value = (v == null ? '' : v); }
    function val(el) { var e = document.getElementById(el); return e ? String(e.value).trim() : ''; }
    function txt(el, s) { var e = document.getElementById(el); if (e) e.textContent = s; }
    function shows(el, on) { var e = document.getElementById(el); if (e) e.style.display = on ? '' : 'none'; }

    function netOf(d) {
      if (!d.network_id) return null;
      for (var i = 0; i < nets.length; i++) { if (nets[i].id === d.network_id) return nets[i]; }
      return null;
    }

    /** Where this directory is reachable — the network's own domain + the city folder, or the
     *  directory's own domain. Never invented: an unset root domain / custom domain reads "—". */
    function whereText(d) {
      var n = netOf(d);
      if (d.network_id) {
        var folder = d.url_value || d.slug;
        var root = n && n.root_domain ? String(n.root_domain).replace(/\/+$/, '') + '/' : '';
        return (n ? n.name : 'Network') + ' — ' + (root ? esc(root) + esc(folder) : '/' + esc(folder));
      }
      return d.custom_domain ? 'Own domain — ' + esc(d.custom_domain) : 'Standalone — no domain set';
    }

    // "6 ad zones, 5 email templates" — what the delete cleared, from the server's own report.
    function sweptText(res) {
      var rows = (res && Array.isArray(res.children_removed)) ? res.children_removed : [];
      var parts = [];
      rows.forEach(function (c) {
        var n = Number(c.rows) || 0;
        if (!n) return;
        var label = String(c.table || 'record').replace(/_/g, ' ').replace(/s$/, '');
        parts.push(n + ' ' + label + (n === 1 ? '' : 's'));
      });
      return parts.length ? 'Cleared ' + parts.join(', ') + '.' : 'Nothing else pointed at it.';
    }

    // What the delete did to the CoreSwift workspace behind the directory (kanban t_d4b8aad7).
    // The server reports one of: removed with it / already gone / never had one / STILL LIVE.
    // Only the last one needs a person, so only that one is spoken as a warning.
    function workspaceText(res) {
      var w = res && res.coreswift_workspace;
      if (!w || !w.detail) return '';
      return ' ' + String(w.detail);
    }

    function load(keepStatus) {
      if (!keepStatus) txt('dr-status', 'Loading…');
      Promise.all([
        api('GET', '/directories?per_page=200'),
        api('GET', '/networks').catch(function () { return []; })
      ]).then(function (res) {
        var list = res[0];
        dirs = (list && Array.isArray(list.data)) ? list.data : [];
        nets = Array.isArray(res[1]) ? res[1] : [];
        fillNetworks();
        render(list);
        if (!keepStatus) txt('dr-status', '');
      }).catch(function (e) { txt('dr-status', 'Failed: ' + e.message); });
    }

    function fillNetworks() {
      var sel = document.getElementById('dr-network');
      if (!sel) return;
      var keep = sel.value;
      sel.innerHTML = '<option value="">— pick a network —</option>' + nets.map(function (n) {
        return '<option value="' + esc(n.id) + '">' + esc(n.name) + (n.root_domain ? ' (' + esc(n.root_domain) + ')' : '') + '</option>';
      }).join('');
      if (keep) sel.value = keep;
    }

    function render(list) {
      var host = document.getElementById('dr-rows');
      if (!host) return;
      var total = (list && typeof list.total === 'number') ? list.total : dirs.length;
      var active = dirs.filter(function (d) { return d.status === 'active'; }).length;
      txt('dr-summary', dirs.length + ' of ' + total + ' directories shown — ' + active +
        ' active, ' + (dirs.length - active) + ' not active.');
      if (!dirs.length) {
        host.innerHTML = '<p class="feature-subtitle" style="opacity:.7">No directories yet — create one above.</p>';
        return;
      }
      var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.82rem">' +
        '<thead><tr><th>Name</th><th>Slug</th><th>Where it lives</th><th>Status</th>' +
        '<th>Created</th><th></th></tr></thead><tbody>';
      dirs.forEach(function (d) {
        var sub = [d.city, d.state].filter(Boolean).join(', ');
        html += '<tr data-dr-row="' + esc(d.slug) + '" data-dr-id="' + esc(d.id) + '">' +
          '<td><b>' + esc(d.name) + '</b>' +
            (sub ? '<div style="opacity:.6;font-size:.75rem">' + esc(sub) + '</div>' : '') +
            (d.description ? '<div style="opacity:.6;font-size:.75rem">' + esc(d.description) + '</div>' : '') +
          '</td>' +
          '<td><code>' + esc(d.slug) + '</code></td>' +
          '<td>' + whereText(d) + '</td>' +
          '<td>' + esc(d.status || 'draft') + '</td>' +
          '<td>' + esc(String(d.created_at || '').slice(0, 10)) + '</td>' +
          '<td style="white-space:nowrap">' +
            '<button class="btn btn-sm" type="button" data-dr-edit="' + esc(d.slug) + '">Edit</button> ' +
            '<button class="btn btn-sm" type="button" data-dr-del="' + esc(d.slug) + '">Delete</button>' +
          '</td></tr>';
      });
      html += '</tbody></table>';
      host.innerHTML = html;
      host.querySelectorAll('[data-dr-edit]').forEach(function (b) {
        b.addEventListener('click', function () { openEditor(b.getAttribute('data-dr-edit')); });
      });
      host.querySelectorAll('[data-dr-del]').forEach(function (b) {
        b.addEventListener('click', function () { removeDir(b.getAttribute('data-dr-del')); });
      });
    }

    function find(slug) {
      for (var i = 0; i < dirs.length; i++) { if (dirs[i].slug === slug) return dirs[i]; }
      return null;
    }

    function openEditor(slug) {
      editingSlug = slug || null;
      var d = slug ? find(slug) : null;
      txt('dr-editor-title', d ? ('Edit — ' + d.name) : 'New directory');
      setv('dr-name', d ? d.name : '');
      setv('dr-slug', d ? d.slug : '');
      setv('dr-city', d ? d.city : '');
      setv('dr-state', d ? d.state : '');
      setv('dr-region', d ? d.region : '');
      setv('dr-country', d ? d.country : '');
      setv('dr-support', d ? d.support_email : '');
      setv('dr-desc', d ? d.description : '');
      setv('dr-domain', d ? d.custom_domain : '');
      var st = document.getElementById('dr-status-sel');
      if (st) st.value = (d && d.status) ? d.status : 'draft';
      var mode = document.getElementById('dr-mode');
      if (mode) mode.value = (d && d.network_id) ? 'connect' : (d ? 'standalone' : 'connect');
      var netsel = document.getElementById('dr-network');
      if (netsel) netsel.value = (d && d.network_id) ? d.network_id : '';
      if (d) {
        // placement is not editable here: moving a directory changes every URL it serves, which
        // is a separate operation. Show where it lives instead of offering a control that lies.
        shows('dr-place-fields', false);
        shows('dr-place-note', true);
        txt('dr-place-text', whereText(d));
        var slugEl = document.getElementById('dr-slug');
        if (slugEl) slugEl.setAttribute('readonly', 'readonly');
      } else {
        shows('dr-place-fields', true);
        shows('dr-place-note', false);
        var slugEl2 = document.getElementById('dr-slug');
        if (slugEl2) slugEl2.removeAttribute('readonly');
      }
      syncMode();
      txt('dr-editor-status', '');
      shows('dr-editor', true);
      var f = document.getElementById('dr-name'); if (f) f.focus();
    }

    function syncMode() {
      var mode = document.getElementById('dr-mode');
      var m = mode ? mode.value : 'connect';
      var netsel = document.getElementById('dr-network');
      var dom = document.getElementById('dr-domain');
      if (netsel) netsel.disabled = (m !== 'connect');
      if (dom) dom.disabled = (m === 'connect');
    }

    function save() {
      var name = val('dr-name');
      if (!name) { txt('dr-editor-status', 'Name is required.'); return; }
      txt('dr-editor-status', 'Saving…');
      if (editingSlug) {
        var body = { name: name, city: val('dr-city'), state: val('dr-state'),
                     region: val('dr-region'), country: val('dr-country'),
                     support_email: val('dr-support'), description: val('dr-desc'),
                     status: document.getElementById('dr-status-sel').value };
        api('PUT', '/directories/' + encodeURIComponent(editingSlug), body).then(function () {
          txt('dr-editor-status', 'Saved.');
          shows('dr-editor', false);
          load();
        }).catch(function (e) { txt('dr-editor-status', 'Failed: ' + e.message); });
        return;
      }
      var m = document.getElementById('dr-mode').value;
      var payload = { name: name, description: val('dr-desc'),
                      status: document.getElementById('dr-status-sel').value,
                      city: val('dr-city'), state: val('dr-state'),
                      region: val('dr-region'), country: val('dr-country'),
                      support_email: val('dr-support'), network_mode: m };
      var slug = val('dr-slug');
      if (slug) payload.slug = slug;
      if (m === 'connect') {
        var nid = val('dr-network');
        if (!nid) { txt('dr-editor-status', 'Pick the network this city belongs to.'); return; }
        payload.parent_network_id = nid;
        payload.url_type = 'subfolder';
        if (slug) payload.url_value = slug;
      } else {
        var dom = val('dr-domain');
        if (dom) payload.custom_domain = dom;
      }
      api('POST', '/directories', payload).then(function (d) {
        txt('dr-editor-status', 'Created.');
        shows('dr-editor', false);
        showStatus('Created ' + ((d && d.slug) || name) + '.');
        load(true);
      }).catch(function (e) {
        // the server's own words: a duplicate slug, an unknown network, a bad domain
        txt('dr-editor-status', 'Failed: ' + e.message);
      });
    }

    // The list can be long, so a message that only exists above the table is a message the
    // operator never sees: every outcome is written into the card AND raised as a fixed toast, so
    // "refused" and "cleared 6 ad zones" are visible wherever the page happens to be scrolled.
    var toastTimer = null;
    function showStatus(s, bad, sticky) {
      txt('dr-status', s);
      var t = document.getElementById('dr-toast');
      if (!t) {
        t = document.createElement('div');
        t.id = 'dr-toast';
        t.setAttribute('role', 'status');
        t.style.cssText = 'position:fixed;left:50%;transform:translateX(-50%);bottom:24px;z-index:99999;' +
          'max-width:min(680px,92vw);padding:12px 16px;border-radius:10px;font-size:14px;line-height:1.45;' +
          'box-shadow:0 10px 30px rgba(0,0,0,.5);border:1px solid transparent;display:none';
        document.body.appendChild(t);
      }
      t.textContent = s;
      t.style.background = bad ? '#7f1d1d' : '#14532d';
      t.style.borderColor = bad ? '#ef4444' : '#22c55e';
      t.style.color = '#fff';
      t.style.display = 'block';
      if (toastTimer) clearTimeout(toastTimer);
      // `sticky` = an outcome the operator has to act on; it stays up until the next message.
      if (sticky) { t.style.display = 'block'; return; }
      toastTimer = setTimeout(function () { t.style.display = 'none'; }, 9000);
    }

    function removeDir(slug) {
      var d = find(slug);
      if (!window.confirm('Delete the directory "' + (d ? d.name : slug) + '"? This cannot be undone.')) return;
      txt('dr-status', 'Deleting…');
      api('DELETE', '/directories/' + encodeURIComponent(slug)).then(function (res) {
        // say what the delete actually cleared, in plain English (the server reports every child
        // row it swept); "nothing else pointed at it" is said out loud rather than left implied.
        // Then what happened to its CoreSwift workspace — a workspace left live is a real thing the
        // operator has to act on, so it is raised in the warning colour and stays on screen
        // instead of fading out with the good news (kanban t_d4b8aad7).
        var live = !!(res && res.coreswift_workspace && res.coreswift_workspace.clean === false);
        showStatus('Deleted ' + slug + '. ' + sweptText(res) + workspaceText(res), live, live);
        load(true);
      }).catch(function (e) {
        // a directory that still holds records is REFUSED and the server says what holds it
        showStatus('Refused: ' + e.message, true);
      });
    }

    var initialized = false;
    function init() {
      if (initialized) return;
      if (!document.getElementById('directories-section')) return;
      initialized = true;
      document.getElementById('dr-new').addEventListener('click', function () { openEditor(null); });
      document.getElementById('dr-refresh').addEventListener('click', load);
      document.getElementById('dr-cancel').addEventListener('click', function () { shows('dr-editor', false); });
      document.getElementById('dr-save').addEventListener('click', save);
      var mode = document.getElementById('dr-mode');
      if (mode) mode.addEventListener('change', syncMode);
      setTimeout(load, 600); // after the panel token + other sections settle
    }
    document.addEventListener('DOMContentLoaded', init);
    if (document.readyState === 'complete' || document.readyState === 'interactive') setTimeout(init, 600);
  })();
