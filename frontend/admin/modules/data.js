/* Module: data — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("data", "      <!-- \ud83e\udded Data Enrichment (Round 11 / T4) \u2014 the rotating re-enrichment cycle.\n           Cadence/batch/enabled are DB-driven; the provider is read from\n           provider_keys at call time. No provider = a recorded SKIP, never a\n           fabricated success. Businesses rotate oldest-enriched-first. -->\n      <div class=\"feature-card\" id=\"data-enrichment-section\">\n        <h3>\ud83e\udded Data Enrichment\n          <span class=\"pk-badge pk-missing\" id=\"de-badge\" style=\"float:right\">loading\u2026</span>\n        </h3>\n        <p class=\"feature-subtitle\">Rotating re-enrichment of phone / website / address / geo across the directory. The <b>provider comes from Provider API Keys</b> (Google Places \u00b7 SerpAPI \u00b7 Bing \u00b7 Google CSE \u00b7 Apify) \u2014 pick one here or leave it on auto. <b>OpenStreetMap (free, no key)</b> is the built-in fallback and can also be pinned here, so enrichment still runs with no paid API at all. <b>Apify is metered and paid per use</b>, so it is never chosen automatically: add its token on the Provider API Keys card and <b>pin it here</b> to switch it on. With nothing configured (or a key the provider rejects) the run records a <b>skip/error</b> and enriches nothing. Every source only <b>fills empty fields</b> \u2014 it never overwrites what an owner or admin typed. By default the auto-refresh touches <b>unclaimed</b> listings only: once a real owner claims a business, their data is authoritative and the cycle leaves it alone.</p>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n          <select class=\"pk-input\" id=\"de-dir\" onchange=\"window.__deLoad()\"><option value=\"\">Global default</option></select>\n          <label style=\"font-size:.8rem;display:flex;gap:6px;align-items:center\"><input type=\"checkbox\" id=\"de-enabled\"> Enabled (scheduler runs it)</label>\n          <label style=\"font-size:.8rem;display:flex;gap:6px;align-items:center;max-width:340px\" title=\"A claimed business is one a real owner manages. Their data is authoritative, so the auto-refresh never overwrites it.\"><input type=\"checkbox\" id=\"de-unclaimed\"> Only refresh <b>unclaimed</b> businesses \u2014 never a listing an owner has claimed</label>\n          <input class=\"pk-input\" id=\"de-cadence\" type=\"number\" min=\"1\" placeholder=\"cadence (hours)\" style=\"flex:0 1 150px\">\n          <input class=\"pk-input\" id=\"de-batch\" type=\"number\" min=\"1\" max=\"500\" placeholder=\"batch size\" style=\"flex:0 1 130px\">\n          <select class=\"pk-input\" id=\"de-provider\"></select>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__deSave()\">Save settings</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__deRun()\">\u25b6 Run now</button>\n          <span class=\"feature-status\" id=\"de-status\"></span>\n        </div>\n        <div id=\"de-sources\" style=\"margin-top:10px\"></div>\n        <!-- B83 item 2 \u2014 ONE SEARCH: every enabled source queried at once, one merged result. -->\n        <div id=\"de-onesearch\" style=\"margin-top:12px;border-top:1px solid var(--border,#1e2a3a);padding-top:10px\">\n          <div style=\"font-weight:600;font-size:.85rem;margin-bottom:4px\">\ud83d\udd0e One search \u2014 look it up in every enabled source at once\n            <span style=\"font-weight:400;color:var(--text-secondary)\">\u2014 the sources you ticked above are queried in parallel and merged into one record; each field shows where it came from. Nothing is written until you press Add.</span>\n          </div>\n          <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n            <input class=\"pk-input\" id=\"de-one-q\" placeholder=\"e.g. Sunrise Organic Farm Orlando FL\" style=\"flex:1 1 340px\">\n            <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__deOneSearch()\">\ud83d\udd0e Search all sources</button>\n            <span class=\"feature-status\" id=\"de-one-status\"></span>\n          </div>\n          <div id=\"de-one-results\" style=\"margin-top:10px\"></div>\n        </div>\n        <div class=\"feature-status\" id=\"de-summary\" style=\"margin-top:8px\">no run recorded yet</div>\n        <div id=\"de-logs\" style=\"margin-top:10px\"></div>\n      </div>\n\n      <!-- \ud83e\uddea Data Company (B91/B117 gap #9) \u2014 the data-source toolbelt: Google Places lookup +\n           details, Yelp lookup, the business-verification queue, and bulk export. Every back end\n           below existed with NO operator surface until now (routes in data_company.rs). Keys are\n           read from Provider API Keys at call time; a provider with no key says so plainly. -->\n      <div class=\"feature-card\" id=\"data-company-section\">\n        <h3>\ud83e\uddea Data Company\n          <span class=\"pk-badge\" id=\"dc-badge\" style=\"float:right\">loading\u2026</span>\n        </h3>\n        <p class=\"feature-subtitle\">The data toolbelt for this directory: look a business up in <b>Google Places</b> (autocomplete \u2192 details), search <b>Yelp</b>, work the <b>business verification</b> queue, and <b>bulk-export</b> the directory's records as JSON or CSV. Google/Yelp keys come from <b>Provider API Keys</b>; a provider that is not configured tells you instead of failing silently.</p>\n\n        <!-- \ud83d\udcc8 The product itself: demand data from real visitor events (searches, unmet demand,\n             what people looked for by area/category). Same figures as the full Demand Analytics\n             screen, summarised here so this tab is the data business, not only its toolbelt. -->\n        <h4 style=\"margin-top:6px\">\ud83d\udcc8 Demand data \u2014 what people actually searched for</h4>\n        <p class=\"feature-subtitle\" style=\"margin:0 0 8px\">Counted from real visitor events on the public site: searches, views, and the searches that came back with <b>nothing</b> (unmet demand \u2014 the gap worth selling). This is the licenceable data product; the full grid, chart and exports live in <b>Demand Analytics</b>.</p>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n          <select class=\"pk-input\" id=\"dc-demand-dir\"><option value=\"\">All directories (network)</option></select>\n          <select class=\"pk-input\" id=\"dc-demand-days\">\n            <option value=\"7\">Last 7 days</option>\n            <option value=\"30\">Last 30 days</option>\n            <option value=\"90\" selected>Last 90 days</option>\n            <option value=\"365\">Last 365 days</option>\n          </select>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__dcDemandLoad()\">\u21bb Refresh demand</button>\n          <a class=\"btn btn-ghost btn-sm\" href=\"#demand-analytics-section\">Open full Demand Analytics \u2192</a>\n          <span class=\"feature-status\" id=\"dc-demand-status\">demand not loaded yet</span>\n        </div>\n        <div id=\"dc-demand-summary\" style=\"margin-top:10px;font-size:.9rem\"></div>\n        <div id=\"dc-demand-unmet\" style=\"margin-top:10px\"></div>\n        <div id=\"dc-demand-cats\" style=\"margin-top:10px\"></div>\n\n        <!-- Google Places lookup -->\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n          <select class=\"pk-input\" id=\"dc-psearch-dir\"><option value=\"\">All / default</option></select>\n          <input class=\"pk-input\" id=\"dc-psearch-q\" placeholder=\"Search Google Places\u2026 e.g. coffee Orlando\" style=\"flex:1 1 320px\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__dcPlacesSearch()\">\ud83d\udd0d Search Places</button>\n          <span class=\"feature-status\" id=\"dc-psearch-status\"></span>\n        </div>\n        <div id=\"dc-psearch-results\" style=\"margin-top:10px\"></div>\n\n        <!-- Yelp lookup -->\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-top:14px\">\n          <select class=\"pk-input\" id=\"dc-yelp-dir\"><option value=\"\">All / default</option></select>\n          <input class=\"pk-input\" id=\"dc-yelp-term\" placeholder=\"term (e.g. coffee)\" style=\"flex:0 1 180px\">\n          <input class=\"pk-input\" id=\"dc-yelp-loc\" placeholder=\"location (e.g. Orlando, FL)\" style=\"flex:0 1 220px\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__dcYelpSearch()\">\ud83d\udd0d Search Yelp</button>\n          <span class=\"feature-status\" id=\"dc-yelp-status\"></span>\n        </div>\n        <div id=\"dc-yelp-results\" style=\"margin-top:10px\"></div>\n\n        <!-- Verification queue -->\n        <h4 style=\"margin-top:18px\">Business verifications</h4>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n          <input class=\"pk-input\" id=\"dc-v-biz\" autocomplete=\"off\" placeholder=\"Search a business by name\u2026\" oninput=\"window.__dcVerifSearchBiz()\" style=\"flex:1 1 340px\">\n          <input type=\"hidden\" id=\"dc-v-biz-id\">\n          <select class=\"pk-input\" id=\"dc-v-method\">\n            <option value=\"manual\">Manual review</option>\n            <option value=\"auto_domain\">Automatic (website domain)</option>\n            <option value=\"document\">Document upload</option>\n            <option value=\"phone\">Phone call</option>\n          </select>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__dcVerifCreate()\">\uff0b Request verification</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__dcVerifLoad()\">\u21bb Refresh</button>\n          <span class=\"feature-status\" id=\"dc-v-status\"></span>\n        </div>\n        <div id=\"dc-v-biz-results\" style=\"font-size:.8rem;margin:2px 0 6px\"></div>\n        <div id=\"dc-v-list\" style=\"margin-top:10px\"></div>\n\n        <!-- Bulk export -->\n        <h4 style=\"margin-top:18px\">Bulk export</h4>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n          <select class=\"pk-input\" id=\"dc-x-entity\">\n            <option value=\"businesses\">businesses</option>\n            <option value=\"reviews\">reviews</option>\n            <option value=\"contacts\">contacts (CRM)</option>\n            <option value=\"deals\">deals</option>\n          </select>\n          <select class=\"pk-input\" id=\"dc-x-dir\"><option value=\"\">All directories</option></select>\n          <select class=\"pk-input\" id=\"dc-x-format\">\n            <option value=\"json\">JSON</option>\n            <option value=\"csv\">CSV</option>\n          </select>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__dcExport()\">\u2b07 Download</button>\n          <span class=\"feature-status\" id=\"dc-x-status\"></span>\n        </div>\n      </div>\n\n      <!-- B112 \u2014 complete per-entity export: one record (business / supplier / customer) with\n           every linked row, or the whole directory in bulk, JSON + CSV, from the panel. -->\n      <div class=\"feature-card\" id=\"entity-export-section\">\n        <h3>\ud83d\udce6 Complete Export \u2014 one record or the whole directory</h3>\n        <p class=\"feature-subtitle\">\n          <b>Download a COMPLETE record for one entity</b> \u2014 a <b>business</b>, a <b>supplier</b> or a\n          <b>customer/user</b> \u2014 as its own row plus every record that hangs off it (reviews, claims,\n          loyalty, submissions, surveys, activity, deals \u2026), gathered together rather than scattered.\n          <b>JSON</b> for a machine, <b>CSV</b> (one section per related record) for a spreadsheet.\n          <b>Bulk</b> downloads every business, supplier or customer in a chosen directory. No code, no scripts.\n        </p>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>Entity type</label>\n            <select id=\"ex-kind\" onchange=\"window.__exInit()\">\n              <option value=\"business\">Business</option>\n              <option value=\"supplier\">Supplier</option>\n              <option value=\"customer\">Customer / user</option>\n            </select>\n          </div>\n          <div class=\"em-field\"><label>Entity id (single record)</label>\n            <input id=\"ex-id\" class=\"pk-input\" placeholder=\"paste a business / supplier / customer id\">\n          </div>\n          <div class=\"em-field\"><label>Directory (for bulk)</label>\n            <select id=\"ex-dir\" onchange=\"window.__exInit()\"></select>\n          </div>\n        </div>\n        <div class=\"pk-controls\" style=\"margin:10px 0\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__exEntity('json')\">\u2b07 This record \u2014 JSON</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__exEntity('csv')\">\u2b07 This record \u2014 CSV</button>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__exBulk('csv')\">\u2b07 Bulk \u2014 CSV</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__exBulk('json')\">\u2b07 Bulk \u2014 JSON</button>\n          <span class=\"feature-status\" id=\"ex-msg\"></span>\n        </div>\n        <p class=\"pk-desc\" style=\"font-size:.78rem;color:var(--text-muted,#8aa0b8)\">\n          \u201cComplete\u201d is the whole live catalog: every related record that points at the row.\n          Scoped to what you administer \u2014 an id you may not read returns a plain \u201cnot found\u201d.\n        </p>\n      </div>", 'main');

MDAdmin.queue(function () {
window.__exInit = function () {
      var sel = document.getElementById('ex-dir');
      if (!sel) return;
      var cur = sel.value;
      sel.innerHTML = (directories || []).map(function (d) {
        return '<option value="' + d.id + '">' + pkEsc((d.name || d.slug) + ' (' + (d.slug || '') + ')') + '</option>';
      }).join('');
      if (cur) sel.value = cur;
    };
});

function exStatus(msg, ok) {
      var el = document.getElementById('ex-msg');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok === false ? '#f87171' : '#22c55e';
    }

function exDownload(path, filename, format) {
      var authToken = token || localStorage.getItem('md_admin_token');
      var headers = {};
      if (authToken) headers['Authorization'] = 'Bearer ' + authToken;
      exStatus('exporting…');
      return fetch(API_BASE + path, { headers: headers }).then(function (res) {
        if (!res.ok) {
          return res.text().then(function (t) {
            var m; try { m = JSON.parse(t).message; } catch (e) { /* not JSON */ }
            throw new Error(m || ('Export failed (' + res.status + ')'));
          });
        }
        return res.text();
      }).then(function (txt) {
        var blob = new Blob([txt], { type: format === 'json' ? 'application/json' : 'text/csv' });
        var a = document.createElement('a');
        a.href = URL.createObjectURL(blob);
        a.download = filename;
        document.body.appendChild(a);
        a.click();
        a.remove();
        setTimeout(function () { URL.revokeObjectURL(a.href); }, 4000);
        exStatus('exported ' + filename);
      }).catch(function (e) { exStatus('export error: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__exEntity = function (format) {
      var kind = document.getElementById('ex-kind').value;
      var id = (document.getElementById('ex-id').value || '').trim();
      if (!id) { exStatus('Enter an entity id (or use Bulk for the whole directory).', false); return; }
      exDownload('/export/entity/' + encodeURIComponent(kind) + '/' + encodeURIComponent(id) + '?format=' + format,
        kind + '_entity_' + id + '.' + format, format);
    };
});

MDAdmin.queue(function () {
window.__exBulk = function (format) {
      var kind = document.getElementById('ex-kind').value;
      var did = (document.getElementById('ex-dir') || {}).value;
      if (!did) { exStatus('Pick a directory for the bulk export.', false); return; }
      exDownload('/export/bulk/' + encodeURIComponent(kind) + '?directory_id=' + encodeURIComponent(did) + '&format=' + format,
        'bulk_' + kind + '_' + did + '.' + format, format);
    };
});

MDAdmin.queue(function () {
window.__trLoad = trFetchList;
});

var deCfg = null;

function deFriendlyNote(l) {
      if (!l || l.status !== 'error') return '';
      var m = String(l.error_message || '');
      if (/page-not-found|no API endpoint|no endpoint|404/i.test(m)) return 'The data provider has no endpoint for that record — check the provider API and the key.';
      if (/401|403|unauthor|forbidden|invalid.{0,12}key|api ?key/i.test(m)) return 'The provider rejected the key — check it is valid and not restricted to another server.';
      if (/429|rate ?limit|quota|too many/i.test(m)) return 'The provider rate-limited the request — the cycle will retry it later.';
      if (/timeout|timed out|unreachable|connect|dns|network/i.test(m)) return 'The provider could not be reached — the cycle will retry it later.';
      return 'The provider returned an error — open the provider dashboard for details.';
    }

function loadDataEnrichment() {
      var dir = document.getElementById('de-dir');
      var qs = dir.value ? '?directory_id=' + encodeURIComponent(dir.value) : '';
      return apiGet('/enrich/status' + qs)
        .then(function (st) {
          deCfg = st || {};
          var s = deCfg.settings || {};

          var keep = dir.value;
          dir.innerHTML = '<option value="">Global default</option>';
          (deCfg.directories || []).forEach(function (d) {
            var o = document.createElement('option');
            o.value = d.id; o.textContent = d.name;
            dir.appendChild(o);
          });
          dir.value = keep || '';

          document.getElementById('de-enabled').checked = !!s.is_enabled;
          document.getElementById('de-unclaimed').checked = s.unclaimed_only !== false;
          document.getElementById('de-cadence').value = s.cadence_hours || 24;
          document.getElementById('de-batch').value = s.batch_size || 25;

          var prov = document.getElementById('de-provider');
          var have = {};
          (deCfg.configured_providers || []).forEach(function (p) { have[p.provider] = p.label; });
          prov.innerHTML = '<option value="">Auto — use whatever is configured</option>';
          (deCfg.supported_adapters || []).forEach(function (a) {
            var o = document.createElement('option');
            o.value = a;
            o.textContent = a + (have[a] ? ' — key: ' + have[a] : ' — NO KEY');
            prov.appendChild(o);
          });
          prov.value = s.provider || '';

          // B83 part 1 — the Sources panel: a checkbox per source with plain-English help.
          var cat = deCfg.source_catalog || [];
          var sbox = document.getElementById('de-sources');
          if (!cat.length) {
            sbox.innerHTML = '';
          } else {
            var sh = '<div style="font-weight:600;font-size:.82rem;margin:0 0 4px">Sources <span style="font-weight:400;color:var(--text-secondary)">— tick the ones to use. A keyless source is on by default; a keyed source switches itself on once its key is saved.</span></div>';
            cat.forEach(function (src) {
              var state = src.enabled ? 'on' : 'off';
              if (src.enabled && src.needs_key && src.key_configured) state = 'on — key configured';
              else if (!src.enabled && src.needs_key && !src.key_configured) state = 'off — no key';
              sh += '<label style="display:flex;gap:8px;align-items:flex-start;margin:5px 0;font-size:.8rem;cursor:pointer">'
                + '<input type="checkbox" class="de-src" value="' + trEsc(src.provider) + '"' + (src.enabled ? ' checked' : '') + '>'
                + '<span><b>' + trEsc(src.label) + '</b> <span style="color:var(--text-secondary)">(' + trEsc(state) + ')</span><br>'
                + '<span style="color:var(--text-secondary)">' + trEsc(src.description) + '</span></span></label>';
            });
            sh += '<div style="margin-top:6px"><button class="btn btn-accent btn-sm" type="button" onclick="window.__deSaveSources()">Save sources</button> <span class="feature-status" id="de-src-status"></span></div>';
            sbox.innerHTML = sh;
          }

          var badge = document.getElementById('de-badge');
          if (deCfg.active_provider) {
            badge.textContent = 'provider: ' + deCfg.active_provider + (deCfg.active_provider_label ? ' (' + deCfg.active_provider_label + ')' : '');
            badge.className = 'pk-badge';
          } else {
            badge.textContent = 'no provider configured';
            badge.className = 'pk-badge pk-missing';
          }

          var t = deCfg.totals || {};
          document.getElementById('de-summary').textContent =
            'last run: ' + (s.last_run_at ? String(s.last_run_at).slice(0, 19) + ' (' + (s.last_status || '?') + ')' : 'never') +
            ' · next run: ' + (s.next_run_at ? String(s.next_run_at).slice(0, 19) : (s.is_enabled ? 'as soon as one is due' : 'not scheduled — disabled')) +
            ' · logs: ' + (t.completed || 0) + ' completed, ' + (t.no_match || 0) + ' no match, ' + (t.errors || 0) + ' errors, ' + (t.skipped || 0) + ' skipped';

          var h = '<table style="width:100%;font-size:.78rem;border-collapse:collapse">';
          h += '<tr style="text-align:left;color:var(--text-secondary)"><th>When</th><th>Provider</th><th>Type</th><th>Business</th><th>Status</th><th>Note</th></tr>';
          (deCfg.recent_logs || []).forEach(function (l) {
            h += '<tr style="border-top:1px solid var(--border,#1e2a3a)">';
            h += '<td style="padding:6px 4px">' + trEsc(String(l.created_at || '').slice(0, 19)) + '</td>';
            h += '<td>' + trEsc(l.source) + '</td>';
            h += '<td>' + trEsc(l.enrichment_type) + '</td>';
            h += '<td>' + trEsc(l.business_name || '—') + '</td>';
            h += '<td>' + trEsc(l.status) + '</td>';
            h += '<td>' + trEsc(deFriendlyNote(l)) + '</td>';
            h += '</tr>';
          });
          h += '</table>';
          document.getElementById('de-logs').innerHTML = (deCfg.recent_logs || []).length
            ? h
            : '<div class="empty-state">No enrichment log entries yet. Run now, or enable the cycle and let the scheduler do it.</div>';
        })
        .catch(function (e) {
          document.getElementById('de-status').textContent = 'error: ' + e.message;
        });
    }

MDAdmin.queue(function () {
window.__deSave = function () {
      var st = document.getElementById('de-status');
      var dir = document.getElementById('de-dir').value || null;
      var body = {
        directory_id: dir,
        is_enabled: document.getElementById('de-enabled').checked,
        cadence_hours: parseInt(document.getElementById('de-cadence').value || '24', 10) || 24,
        batch_size: parseInt(document.getElementById('de-batch').value || '25', 10) || 25,
        provider: document.getElementById('de-provider').value || '',
        unclaimed_only: document.getElementById('de-unclaimed').checked
      };
      st.textContent = 'saving…';
      apiPut('/enrich/settings', body)
        .then(function (row) {
          st.textContent = 'saved — ' + (row.is_enabled ? 'enabled every ' + row.cadence_hours + 'h' : 'disabled');
          return loadDataEnrichment();
        })
        .catch(function (e) { st.textContent = 'error: ' + e.message; });
    };
});

MDAdmin.queue(function () {
window.__deRun = function () {
      var st = document.getElementById('de-status');
      var dir = document.getElementById('de-dir').value || null;
      var body = { directory_id: dir };
      var batch = parseInt(document.getElementById('de-batch').value || '0', 10);
      if (batch > 0) body.batch_size = batch;
      st.textContent = 'running…';
      apiPost('/enrich/run', body)
        .then(function (o) {
          st.textContent = (o.status || 'done') + ' — ' + (o.message || '');
          return loadDataEnrichment();
        })
        .catch(function (e) { st.textContent = 'run failed: ' + e.message; });
    };
});

MDAdmin.queue(function () {
window.__deLoad = loadDataEnrichment;
});

MDAdmin.queue(function () {
window.__deSaveSources = function () {
      var st = document.getElementById('de-src-status');
      var dir = document.getElementById('de-dir').value || null;
      var picked = [];
      document.querySelectorAll('#de-sources input.de-src').forEach(function (c) {
        if (c.checked) picked.push(c.value);
      });
      if (st) st.textContent = 'saving sources…';
      apiPut('/enrich/settings', { directory_id: dir, sources: picked })
        .then(function () {
          if (st) st.textContent = 'sources saved';
          return loadDataEnrichment();
        })
        .catch(function (e) { if (st) st.textContent = 'error: ' + e.message; });
    };
});

var deOneLast = null;

function deSlug(s) {
      return String(s || '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 80);
    }

MDAdmin.queue(function () {
window.__deOneSearch = function () {
      var st = document.getElementById('de-one-status');
      var res = document.getElementById('de-one-results');
      var q = (document.getElementById('de-one-q').value || '').trim();
      if (q.length < 2) { st.textContent = 'Type at least two characters.'; return; }
      var dir = document.getElementById('de-dir').value || null;
      st.textContent = 'searching every enabled source at once…';
      res.innerHTML = '';
      apiPost('/enrich/search', { query: q, directory_id: dir })
        .then(function (r) {
          deOneLast = r;
          st.textContent = (r.matched_count || 0) + ' of ' + (r.enabled_count || 0) + ' enabled source(s) matched';
          var h = '<table style="width:100%;font-size:.78rem;border-collapse:collapse;margin-bottom:8px">'
            + '<tr style="text-align:left;color:var(--text-secondary)"><th>Source</th><th>Result</th><th>Note</th></tr>';
          (r.sources || []).forEach(function (s) {
            h += '<tr style="border-top:1px solid var(--border,#1e2a3a)"><td style="padding:5px 4px">' + trEsc(s.label) + '</td>'
              + '<td>' + trEsc(s.status) + '</td><td style="color:var(--text-secondary)">' + trEsc(s.message || '') + '</td></tr>';
          });
          h += '</table>';
          var fields = r.fields || {};
          var keys = Object.keys(fields);
          if (!keys.length) {
            h += '<div class="empty-state">No source returned a match for “' + trEsc(q) + '”. Try a more specific name and city, or tick more sources above.</div>';
          } else {
            var order = ['name', 'address', 'phone', 'website', 'latitude', 'longitude', 'rating'];
            keys.sort(function (a, b) { return order.indexOf(a) - order.indexOf(b); });
            h += '<div style="font-weight:600;font-size:.82rem;margin:4px 0">Merged record <span style="font-weight:400;color:var(--text-secondary)">— the source that supplied each field is shown on the right.</span></div>';
            h += '<table style="width:100%;font-size:.8rem;border-collapse:collapse">';
            keys.forEach(function (k) {
              var f = fields[k] || {};
              var val = (f.value === null || f.value === undefined) ? '' : String(f.value);
              h += '<tr style="border-top:1px solid var(--border,#1e2a3a)"><td style="padding:5px 4px;color:var(--text-secondary);text-transform:capitalize">' + trEsc(k) + '</td>'
                + '<td>' + trEsc(val) + '</td>'
                + '<td style="color:var(--text-secondary)">' + trEsc(f.source || '') + '</td></tr>';
            });
            h += '</table>';
            var cf = r.conflicts || {};
            var ck = Object.keys(cf);
            if (ck.length) {
              var parts = [];
              ck.forEach(function (k) {
                (cf[k] || []).forEach(function (c) { parts.push(k + ' = "' + c.value + '" (' + c.source + ')'); });
              });
              h += '<div style="font-size:.75rem;color:var(--text-secondary);margin-top:6px">Other values found (kept for review, not discarded): ' + trEsc(parts.join(' · ')) + '</div>';
            }
            h += '<div style="margin-top:8px"><button class="btn btn-accent btn-sm" type="button" onclick="window.__deOneAdd()">➕ Add to directory</button> <span class="feature-status" id="de-one-add-status"></span></div>';
          }
          res.innerHTML = h;
        })
        .catch(function (e) { st.textContent = 'search failed: ' + (e.message || e); });
    };
});

MDAdmin.queue(function () {
window.__deOneAdd = function () {
      var st = document.getElementById('de-one-add-status');
      if (!deOneLast || !deOneLast.result) { if (st) st.textContent = 'nothing to add'; return; }
      var dirId = document.getElementById('de-dir').value || '';
      var dir = null;
      ((deCfg && deCfg.directories) || []).forEach(function (d) { if (String(d.id) === String(dirId)) dir = d; });
      if (!dir || !dir.slug) { if (st) st.textContent = 'Pick a specific directory above (not “Global default”) first.'; return; }
      var r = deOneLast.result;
      var name = r.name || '';
      if (!name) { if (st) st.textContent = 'no name was found — cannot add.'; return; }
      var body = {
        name: name,
        slug: deSlug(name),
        address: r.address || null,
        phone: r.phone || null,
        website: r.website || null,
        latitude: (typeof r.latitude === 'number') ? r.latitude : null,
        longitude: (typeof r.longitude === 'number') ? r.longitude : null,
        status: 'draft'
      };
      if (st) st.textContent = 'adding…';
      apiPost('/directories/' + encodeURIComponent(dir.slug) + '/businesses', body)
        .then(function () {
          if (st) st.textContent = 'added to ' + (dir.name || dir.slug) + ' as a DRAFT (hidden until you publish it).';
        })
        .catch(function (e) { if (st) st.textContent = 'could not add: ' + (e.message || e); });
    };
});

var dcPlaces = [];

MDAdmin.queue(function () {
window.__dcDemandLoad = function () {
      var st = document.getElementById('dc-demand-status');
      var sum = document.getElementById('dc-demand-summary');
      var unmetBox = document.getElementById('dc-demand-unmet');
      var catBox = document.getElementById('dc-demand-cats');
      if (!st || !sum) return;
      var dir = (document.getElementById('dc-demand-dir') || {}).value || '';
      var days = (document.getElementById('dc-demand-days') || {}).value || '90';
      var p = ['days=' + encodeURIComponent(days)];
      if (dir) p.push('directory_id=' + encodeURIComponent(dir));
      st.textContent = 'loading…';
      apiGet('/analytics/demand/rollups?' + p.join('&')).then(function (r) {
        var s = r.summary || {};
        var mix = r.search_vs_view || {};
        var win = (r.scope && r.scope.days) || days;
        st.textContent = 'loaded · last ' + win + ' days';
        sum.innerHTML = '<b>' + (s.total_events || 0) + '</b> visitor events · <b>' + (mix.searches || 0) +
          '</b> searches · <b>' + (s.distinct_visitors || 0) + '</b> visitors · <b>' +
          (s.distinct_categories || 0) + '</b> categories · <b>' + (s.distinct_areas || 0) + '</b> areas';

        var unmet = (r.unmet_demand || []).slice(0, 8);
        var h = '<div style="font-size:.85rem;font-weight:600;margin-bottom:4px">Unmet demand — searches that found nothing</div>';
        if (!unmet.length) {
          h += '<div class="empty-state">No zero-result searches in this window.</div>';
        } else {
          h += '<table style="width:100%;font-size:.8rem;border-collapse:collapse"><tr style="text-align:left;color:var(--text-secondary)"><th>Category</th><th>What they searched</th><th>Searches</th></tr>';
          unmet.forEach(function (u) {
            h += '<tr style="border-top:1px solid var(--border,#1e2a3a)"><td style="padding:5px 4px">' +
              daEsc(u.category || 'Uncategorized') + '</td><td>' + daEsc(u.term || '(any)') +
              '</td><td>' + (u.zero_result_searches || 0) + '</td></tr>';
          });
          h += '</table>';
        }
        unmetBox.innerHTML = h;

        var byCat = {};
        (r.top_category_per_area || []).forEach(function (x) {
          var k = x.category || 'Uncategorized';
          byCat[k] = (byCat[k] || 0) + (x.events || 0);
        });
        var cats = Object.keys(byCat).map(function (k) { return [k, byCat[k]]; })
          .sort(function (a, b) { return b[1] - a[1]; }).slice(0, 5);
        var ch = '<div style="font-size:.85rem;font-weight:600;margin-bottom:4px">Top categories by demand</div>';
        ch += cats.length
          ? '<div style="font-size:.8rem">' + cats.map(function (c) { return daEsc(c[0]) + ' <b>' + c[1] + '</b>'; }).join(' · ') + '</div>'
          : '<div class="empty-state">No category demand recorded in this window.</div>';
        catBox.innerHTML = ch;
      }).catch(function (e) { st.textContent = 'error: ' + e.message; });
    };
});

function dcFillDirs() {
      ['dc-psearch-dir', 'dc-yelp-dir', 'dc-x-dir', 'dc-demand-dir'].forEach(function (id) {
        var sel = document.getElementById(id);
        if (!sel) return;
        var keep = sel.value;
        var blank = (id === 'dc-x-dir' || id === 'dc-demand-dir') ? 'All directories' : 'All / default';
        sel.innerHTML = '<option value="">' + blank + '</option>';
        (directories || []).forEach(function (d) {
          var o = document.createElement('option');
          o.value = d.id; o.textContent = d.name;
          sel.appendChild(o);
        });
        sel.value = keep || '';
      });
    }

function loadDataCompany() {
      var b = document.getElementById('dc-badge');
      if (b) {
        b.textContent = 'Places · Yelp · verifications · export';
        b.className = 'pk-badge';
      }
      dcFillDirs();
      window.__dcVerifLoad();
      window.__dcDemandLoad();
    }

MDAdmin.queue(function () {
window.__dcPlacesSearch = function () {
      var st = document.getElementById('dc-psearch-status');
      var box = document.getElementById('dc-psearch-results');
      var q = (document.getElementById('dc-psearch-q').value || '').trim();
      if (!q) { st.textContent = 'type something to search'; return; }
      var dir = document.getElementById('dc-psearch-dir').value;
      st.textContent = 'searching…';
      box.innerHTML = '';
      apiGet('/places/autocomplete?input=' + encodeURIComponent(q) + (dir ? '&directory_id=' + encodeURIComponent(dir) : ''))
        .then(function (r) {
          dcPlaces = (r && r.results) || [];
          st.textContent = dcPlaces.length + ' result(s)' + (r && r.cached ? ' (cached)' : '');
          if (!dcPlaces.length) { box.innerHTML = '<div class="empty-state">No Google Places matches.</div>'; return; }
          var h = '<table style="width:100%;font-size:.8rem;border-collapse:collapse">';
          h += '<tr style="text-align:left;color:var(--text-secondary)"><th>Name</th><th>Address</th><th></th></tr>';
          dcPlaces.forEach(function (p, i) {
            h += '<tr style="border-top:1px solid var(--border,#1e2a3a)">';
            h += '<td style="padding:6px 4px">' + trEsc(p.name) + '</td>';
            h += '<td>' + trEsc(p.formatted_address) + '</td>';
            h += '<td><button class="btn btn-ghost btn-sm" type="button" onclick="window.__dcPlaceDetails(' + i + ')">Details</button></td>';
            h += '</tr>';
          });
          h += '</table><div id="dc-place-detail" style="margin-top:10px"></div>';
          box.innerHTML = h;
        })
        .catch(function (e) { st.textContent = 'error: ' + e.message; });
    };
});

MDAdmin.queue(function () {
window.__dcPlaceDetails = function (i) {
      var p = dcPlaces[i];
      var out = document.getElementById('dc-place-detail');
      if (!p || !out) return;
      var dir = document.getElementById('dc-psearch-dir').value;
      out.innerHTML = 'loading details…';
      apiGet('/places/details?place_id=' + encodeURIComponent(p.place_id) + (dir ? '&directory_id=' + encodeURIComponent(dir) : ''))
        .then(function (r) {
          var d = (r && r.place) || {};
          if (Array.isArray(d)) d = d[0] || {}; // defensive: a cached array must never render as one place
          var rows = [
            ['Name', d.name || p.name],
            ['Address', d.formatted_address || p.formatted_address],
            ['Phone', d.formatted_phone_number || '—'],
            ['Website', d.website || '—'],
            ['Rating', (d.rating != null ? d.rating + ' ★' : '—') + (d.user_ratings_total != null ? ' (' + d.user_ratings_total + ')' : '')],
            ['Types', (d.types || p.types || []).join(', ')],
            ['Place id', p.place_id]
          ];
          var h = '<div class="feature-card" style="padding:10px">';
          if (r && r.is_franchise) h += '<div style="margin-bottom:6px">🏷 likely franchise / chain</div>';
          rows.forEach(function (kv) {
            h += '<div style="font-size:.82rem"><b>' + kv[0] + ':</b> ' + trEsc(String(kv[1] == null ? '' : kv[1])) + '</div>';
          });
          if (d.website) h += '<div style="margin-top:6px"><a href="' + trEsc(d.website) + '" target="_blank" rel="noopener">open website ↗</a></div>';
          h += '</div>';
          out.innerHTML = h;
        })
        .catch(function (e) { out.innerHTML = '<span style="color:#dc2626">Details failed: ' + trEsc(e.message) + '</span>'; });
    };
});

MDAdmin.queue(function () {
window.__dcYelpSearch = function () {
      var st = document.getElementById('dc-yelp-status');
      var box = document.getElementById('dc-yelp-results');
      var term = (document.getElementById('dc-yelp-term').value || '').trim();
      var loc = (document.getElementById('dc-yelp-loc').value || '').trim();
      var dir = document.getElementById('dc-yelp-dir').value;
      if (!term && !loc) { st.textContent = 'enter a term and/or location'; return; }
      st.textContent = 'searching…';
      box.innerHTML = '';
      var qs = '/yelp/search?' + (term ? 'term=' + encodeURIComponent(term) : '') +
        (loc ? '&location=' + encodeURIComponent(loc) : '') +
        (dir ? '&directory_id=' + encodeURIComponent(dir) : '');
      apiGet(qs)
        .then(function (r) {
          var rows = (r && (r.businesses || r.results)) || [];
          st.textContent = rows.length + ' result(s)';
          if (!rows.length) { box.innerHTML = '<div class="empty-state">No Yelp matches.</div>'; return; }
          var h = '<table style="width:100%;font-size:.8rem;border-collapse:collapse">';
          h += '<tr style="text-align:left;color:var(--text-secondary)"><th>Name</th><th>Rating</th><th>Address</th></tr>';
          rows.forEach(function (b) {
            var addr = (b.location && (b.location.display_address || b.location.address1)) || '';
            if (Array.isArray(addr)) addr = addr.join(', ');
            h += '<tr style="border-top:1px solid var(--border,#1e2a3a)">';
            h += '<td style="padding:6px 4px">' + trEsc(b.name) + '</td>';
            h += '<td>' + trEsc(b.rating != null ? b.rating : '') + '</td>';
            h += '<td>' + trEsc(addr) + '</td></tr>';
          });
          h += '</table>';
          box.innerHTML = h;
        })
        .catch(function (e) { st.textContent = e.message; });
    };
});

MDAdmin.queue(function () {
window.__dcVerifSearchBiz = function () {
      var box = document.getElementById('dc-v-biz-results');
      if (!box) return;
      var bid = document.getElementById('dc-v-biz-id'); if (bid) bid.value = '';
      var q = (document.getElementById('dc-v-biz').value || '').trim();
      if (q.length < 2) { box.innerHTML = ''; return; }
      apiGet('/admin/businesses?q=' + encodeURIComponent(q) + '&per_page=8').then(function (d) {
        var rows = (d && d.rows) || [];
        if (!rows.length) { box.innerHTML = '<span style="color:var(--text-secondary)">No matching businesses.</span>'; return; }
        box.innerHTML = rows.map(function (b) {
          return '<button class="btn btn-ghost btn-sm" type="button" data-bid="' + trEsc(b.id) + '" data-bname="' + trEsc(b.name) + '" onclick="window.__dcVerifPickBiz(this)" style="margin:2px 4px 2px 0">' + trEsc(b.name) + (b.city ? ' · ' + trEsc(b.city) : '') + '</button>';
        }).join('');
      }).catch(function (e) { box.innerHTML = '<span style="color:#ef4444">Search failed: ' + trEsc(e.message) + '</span>'; });
    };
});

MDAdmin.queue(function () {
window.__dcVerifPickBiz = function (el) {
      var id = el.getAttribute('data-bid');
      var hid = document.getElementById('dc-v-biz-id'); if (hid) hid.value = id;
      document.getElementById('dc-v-biz').value = el.getAttribute('data-bname');
      document.getElementById('dc-v-biz-results').innerHTML = '<span style="color:#22c55e">Selected ' + trEsc(el.getAttribute('data-bname')) + '.</span>';
    };
});

MDAdmin.queue(function () {
window.__dcVerifLoad = function () {
      var box = document.getElementById('dc-v-list');
      if (!box) return;
      return apiGet('/verifications')
        .then(function (rows) {
          rows = Array.isArray(rows) ? rows : ((rows && rows.data) || []);
          if (!rows.length) { box.innerHTML = '<div class="empty-state">No verification requests yet.</div>'; return; }
          var h = '<table style="width:100%;font-size:.78rem;border-collapse:collapse">';
          h += '<tr style="text-align:left;color:var(--text-secondary)"><th>Business</th><th>Method</th><th>Status</th><th>Created</th><th>Actions</th></tr>';
          rows.forEach(function (v) {
            h += '<tr style="border-top:1px solid var(--border,#1e2a3a)">';
            h += '<td style="padding:6px 4px">' + trEsc(v.business_name || '—') + '</td>';
            h += '<td>' + trEsc({ manual: 'Manual review', auto_domain: 'Automatic (website domain)', document: 'Document upload', phone: 'Phone call' }[v.method] || v.method) + '</td>';
            h += '<td>' + trEsc(v.status) + '</td>';
            h += '<td>' + trEsc(String(v.created_at || '').slice(0, 19)) + '</td>';
            h += '<td><button class="btn btn-ghost btn-sm" type="button" onclick="window.__dcVerifUpdate(\'' + trEsc(v.id) + '\',\'approved\')">✓ Approve</button> ';
            h += '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__dcVerifUpdate(\'' + trEsc(v.id) + '\',\'rejected\')">✕ Reject</button></td>';
            h += '</tr>';
          });
          h += '</table>';
          box.innerHTML = h;
        })
        .catch(function (e) { box.innerHTML = '<span style="color:#dc2626">' + trEsc(e.message) + '</span>'; });
    };
});

MDAdmin.queue(function () {
window.__dcVerifCreate = function () {
      var st = document.getElementById('dc-v-status');
      var hid = document.getElementById('dc-v-biz-id');
      var biz = ((hid && hid.value) || '').trim();
      var method = document.getElementById('dc-v-method').value || 'manual';
      if (!biz) { st.textContent = 'Pick a business first — type its name and choose it from the list.'; return; }
      st.textContent = 'requesting…';
      apiPost('/verifications', { business_id: biz, method: method })
        .then(function () {
          st.textContent = 'requested';
          var bi = document.getElementById('dc-v-biz'); if (bi) bi.value = '';
          if (hid) hid.value = '';
          var rb = document.getElementById('dc-v-biz-results'); if (rb) rb.innerHTML = '';
          window.__dcVerifLoad();
        })
        .catch(function (e) { st.textContent = 'failed: ' + e.message; });
    };
});

MDAdmin.queue(function () {
window.__dcVerifUpdate = function (id, status) {
      var st = document.getElementById('dc-v-status');
      st.textContent = status + '…';
      apiPut('/verifications/' + id, { status: status })
        .then(function () { st.textContent = status; window.__dcVerifLoad(); })
        .catch(function (e) { st.textContent = 'failed: ' + e.message; });
    };
});

MDAdmin.queue(function () {
window.__dcExport = function () {
      var st = document.getElementById('dc-x-status');
      var ent = document.getElementById('dc-x-entity').value;
      var dir = document.getElementById('dc-x-dir').value;
      var fmt = document.getElementById('dc-x-format').value;
      st.textContent = 'exporting…';
      var qs = '/export/bulk?entity_type=' + encodeURIComponent(ent) + '&format=' + encodeURIComponent(fmt) +
        (dir ? '&directory_id=' + encodeURIComponent(dir) : '');
      apiGet(qs)
        .then(function (r) {
          var text, name, mime;
          if (fmt === 'csv' && Array.isArray(r.data) && typeof r.data[0] === 'string') {
            text = r.data.join('\n'); name = ent + '-export.csv'; mime = 'text/csv';
          } else {
            text = JSON.stringify(r.data == null ? r : r.data, null, 2);
            name = ent + '-export.json'; mime = 'application/json';
          }
          var blob = new Blob([text], { type: mime });
          var a = document.createElement('a');
          a.href = URL.createObjectURL(blob);
          a.download = name;
          document.body.appendChild(a); a.click(); a.remove();
          setTimeout(function () { URL.revokeObjectURL(a.href); }, 4000);
          st.textContent = 'downloaded ' + name + ' (' + (r.count != null ? r.count : '?') + ' rows)';
        })
        .catch(function (e) { st.textContent = 'export failed: ' + e.message; });
    };
});

MDAdmin.queue(function () {
window.__azCreate = function () {
      var sel = document.getElementById('az-directory');
      var did = sel ? sel.value : null;
      if (!did) { azStatus('No directory selected', false); return; }
      var have = {};
      adZones.forEach(function (z) { have[z.zone_key] = true; });
      var missing = AZ_SLOTS.filter(function (s) { return !have[s.key]; });
      if (!missing.length) { azStatus('All 6 standard slots already exist for this directory', false); return; }
      var s = missing[0];
      apiPost('/ad-zones', {
        name: s.name, zone_key: s.key, width: s.w, height: s.h,
        price_monthly: s.price, directory_id: did, status: 'available'
      })
        .then(function () { showToast('Added ' + s.name); loadAdZones(); })
        .catch(function (e) { azStatus('Create failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__azProvision = function () {
      var sel = document.getElementById('az-directory');
      var did = sel ? sel.value : null;
      if (!did) { azStatus('No directory selected', false); return; }
      var d = (directories || []).filter(function (x) { return x.id === did; })[0];
      var slug = d ? d.slug : null;
      if (!slug) { azStatus('Could not resolve this directory — reload the page.', false); return; }
      azStatus('Provisioning standard defaults…', true);
      apiFetch('POST', '/directories/' + encodeURIComponent(slug) + '/provision-defaults')
        .then(function (r) {
          var az = (r && r.ad_zones_created) || 0;
          var et = (r && r.email_templates_created) || 0;
          azStatus('Done — ' + az + ' ad zone(s) created, ' + et + ' email template(s) created.', true);
          showToast('Provisioned ' + az + ' ad zone(s)' + (et ? ', ' + et + ' email template(s)' : ''));
          loadAdZones();
        })
        .catch(function (e) { azStatus('Provision failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__azSave = function (id) {
      var body = {
        price_monthly: parseFloat((document.getElementById('az-price-' + id) || {}).value) || 0,
        status: (document.getElementById('az-status-' + id) || {}).value || 'available',
        current_ad_url: (document.getElementById('az-url-' + id) || {}).value || null,
        current_ad_image: (document.getElementById('az-img-' + id) || {}).value || null
      };
      apiFetch('PUT', '/ad-zones/' + id, body)
        .then(function () { showToast('Ad zone saved'); loadAdZones(); })
        .catch(function (e) { azStatus('Save failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__azClear = function (id) {
      apiFetch('PUT', '/ad-zones/' + id, { status: 'available', current_ad_url: null, current_ad_image: null })
        .then(function () { showToast('Zone released'); loadAdZones(); })
        .catch(function (e) { azStatus('Update failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__azDelete = function (id) {
      if (!confirm('Delete this ad zone?')) return;
      apiFetch('DELETE', '/ad-zones/' + id)
        .then(function () { showToast('Ad zone deleted'); loadAdZones(); })
        .catch(function (e) { azStatus('Delete failed: ' + e.message, false); });
    };
});
