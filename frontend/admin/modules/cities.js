/* Module: cities — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("cities", "      <!-- \ud83c\udfd8 Satellite towns (W30) \u2014 the control for GET /seo/satellite-towns/:directory_id,\n           PUT /seo/satellite-towns/:directory_id/:town_key and\n           PUT /seo/satellite-settings/:directory_id.\n           Town pages used to publish the moment a town had three listings \u2014 no human decision,\n           so an import could put a page (and a sitemap entry) live with nobody having looked at\n           it. Now each town is a TAB here: you see how many listings it has and whether it is\n           draft (publishes nothing), approved (waiting for enough listings) or live (published,\n           linked, in the sitemap). The tab strip is built from the city's own towns, so no town\n           name is hardcoded anywhere. Unchecking \"Include satellite towns\" unpublishes every\n           town of that city at once and keeps the approvals. -->\n      <div class=\"feature-card\" id=\"sat-towns-section\">\n        <h3>\ud83c\udfd8 Satellite Towns</h3>\n        <p class=\"feature-subtitle\">The smaller towns around each city. A town only gets its own page once you approve it, so nothing goes public \u2014 or into the sitemap \u2014 without your decision. Pick a city, open a town's tab, and approve or revoke it: the live site follows immediately.</p>\n        <div class=\"pk-controls\" style=\"margin-bottom:10px\">\n          <select class=\"input\" id=\"sat-dir\" onchange=\"window.__satPickDir(this.value)\" style=\"min-width:220px\"></select>\n          <label style=\"display:inline-flex;align-items:center;gap:6px\"><input type=\"checkbox\" id=\"sat-include\" onchange=\"window.__satInclude()\"> Include satellite towns</label>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__satDetect()\">\ud83d\udccd Find nearby towns</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__satLoad()\">\u21bb Refresh</button>\n          <span class=\"feature-status\" id=\"sat-status\"></span>\n        </div>\n        <div id=\"sat-tabs\" style=\"display:flex;flex-wrap:wrap;gap:6px;margin-bottom:12px\"></div>\n        <div id=\"sat-panel\"><p class=\"feature-subtitle\">Loading towns\u2026</p></div>\n      </div>", 'main');
MDAdmin.inject("cities", "    <div class=\"feature-card\" id=\"network-management-section\">\n      <h3>\ud83d\uddc2 Network Management</h3>\n      <p class=\"feature-subtitle\">Every per-city dataset across the whole network in <b>one place</b> \u2014 the city is on every row, filterable, with per-city counts. Scope it with the context bar above (a whole network, one city, or everything).</p>\n\n      <div class=\"pk-controls\" style=\"margin:10px 0;display:flex;flex-wrap:wrap;gap:10px;align-items:flex-end\">\n        <div class=\"em-field\"><label>Dataset</label>\n          <select id=\"nm-kind\">\n            <option value=\"businesses\">Businesses (directory listings)</option>\n            <option value=\"suppliers\">Suppliers (B2B)</option>\n            <option value=\"leads\">Leads</option>\n            <option value=\"claims\">Claimed businesses</option>\n            <option value=\"deals\">Deals</option>\n            <option value=\"events\">Events</option>\n            <option value=\"articles\">Articles</option>\n            <option value=\"subscribers\">Subscribers</option>\n          </select>\n        </div>\n        <div class=\"em-field\"><label>City</label>\n          <select id=\"nm-city\"><option value=\"\">All cities in scope</option></select>\n        </div>\n        <div class=\"em-field\"><label>Search</label>\n          <input id=\"nm-q\" placeholder=\"name, email, category\u2026\">\n        </div>\n        <button class=\"btn btn-accent btn-sm\" type=\"button\" id=\"nm-load\">Load</button>\n        <span class=\"feature-status\" id=\"nm-status\"></span>\n      </div>\n\n      <p class=\"feature-subtitle\" style=\"margin-top:8px\"><b>Per-city counts</b> \u2014 <span id=\"nm-scope-label\">\u2014</span></p>\n      <div id=\"nm-counts\" style=\"overflow:auto\"></div>\n\n      <p class=\"feature-subtitle\" style=\"margin-top:16px\"><b>Records</b> \u2014 <span id=\"nm-total\">\u2014</span>. Every row carries its city.</p>\n      <div id=\"nm-rows\" style=\"overflow:auto\"></div>\n    </div>\n  </div>", 'tail');

MDAdmin.queue(function () {
window.__smLoad = loadSitemapConfigs;
});

MDAdmin.queue(function () {
window.__smSave = saveSitemapConfig;
});

MDAdmin.queue(function () {
window.__smRegenerate = regenerateSitemap;
});

var satTowns = [];

var satDirId = null;

var satActiveKey = null;

function satStatusWord(t) {
      if (t.status === 'live') return 'live — page is published and in the sitemap';
      if (t.status === 'approved') return 'approved — waiting for at least 3 listings before its page can publish';
      return 'draft — not published anywhere';
    }

function satRenderTabs() {
      var strip = document.getElementById('sat-tabs');
      if (!strip) return;
      var towns = satTowns.filter(function (t) { return !t.is_home; });
      if (!towns.length) {
        strip.innerHTML = '';
        document.getElementById('sat-panel').innerHTML = '<p class="feature-subtitle">This city has no neighbouring towns with listings yet. Towns appear here automatically as soon as listings carry their town name.</p>';
        return;
      }
      var html = '';
      towns.forEach(function (t) {
        var active = (t.town_key === satActiveKey);
        var badge = t.status === 'live' ? '●' : (t.status === 'approved' ? '◐' : '○');
        html += '<button class="btn btn-sm ' + (active ? 'btn-accent' : 'btn-ghost') + '" type="button" onclick="window.__satPick(\'' + pkEsc(t.town_key).replace(/'/g, '&#39;') + '\')">' + badge + ' ' + pkEsc(t.town_label) + ' (' + t.count + ')</button>';
      });
      strip.innerHTML = html;
    }

function satRenderPanel() {
      var panel = document.getElementById('sat-panel');
      if (!panel) return;
      var t = null;
      for (var i = 0; i < satTowns.length; i++) { if (satTowns[i].town_key === satActiveKey) { t = satTowns[i]; break; } }
      if (!t) { panel.innerHTML = ''; return; }
      var approved = !!t.approved;
      var includeOff = document.getElementById('sat-include') && !document.getElementById('sat-include').checked;
      var btn = approved
        ? '<button class="btn btn-sm" type="button" style="background:#7f1d1d;color:#fff" onclick="window.__satApprove(false)">Take this town offline</button>'
        : '<button class="btn btn-accent btn-sm" type="button" onclick="window.__satApprove(true)">Approve this town</button>';
      panel.innerHTML =
        '<div style="border:1px solid #1f2937;border-radius:10px;padding:14px">' +
        '<div style="font-size:17px;font-weight:700;margin-bottom:4px">' + pkEsc(t.town_label) + '</div>' +
        '<div class="feature-subtitle" style="margin-bottom:10px">' + t.count + ' listing' + (t.count === 1 ? '' : 's') + ' · ' + satStatusWord(t) + '</div>' +
        (includeOff ? '<div class="feature-subtitle" style="color:#fbbf24;margin-bottom:10px">Satellite towns are switched OFF for this city, so this approval has no effect until you tick “Include satellite towns”.</div>' : '') +
        '<div class="pk-controls">' + btn + '</div>' +
        (t.status === 'live' ? '<div class="feature-subtitle" style="margin-top:10px">Public page: <code>/' + pkEsc(t.slug) + '</code> under this city</div>' : '') +
        '</div>';
    }

function loadSatelliteTowns(dirId) {
      var sel = document.getElementById('sat-dir');
      if (!sel) return Promise.resolve();
      var dirsP = apiGet('/directories?per_page=100').catch(function () { return { data: [] }; });
      return dirsP.then(function (dirsRes) {
        var dirs = (dirsRes && dirsRes.data) || [];
        if (!dirs.length) { r8Status('sat-status', 'No cities found', false); return; }
        var current = dirId || satDirId || dirs[0].id;
        var opts = '';
        dirs.forEach(function (d) {
          opts += '<option value="' + pkEsc(d.id) + '"' + (d.id === current ? ' selected' : '') + '>' + pkEsc(d.name || d.slug) + '</option>';
        });
        sel.innerHTML = opts;
        satDirId = current;
        return satLoadCity(current);
      });
    }

function satLoadCity(dirId) {
      satDirId = dirId;
      r8Status('sat-status', 'Loading towns…', false);
      return apiGet('/seo/satellite-towns/' + encodeURIComponent(dirId)).then(function (r) {
        satTowns = (r && r.towns) || [];
        var inc = document.getElementById('sat-include');
        if (inc) inc.checked = !!(r && r.include_satellite_towns);
        var others = satTowns.filter(function (t) { return !t.is_home; });
        if (!satActiveKey || !others.some(function (t) { return t.town_key === satActiveKey; })) {
          satActiveKey = others.length ? others[0].town_key : null;
        }
        satRenderTabs();
        satRenderPanel();
        var live = others.filter(function (t) { return t.status === 'live'; }).length;
        r8Status('sat-status', others.length + ' town' + (others.length === 1 ? '' : 's') + ', ' + live + ' live', true);
      }).catch(function (e) {
        r8Status('sat-status', 'Could not load towns: ' + e.message, false);
      });
    }

MDAdmin.queue(function () {
window.__satLoad = function () { return loadSatelliteTowns(); };
});

MDAdmin.queue(function () {
window.__satPickDir = function (dirId) { return satLoadCity(dirId); };
});

MDAdmin.queue(function () {
window.__satPick = function (key) {
      if (!key) return;
      satActiveKey = key;
      satRenderTabs();
      satRenderPanel();
    };
});

MDAdmin.queue(function () {
window.__satApprove = function (approved) {
      if (!satDirId || !satActiveKey) return;
      r8Status('sat-status', approved ? 'Approving…' : 'Taking offline…', false);
      return apiPut('/seo/satellite-towns/' + encodeURIComponent(satDirId) + '/' + encodeURIComponent(satActiveKey), { approved: approved })
        .then(function () {
          showToast(approved ? 'Town approved' : 'Town taken offline');
          return satLoadCity(satDirId).then(function () {
            r8Status('sat-status', approved ? 'Approved — its page is live as soon as it has 3 listings' : 'Taken offline — the page and its sitemap entry are gone', true);
          });
        })
        .catch(function (e) { r8Status('sat-status', 'Could not change that town: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__satDetect = function () {
      if (!satDirId) return;
      r8Status('sat-status', 'Asking Google which towns are around this city…', false);
      return apiPost('/seo/satellite-towns/' + encodeURIComponent(satDirId) + '/detect', {})
        .then(function (r) {
          var added = (r && r.added) || 0;
          var skipped = ((r && r.hubs_skipped) || []).length;
          var keyOff = !!(r && r.key && r.key.switched_on === false);
          return satLoadCity(satDirId).then(function () {
            r8Status('sat-status',
              added + ' new town' + (added === 1 ? '' : 's') + ' added as drafts' +
              (skipped ? ' · ' + skipped + ' skipped because already a city of their own' : '') +
              (keyOff ? ' · the Google key that answered is switched off in the Integration Center' : ''),
              true);
          });
        })
        .catch(function (e) { r8Status('sat-status', 'Could not look for nearby towns: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__satInclude = function () {
      if (!satDirId) return;
      var inc = document.getElementById('sat-include');
      var on = !!(inc && inc.checked);
      return apiPut('/seo/satellite-settings/' + encodeURIComponent(satDirId), { include_satellite_towns: on })
        .then(function () {
          showToast(on ? 'Satellite towns on' : 'Satellite towns off');
          return satLoadCity(satDirId).then(function () {
            r8Status('sat-status', on ? 'Satellite towns on for this city' : 'Satellite towns off — every town page of this city is now unpublished', true);
          });
        })
        .catch(function (e) { r8Status('sat-status', 'Could not save the switch: ' + e.message, false); });
    };
});

  /* ============================================================
     Network Management card (kanban B96) — ONE surface for every
     per-city dataset, city visible + filterable on every row.
     Reads the scope from the persistent context bar (MDContextBar).
     ============================================================ */
  (function () {
    var API = '/api/v1';
    function tok() { try { return localStorage.getItem('md_admin_token'); } catch (e) { return null; } }
    function esc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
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
    // scope from the context bar: a whole network, one city, or everything
    function scopeParams() {
      var p = {};
      var sc = (window.MDContextBar && window.MDContextBar.scope()) || 'all:';
      if (sc.indexOf('net:') === 0) p.network_id = sc.slice(4);
      else if (sc.indexOf('dir:') === 0) p.directory_id = sc.slice(4);
      var city = document.getElementById('nm-city').value; // city filter wins over the scoped set
      if (city) p.directory_id = city;
      return p;
    }
    var TYPE_COL = { businesses: 'Type', suppliers: 'Type', leads: 'Category', claims: 'Owner',
                     deals: 'Status', events: 'Status', articles: 'Status', subscribers: 'Status' };
    var KINDS = ['businesses', 'suppliers', 'claims', 'leads', 'deals', 'events', 'articles', 'subscribers'];

    function loadCounts() {
      var p = scopeParams();
      api('/admin/network/counts' + qs(p)).then(function (d) {
        var rows = d.rows || [];
        var label = rows.length === 1
          ? (rows[0].directory_name + ' — ' + (rows[0].network_name || 'Standalone'))
          : (rows.length + ' cities');
        document.getElementById('nm-scope-label').textContent = label;
        var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.82rem">' +
          '<thead><tr><th>City</th><th>Network</th>' +
          KINDS.map(function (k) {
            return '<th style="text-align:right">' + esc(k.charAt(0).toUpperCase() + k.slice(1)) + '</th>';
          }).join('') + '</tr></thead><tbody>';
        var totals = {};
        rows.forEach(function (r) {
          html += '<tr><td><b>' + esc(r.directory_name) + '</b>' +
            (r.is_primary ? ' <span class="badge">primary</span>' : '') +
            (r.state ? ' <span style="opacity:.6">' + esc(r.state) + '</span>' : '') +
            '</td><td>' + esc(r.network_name) + '</td>';
          KINDS.forEach(function (k) {
            var v = r[k] || 0; totals[k] = (totals[k] || 0) + v;
            html += '<td style="text-align:right">' + v + '</td>';
          });
          html += '</tr>';
        });
        html += '</tbody><tfoot><tr><td colspan="2"><b>Total</b></td>' +
          KINDS.map(function (k) { return '<td style="text-align:right"><b>' + (totals[k] || 0) + '</b></td>'; }).join('') +
          '</tr></tfoot></table>';
        document.getElementById('nm-counts').innerHTML = html;
      }).catch(function (e) {
        document.getElementById('nm-counts').innerHTML =
          '<p class="feature-subtitle">Counts unavailable: ' + esc(e.message) + '</p>';
      });
    }

    function loadRows() {
      var p = scopeParams();
      p.kind = document.getElementById('nm-kind').value;
      var q = document.getElementById('nm-q').value.trim(); if (q) p.q = q;
      p.per_page = 100;
      document.getElementById('nm-status').textContent = 'Loading…';
      api('/admin/network/entities' + qs(p)).then(function (d) {
        var rows = d.rows || [];
        document.getElementById('nm-total').textContent =
          d.total + ' record' + (d.total === 1 ? '' : 's');
        var typeCol = TYPE_COL[p.kind] || 'Type';
        var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.82rem">' +
          '<thead><tr><th>Name</th><th>City</th><th>Directory</th><th>' + esc(typeCol) +
          '</th><th>Status</th><th>Created</th></tr></thead><tbody>';
        if (!rows.length) html += '<tr><td colspan="6" style="opacity:.6">No records in this scope.</td></tr>';
        rows.forEach(function (r) {
          html += '<tr><td>' + esc(r.name) + '</td>' +
            '<td>' + esc(r.city) + (r.state ? ', ' + esc(r.state) : '') + '</td>' +
            '<td>' + esc(r.directory_name) + '</td><td>' + esc(r.type) + '</td>' +
            '<td>' + esc(r.status) + '</td><td>' + esc(String(r.created_at || '').slice(0, 10)) + '</td></tr>';
        });
        html += '</tbody></table>';
        document.getElementById('nm-rows').innerHTML = html;
        document.getElementById('nm-status').textContent = '';
      }).catch(function (e) { document.getElementById('nm-status').textContent = 'Failed: ' + e.message; });
    }

    function fillCityFilter() {
      var sel = document.getElementById('nm-city');
      if (!sel) return;
      var dirs = (window.MDContextBar && window.MDContextBar.dirsForScope()) || [];
      var cur = sel.value;
      sel.innerHTML = '<option value="">All cities in scope</option>' + dirs.map(function (d) {
        return '<option value="' + esc(d.id) + '">' + esc(d.name || d.slug) + '</option>';
      }).join('');
      sel.value = cur;
    }

    function nmReload() {
      if (!document.getElementById('nm-counts')) return;
      fillCityFilter(); loadCounts(); loadRows();
    }

    document.addEventListener('md-context-change', nmReload);
    document.addEventListener('DOMContentLoaded', function () {
      var load = document.getElementById('nm-load');
      if (!load) return;
      load.addEventListener('click', function () { loadCounts(); loadRows(); });
      document.getElementById('nm-kind').addEventListener('change', loadRows);
      document.getElementById('nm-city').addEventListener('change', function () { loadCounts(); loadRows(); });
      document.getElementById('nm-q').addEventListener('keydown', function (e) { if (e.key === 'Enter') loadRows(); });
      setTimeout(nmReload, 500); // after MDContextBar has loaded directories
    });
    if (document.readyState === 'complete' || document.readyState === 'interactive') setTimeout(nmReload, 500);
  })();
