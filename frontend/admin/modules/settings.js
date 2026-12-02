/* Module: settings — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("settings", "      <!-- \ud83c\udf10 Domains, subdomains and subfolders per directory (Feature 2, 2026-09-29).\n           One directory may be served on a subdomain of its network's root domain, on its own\n           custom domain, or in a subfolder of a host. \"Check live\" records what was actually\n           observed, so a domain whose DNS still points elsewhere is never shown as working. -->\n      <div class=\"feature-card\" id=\"domains-section\">\n        <h3>\ud83c\udf10 Domains, Subdomains &amp; Subfolders</h3>\n        <p class=\"feature-subtitle\">Serve any directory \u2014 inside a network or standing alone \u2014 on <b>a subdomain of its network</b> (palm-bay.zaarhub.com), on <b>its own custom domain</b>, or in <b>a subfolder of a host</b> (zaarhub.com/palm-bay). Each mapping has a status, and <b>Check live</b> records what was actually observed: a host whose DNS still points elsewhere is reported as <b>not live</b>, never as working.</p>\n        <div class=\"pk-controls\" style=\"margin-bottom:10px\">\n          <select class=\"pk-input\" id=\"dm-directory\" onchange=\"window.__dmLoad()\"></select>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__dmLoad()\">\u21bb Refresh</button>\n        </div>\n        <div id=\"dm-network\"></div>\n        <div id=\"dm-list\"></div>\n        <div class=\"pk-addrow\" style=\"margin-top:12px\">\n          <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n            <select class=\"pk-input\" id=\"dm-type\" style=\"flex:0 1 200px\" onchange=\"window.__dmTypeHint()\">\n              <option value=\"subdomain\">Subdomain of the network</option>\n              <option value=\"custom\">Its own custom domain</option>\n              <option value=\"subfolder\">Subfolder of a host</option>\n            </select>\n            <input class=\"pk-input\" id=\"dm-host\" placeholder=\"palm-bay.zaarhub.com\">\n            <input class=\"pk-input\" id=\"dm-path\" placeholder=\"/palm-bay\" style=\"flex:0 1 150px\">\n            <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__dmAdd()\">\uff0b Add mapping</button>\n          </div>\n          <div class=\"pk-desc\" id=\"dm-hint\" style=\"margin-top:6px\"></div>\n        </div>\n        <div class=\"feature-status\" id=\"dm-status\"></div>\n      </div>\n\n      <!-- \u2699\ufe0f Directory Events (n8n bridge) \u2014 GET /directory-events, GET /directory-events/unprocessed,\n           POST /directory-events/:id/process. Live backend, no caller outside the raw /admin-ops\n           explorer (fleet feature-reachability audit). Operator-only: see the outbound event queue\n           and mark an event processed once n8n has handled it. -->\n      <div class=\"feature-card\" id=\"directory-events-section\">\n        <h3>\u2699\ufe0f Directory Events\n          <span class=\"pk-badge pk-missing\" id=\"de-badge\" style=\"float:right\">loading\u2026</span>\n        </h3>\n        <p class=\"feature-subtitle\">The outbound event queue that feeds the n8n automation bridge. Each row is one event a directory emitted; <b>Mark processed</b> records that it was handled (idempotent, per event).</p>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:10px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;min-width:150px\">Show\n            <select class=\"pk-input\" id=\"de-filter\" onchange=\"window.__deLoad()\">\n              <option value=\"\">Recent events</option>\n              <option value=\"unprocessed\">Unprocessed only</option>\n            </select></label>\n          <button class=\"btn btn-ghost btn-sm\" style=\"align-self:flex-end\" onclick=\"window.__deLoad()\">\u21bb Refresh</button>\n        </div>\n        <div id=\"de-list\"></div>\n        <div class=\"feature-status\" id=\"de-status\"></div>\n      </div>", 'main');
MDAdmin.inject("settings", "  <!-- \ud83e\uddfe Directory Details \u2014 the CANONICAL identity record (card B119). Every merge field across\n       legal pages, the website, the footer, emails, SEO and the onboarding survey reads from the\n       record edited here: ONE place to enter a directory's name, city, support email, contact\n       details and brand colours. A city in a network inherits the network's values unless it sets\n       its own, and the scope line below always says which entity is being edited. -->\n  <div style=\"max-width:1200px;margin:24px auto;padding:0 24px\" id=\"directory-details-wrap\">\n    <div class=\"section-label\" id=\"directory-details-section\">\ud83e\uddfe Directory Details</div>\n    <p style=\"font-size:.85rem;color:var(--text-secondary);margin:8px 0 0\">\n      The one record every merge field pulls from. Fill these in once and\n      <code>{directory_name}</code>, <code>{city}</code>, <code>{support_email}</code>,\n      <code>{primary_color}</code> and the rest resolve everywhere \u2014 legal pages, the website, the\n      footer, emails, SEO and the onboarding survey. Leave a field blank to inherit from the network.\n    </p>\n    <div style=\"background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:20px;margin-top:12px\">\n      <div style=\"display:flex;gap:12px;align-items:center;flex-wrap:wrap;margin-bottom:14px\">\n        <label style=\"font-size:.85rem;color:var(--text-secondary)\">Editing</label>\n        <select id=\"dd-directory\" style=\"min-width:280px;padding:7px 10px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a);color:var(--text)\"></select>\n        <span id=\"dd-scope\" class=\"badge\">\u2014</span>\n        <span id=\"dd-status\" style=\"font-size:.8rem;color:var(--text-secondary)\"></span>\n      </div>\n\n      <div style=\"display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:14px\">\n        <div><label style=\"font-size:.8rem;color:var(--text-secondary)\">Directory name</label>\n          <input id=\"dd-name\" class=\"dd-mf-target\" style=\"width:100%;padding:8px 10px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a);color:var(--text)\"></div>\n        <div><label style=\"font-size:.8rem;color:var(--text-secondary)\">City</label>\n          <input id=\"dd-city\" class=\"dd-mf-target\" style=\"width:100%;padding:8px 10px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a);color:var(--text)\"></div>\n        <div><label style=\"font-size:.8rem;color:var(--text-secondary)\">State / county</label>\n          <input id=\"dd-state\" class=\"dd-mf-target\" placeholder=\"FL\" style=\"width:100%;padding:8px 10px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a);color:var(--text)\"></div>\n        <div><label style=\"font-size:.8rem;color:var(--text-secondary)\">Public site address (custom domain)</label>\n          <input id=\"dd-siteurl\" class=\"dd-mf-target\" placeholder=\"zaarhub.com\" style=\"width:100%;padding:8px 10px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a);color:var(--text)\"></div>\n        <div><label style=\"font-size:.8rem;color:var(--text-secondary)\">Support email <span style=\"color:var(--warn,#ffb454)\">(visitors write to this)</span></label>\n          <input id=\"dd-support-email\" class=\"dd-mf-target\" type=\"email\" placeholder=\"support@yourdomain.com\" style=\"width:100%;padding:8px 10px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a);color:var(--text)\"></div>\n        <div><label style=\"font-size:.8rem;color:var(--text-secondary)\">Contact email</label>\n          <input id=\"dd-contact-email\" class=\"dd-mf-target\" type=\"email\" style=\"width:100%;padding:8px 10px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a);color:var(--text)\"></div>\n        <div><label style=\"font-size:.8rem;color:var(--text-secondary)\">Contact phone</label>\n          <input id=\"dd-phone\" class=\"dd-mf-target\" style=\"width:100%;padding:8px 10px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a);color:var(--text)\"></div>\n        <div><label style=\"font-size:.8rem;color:var(--text-secondary)\">Legal / entity name</label>\n          <input id=\"dd-legal-name\" class=\"dd-mf-target\" style=\"width:100%;padding:8px 10px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a);color:var(--text)\"></div>\n        <div><label style=\"font-size:.8rem;color:var(--text-secondary)\">Niche / industry <span style=\"color:var(--text-secondary)\">(the vertical this directory is about)</span></label>\n          <select id=\"dd-industry\" style=\"width:100%;padding:8px 10px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a);color:var(--text)\">\n            <option value=\"\">\u2014 none \u2014</option>\n          </select>\n          <div style=\"font-size:.72rem;color:var(--text-secondary);margin-top:4px\">Managed in the \ud83c\udfed Industries section above.</div></div>\n      </div>\n\n      <div style=\"display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:14px;margin-top:14px\">\n        <div><label style=\"font-size:.8rem;color:var(--text-secondary)\">Primary colour</label>\n          <input id=\"dd-primary\" type=\"color\" style=\"width:100%;height:36px;padding:2px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a)\"></div>\n        <div><label style=\"font-size:.8rem;color:var(--text-secondary)\">Accent colour</label>\n          <input id=\"dd-accent\" type=\"color\" style=\"width:100%;height:36px;padding:2px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a)\"></div>\n        <div><label style=\"font-size:.8rem;color:var(--text-secondary)\">Background colour</label>\n          <input id=\"dd-background\" type=\"color\" style=\"width:100%;height:36px;padding:2px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a)\"></div>\n        <div><label style=\"font-size:.8rem;color:var(--text-secondary)\">Text colour</label>\n          <input id=\"dd-text\" type=\"color\" style=\"width:100%;height:36px;padding:2px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a)\"></div>\n      </div>\n\n      <div style=\"display:flex;gap:10px;align-items:center;flex-wrap:wrap;margin-top:16px;padding-top:14px;border-top:1px solid var(--border)\">\n        <label style=\"font-size:.8rem;color:var(--text-secondary)\">Insert merge field</label>\n        <select id=\"dd-mf\" style=\"min-width:240px;padding:7px 10px;border:1px solid var(--border);border-radius:6px;background:var(--bg-input,#0f172a);color:var(--text)\"></select>\n        <button class=\"btn btn-ghost btn-sm\" type=\"button\" id=\"dd-mf-insert\">Insert into last field</button>\n        <button class=\"btn btn-ghost btn-sm\" type=\"button\" id=\"dd-mf-preview\">Preview with real values</button>\n        <button class=\"btn btn-accent\" type=\"button\" id=\"dd-save\">Save Directory Details</button>\n      </div>\n      <div id=\"dd-preview\" style=\"display:none;margin-top:12px;padding:12px;border:1px solid var(--border);border-radius:6px;background:var(--bg-subtle,#0b1220);font-size:.85rem\"></div>\n    </div>\n  </div>\n  <div style=\"max-width:1200px;margin:24px auto;padding:0 24px\">\n    <!-- ===== Networks: create, configure and brand a network (kanban B91/B117 gap #3) =====\n         The network CRUD handlers (get/create/update/delete/directories/branding) existed in\n         handlers/networks.rs but were UNROUTED, so a network could only be created with SQL.\n         This is the control: list every network, create one, edit name/slug/description/root\n         domain/status, edit its brand colours, and see the cities attached. Delete is refused\n         while cities still hang off it (they would be orphaned, not deleted). -->\n    <div class=\"feature-card\" id=\"networks-section\">\n      <h3>\ud83c\udf10 Networks</h3>\n      <p class=\"feature-subtitle\">A network groups the cities that share one brand and root domain. Create one, set its root domain (the namespace its city subdomains live under, e.g. <code>zaarhub.com</code>), and brand it. A network with cities attached cannot be deleted.</p>\n      <div class=\"pk-controls\" style=\"margin:10px 0\">\n        <button class=\"btn btn-accent btn-sm\" type=\"button\" id=\"nw-new\">\uff0b New network</button>\n        <span class=\"feature-status\" id=\"nw-status\"></span>\n      </div>\n      <div id=\"nw-rows\" style=\"overflow:auto\"></div>\n\n      <div id=\"nw-editor\" style=\"display:none;margin-top:14px;border-top:1px dashed var(--border,#1e3a5f);padding-top:12px\">\n        <h4 id=\"nw-editor-title\" style=\"margin:0 0 8px\">New network</h4>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>Name</label><input id=\"nw-name\" placeholder=\"ZaarHub\"></div>\n          <div class=\"em-field\"><label>Slug</label><input id=\"nw-slug\" placeholder=\"zaarhub\"><span class=\"pg-field-help\">lower-case, unique; used in ids and URLs.</span></div>\n          <div class=\"em-field\"><label>Root domain</label><input id=\"nw-root\" placeholder=\"zaarhub.com\"><span class=\"pg-field-help\">Bare domain \u2014 no scheme, no path. City subdomains hang off it.</span></div>\n          <div class=\"em-field\"><label>Status</label>\n            <select id=\"nw-status-sel\"><option value=\"active\">active</option><option value=\"inactive\">inactive</option><option value=\"suspended\">suspended</option></select>\n          </div>\n          <div class=\"em-field\" style=\"grid-column:1/-1\"><label>Description</label><input id=\"nw-desc\" placeholder=\"What this network is\"></div>\n        </div>\n        <div class=\"pk-controls\" style=\"margin-top:10px\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" id=\"nw-save\">Save network</button>\n          <button class=\"btn btn-sm\" type=\"button\" id=\"nw-cancel\">Cancel</button>\n          <span class=\"feature-status\" id=\"nw-editor-status\"></span>\n        </div>\n      </div>\n\n      <div id=\"nw-branding\" style=\"display:none;margin-top:14px;border-top:1px dashed var(--border,#1e3a5f);padding-top:12px\">\n        <h4 id=\"nw-brand-title\" style=\"margin:0 0 8px\">Branding</h4>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>Logo URL</label><input id=\"nwb-logo\" placeholder=\"https://\u2026\"></div>\n          <div class=\"em-field\"><label>Footer logo URL</label><input id=\"nwb-logo-footer\" placeholder=\"https://\u2026\"></div>\n          <div class=\"em-field\"><label>Favicon URL</label><input id=\"nwb-favicon\" placeholder=\"https://\u2026\"></div>\n          <div class=\"em-field\"><label>Primary colour</label><input id=\"nwb-primary\" placeholder=\"#0ea5e9\"></div>\n          <div class=\"em-field\"><label>Secondary colour</label><input id=\"nwb-secondary\" placeholder=\"#0f172a\"></div>\n          <div class=\"em-field\"><label>Accent colour</label><input id=\"nwb-accent\" placeholder=\"#22c55e\"></div>\n          <div class=\"em-field\"><label>Background</label><input id=\"nwb-bg\" placeholder=\"#ffffff\"></div>\n          <div class=\"em-field\"><label>Text colour</label><input id=\"nwb-text\" placeholder=\"#111827\"></div>\n          <div class=\"em-field\"><label>Heading colour</label><input id=\"nwb-heading\" placeholder=\"#111827\"></div>\n          <div class=\"em-field\"><label>Heading font</label><input id=\"nwb-hfont\" placeholder=\"Inter\"></div>\n          <div class=\"em-field\"><label>Body font</label><input id=\"nwb-bfont\" placeholder=\"Inter\"></div>\n        </div>\n        <div class=\"pk-controls\" style=\"margin-top:10px\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" id=\"nwb-save\">Save branding</button>\n          <button class=\"btn btn-sm\" type=\"button\" id=\"nwb-close\">Close</button>\n          <span class=\"feature-status\" id=\"nwb-status\"></span>\n        </div>\n        <p class=\"pg-field-help\" style=\"margin-top:6px\">Only filled fields are sent \u2014 a blank field leaves the stored value unchanged.</p>\n      </div>\n    </div>\n\n    <!-- ===== Supplier Prospecting (card B80): internal-only sourcing surface =====\n         David (2026-09-30): find candidate suppliers and reach out to them. A prospect is an\n         INTERNAL record (a businesses row with status='prospect') \u2014 it never appears in the\n         public directory, B2B marketplace, sitemaps or SEO output. Converting a prospect to a\n         live supplier publishes the SAME record; it never creates a second one. -->\n  </div>", 'tail');

function dmStatus(msg, ok) {
      var el = document.getElementById('dm-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : '#f87171';
    }

function dmTypeOptions(selected) {
      var opts = [['subdomain', 'Subdomain of the network'], ['custom', 'Custom domain'], ['subfolder', 'Subfolder of a host']];
      return opts.map(function (o) {
        return '<option value="' + o[0] + '"' + (o[0] === selected ? ' selected' : '') + '>' + o[1] + '</option>';
      }).join('');
    }

function dmStatusOptions(selected) {
      return ['pending', 'active'].map(function (s) {
        return '<option value="' + s + '"' + (s === selected ? ' selected' : '') + '>' + s + '</option>';
      }).join('');
    }

MDAdmin.queue(function () {
window.__dmTypeHint = function () {
      var t = document.getElementById('dm-type');
      var host = document.getElementById('dm-host');
      var path = document.getElementById('dm-path');
      var hint = document.getElementById('dm-hint');
      if (!t || !host || !path || !hint) return;
      if (t.value === 'subdomain') {
        host.placeholder = 'palm-bay.zaarhub.com';
        path.value = '';
        path.disabled = true;
        hint.textContent = 'Must end with the network root domain below. If the root domain is empty, set it first.';
      } else if (t.value === 'custom') {
        host.placeholder = 'www.theplumber.com';
        path.value = '';
        path.disabled = true;
        hint.textContent = 'The owner points their own domain here (A or CNAME to this server), then press Check live.';
      } else {
        host.placeholder = 'zaarhub.com';
        path.disabled = false;
        path.placeholder = '/palm-bay';
        hint.textContent = 'Several directories may share one host under different paths.';
      }
    };
});

MDAdmin.queue(function () {
window.__dmLoad = function () {
      var sel = document.getElementById('dm-directory');
      var list = document.getElementById('dm-list');
      var netBox = document.getElementById('dm-network');
      if (!sel || !list) return;
      var id = sel.value || (directories[0] && directories[0].id);
      if (!id) { list.innerHTML = '<div class="empty-state"><p>No directories yet.</p></div>'; return; }
      sel.value = id;
      list.innerHTML = '<div class="loading-state"><span class="spinner"></span> Loading domains…</div>';
      apiGet('/directories/' + id + '/domains')
        .then(function (r) {
          dmMappings = r.data || [];
          if (netBox) {
            if (r.network) {
              netBox.innerHTML = '<div class="pk-controls" style="margin-bottom:8px;flex-wrap:wrap;gap:8px">' +
                '<span class="pk-desc">Network <b>' + pkEsc(r.network.name || r.network.slug) + '</b> · root domain:</span>' +
                '<input class="pk-input" id="dm-root" value="' + pkEsc(r.network.root_domain || '') + '" placeholder="zaarhub.com" style="flex:0 1 230px">' +
                '<button class="btn btn-ghost btn-sm" type="button" data-dm-action="setroot" data-dm-net="' + r.network.id + '">Save root domain</button>' +
                (r.suggested_subdomain
                  ? '<span class="pk-desc">a city subdomain would be <code>' + pkEsc(r.suggested_subdomain) + '</code></span>'
                  : '<span class="pk-desc">set the root domain to turn on network subdomains</span>') +
                '</div>';
            } else {
              netBox.innerHTML = '<div class="pk-desc" style="margin-bottom:8px">This directory stands alone (no network) — it can still use its own custom domain or a subfolder.</div>';
            }
          }
          if (!dmMappings.length) {
            list.innerHTML = '<div class="empty-state"><p>No domain attached to <b>' + pkEsc(r.directory.name || r.directory.slug) + '</b> yet.</p></div>';
          } else {
            list.innerHTML = dmMappings.map(function (m) {
              var live = m.live_status === 'live'
                ? '<span class="pk-badge pk-ok">live</span>'
                : m.live_status
                  ? '<span class="pk-badge pk-missing">' + pkEsc(m.live_status) + '</span>'
                  : '<span class="pk-badge pk-missing">not checked</span>';
              var stat = m.status === 'active' ? '<span class="pk-badge pk-ok">active</span>' : '<span class="pk-badge pk-missing">pending</span>';
              return '<div class="pk-keyline" data-dm="' + m.id + '">' +
                '<input class="pk-input" id="dm-host-' + m.id + '" value="' + pkEsc(m.domain || '') + '" style="flex:0 1 220px">' +
                '<input class="pk-input" id="dm-path-' + m.id + '" value="' + pkEsc(m.url_path || '') + '" placeholder="(whole host)" style="flex:0 1 130px">' +
                '<select class="pk-input" id="dm-type-' + m.id + '" style="flex:0 1 165px">' + dmTypeOptions(m.type) + '</select>' +
                '<select class="pk-input" id="dm-status-' + m.id + '" style="flex:0 1 115px">' + dmStatusOptions(m.status) + '</select>' +
                stat + live +
                '<span class="spacer"></span>' +
                '<button class="btn btn-ghost btn-sm" type="button" data-dm-action="save" data-dm-id="' + m.id + '">💾 Save</button>' +
                '<button class="btn btn-ghost btn-sm" type="button" data-dm-action="check" data-dm-id="' + m.id + '">🩺 Check live</button>' +
                '<button class="btn btn-ghost btn-sm" type="button" data-dm-action="verify" data-dm-id="' + m.id + '">Verify DNS</button>' +
                '<button class="btn btn-ghost btn-sm" type="button" data-dm-action="delete" data-dm-id="' + m.id + '">Delete</button>' +
                '<div class="pk-desc" style="flex:1 1 100%;font-size:.72rem">' +
                  'serves <code>' + pkEsc(m.url || '') + '</code> · ' +
                  (m.last_checked_at ? 'checked ' + pkEsc(m.last_checked_at) : 'never checked') +
                  (m.last_check_detail ? ' · ' + pkEsc(m.last_check_detail) : '') +
                '</div>' +
              '</div>';
            }).join('');
          }
          dmStatus(dmMappings.length + ' mapping(s) on this directory', true);
          window.__dmTypeHint();
        })
        .catch(function (e) {
          list.innerHTML = '<div class="empty-state"><p>Could not load domains.</p></div>';
          dmStatus('Could not load domains: ' + e.message, false);
        });
    };
});

MDAdmin.queue(function () {
document.addEventListener('click', function (ev) {
      var btn = ev.target.closest ? ev.target.closest('[data-dm-action]') : null;
      if (!btn) return;
      ev.preventDefault();
      var action = btn.getAttribute('data-dm-action');
      var id = btn.getAttribute('data-dm-id');
      if (action === 'save') window.__dmSave(id);
      else if (action === 'check') window.__dmCheck(id);
      else if (action === 'verify') window.__dmVerify(id);
      else if (action === 'delete') window.__dmDelete(id);
      else if (action === 'setroot') window.__dmSetRoot(btn.getAttribute('data-dm-net'));
    });
});

MDAdmin.queue(function () {
window.__dmAdd = function () {
      var sel = document.getElementById('dm-directory');
      var typeEl = document.getElementById('dm-type');
      var host = (document.getElementById('dm-host').value || '').trim();
      var path = (document.getElementById('dm-path').value || '').trim();
      if (!sel || !sel.value) { dmStatus('Pick a directory first', false); return; }
      if (!host) { dmStatus('Enter the domain or subdomain to attach', false); return; }
      var body = { domain: host, domain_type: typeEl.value, directory_id: sel.value };
      if (typeEl.value === 'subfolder') body.url_path = path;
      apiPost('/domains', body)
        .then(function () {
          dmStatus('Mapping added (pending until its DNS is verified and live-checked)', true);
          showToast('Domain mapping added');
          document.getElementById('dm-host').value = '';
          document.getElementById('dm-path').value = '';
          window.__dmLoad();
        })
        .catch(function (e) { dmStatus('Could not add mapping: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__dmSave = function (id) {
      var hostEl = document.getElementById('dm-host-' + id);
      var pathEl = document.getElementById('dm-path-' + id);
      var typeEl = document.getElementById('dm-type-' + id);
      var statusEl = document.getElementById('dm-status-' + id);
      var body = {};
      if (hostEl && hostEl.value.trim()) body.domain = hostEl.value.trim();
      if (pathEl) body.url_path = pathEl.value.trim();
      if (typeEl) body.domain_type = typeEl.value;
      if (statusEl) body.status = statusEl.value;
      apiPut('/domains/' + id, body)
        .then(function () { dmStatus('Mapping updated', true); showToast('Mapping updated'); window.__dmLoad(); })
        .catch(function (e) { dmStatus('Could not update: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__dmCheck = function (id) {
      dmStatus('Checking DNS and the live URL…', true);
      apiPost('/domains/' + id + '/check', {})
        .then(function (r) {
          var ok = r.live_status === 'live';
          dmStatus((ok ? 'LIVE — ' : 'NOT LIVE — ') + r.detail, ok);
          showToast(r.live_status);
          window.__dmLoad();
        })
        .catch(function (e) { dmStatus('Check failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__dmVerify = function (id) {
      apiPost('/domains/' + id + '/verify', {})
        .then(function (r) {
          dmStatus((r.message || 'Verified') + ' · nginx: ' + (r.nginx_configured ? 'ok' : 'skipped') +
                   ' · ssl: ' + (r.ssl_configured ? 'ok' : 'skipped'), true);
          window.__dmLoad();
        })
        .catch(function (e) { dmStatus('Verification failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__dmDelete = function (id) {
      if (!confirm('Delete this domain mapping? The public site keeps serving the directory on zaarhub.com.')) return;
      apiFetch('DELETE', '/domains/' + id)
        .then(function () { dmStatus('Mapping removed', true); window.__dmLoad(); })
        .catch(function (e) { dmStatus('Could not delete: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__dmSetRoot = function (networkId) {
      var el = document.getElementById('dm-root');
      var value = el ? el.value.trim() : '';
      if (!value) { dmStatus('Enter the network root domain, e.g. zaarhub.com', false); return; }
      apiPut('/networks/' + networkId + '/root-domain', { root_domain: value })
        .then(function () { dmStatus('Root domain saved — subdomain mappings for this network now check out', true); window.__dmLoad(); })
        .catch(function (e) { dmStatus('Could not save root domain: ' + e.message, false); });
    };
});

var ddDirs = [];

var ddLastField = null;

function ddEl(id) { return document.getElementById(id); }

function ddColor(v, fallback) { return /^#[0-9a-fA-F]{6}$/.test(v || '') ? v : fallback; }

function ddStatus(msg, ok) {
      var el = ddEl('dd-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok === false ? 'var(--warn,#ffb454)' : 'var(--ok,#3ddc97)';
    }

function ddFind(slug) {
      for (var i = 0; i < ddDirs.length; i++) if (ddDirs[i].slug === slug) return ddDirs[i];
      return null;
    }

function ddScopeText(d) {
      if (!d) return '—';
      return d.network_id
        ? 'City in a network — blank fields inherit the network'
        : 'Standalone directory — owns its own values';
    }

function ddLoad() {
      var sel = ddEl('dd-directory');
      var slug = sel ? sel.value : '';
      if (!slug) return;
      apiGet('/directories/' + encodeURIComponent(slug)).then(function (d) {
        var cs = (d && d.color_scheme) || {};
        ddEl('dd-name').value = (d && d.name) || '';
        ddEl('dd-city').value = (d && d.city) || '';
        ddEl('dd-state').value = (d && d.state) || '';
        ddEl('dd-siteurl').value = (d && (d.custom_domain || d.url_value)) || '';
        ddEl('dd-support-email').value = (d && d.support_email) || '';
        ddEl('dd-contact-email').value = (d && d.contact_email) || '';
        ddEl('dd-phone').value = (d && d.contact_phone) || '';
        ddEl('dd-legal-name').value = (d && d.legal_name) || '';
        var ddInd = ddEl('dd-industry'); if (ddInd) ddInd.value = (d && d.industry_slug) || '';
        ddEl('dd-primary').value = ddColor(cs.primary, '#2563eb');
        ddEl('dd-accent').value = ddColor(cs.accent, '#f59e0b');
        ddEl('dd-background').value = ddColor(cs.background, '#ffffff');
        ddEl('dd-text').value = ddColor(cs.text, '#1e293b');
        var sc = ddEl('dd-scope'); if (sc) sc.textContent = ddScopeText(d);
        ddStatus(slug + ' loaded', true);
      }).catch(function (e) { ddStatus('Could not load ' + slug + ': ' + e.message, false); });
    }

function ddInit() {
      var sel = ddEl('dd-directory');
      if (!sel || sel.getAttribute('data-dd-wired')) return;
      sel.setAttribute('data-dd-wired', '1');
      sel.addEventListener('change', ddLoad);
      Array.prototype.forEach.call(document.querySelectorAll('.dd-mf-target'), function (el) {
        el.addEventListener('focus', function () { ddLastField = el; });
      });
      ddEl('dd-save').addEventListener('click', ddSave);
      ddEl('dd-mf-insert').addEventListener('click', ddInsertField);
      ddEl('dd-mf-preview').addEventListener('click', ddPreview);
      apiGet('/zaarhub/admin/merge-fields').then(function (d) {
        var fields = (d && d.fields) || [];
        ddEl('dd-mf').innerHTML = fields.map(function (f) {
          return '<option value="' + pkEsc(f.name) + '">' + pkEsc(f.name) + ' — ' + pkEsc(f.description) + '</option>';
        }).join('') || '<option value="">No fields</option>';
      }).catch(function () { ddEl('dd-mf').innerHTML = '<option value="">Unavailable</option>'; });
      apiGet('/directories?per_page=100').then(function (r) {
        ddDirs = (r && r.data) || [];
        sel.innerHTML = ddDirs.map(function (d) {
          return '<option value="' + pkEsc(d.slug) + '">' + pkEsc(d.name || d.slug) + ' (' + pkEsc(d.slug) + ')</option>';
        }).join('') || '<option value="">No directories</option>';
        if (ddDirs.length) ddLoad();
      }).catch(function (e) {
        sel.innerHTML = '<option value="">Could not load directories</option>';
        ddStatus('Could not load directories: ' + e.message, false);
      });
      // B115 — the niche / industry this directory is built on (the admin-editable catalogue).
      apiGet('/industries/available').then(function (rows) {
        var ind = ddEl('dd-industry');
        if (!ind) return;
        rows = rows || [];
        ind.innerHTML = '<option value="">— none —</option>' + rows.map(function (r) {
          return '<option value="' + pkEsc(r.slug) + '">' + pkEsc((r.icon ? r.icon + ' ' : '') + (r.name || r.slug)) + '</option>';
        }).join('');
        var cur = ddFind(sel ? sel.value : '');
        ind.value = (cur && cur.industry_slug) || '';
      }).catch(function () { /* keep the "none" option if the catalogue is unreachable */ });
    }

function ddSave() {
      var sel = ddEl('dd-directory');
      var slug = sel ? sel.value : '';
      if (!slug) { ddStatus('Pick a directory first', false); return; }
      var name = ddEl('dd-name').value.trim();
      if (!name) { ddStatus('Directory name is required', false); return; }
      var current = ddFind(slug);
      var cs = (current && current.color_scheme) || {};
      var body = {
        name: name,
        city: ddEl('dd-city').value.trim() || null,
        state: ddEl('dd-state').value.trim() || null,
        support_email: ddEl('dd-support-email').value.trim(),
        contact_email: ddEl('dd-contact-email').value.trim(),
        contact_phone: ddEl('dd-phone').value.trim(),
        legal_name: ddEl('dd-legal-name').value.trim(),
        industry_slug: ddEl('dd-industry') ? ddEl('dd-industry').value : '',
        color_scheme: Object.assign({}, cs, {
          primary: ddEl('dd-primary').value,
          accent: ddEl('dd-accent').value,
          background: ddEl('dd-background').value,
          text: ddEl('dd-text').value
        })
      };
      var siteurl = ddEl('dd-siteurl').value.trim();
      // Blank means "leave as-is" — sending an empty custom_domain would blank {site_url}.
      if (siteurl) body.custom_domain = siteurl.replace(/^https?:\/\//, '').replace(/\/+$/, '');
      ddStatus('Saving…', true);
      apiPut('/directories/' + encodeURIComponent(slug), body).then(function () {
        ddStatus('✓ Saved — every merge field now reads these values', true);
      }).catch(function (e) { ddStatus('Save failed: ' + e.message, false); });
    }

function ddInsertField() {
      var name = ddEl('dd-mf').value;
      if (!name) return;
      var ta = ddLastField || ddEl('dd-support-email');
      if (!ta) return;
      var token = '{' + name + '}';
      var s = ta.selectionStart != null ? ta.selectionStart : ta.value.length;
      var e = ta.selectionEnd != null ? ta.selectionEnd : ta.value.length;
      ta.value = ta.value.slice(0, s) + token + ta.value.slice(e);
      ta.focus();
      ta.selectionStart = ta.selectionEnd = s + token.length;
      ddStatus('Inserted ' + token, true);
    }

function ddPreview() {
      var box = ddEl('dd-preview');
      var slug = ddEl('dd-directory').value;
      var current = ddFind(slug);
      var tpl = ddEl('dd-support-email').value || ddEl('dd-legal-name').value || ddEl('dd-name').value;
      if (!tpl) { ddStatus('Nothing to preview', false); return; }
      box.style.display = 'block';
      box.innerHTML = 'Rendering…';
      apiPost('/zaarhub/admin/merge-fields/preview', {
        content: tpl, directory_id: current ? current.id : null
      }).then(function (d) {
        var warn = (d.missing && d.missing.length)
          ? '<div style="margin-bottom:8px;padding:6px 10px;background:#fef3c7;border:1px solid #f59e0b;border-radius:6px">Blank for this directory: ' + d.missing.map(pkEsc).join(', ') + ' — set it, or remove it.</div>' : '';
        var unk = (d.unknown && d.unknown.length)
          ? '<div style="margin-bottom:8px;padding:6px 10px;background:#fee2e2;border:1px solid #dc2626;border-radius:6px">Unknown field(s): ' + d.unknown.map(pkEsc).join(', ') + ' — not a known merge field.</div>' : '';
        box.innerHTML = warn + unk + pkEsc(d.html || '');
      }).catch(function (e) { box.innerHTML = '<span style="color:#dc2626">Preview failed: ' + pkEsc(e.message) + '</span>'; });
    }

  /* ============================================================
     Networks card (kanban B91/B117 completeness inventory gap #3) —
     create, configure and brand a network. The CRUD handlers in
     handlers/networks.rs existed but were UNROUTED (a network could
     only be created with SQL); this is their control. Every call is
     operator-guarded server-side; a refused delete reports the
     server's own message (never a fabricated success).
     ============================================================ */
  (function () {
    var API = '/api/v1';
    var nets = [];
    var editingId = null;
    var brandingId = null;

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
        return r.json().then(function (d) {
          if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
          return d;
        });
      });
    }
    function setv(el, v) { var e = document.getElementById(el); if (e) e.value = (v == null ? '' : v); }
    function val(el) { var e = document.getElementById(el); return e ? e.value.trim() : ''; }
    function txt(el, s) { var e = document.getElementById(el); if (e) e.textContent = s; }

    function load() {
      txt('nw-status', 'Loading…');
      api('GET', '/networks').then(function (list) {
        nets = Array.isArray(list) ? list : [];
        return Promise.all(nets.map(function (n) {
          return api('GET', '/networks/' + n.id + '/directories')
            .then(function (d) { n._dirs = (d || []).length; })
            .catch(function () { n._dirs = null; });
        }));
      }).then(function () {
        render();
        txt('nw-status', '');
      }).catch(function (e) { txt('nw-status', 'Failed: ' + e.message); });
    }

    function render() {
      var host = document.getElementById('nw-rows');
      if (!host) return;
      if (!nets.length) { host.innerHTML = '<p class="feature-subtitle" style="opacity:.7">No networks yet — create one above.</p>'; return; }
      var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.82rem">' +
        '<thead><tr><th>Name</th><th>Slug</th><th>Root domain</th><th>Status</th>' +
        '<th style="text-align:right">Cities</th><th>Created</th><th></th></tr></thead><tbody>';
      nets.forEach(function (n) {
        html += '<tr>' +
          '<td><b>' + esc(n.name) + '</b>' + (n.description ? '<div style="opacity:.6;font-size:.75rem">' + esc(n.description) + '</div>' : '') + '</td>' +
          '<td><code>' + esc(n.slug) + '</code></td>' +
          '<td>' + (n.root_domain ? esc(n.root_domain) : '<span style="opacity:.5">— not set —</span>') + '</td>' +
          '<td>' + esc(n.status || 'active') + '</td>' +
          '<td style="text-align:right">' + (n._dirs == null ? '?' : n._dirs) + '</td>' +
          '<td>' + esc(String(n.created_at || '').slice(0, 10)) + '</td>' +
          '<td style="white-space:nowrap">' +
            '<button class="btn btn-sm" type="button" data-nw-edit="' + esc(n.id) + '">Edit</button> ' +
            '<button class="btn btn-sm" type="button" data-nw-brand="' + esc(n.id) + '">Branding</button> ' +
            '<button class="btn btn-sm" type="button" data-nw-del="' + esc(n.id) + '">Delete</button>' +
          '</td></tr>';
      });
      html += '</tbody></table>';
      host.innerHTML = html;
      host.querySelectorAll('[data-nw-edit]').forEach(function (b) { b.addEventListener('click', function () { openEditor(b.getAttribute('data-nw-edit')); }); });
      host.querySelectorAll('[data-nw-brand]').forEach(function (b) { b.addEventListener('click', function () { openBranding(b.getAttribute('data-nw-brand')); }); });
      host.querySelectorAll('[data-nw-del]').forEach(function (b) { b.addEventListener('click', function () { removeNet(b.getAttribute('data-nw-del')); }); });
    }

    function showEditor(show) { var e = document.getElementById('nw-editor'); if (e) e.style.display = show ? 'block' : 'none'; }
    function showBranding(show) { var e = document.getElementById('nw-branding'); if (e) e.style.display = show ? 'block' : 'none'; }

    function openEditor(id) {
      editingId = id || null;
      var n = id ? nets.filter(function (x) { return x.id === id; })[0] : null;
      txt('nw-editor-title', n ? ('Edit — ' + n.name) : 'New network');
      setv('nw-name', n ? n.name : '');
      setv('nw-slug', n ? n.slug : '');
      setv('nw-root', n ? n.root_domain : '');
      setv('nw-desc', n ? n.description : '');
      var sel = document.getElementById('nw-status-sel'); if (sel) sel.value = (n && n.status) ? n.status : 'active';
      txt('nw-editor-status', '');
      showEditor(true);
      var focus = document.getElementById('nw-name'); if (focus) focus.focus();
    }

    function saveEditor() {
      var body = {
        name: val('nw-name'),
        slug: val('nw-slug'),
        description: val('nw-desc'),
        root_domain: val('nw-root'),
        status: document.getElementById('nw-status-sel').value
      };
      if (!body.name || !body.slug) { txt('nw-editor-status', 'Name and slug are required.'); return; }
      txt('nw-editor-status', 'Saving…');
      var p = editingId ? api('PUT', '/networks/' + editingId, body) : api('POST', '/networks', body);
      p.then(function () {
        txt('nw-editor-status', 'Saved.');
        showEditor(false);
        load();
      }).catch(function (e) { txt('nw-editor-status', 'Failed: ' + e.message); });
    }

    function openBranding(id) {
      brandingId = id;
      var n = nets.filter(function (x) { return x.id === id; })[0];
      txt('nw-brand-title', 'Branding — ' + (n ? n.name : ''));
      ['nwb-logo', 'nwb-logo-footer', 'nwb-favicon', 'nwb-primary', 'nwb-secondary', 'nwb-accent',
       'nwb-bg', 'nwb-text', 'nwb-heading', 'nwb-hfont', 'nwb-bfont'].forEach(function (f) { setv(f, ''); });
      txt('nwb-status', 'Loading…');
      showBranding(true);
      api('GET', '/networks/' + id + '/branding').then(function (b) {
        setv('nwb-logo', b.logo_url); setv('nwb-logo-footer', b.logo_footer_url); setv('nwb-favicon', b.favicon_url);
        setv('nwb-primary', b.primary_color); setv('nwb-secondary', b.secondary_color); setv('nwb-accent', b.accent_color);
        setv('nwb-bg', b.background_color); setv('nwb-text', b.text_color); setv('nwb-heading', b.heading_color);
        setv('nwb-hfont', b.heading_font); setv('nwb-bfont', b.body_font);
        txt('nwb-status', '');
      }).catch(function (e) {
        if (/not found/i.test(e.message)) { txt('nwb-status', 'No branding saved yet — fill a field and Save to create it.'); }
        else { txt('nwb-status', 'Failed: ' + e.message); }
      });
    }

    function saveBranding() {
      var map = {
        logo_url: 'nwb-logo', logo_footer_url: 'nwb-logo-footer', favicon_url: 'nwb-favicon',
        primary_color: 'nwb-primary', secondary_color: 'nwb-secondary', accent_color: 'nwb-accent',
        background_color: 'nwb-bg', text_color: 'nwb-text', heading_color: 'nwb-heading',
        heading_font: 'nwb-hfont', body_font: 'nwb-bfont'
      };
      var body = {};
      Object.keys(map).forEach(function (k) { var v = val(map[k]); if (v) body[k] = v; });
      txt('nwb-status', 'Saving…');
      api('PUT', '/networks/' + brandingId + '/branding', body).then(function () {
        txt('nwb-status', 'Saved.');
      }).catch(function (e) { txt('nwb-status', 'Failed: ' + e.message); });
    }

    function removeNet(id) {
      var n = nets.filter(function (x) { return x.id === id; })[0];
      if (!window.confirm('Delete network "' + (n ? n.name : id) + '"? This cannot be undone.')) return;
      api('DELETE', '/networks/' + id).then(function () {
        txt('nw-status', 'Deleted.');
        load();
      }).catch(function (e) { txt('nw-status', 'Refused: ' + e.message); });
    }

    var initialized = false;
    function init() {
      if (initialized) return;
      if (!document.getElementById('networks-section')) return;
      initialized = true;
      document.getElementById('nw-new').addEventListener('click', function () { openEditor(null); });
      document.getElementById('nw-cancel').addEventListener('click', function () { showEditor(false); });
      document.getElementById('nw-save').addEventListener('click', saveEditor);
      document.getElementById('nwb-save').addEventListener('click', saveBranding);
      document.getElementById('nwb-close').addEventListener('click', function () { showBranding(false); });
      setTimeout(load, 600); // after the panel token + other sections settle
    }
    document.addEventListener('DOMContentLoaded', init);
    if (document.readyState === 'complete' || document.readyState === 'interactive') setTimeout(init, 600);
  })();

  (function () {
    var API = '/api/v1';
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
    function post(path) {
      var h = { 'Content-Type': 'application/json' }; var t = tok(); if (t) h['Authorization'] = 'Bearer ' + t;
      return fetch(API + path, { method: 'POST', headers: h }).then(function (r) {
        return r.text().then(function (txt) {
          var d = null; try { d = txt ? JSON.parse(txt) : null; } catch (e) {}
          if (!r.ok) throw new Error((d && d.message) || ('HTTP ' + r.status));
          return d;
        });
      });
    }
    function status(msg) { var el = document.getElementById('de-status'); if (el) el.textContent = msg || ''; }
    function ts(v) { return v ? String(v).replace('T', ' ').slice(0, 16) : ''; }
    function load() {
      if (!document.getElementById('de-list')) return;
      var f = document.getElementById('de-filter');
      var path = (f && f.value === 'unprocessed') ? '/directory-events/unprocessed' : '/directory-events?limit=200';
      status('Loading…');
      req(path).then(function (r) {
        var ev = Array.isArray(r) ? r : (r && Array.isArray(r.events) ? r.events : []);
        render(ev);
        var badge = document.getElementById('de-badge');
        if (badge) {
          badge.textContent = ev.length + ' event' + (ev.length === 1 ? '' : 's');
          badge.className = 'pk-badge ' + (ev.length ? 'pk-ok' : 'pk-missing');
        }
        status('');
      }).catch(function (e) { status('Failed: ' + e.message); });
    }
    function render(ev) {
      var el = document.getElementById('de-list'); if (!el) return;
      var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.8rem">' +
        '<thead><tr><th>When</th><th>Event</th><th>Entity</th><th>Processed</th><th>n8n</th><th></th></tr></thead><tbody>';
      if (!ev.length) {
        html += '<tr><td colspan="6" style="opacity:.6">No events.</td></tr>';
      }
      ev.forEach(function (e) {
        var done = e.processed === true || e.processed === 'true';
        var act = done ? '' : '<button class="btn btn-ghost btn-sm" onclick="window.__deProcess(\'' + esc(e.id) + '\')">Mark processed</button>';
        html += '<tr><td>' + esc(ts(e.created_at)) + '</td><td>' + esc(e.event_type || '—') + '</td>' +
          '<td>' + esc(e.entity_type || '') + '</td><td>' + (done ? '✓' : '—') + '</td>' +
          '<td>' + (e.n8n_webhook_sent ? 'sent' : (e.n8n_webhook_failed ? 'failed' : '—')) + '</td><td>' + act + '</td></tr>';
      });
      html += '</tbody></table>';
      el.innerHTML = html;
    }
    function process(id) {
      status('Marking…');
      post('/directory-events/' + encodeURIComponent(id) + '/process').then(function () {
        status('Marked processed.'); load();
      }).catch(function (e) { status('Failed: ' + e.message); });
    }
    window.__deLoad = load;
    window.__deProcess = process;
    var inited = false;
    function init() {
      if (inited || !document.getElementById('directory-events-section')) return;
      inited = true; load();
      initProviderCard();
    }

    // t_3d52de1a — event provider feeds. GET/PUT/DELETE
    // /admin/directories/:dir/event-providers/:id existed with no operator control: a feed could
    // only be re-pointed (city/state/radius) or removed with curl.
    var evDir = '';
    function initProviderCard() {
      var sec = document.getElementById('directory-events-section');
      if (!sec || document.getElementById('event-providers-section')) return;
      var card = document.createElement('div');
      card.className = 'feature-card';
      card.id = 'event-providers-section';
      card.innerHTML =
        '<h3>📅 Event provider feeds</h3>' +
        '<p class="feature-subtitle">Where this directory pulls its events from. Re-point a feed (city, state, radius) or remove it — the sync itself keeps running on its own schedule.</p>' +
        '<div class="pk-controls" style="margin-bottom:10px">' +
        '<select class="pk-input" id="evp-dir" style="min-width:260px"></select>' +
        '<button class="btn btn-ghost btn-sm" type="button" id="evp-load">↻ Load feeds</button>' +
        '<span class="feature-status" id="evp-status"></span></div>' +
        '<div id="evp-list"></div>';
      sec.parentNode.insertBefore(card, sec.nextSibling);
      var b = document.getElementById('evp-load');
      if (b) b.addEventListener('click', loadProviders);
      var sel = document.getElementById('evp-dir');
      if (sel) sel.addEventListener('change', loadProviders);
      apiGet('/directories?per_page=100').then(function (d) {
        var list = Array.isArray(d) ? d : ((d && (d.directories || d.items || d.data)) || []);
        sel.innerHTML = '<option value="">— pick a directory —</option>' +
          list.map(function (x) { return '<option value="' + esc(x.id) + '">' + esc(x.name || x.slug || x.id) + '</option>'; }).join('');
      }).catch(function () {});
    }
    function evpStatus(msg, ok) {
      var s = document.getElementById('evp-status');
      if (!s) return;
      s.textContent = msg || '';
      s.style.color = ok ? 'var(--ok,#3ddc97)' : 'var(--warn,#ffb454)';
    }
    function loadProviders() {
      var sel = document.getElementById('evp-dir');
      var el = document.getElementById('evp-list');
      if (!sel || !el) return;
      evDir = sel.value;
      if (!evDir) { el.innerHTML = '<p class="feature-subtitle">Pick a directory first.</p>'; return; }
      evpStatus('Loading…', true);
      apiGet('/admin/directories/' + encodeURIComponent(evDir) + '/event-providers').then(function (d) {
        var rows = (d && d.providers) || [];
        var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.8rem"><thead><tr>' +
          '<th>Provider</th><th>City</th><th>State</th><th>Radius (mi)</th><th>Active</th><th>Last sync</th><th></th></tr></thead><tbody>';
        if (!rows.length) html += '<tr><td colspan="7" style="opacity:.6">No provider feeds for this directory.</td></tr>';
        rows.forEach(function (p) {
          var cfg = p.config || {};
          html += '<tr data-evp-row="' + esc(p.id) + '">' +
            '<td><b>' + esc(p.provider_type || '') + '</b>' + (p.last_sync_status ? '<div style="opacity:.7">' + esc(p.last_sync_status) + (p.last_error ? ': ' + esc(p.last_error) : '') + '</div>' : '') + '</td>' +
            '<td><input class="pk-input" data-evp-field="city" value="' + esc(cfg.city || '') + '" style="min-width:130px"></td>' +
            '<td><input class="pk-input" data-evp-field="state" value="' + esc(cfg.state || '') + '" style="width:70px"></td>' +
            '<td><input class="pk-input" data-evp-field="radius_miles" type="number" min="1" value="' + esc(cfg.radius_miles == null ? '' : String(cfg.radius_miles)) + '" style="width:85px"></td>' +
            '<td style="text-align:center"><input type="checkbox" data-evp-field="is_active"' + (p.is_active ? ' checked' : '') + '></td>' +
            '<td>' + esc(ts(p.last_sync_at)) + '</td>' +
            '<td><button class="btn btn-accent btn-sm" type="button" onclick="window.__evpSave(\'' + esc(p.id) + '\')">Save</button> ' +
            '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__evpDelete(\'' + esc(p.id) + '\')">Delete</button></td></tr>';
        });
        html += '</tbody></table>';
        el.innerHTML = html;
        evpStatus(rows.length + ' feed' + (rows.length === 1 ? '' : 's'), true);
      }).catch(function (e) { evpStatus('Failed: ' + e.message, false); });
    }
    window.__evpSave = function (id) {
      var row = document.querySelector('[data-evp-row="' + id + '"]');
      if (!row) return;
      var val = function (k) { var el = row.querySelector('[data-evp-field="' + k + '"]'); return el ? el.value : ''; };
      var radius = String(val('radius_miles')).trim();
      var body = {
        city: val('city') || null,
        state: val('state') || null,
        radius_miles: radius === '' ? null : parseInt(radius, 10),
        is_active: !!row.querySelector('[data-evp-field="is_active"]').checked
      };
      evpStatus('Saving…', true);
      apiPut('/admin/directories/' + encodeURIComponent(evDir) + '/event-providers/' + encodeURIComponent(id), body).then(function () {
        evpStatus('Saved', true);
        loadProviders();
      }).catch(function (e) { evpStatus('Save failed: ' + e.message, false); });
    };
    window.__evpDelete = function (id) {
      if (!confirm('Remove this event feed? Events already imported are kept.')) return;
      evpStatus('Removing…', true);
      apiDelete('/admin/directories/' + encodeURIComponent(evDir) + '/event-providers/' + encodeURIComponent(id)).then(function () {
        evpStatus('Removed', true);
        loadProviders();
      }).catch(function (e) { evpStatus('Remove failed: ' + e.message, false); });
    };
    document.addEventListener('DOMContentLoaded', init);
    if (document.readyState === 'complete' || document.readyState === 'interactive') setTimeout(init, 400);
  })();
