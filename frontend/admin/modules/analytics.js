/* Module: analytics — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("analytics", "      <!-- \ud83d\udcc8 Demand Analytics (Round 11 / T1) \u2014 area \u2192 category \u2192 time-of-day demand.\n           Charts are inline SVG built in-app: no CDN dependency (a 404ing CDN has\n           bitten this repo before). Export buttons download the very same query the\n           table renders, so the licenceed file can never drift from the screen. -->\n      <div class=\"feature-card\" id=\"demand-analytics-section\">\n        <h3>\ud83d\udcc8 Demand Analytics\n          <span class=\"pk-badge pk-missing\" id=\"da-badge\" style=\"float:right\">loading\u2026</span>\n        </h3>\n        <p class=\"feature-subtitle\">Demand volume by <b>area (zip/city) \u2192 service category \u2192 time of day</b>, aggregated from real visitor events. This is the licenceable data product: the CSV/JSON exports run the same queries as the grid below.</p>\n\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n          <select class=\"pk-input\" id=\"da-directory\" onchange=\"window.__daReload()\"><option value=\"\">All directories (network)</option></select>\n          <select class=\"pk-input\" id=\"da-category\"><option value=\"\">All categories</option></select>\n          <select class=\"pk-input\" id=\"da-days\"></select>\n          <select class=\"pk-input\" id=\"da-bucket\">\n            <option value=\"hour\">Bucket: hour of day</option>\n            <option value=\"day_of_week\">Bucket: day of week</option>\n            <option value=\"day\">Bucket: day</option>\n            <option value=\"week\">Bucket: week</option>\n          </select>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__daLoad()\">Load demand</button>\n        </div>\n\n        <div class=\"pk-controls\" style=\"margin-top:8px;flex-wrap:wrap;gap:8px\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__daExport('csv','matrix')\">\u2b07 Matrix CSV</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__daExport('json','matrix')\">\u2b07 Matrix JSON</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__daExport('csv','rollups')\">\u2b07 Rollups CSV</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__daExport('json','rollups')\">\u2b07 Rollups JSON</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__daExport('csv','supply')\">\u2b07 Supply CSV</button>\n        </div>\n\n        <div class=\"feature-status\" id=\"da-summary\">demand not loaded yet</div>\n        <div id=\"da-empty\" class=\"empty-state hidden\" style=\"margin:10px 0\">Not enough data yet \u2014 demand analytics needs visitor events carrying a business or category. Events are already being collected; this view fills in as soon as they arrive.</div>\n        <div id=\"da-chart\" style=\"margin-top:10px\"></div>\n        <div id=\"da-table\" style=\"overflow-x:auto;margin-top:10px\"></div>\n        <div id=\"da-rollups\" style=\"margin-top:12px\"></div>\n\n        <!-- Admin-editable settings: windows, default window, bucket, top-N, export cap -->\n        <div style=\"margin-top:16px;border-top:1px solid var(--border,#1e2a3a);padding-top:12px\">\n          <label style=\"font-size:.82rem;font-weight:600;display:block\">\u2699\ufe0f Analytics settings</label>\n          <p class=\"feature-subtitle\" style=\"margin:4px 0 8px\">Window choices, the default window, the bucket and the export row cap come from <code>demand_analytics_settings</code> \u2014 nothing here is compiled in. Pick a directory above to save a per-directory override; leave it on \u201cAll directories\u201d to edit the global default.</p>\n          <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n            <input class=\"pk-input\" id=\"da-windows\" placeholder=\"windows in days, e.g. 7,30,90,180,365\" style=\"flex:1 1 240px\">\n            <input class=\"pk-input\" id=\"da-default-window\" type=\"number\" min=\"1\" placeholder=\"default window (days)\" style=\"flex:0 1 170px\">\n            <input class=\"pk-input\" id=\"da-topn\" type=\"number\" min=\"1\" placeholder=\"top N\" style=\"flex:0 1 110px\">\n            <input class=\"pk-input\" id=\"da-rowlimit\" type=\"number\" min=\"1\" placeholder=\"export row cap\" style=\"flex:0 1 150px\">\n            <select class=\"pk-input\" id=\"da-bucket-default\">\n              <option value=\"hour\">Default bucket: hour</option>\n              <option value=\"day_of_week\">Default bucket: day of week</option>\n              <option value=\"day\">Default bucket: day</option>\n              <option value=\"week\">Default bucket: week</option>\n            </select>\n            <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__daSaveSettings()\">Save settings</button>\n          </div>\n          <div class=\"feature-status\" id=\"da-settings-status\"></div>\n        </div>\n      </div>\n\n      <!-- \ud83d\udcde Calls (card B91) \u2014 the call_logs + twilio_numbers back end (call_tracking.rs) had\n           no screen outside the raw /admin-ops API explorer, and /directories/:slug/phone-numbers\n           was an unmounted handler. This is the console control: scope to one city or the whole\n           platform, see the call log and the numbers that feed it (read-only \u2014 numbers are\n           provisioned by the telephony provider). -->\n      <div class=\"feature-card\" id=\"calls-section\">\n        <h3>\ud83d\udcde Calls &amp; Tracking Numbers\n          <span class=\"pk-badge pk-missing\" id=\"cl-badge\" style=\"float:right\">loading\u2026</span>\n        </h3>\n        <p class=\"feature-subtitle\">Call tracking for the platform and per city. Pick a directory to scope the log and its tracking numbers, or stay on <b>All directories</b> for the platform view. Numbers are provisioned by the telephony provider; this screen shows what exists, where it forwards and whether call logging is on.</p>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:10px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;min-width:230px\">Scope\n            <select class=\"pk-input\" id=\"cl-directory\" onchange=\"window.__clLoad()\"><option value=\"\">Loading\u2026</option></select></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;min-width:150px\">Show\n            <select class=\"pk-input\" id=\"cl-filter\" onchange=\"window.__clRender()\">\n              <option value=\"\">All calls</option>\n              <option value=\"missed\">Missed</option>\n              <option value=\"completed\">Completed</option>\n              <option value=\"voicemail\">Voicemail</option>\n            </select></label>\n          <button class=\"btn btn-ghost btn-sm\" style=\"align-self:flex-end\" onclick=\"window.__clLoad()\">\u21bb Refresh</button>\n        </div>\n        <div class=\"stats-row\" id=\"cl-stats\"></div>\n        <div style=\"font-weight:600;font-size:.9rem;margin:12px 0 6px\">Call log</div>\n        <div id=\"cl-list\"></div>\n        <div style=\"font-weight:600;font-size:.9rem;margin:14px 0 6px\">Tracking numbers</div>\n        <div id=\"cl-numbers\"></div>\n        <div class=\"feature-status\" id=\"cl-status\"></div>\n      </div>", 'main');
MDAdmin.inject("analytics", "<style>\n.sib-analytics{\n  --brand: #f27f2f; --brand-dark: #2b3255; --bg: #f8f9fc; --card: #ffffff;\n  --text: #1a1a2e; --text-muted: #6b7280; --border: #e5e7eb;\n  --green: #16a34a; --red: #ef4444; --blue: #3b82f6; --purple: #8b5cf6;\n  --radius: 14px; --shadow: 0 1px 3px rgba(0,0,0,.06);\n}.sib-analytics *{margin:0;padding:0;box-sizing:border-box}.sib-analytics{font-family:Inter,system-ui,sans-serif;background:var(--bg);color:var(--text);line-height:1.5}.sib-analytics header{background:var(--brand-dark);color:white;padding:16px 24px;display:flex;justify-content:space-between;align-items:center}.sib-analytics header h1{font-size:20px;font-weight:800}.sib-analytics header h1 span{color:var(--brand)}.sib-analytics header nav a{color:rgba(255,255,255,.75);text-decoration:none;font-size:13px;font-weight:500;margin-left:16px}.sib-analytics header nav a:hover{color:var(--brand)}.sib-analytics .page{max-width:1400px;margin:0 auto;padding:24px}.sib-analytics .cards{display:grid;grid-template-columns:repeat(auto-fill,minmax(200px,1fr));gap:16px;margin-bottom:24px}.sib-analytics .card{background:var(--card);border-radius:var(--radius);padding:20px;box-shadow:var(--shadow)}.sib-analytics .card .label{font-size:11px;font-weight:700;text-transform:uppercase;letter-spacing:.5px;color:var(--text-muted);margin-bottom:4px}.sib-analytics .card .value{font-size:28px;font-weight:800}.sib-analytics .card .value.green{color:var(--green)}.sib-analytics .card .value.orange{color:var(--brand)}.sib-analytics .card .value.blue{color:var(--blue)}.sib-analytics .card .value.purple{color:var(--purple)}.sib-analytics .chart-section{background:var(--card);border-radius:var(--radius);padding:24px;box-shadow:var(--shadow);margin-bottom:24px}.sib-analytics .chart-section h2{font-size:16px;font-weight:700;margin-bottom:16px}.sib-analytics .bar-chart{display:flex;align-items:flex-end;gap:8px;height:120px;padding-bottom:20px;border-bottom:1px solid var(--border)}.sib-analytics .bar-item{flex:1;display:flex;flex-direction:column;align-items:center;gap:4px;min-width:40px}.sib-analytics .bar{width:100%;max-width:50px;background:var(--brand);border-radius:6px 6px 0 0;transition:height .3s;min-height:2px}.sib-analytics .bar-label{font-size:9px;color:var(--text-muted);text-align:center;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:50px}.sib-analytics .bar-count{font-size:10px;font-weight:700}.sib-analytics table{width:100%;border-collapse:collapse}.sib-analytics th{text-align:left;font-size:11px;font-weight:700;text-transform:uppercase;letter-spacing:.5px;color:var(--text-muted);padding:12px 16px;border-bottom:1px solid var(--border)}.sib-analytics td{padding:12px 16px;border-bottom:1px solid var(--border);font-size:14px}.sib-analytics tr:hover td{background:var(--bg)}.sib-analytics .badge{display:inline-block;padding:3px 10px;border-radius:6px;font-size:11px;font-weight:700}.sib-analytics .badge.green{background:#dcfce7;color:#166534}.sib-analytics .badge.orange{background:#fff7f0;color:var(--brand)}.sib-analytics .badge.blue{background:#dbeafe;color:#1d4ed8}.sib-analytics .metric-row{display:flex;gap:8px;align-items:center}.sib-analytics .progress-bar{width:80px;height:6px;background:var(--border);border-radius:3px;overflow:hidden}.sib-analytics .progress-bar .fill{height:100%;border-radius:3px;background:var(--green)}.sib-analytics .tabs{display:flex;gap:2px;margin-bottom:16px;border-bottom:2px solid var(--border)}.sib-analytics .tab{padding:10px 20px;font-size:13px;font-weight:600;color:var(--text-muted);cursor:pointer;border:none;background:none;border-bottom:2px solid transparent;margin-bottom:-2px;transition:all .15s}.sib-analytics .tab:hover{color:var(--brand)}.sib-analytics .tab.active{color:var(--brand);border-bottom-color:var(--brand)}.sib-analytics .loading{text-align:center;padding:48px;color:var(--text-muted)}.sib-analytics .empty{text-align:center;padding:48px;color:var(--text-muted)}@media(max-width:768px){.sib-analytics .cards{grid-template-columns:1fr 1fr}}\n\n</style>\n<div class=\"sib-screen sib-analytics\" style=\"max-width:1200px;margin:24px auto;padding:0 24px\">\n\n\n<header>\n  <h1>Zaar<span>Hub</span> Analytics</h1>\n  <nav>\n    <a href=\"https://zaarhub.com\">Home</a>\n    <a href=\"/zaarhub\">Cities</a>\n  </nav>\n</header>\n\n<div class=\"page\">\n  <!-- Overview cards -->\n  <div class=\"cards\" id=\"overview-cards\">\n    <div class=\"card\"><div class=\"label\">Total Cities</div><div class=\"value blue\" id=\"v-cities\">\u2014</div></div>\n    <div class=\"card\"><div class=\"label\">Listings</div><div class=\"value\" id=\"v-listings\">\u2014</div></div>\n    <div class=\"card\"><div class=\"label\">Active Offers</div><div class=\"value orange\" id=\"v-offers\">\u2014</div></div>\n    <div class=\"card\"><div class=\"label\">Total Claims</div><div class=\"value purple\" id=\"v-claims\">\u2014</div></div>\n    <div class=\"card\"><div class=\"label\">Claims Today</div><div class=\"value green\" id=\"v-today\">\u2014</div></div>\n    <div class=\"card\"><div class=\"label\">Redemption Rate</div><div class=\"value orange\" id=\"v-rate\">\u2014</div></div>\n  </div>\n\n  <!-- Weekly trend chart -->\n  <div class=\"chart-section\">\n    <h2>\ud83d\udcca Claims \u2014 Last 7 Days</h2>\n    <div class=\"bar-chart\" id=\"weekly-chart\"><div class=\"loading\">Loading...</div></div>\n  </div>\n\n  <!-- Date range for the tables below -->\n  <div class=\"chart-section\" style=\"display:flex;gap:10px;align-items:flex-end;flex-wrap:wrap;padding:16px 24px\">\n    <label style=\"display:flex;flex-direction:column;gap:4px;font-size:12px;font-weight:600;color:var(--text-muted)\">\n      From\n      <input type=\"date\" id=\"rng-start\" style=\"padding:6px 8px;border:1px solid var(--border);border-radius:8px;font:inherit\">\n    </label>\n    <label style=\"display:flex;flex-direction:column;gap:4px;font-size:12px;font-weight:600;color:var(--text-muted)\">\n      To\n      <input type=\"date\" id=\"rng-end\" style=\"padding:6px 8px;border:1px solid var(--border);border-radius:8px;font:inherit\">\n    </label>\n    <button onclick=\"MDMod.analytics.applyRange()\" style=\"padding:7px 16px;border:0;border-radius:8px;background:var(--brand);color:#fff;font-weight:700;cursor:pointer\">Apply</button>\n    <button onclick=\"MDMod.analytics.clearRange()\" style=\"padding:7px 16px;border:1px solid var(--border);border-radius:8px;background:#fff;color:var(--text);font-weight:600;cursor:pointer\">Clear</button>\n    <span id=\"rng-note\" style=\"font-size:12px;color:var(--text-muted)\">Applies to the Top Offers and Recent Claims tables.</span>\n  </div>\n\n  <!-- Tabs: Offers, Claims, Cities, Categories -->\n  <div class=\"tabs\">\n    <button class=\"tab active\" onclick=\"MDMod.analytics.switchTab(this,'offers')\">Top Offers</button>\n    <button class=\"tab\" onclick=\"MDMod.analytics.switchTab(this,'claims')\">Recent Claims</button>\n    <button class=\"tab\" onclick=\"MDMod.analytics.switchTab(this,'cities')\">City Performance</button>\n    <button class=\"tab\" onclick=\"MDMod.analytics.switchTab(this,'categories')\">Categories</button>\n  </div>\n\n  <div class=\"chart-section\" id=\"tab-content\">\n    <div class=\"loading\">Loading...</div>\n  </div>\n</div>\n\n\n\n</div>", 'tail');

var daCfg = null;

function daEsc(s) {
      return String(s == null ? '' : s)
        .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
    }

function daParams() {
      var p = [];
      var dir = document.getElementById('da-directory').value;
      var cat = document.getElementById('da-category').value;
      var days = document.getElementById('da-days').value;
      var bucket = document.getElementById('da-bucket').value;
      if (dir) p.push('directory_id=' + encodeURIComponent(dir));
      if (cat) p.push('category_id=' + encodeURIComponent(cat));
      if (days) p.push('days=' + encodeURIComponent(days));
      if (bucket) p.push('bucket=' + encodeURIComponent(bucket));
      return p.length ? '?' + p.join('&') : '';
    }

function loadDemandAnalytics() {
      var dirSel = document.getElementById('da-directory');
      var qs = dirSel.value ? '?directory_id=' + encodeURIComponent(dirSel.value) : '';
      return apiGet('/analytics/demand/config' + qs).then(function (cfg) {
        daCfg = cfg;
        var s = cfg.settings || {};

        var keep = dirSel.value;
        dirSel.innerHTML = '<option value="">All directories (network)</option>';
        (cfg.directories || []).forEach(function (d) {
          var o = document.createElement('option');
          o.value = d.id; o.textContent = d.name; dirSel.appendChild(o);
        });
        dirSel.value = keep;

        var catSel = document.getElementById('da-category');
        catSel.innerHTML = '<option value="">All categories</option>';
        (cfg.categories || []).forEach(function (k) {
          var o = document.createElement('option');
          o.value = k.id; o.textContent = k.name; catSel.appendChild(o);
        });

        var daySel = document.getElementById('da-days');
        daySel.innerHTML = '';
        (s.window_options_days || [7, 30, 90, 365]).forEach(function (d) {
          var o = document.createElement('option');
          o.value = d; o.textContent = 'Last ' + d + ' days'; daySel.appendChild(o);
        });
        daySel.value = s.default_window_days || 90;

        document.getElementById('da-bucket').value = s.bucket_size || 'hour';
        document.getElementById('da-bucket-default').value = s.bucket_size || 'hour';
        document.getElementById('da-windows').value = (s.window_options_days || []).join(',');
        document.getElementById('da-default-window').value = s.default_window_days || 90;
        document.getElementById('da-topn').value = s.top_categories || 5;
        document.getElementById('da-rowlimit').value = s.export_row_limit || 5000;

        return daLoad();
      }).catch(function (e) {
        var b = document.getElementById('da-badge');
        b.textContent = 'error: ' + e.message;
        b.className = 'pk-badge pk-missing';
      });
    }

function daLoad() {
      var badge = document.getElementById('da-badge');
      badge.textContent = 'loading…';
      badge.className = 'pk-badge pk-missing';
      var params = daParams();

      return apiGet('/analytics/demand/matrix' + params).then(function (m) {
        var s = m.summary || {};
        document.getElementById('da-summary').textContent =
          (s.total_events || 0) + ' events · ' + (s.distinct_areas || 0) + ' areas · ' +
          (s.distinct_categories || 0) + ' categories · ' + (s.distinct_visitors || 0) +
          ' visitors · window ' + ((m.scope && m.scope.days) || '?') + 'd · bucket ' +
          ((m.scope && m.scope.bucket) || '');
        var empty = document.getElementById('da-empty');
        if (m.has_data) { empty.classList.add('hidden'); } else { empty.classList.remove('hidden'); }
        daRenderChart(m.rows || [], (m.scope && m.scope.bucket) || 'bucket');
        daRenderTable(m.rows || []);
        badge.textContent = m.has_data ? ('OK · ' + m.row_count + ' rows') : 'no data yet';
        badge.className = 'pk-badge ' + (m.has_data ? 'pk-ok' : 'pk-missing');
        return apiGet('/analytics/demand/rollups' + params);
      }).then(function (r) {
        daRenderRollups(r);
      }).catch(function (e) {
        badge.textContent = 'error: ' + e.message;
        badge.className = 'pk-badge pk-missing';
      });
    }

function daRenderChart(rows, bucketLabel) {
      var host = document.getElementById('da-chart');
      var byBucket = {};
      rows.forEach(function (r) {
        var k = r.bucket_label || '?';
        byBucket[k] = (byBucket[k] || 0) + (r.events || 0);
      });
      var keys = Object.keys(byBucket);
      if (!keys.length) { host.innerHTML = ''; return; }
      keys.sort(function (a, b) { return (byBucket[b] - byBucket[a]); });
      keys = keys.slice(0, 24);
      var max = 1;
      keys.forEach(function (k) { if (byBucket[k] > max) max = byBucket[k]; });

      var barW = 34, gap = 10, h = 120, top = 16;
      var w = keys.length * (barW + gap) + gap;
      var svg = '<svg width="' + w + '" height="' + (h + 40) + '" role="img" aria-label="Demand by ' + daEsc(bucketLabel) + '">';
      keys.forEach(function (k, i) {
        var v = byBucket[k];
        var bh = Math.round((v / max) * h);
        var x = gap + i * (barW + gap);
        var y = top + (h - bh);
        svg += '<rect x="' + x + '" y="' + y + '" width="' + barW + '" height="' + bh + '" rx="3" fill="#38bdf8"></rect>';
        svg += '<text x="' + (x + barW / 2) + '" y="' + (y - 4) + '" font-size="10" fill="#cbd5e1" text-anchor="middle">' + v + '</text>';
        svg += '<text x="' + (x + barW / 2) + '" y="' + (top + h + 14) + '" font-size="9" fill="#8aa0b8" text-anchor="middle">' + daEsc(k) + '</text>';
      });
      svg += '</svg>';
      host.innerHTML = '<div style="font-size:.78rem;color:var(--text-muted,#8aa0b8);margin-bottom:4px">Demand volume by ' + daEsc(bucketLabel) + ' (top ' + keys.length + ' of the returned rows)</div>' + svg;
    }

function daRenderTable(rows) {
      var host = document.getElementById('da-table');
      if (!rows.length) { host.innerHTML = ''; return; }
      var shown = rows.slice(0, 100);
      var html = '<table style="width:100%;border-collapse:collapse;font-size:.8rem">' +
        '<thead><tr>' +
        ['Area', 'City', 'Category', 'Bucket', 'Hour', 'DOW', 'Events', 'Visitors', 'Sessions', 'Views', 'Searches', 'Calls', 'Web', 'Dir']
          .map(function (h) { return '<th style="text-align:left;padding:6px;border-bottom:1px solid var(--border,#1e2a3a)">' + h + '</th>'; }).join('') +
        '</tr></thead><tbody>';
      shown.forEach(function (r) {
        html += '<tr>' +
          '<td style="padding:5px 6px">' + daEsc(r.area) + '</td>' +
          '<td style="padding:5px 6px">' + daEsc(r.city) + '</td>' +
          '<td style="padding:5px 6px">' + daEsc(r.category) + '</td>' +
          '<td style="padding:5px 6px">' + daEsc(r.bucket_label) + '</td>' +
          '<td style="padding:5px 6px">' + r.hour_of_day + '</td>' +
          '<td style="padding:5px 6px">' + r.day_of_week + '</td>' +
          '<td style="padding:5px 6px">' + r.events + '</td>' +
          '<td style="padding:5px 6px">' + r.unique_visitors + '</td>' +
          '<td style="padding:5px 6px">' + r.sessions + '</td>' +
          '<td style="padding:5px 6px">' + r.views + '</td>' +
          '<td style="padding:5px 6px">' + r.searches + '</td>' +
          '<td style="padding:5px 6px">' + r.phone_clicks + '</td>' +
          '<td style="padding:5px 6px">' + r.website_clicks + '</td>' +
          '<td style="padding:5px 6px">' + r.direction_clicks + '</td>' +
          '</tr>';
      });
      html += '</tbody></table>';
      if (rows.length > shown.length) {
        html += '<div style="font-size:.75rem;color:var(--text-muted,#8aa0b8);margin-top:4px">Showing first ' + shown.length + ' of ' + rows.length + ' rows — use an export for the full set.</div>';
      }
      host.innerHTML = html;
    }

function daRollupTable(title, cols, rows, mapFn) {
      if (!rows || !rows.length) { return '<div style="font-size:.8rem;color:var(--text-muted,#8aa0b8);margin:6px 0">' + daEsc(title) + ': no data yet</div>'; }
      var h = '<div style="font-size:.82rem;font-weight:600;margin:8px 0 4px">' + daEsc(title) + '</div>' +
        '<table style="width:100%;border-collapse:collapse;font-size:.78rem"><thead><tr>' +
        cols.map(function (c) { return '<th style="text-align:left;padding:5px;border-bottom:1px solid var(--border,#1e2a3a)">' + daEsc(c) + '</th>'; }).join('') +
        '</tr></thead><tbody>';
      rows.forEach(function (r) {
        h += '<tr>' + mapFn(r).map(function (v) { return '<td style="padding:4px 5px">' + daEsc(v) + '</td>'; }).join('') + '</tr>';
      });
      return h + '</tbody></table>';
    }

function daRenderRollups(r) {
      var host = document.getElementById('da-rollups');
      if (!r) { host.innerHTML = ''; return; }
      var mix = r.search_vs_view || {};
      var html = '';
      html += daRollupTable('Top category per area', ['Area', 'Category', 'Events'],
        r.top_category_per_area, function (x) { return [x.area, x.category, x.events]; });
      html += daRollupTable('Peak hour per category', ['Category', 'Peak hour', 'Events'],
        r.peak_hour_per_category, function (x) { return [x.category, ('0' + x.hour_of_day).slice(-2) + ':00', x.events]; });
      html += '<div style="font-size:.82rem;font-weight:600;margin:10px 0 4px">Search vs view mix</div>' +
        '<div style="font-size:.8rem;color:var(--text-secondary,#cbd5e1)">' + (mix.searches || 0) + ' searches · ' +
        (mix.views || 0) + ' views · ' + (mix.other_events || 0) + ' other events · ' +
        (mix.phone_clicks || 0) + ' phone clicks · ' + (mix.website_clicks || 0) + ' website clicks</div>';
      html += daRollupTable('Unmet demand (searches that returned nothing)', ['Category', 'Term', 'Searches'],
        r.unmet_demand, function (x) { return [x.category, x.term, x.zero_result_searches]; });
      html += daRollupTable('Supply by category (businesses listed)', ['Category', 'Businesses', 'Claimed'],
        r.supply_by_category, function (x) { return [x.category, x.businesses, x.claimed]; });
      host.innerHTML = html;
    }

function daExport(format, scope) {
      var params = daParams();
      var path = API_BASE + '/analytics/demand/export' + params +
        (params ? '&' : '?') + 'format=' + encodeURIComponent(format) + '&scope=' + encodeURIComponent(scope);
      var authToken = token || localStorage.getItem('md_admin_token');
      var headers = {};
      if (authToken) headers['Authorization'] = 'Bearer ' + authToken;
      var status = document.getElementById('da-settings-status');
      return fetch(path, { headers: headers }).then(function (res) {
        if (!res.ok) { throw new Error('Export failed (' + res.status + ')'); }
        return res.text();
      }).then(function (txt) {
        var blob = new Blob([txt], { type: format === 'json' ? 'application/json' : 'text/csv' });
        var a = document.createElement('a');
        a.href = URL.createObjectURL(blob);
        a.download = 'demand_' + scope + '.' + (format === 'json' ? 'json' : 'csv');
        document.body.appendChild(a);
        a.click();
        a.remove();
        setTimeout(function () { URL.revokeObjectURL(a.href); }, 4000);
        status.textContent = 'exported demand_' + scope + '.' + (format === 'json' ? 'json' : 'csv');
      }).catch(function (e) {
        status.textContent = 'export error: ' + e.message;
      });
    }

function daSaveSettings() {
      var status = document.getElementById('da-settings-status');
      var dir = document.getElementById('da-directory').value;
      var windows = (document.getElementById('da-windows').value || '')
        .split(',').map(function (v) { return parseInt(v.trim(), 10); })
        .filter(function (n) { return !isNaN(n) && n > 0; });
      var body = {
        directory_id: dir || null,
        default_window_days: parseInt(document.getElementById('da-default-window').value, 10) || null,
        top_categories: parseInt(document.getElementById('da-topn').value, 10) || null,
        export_row_limit: parseInt(document.getElementById('da-rowlimit').value, 10) || null,
        bucket_size: document.getElementById('da-bucket-default').value
      };
      if (windows.length) body.window_options_days = windows;
      status.textContent = 'saving…';
      return apiFetch('PUT', '/analytics/demand/config', body).then(function (res) {
        status.textContent = 'saved — windows: ' + ((res.settings && res.settings.window_options_days) || []).join(', ') +
          ' · default ' + (res.settings && res.settings.default_window_days) + 'd' +
          ' · bucket ' + (res.settings && res.settings.bucket_size) +
          ' · top ' + (res.settings && res.settings.top_categories) +
          ' · cap ' + (res.settings && res.settings.export_row_limit);
        return loadDemandAnalytics();
      }).catch(function (e) {
        status.textContent = 'save error: ' + e.message;
      });
    }

  /* ============================================================
     📞 Calls (card B91) — per-directory + platform call log and tracking numbers.
     GET /call-logs                       (operator, platform view)
     GET /phone-numbers                   (operator, platform view)
     GET /directories/:slug/call-logs     (directory-scoped)
     GET /directories/:slug/phone-numbers (directory-scoped; handler was unmounted, now live)
     Read-only: numbers are provisioned by the telephony provider. All calls ride the
     panel's token and the /api/v1 base so nothing drifts from the rest of the console.
     ============================================================ */
  (function () {
    var API = '/api/v1';
    var LOGS = [], NUMS = [];
    function tok() { try { return localStorage.getItem('md_admin_token'); } catch (e) { return null; } }
    function esc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
      });
    }
    function req(path) {
      var h = {}; var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      return fetch(API + path, { headers: h }).then(function (r) {
        return r.text().then(function (txt) {
          var d = null; try { d = txt ? JSON.parse(txt) : null; } catch (e) {}
          if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
          return d;
        });
      });
    }
    function post(path, body) {
      var h = { 'Content-Type': 'application/json' }; var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      return fetch(API + path, { method: 'POST', headers: h, body: body ? JSON.stringify(body) : '{}' }).then(function (r) {
        return r.text().then(function (txt) {
          var d = null; try { d = txt ? JSON.parse(txt) : null; } catch (e) {}
          if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
          return d;
        });
      });
    }
    function status(msg) { var el = document.getElementById('cl-status'); if (el) el.textContent = msg || ''; }
    function sel() { var el = document.getElementById('cl-directory'); return el ? el.value : ''; }
    function dur(sec) {
      var s = parseInt(sec, 10); if (!s || s < 0) s = 0;
      var m = Math.floor(s / 60); s = s % 60;
      return m + 'm ' + (s < 10 ? '0' : '') + s + 's';
    }
    function ts(v) { return v ? String(v).replace('T', ' ').slice(0, 16) : ''; }

    function loadDirs() {
      var el = document.getElementById('cl-directory'); if (!el) return;
      req('/directories?per_page=100').then(function (r) {
        var dirs = (r && r.data) || [];
        var saved = null; try { saved = localStorage.getItem('cl_dir'); } catch (e) {}
        var h = '<option value="">All directories (platform view)</option>';
        dirs.forEach(function (d) {
          h += '<option value="' + esc(d.slug) + '">' + esc(d.name || d.slug) + ' (' + esc(d.slug) + ')</option>';
        });
        el.innerHTML = h;
        if (saved) el.value = saved;
        load();
      }).catch(function (e) {
        el.innerHTML = '<option value="">Could not load directories</option>';
        status('Could not load directories: ' + e.message);
      });
    }

    function load() {
      if (!document.getElementById('cl-list')) return;
      var slug = sel();
      try { localStorage.setItem('cl_dir', slug); } catch (e) {}
      var logPath = slug ? ('/directories/' + encodeURIComponent(slug) + '/call-logs?limit=200')
                         : '/call-logs?limit=200';
      var numPath = slug ? ('/directories/' + encodeURIComponent(slug) + '/phone-numbers?limit=200')
                         : '/phone-numbers?limit=200';
      status('Loading…');
      Promise.all([req(logPath), req(numPath)]).then(function (res) {
        LOGS = Array.isArray(res[0]) ? res[0] : [];
        NUMS = Array.isArray(res[1]) ? res[1] : [];
        renderStats(); render(); renderNumbers();
        var badge = document.getElementById('cl-badge');
        if (badge) {
          badge.textContent = LOGS.length + ' call' + (LOGS.length === 1 ? '' : 's');
          badge.className = 'pk-badge ' + (LOGS.length ? 'pk-ok' : 'pk-missing');
        }
        status('');
      }).catch(function (e) { status('Failed: ' + e.message); });
    }

    function renderStats() {
      var el = document.getElementById('cl-stats'); if (!el) return;
      var missed = 0, completed = 0, leads = 0, durTotal = 0;
      LOGS.forEach(function (l) {
        if (l.call_status === 'missed') missed++;
        if (l.call_status === 'completed') completed++;
        if (l.lead_name) leads++;
        durTotal += parseInt(l.duration_seconds, 10) || 0;
      });
      var avg = LOGS.length ? Math.round(durTotal / LOGS.length) : 0;
      function card(v, label) {
        return '<div class="stat-card"><div class="stat-value">' + v + '</div><div class="stat-label">' + label + '</div></div>';
      }
      el.innerHTML = card(LOGS.length, 'Calls') + card(missed, 'Missed') + card(completed, 'Completed') +
        card(leads, 'Leads') + card(avg + 's', 'Avg duration');
    }

    function render() {
      var el = document.getElementById('cl-list'); if (!el) return;
      var f = (document.getElementById('cl-filter').value || '');
      var rows = LOGS.filter(function (l) { return !f || l.call_status === f; });
      var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.8rem">' +
        '<thead><tr><th>When</th><th>Caller</th><th>Direction</th><th>Status</th><th>Duration</th><th>Lead</th><th>Business</th></tr></thead><tbody>';
      if (!rows.length) {
        html += '<tr><td colspan="7" style="opacity:.6">No calls' + (f ? ' with that status' : ' recorded') + '.</td></tr>';
      }
      rows.forEach(function (l) {
        html += '<tr><td>' + esc(ts(l.created_at)) + '</td><td>' + esc(l.caller_number || '—') + '</td>' +
          '<td>' + esc(l.direction || '') + '</td><td>' + esc(l.call_status || '') + '</td>' +
          '<td>' + esc(dur(l.duration_seconds)) + '</td><td>' + esc(l.lead_name || '—') + '</td>' +
          '<td>' + esc(l.business_id ? String(l.business_id).slice(0, 8) + '…' : '—') + '</td></tr>';
      });
      html += '</tbody></table>';
      el.innerHTML = html;
    }

    function renderNumbers() {
      var el = document.getElementById('cl-numbers'); if (!el) return;
      var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.8rem">' +
        '<thead><tr><th>Number</th><th>Name</th><th>Provider</th><th>Forwards to</th><th>Logging</th><th>Status</th><th></th></tr></thead><tbody>';
      if (!NUMS.length) {
        html += '<tr><td colspan="7" style="opacity:.6">No tracking numbers' + (sel() ? ' in this directory' : '') + '.</td></tr>';
      }
      NUMS.forEach(function (n) {
        var prov = '';
        if (n.status !== 'provisioned') {
          prov = '<button class="btn btn-ghost btn-sm" onclick="window.__clProvision(\'' + esc(n.id) + '\')">Provision</button>';
        }
        html += '<tr><td><b>' + esc(n.phone_number) + '</b></td><td>' + esc(n.friendly_name || '—') + '</td>' +
          '<td>' + esc(n.provider || '—') + '</td><td>' + esc(n.forwarding_number || '—') + '</td>' +
          '<td>' + (n.call_logging ? 'on' : 'off') + '</td><td>' + esc(n.status || '') + '</td><td>' + prov + '</td></tr>';
      });
      html += '</tbody></table>';
      el.innerHTML = html;
    }

    function provision(id) {
      status('Provisioning…');
      post('/phone-numbers/' + encodeURIComponent(id) + '/provision').then(function (r) {
        status('Number ' + (r && r.phone_number ? r.phone_number : '') + ' provisioned.');
        load();
      }).catch(function (e) { status('Provision failed: ' + e.message); });
    }

    window.__clLoad = load;
    window.__clRender = render;
    window.__clProvision = provision;
    var inited = false;
    function init() {
      if (inited || !document.getElementById('calls-section')) return;
      inited = true;
      // Carry the console's chosen city into this card's scope, like the other per-directory cards.
      document.addEventListener('md-context-change', function (e) {
        try {
          var sc = (e && e.detail && e.detail.scope) || '';
          if (sc.indexOf('dir:') === 0 && window.MDContextBar && window.MDContextBar.dirsForScope) {
            var ds = window.MDContextBar.dirsForScope(sc);
            var el = document.getElementById('cl-directory');
            if (ds && ds.length && el && el.value !== ds[0].slug) { el.value = ds[0].slug; load(); }
          }
        } catch (err) {}
      });
      loadDirs();
    }
    document.addEventListener('DOMContentLoaded', init);
    if (document.readyState === 'complete' || document.readyState === 'interactive') setTimeout(init, 400);
  })();

/* folded from zaarhub-analytics.html */
(function(){

const API = '/api/v1/zaarhub/analytics';
let currentTab = 'offers';
let rangeStart = '';
let rangeEnd = '';

function rangeQS() {
  const p = new URLSearchParams();
  if (rangeStart) p.set('start', rangeStart);
  if (rangeEnd) p.set('end', rangeEnd);
  return p.toString();
}

function applyRange() {
  rangeStart = document.getElementById('rng-start').value;
  rangeEnd = document.getElementById('rng-end').value;
  if (rangeStart && rangeEnd && rangeStart > rangeEnd) {
    document.getElementById('rng-note').textContent = 'The "From" date must be on or before the "To" date.';
    return;
  }
  loadTab(currentTab);
}

function clearRange() {
  document.getElementById('rng-start').value = '';
  document.getElementById('rng-end').value = '';
  rangeStart = '';
  rangeEnd = '';
  document.getElementById('rng-note').textContent = 'Applies to the Top Offers and Recent Claims tables.';
  loadTab(currentTab);
}

async function init() {
  try {
    const res = await fetch(`${API}/overview`);
    const d = await res.json();
    const t = d.totals;
    document.getElementById('v-cities').textContent = t.cities;
    document.getElementById('v-listings').textContent = t.listings.toLocaleString();
    document.getElementById('v-offers').textContent = t.active_offers;
    document.getElementById('v-claims').textContent = t.total_claims.toLocaleString();
    document.getElementById('v-today').textContent = t.claims_today;
    document.getElementById('v-rate').textContent = t.redemption_rate;

    // Weekly chart
    const chart = document.getElementById('weekly-chart');
    if (d.weekly_trend?.length) {
      const max = Math.max(1, ...d.weekly_trend.map(w => w.claims));
      chart.innerHTML = d.weekly_trend.map(w => {
        const pct = (w.claims / max * 100).toFixed(0);
        const date = w.date.slice(5);
        return `<div class="bar-item"><span class="bar-count">${w.claims}</span><div class="bar" style="height:${pct}%"></div><span class="bar-label">${date}</span></div>`;
      }).join('');
    } else {
      chart.innerHTML = '<div class="empty" style="width:100%">No claims yet this week</div>';
    }
  } catch(e) { console.error(e); }

  loadTab(currentTab);
}

async function loadTab(tab) {
  const el = document.getElementById('tab-content');
  el.innerHTML = '<div class="loading">Loading...</div>';

  try {
    let url, headers, rows;
    const qs = rangeQS();
    const suffix = qs ? '&' + qs : '';
    switch(tab) {
      case 'offers':
        url = `${API}/offers?per_page=50${suffix}`;
        break;
      case 'claims':
        url = `${API}/claims?per_page=50${suffix}`;
        break;
      case 'cities':
        url = `${API}/cities`;
        break;
      case 'categories':
        url = `${API}/categories`;
        break;
    }
    const res = await fetch(url);
    const d = await res.json();

    if (!res.ok) {
      el.innerHTML = '<div class="empty">⚠️ ' + esc(d.message || 'Failed to load data') + '</div>';
      return;
    }

    const note = document.getElementById('rng-note');
    if (note) {
      note.textContent = (tab === 'offers' || tab === 'claims') && qs
        ? 'Showing ' + (tab === 'offers' ? 'offers' : 'claims') + ' from ' + (d.range?.start || '…').slice(0, 10) + ' to ' + (d.range?.end || '…').slice(0, 10) + '.'
        : 'Applies to the Top Offers and Recent Claims tables.';
    }

    if (tab === 'offers') renderOffers(d.offers, el);
    else if (tab === 'claims') renderClaims(d.claims, el);
    else if (tab === 'cities') renderCities(d.cities, el);
    else if (tab === 'categories') renderCategories(d.categories, el);
  } catch(e) {
    el.innerHTML = '<div class="empty">⚠️ Failed to load data</div>';
  }
}

function renderOffers(offers, el) {
  if (!offers?.length) { el.innerHTML = '<div class="empty">No offers yet</div>'; return; }
  let html = `<table><thead><tr><th>Offer</th><th>Business</th><th>Type</th><th>Discount</th><th>Claims</th><th>Redeemed</th><th>Rate</th></tr></thead><tbody>`;
  offers.forEach(o => {
    html += `<tr>
      <td><strong>${esc(o.offer_title)}</strong></td>
      <td>${esc(o.business_name)} <span class="badge orange">${esc(o.category||'')}</span></td>
      <td><span class="badge blue">${esc(o.offer_type)}</span></td>
      <td>${esc(o.discount_value||'—')}</td>
      <td><strong>${o.total_claims}</strong> ${o.max_claims ? `/ ${o.max_claims}` : ''}</td>
      <td>${o.total_redeemed}</td>
      <td><span class="badge ${parseFloat(o.redemption_rate) > 20 ? 'green' : 'orange'}">${o.redemption_rate}</span></td>
    </tr>`;
  });
  html += '</tbody></table>';
  el.innerHTML = html;
}

function renderClaims(claims, el) {
  if (!claims?.length) { el.innerHTML = '<div class="empty">No claims yet</div>'; return; }
  let html = `<table><thead><tr><th>Time</th><th>Business</th><th>Offer</th><th>Promo Code</th><th>Email/Phone</th><th>Status</th></tr></thead><tbody>`;
  claims.forEach(c => {
    const email = c.email || c.phone || c.visitor_id?.slice(0,8) || 'anon';
    const status = c.redeemed ? '<span class="badge green">✅ Redeemed</span>' : '<span class="badge orange">📋 Claimed</span>';
    html += `<tr>
      <td>${c.claimed_at?.replace('T',' ')?.slice(0,19) || '—'}</td>
      <td><strong>${esc(c.business_name)}</strong></td>
      <td>${esc(c.offer_title)}</td>
      <td><code>${c.promo_code || '—'}</code></td>
      <td>${esc(email)}</td>
      <td>${status}</td>
    </tr>`;
  });
  html += '</tbody></table>';
  el.innerHTML = html;
}

function renderCities(cities, el) {
  if (!cities?.length) { el.innerHTML = '<div class="empty">No city data</div>'; return; }
  let html = `<table><thead><tr><th>City</th><th>Listings</th><th>Offers</th><th>Claims</th><th>Redeemed</th><th>Rate</th></tr></thead><tbody>`;
  cities.forEach(c => {
    html += `<tr>
      <td><a href="/zaarhub/${c.city_slug}" style="color:var(--brand);font-weight:700">${esc(c.city_name)}</a></td>
      <td>${c.listing_count.toLocaleString()}</td>
      <td>${c.offer_count}</td>
      <td><strong>${c.claim_count}</strong></td>
      <td>${c.redeemed_count}</td>
      <td><span class="badge ${parseFloat(c.redemption_rate) > 20 ? 'green' : 'orange'}">${c.redemption_rate}</span></td>
    </tr>`;
  });
  html += '</tbody></table>';
  el.innerHTML = html;
}

function renderCategories(cats, el) {
  if (!cats?.length) { el.innerHTML = '<div class="empty">No category data</div>'; return; }
  let html = `<table><thead><tr><th>Category</th><th>Listings</th><th>Offers</th><th>Claims</th></tr></thead><tbody>`;
  cats.forEach(c => {
    html += `<tr>
      <td><strong>${esc(c.category)}</strong></td>
      <td>${c.listing_count.toLocaleString()}</td>
      <td>${c.offer_count}</td>
      <td>${c.claim_count}</td>
    </tr>`;
  });
  html += '</tbody></table>';
  el.innerHTML = html;
}

function switchTab(btn, tab) {
  document.querySelectorAll('.tab').forEach(t => t.classList.remove('active'));
  btn.classList.add('active');
  currentTab = tab;
  loadTab(tab);
}

function esc(s) {
  if (!s) return '';
  const d = document.createElement('div');
  d.textContent = s;
  return d.innerHTML;
}

init();

window.MDMod = window.MDMod || {}; window.MDMod["analytics"] = {rangeQS:rangeQS,applyRange:applyRange,clearRange:clearRange,init:init,loadTab:loadTab,renderOffers:renderOffers,renderClaims:renderClaims,renderCities:renderCities,renderCategories:renderCategories,switchTab:switchTab,esc:esc};

})();
