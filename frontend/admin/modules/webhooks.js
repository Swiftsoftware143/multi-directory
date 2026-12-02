/* Module: webhooks — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("webhooks", "      <!-- \ud83e\udde9 API Access & Webhooks (B91 / B117 gap #4) \u2014 /api-keys and /webhooks carry a full\n           operator-guarded CRUD API (src/handlers/api_complete.rs) but the panel had NO control\n           for either (api_keys 0 rows, 750 webhook rows, both curl-only). This is that control. -->\n      <div class=\"feature-card\" id=\"developer-api-section\">\n        <h3>\ud83e\udde9 API Access &amp; Webhooks</h3>\n        <p class=\"feature-subtitle\" id=\"ak-subtitle\">Your account's API key lets an outside app read and update your listings with your own permissions. Keep it secret; you can show it or replace it here at any time.</p>\n\n        <div style=\"font-weight:600;font-size:.9rem;margin:4px 0 8px\">API keys</div>\n        <div class=\"pk-controls\" id=\"ak-create-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:10px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Name\n            <input class=\"pk-input\" id=\"ak-name\" placeholder=\"e.g. Website integration\"></label>\n          <label style=\"font-size:.75rem;flex:1;min-width:220px;display:flex;flex-direction:column;gap:3px\">Scopes (optional, comma-separated)\n            <input class=\"pk-input\" id=\"ak-scopes\" placeholder=\"read, write\"></label>\n          <button class=\"btn btn-accent btn-sm\" onclick=\"window.__akCreate()\">+ Create key</button>\n        </div>\n        <div id=\"ak-new\" style=\"display:none;background:var(--bg-card);border:1px solid var(--border);border-radius:6px;padding:10px;margin-bottom:10px;font-size:.82rem\"></div>\n        <div id=\"ak-list\"></div>\n        <div class=\"feature-status\" id=\"ak-status\"></div>\n\n        <div id=\"dk-block\" style=\"border-top:1px solid var(--border);margin-top:16px;padding-top:14px\">\n          <div style=\"display:flex;align-items:center;gap:12px;margin-bottom:8px\">\n            <div style=\"font-weight:600;font-size:.9rem\">\ud83d\udd11 Directory keys (MCP door)</div>\n            <span style=\"font-size:.75rem;color:var(--text-secondary)\">One key per city, scoped to that city alone, for <code>/admin/mcp</code>. Operator-only.</span>\n          </div>\n          <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:10px\">\n            <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;min-width:220px\">City / directory\n              <select class=\"pk-input\" id=\"dk-dir\" onchange=\"window.__dkLoad()\"></select></label>\n            <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">New key name\n              <input class=\"pk-input\" id=\"dk-name\" placeholder=\"e.g. Palm Bay CEO bot\"></label>\n            <button class=\"btn btn-accent btn-sm\" onclick=\"window.__dkMint()\">+ Mint key</button>\n            <span style=\"display:flex;align-items:flex-end\"><button class=\"btn btn-ghost btn-sm\" onclick=\"window.__dkLoad()\">\u21bb Refresh</button></span>\n          </div>\n          <div id=\"dk-new\" style=\"display:none;background:var(--bg-card);border:1px solid var(--border);border-radius:6px;padding:10px;margin-bottom:10px;font-size:.82rem\"></div>\n          <div id=\"dk-list\"></div>\n          <div class=\"feature-status\" id=\"dk-status\"></div>\n        </div>\n\n        <div id=\"wh-block\">\n        <div style=\"display:flex;align-items:center;gap:12px;margin:18px 0 8px;border-top:1px solid var(--border);padding-top:14px\">\n          <div style=\"font-weight:600;font-size:.9rem\">Webhooks</div>\n          <button class=\"btn btn-ghost btn-sm\" onclick=\"window.__whRefresh()\">\u21bb Refresh</button>\n          <span style=\"font-size:.75rem;color:var(--text-secondary)\">Deliveries arrive a few seconds after the change.</span>\n        </div>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:8px\">\n          <label style=\"font-size:.75rem;flex:1;min-width:240px;display:flex;flex-direction:column;gap:3px\">Endpoint URL\n            <input class=\"pk-input\" id=\"wh-url\" placeholder=\"https://example.com/hooks/zaarhub\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Signing secret (optional)\n            <input class=\"pk-input\" id=\"wh-secret\" placeholder=\"shared secret\"></label>\n          <button class=\"btn btn-accent btn-sm\" onclick=\"window.__whCreate()\">+ Add webhook</button>\n        </div>\n        <div id=\"wh-events\" style=\"font-size:.78rem;color:var(--text-secondary);margin-bottom:10px\"></div>\n        <div id=\"wh-list\"></div>\n        <div id=\"wh-deliveries\" style=\"margin-top:10px\"></div>\n        <div class=\"feature-status\" id=\"wh-status\"></div>\n        </div>\n      </div>\n\n      <!-- B111 \u2014 native per-entity CoreSwift sync: push ONE record or ALL of a kind in a directory,\n           with honest per-record state (synced / error / not connected). Resumable and idempotent. -->\n      <div class=\"feature-card\" id=\"entity-sync-section\">\n        <h3>\ud83d\udd17 CoreSwift Sync \u2014 every entity, one record at a time</h3>\n        <p class=\"feature-subtitle\">\n          Push a <b>business</b>, a <b>supplier</b> or a <b>customer/user</b> into the connected\n          CoreSwift account \u2014 <b>one record</b> or <b>every record of a kind in a directory</b>.\n          Each record keeps its own honest state (<b>synced</b>, <b>error</b>, <b>not connected</b>),\n          when it last pushed and why it failed, so a run is <b>resumable</b> \u2014 a synced record is\n          skipped unless you tick <b>Force</b>. Nothing is faked: if CoreSwift is not connected for the\n          directory, or the hub refuses, the row says so.\n        </p>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>Entity type</label>\n            <select id=\"cs-sync-kind\">\n              <option value=\"business\">Business</option>\n              <option value=\"supplier\">Supplier</option>\n              <option value=\"customer\">Customer / user</option>\n            </select>\n          </div>\n          <div class=\"em-field\"><label>Directory</label>\n            <select id=\"cs-sync-dir\"></select>\n          </div>\n          <div class=\"em-field\"><label>Only show</label>\n            <select id=\"cs-sync-filter\">\n              <option value=\"\">All statuses</option>\n              <option value=\"synced\">Synced</option>\n              <option value=\"error\">Error</option>\n              <option value=\"not_configured\">Not connected</option>\n              <option value=\"pending\">Never pushed</option>\n            </select>\n          </div>\n        </div>\n        <div class=\"pk-controls\" style=\"margin:10px 0\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__csSyncLoad()\">\ud83d\udd04 Load records</button>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__csSyncPushAll(false)\">\u2b06 Push all (skip synced)</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__csSyncPushAll(true)\">\u27f3 Push all (force)</button>\n          <label style=\"margin-left:8px;font-size:.8rem\"><input type=\"checkbox\" id=\"cs-sync-force\"> Force single push</label>\n          <span class=\"feature-status\" id=\"cs-sync-msg\"></span>\n        </div>\n        <div style=\"overflow:auto;max-height:360px\">\n          <table class=\"pk-table\" style=\"width:100%;border-collapse:collapse;font-size:.85rem\">\n            <thead><tr><th>Entity</th><th>Status</th><th>CoreSwift contact</th><th>Last push</th><th>Error</th><th></th></tr></thead>\n            <tbody id=\"cs-sync-rows\"><tr><td colspan=\"6\" style=\"color:var(--text-muted,#8aa0b8)\">Pick a directory and click \u201cLoad records\u201d.</td></tr></tbody>\n          </table>\n        </div>\n      </div>\n\n      <!-- \ud83d\udd0c B67 \u2014 CoreSwift connection screen (B91 / B117 gap #5). src/handlers/\n           coreswift_integration_handler.rs shipped a full operator-guarded targets/get/save/test/\n           delete surface, but the panel had NO control for it \u2014 its own Integrations card admitted\n           \"there is no connection screen in this panel yet\". This is that screen: link ONE CoreSwift\n           account per NETWORK or per DIRECTORY, probe it BEFORE saving (never a fake \"connected\"),\n           test the stored link, or disconnect. Credentials live encrypted on the scope row in the\n           DB \u2014 nothing server-wide, nothing hardcoded. A directory inherits its network unless\n           linked itself. -->\n      <div class=\"feature-card\" id=\"coreswift-connection-section\">\n        <h3>\ud83d\udd0c CoreSwift Connection</h3>\n        <p class=\"feature-subtitle\">\n          Link the CoreSwift account that receives this directory's data. <b>Every network and every\n          directory links its own</b> \u2014 a city inherits its network's connection unless it is linked\n          here itself. The link is <b>probed before it is saved</b>: with a personal\n          <code>csk_</code> key CoreSwift verifies the tenant itself, and with only the fleet\n          internal key the panel confirms the hub is reachable and says plainly that the tenant id\n          was <b>not</b> verified. Credentials are stored encrypted against the scope row: nothing is\n          server-wide and nothing is hardcoded.\n        </p>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>Scope</label>\n            <select id=\"cs-conn-scope\" onchange=\"window.__csConnScopeChanged()\">\n              <option value=\"network\">Network</option>\n              <option value=\"directory\">Directory</option>\n            </select>\n          </div>\n          <div class=\"em-field\"><label>Which one</label>\n            <select id=\"cs-conn-target\" onchange=\"window.__csConnLoad()\"></select>\n          </div>\n        </div>\n        <div id=\"cs-conn-status\" style=\"font-size:.85rem;margin:10px 0\"></div>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>CoreSwift tenant id</label>\n            <input class=\"pk-input\" id=\"cs-conn-tenant\" placeholder=\"uuid of the target tenant\"></div>\n          <div class=\"em-field\"><label>Base URL (blank = platform default)</label>\n            <input class=\"pk-input\" id=\"cs-conn-base\" placeholder=\"https://\u2026\"></div>\n          <div class=\"em-field\"><label>Personal key (csk_\u2026, optional \u2014 enables the list picker)</label>\n            <input class=\"pk-input\" id=\"cs-conn-key\" type=\"password\" placeholder=\"stored encrypted; leave blank to keep\"></div>\n        </div>\n        <div style=\"font-weight:600;font-size:.85rem;margin:10px 0 6px\">List ids (optional \u2014 the hub picker fills these when a personal key is set)</div>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>Users</label><input class=\"pk-input\" id=\"cs-conn-l-users\"></div>\n          <div class=\"em-field\"><label>Businesses</label><input class=\"pk-input\" id=\"cs-conn-l-businesses\"></div>\n          <div class=\"em-field\"><label>Suppliers</label><input class=\"pk-input\" id=\"cs-conn-l-suppliers\"></div>\n          <div class=\"em-field\"><label>Sponsors</label><input class=\"pk-input\" id=\"cs-conn-l-sponsors\"></div>\n          <div class=\"em-field\"><label>Claimed</label><input class=\"pk-input\" id=\"cs-conn-l-claimed\"></div>\n          <div class=\"em-field\"><label>Newsletter</label><input class=\"pk-input\" id=\"cs-conn-l-newsletter\"></div>\n          <div class=\"em-field\"><label>Claimed tag (blank = slug-derived)</label><input class=\"pk-input\" id=\"cs-conn-tag\" placeholder=\"e.g. pb-biz-zh-interested\"></div>\n        </div>\n        <div class=\"pk-controls\" style=\"margin-top:12px\">\n          <button class=\"btn btn-ghost btn-sm\" onclick=\"window.__csConnLoad()\">\ud83d\udd04 Reload</button>\n          <button class=\"btn btn-accent btn-sm\" onclick=\"window.__csConnSave()\">\ud83d\udd17 Connect &amp; probe</button>\n          <button class=\"btn btn-ghost btn-sm\" onclick=\"window.__csConnTest()\">\ud83e\uddea Test stored link</button>\n          <button class=\"btn btn-ghost btn-sm\" onclick=\"window.__csConnDisconnect()\">\ud83d\uddd1 Disconnect</button>\n          <span class=\"feature-status\" id=\"cs-conn-msg\"></span>\n        </div>\n      </div>", 'main');

MDAdmin.queue(function () {
window.__csSyncInit = function () {
      var sel = document.getElementById('cs-sync-dir');
      if (!sel || sel.options.length) return;
      sel.innerHTML = (directories || []).map(function (d) {
        return '<option value="' + d.id + '">' + pkEsc((d.name || d.slug) + ' (' + (d.slug || '') + ')') + '</option>';
      }).join('');
    };
});

function csSyncStatus(msg, ok) {
      var el = document.getElementById('cs-sync-msg');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok === false ? '#f87171' : '#22c55e';
    }

MDAdmin.queue(function () {
window.__csSyncLoad = function () {
      var kind = document.getElementById('cs-sync-kind').value;
      var did = (document.getElementById('cs-sync-dir') || {}).value;
      var filter = (document.getElementById('cs-sync-filter') || {}).value || '';
      if (!did) { csSyncStatus('Pick a directory first.', false); return; }
      csSyncStatus('loading…');
      var q = '/integrations/coreswift/sync/state?kind=' + encodeURIComponent(kind) + '&directory_id=' + encodeURIComponent(did);
      if (filter) q += '&status=' + encodeURIComponent(filter);
      apiGet(q).then(function (res) {
        var rows = res.rows || [];
        var tb = document.getElementById('cs-sync-rows');
        if (!tb) return;
        if (!rows.length) {
          tb.innerHTML = '<tr><td colspan="6" style="color:var(--text-muted,#8aa0b8)">No records match.</td></tr>';
        } else {
          tb.innerHTML = rows.map(function (r) {
            var cid = r.coreswift_contact_id || '';
            var when = r.last_pushed_at ? String(r.last_pushed_at).replace('T', ' ').slice(0, 19) : '';
            return '<tr><td>' + pkEsc(r.label || r.id) + '</td>' +
              '<td>' + pkEsc(r.status || 'pending') + '</td>' +
              '<td style="font-size:.72rem">' + pkEsc(cid) + '</td>' +
              '<td style="font-size:.75rem">' + pkEsc(when) + '</td>' +
              '<td style="font-size:.72rem;color:#f87171">' + pkEsc(r.last_error || '') + '</td>' +
              '<td><button class="btn btn-ghost btn-sm" type="button" onclick="window.__csSyncPush(\'' + r.id + '\')">Push</button></td></tr>';
          }).join('');
        }
        var c = res.counts || {};
        csSyncStatus('loaded ' + rows.length + ' · synced ' + (c.synced || 0) + ', error ' + (c.error || 0) +
          ', not connected ' + (c.not_configured || 0) + ', never pushed ' + (c.pending || 0), true);
      }).catch(function (e) { csSyncStatus('load error: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__csSyncPush = function (id) {
      var kind = document.getElementById('cs-sync-kind').value;
      var force = !!(document.getElementById('cs-sync-force') || {}).checked;
      csSyncStatus('pushing…');
      apiPost('/integrations/coreswift/sync/push', { kind: kind, id: id, force: force }).then(function (r) {
        csSyncStatus((r.status || '') + (r.error ? ': ' + r.error : ''), r.success);
        window.__csSyncLoad();
      }).catch(function (e) { csSyncStatus('push error: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__csSyncPushAll = function (force) {
      var kind = document.getElementById('cs-sync-kind').value;
      var did = (document.getElementById('cs-sync-dir') || {}).value;
      if (!did) { csSyncStatus('Pick a directory first.', false); return; }
      csSyncStatus('pushing batch…');
      apiPost('/integrations/coreswift/sync/push-all', { kind: kind, directory_id: did, force: !!force, limit: 50 }).then(function (r) {
        csSyncStatus('pushed ' + r.pushed + ', failed ' + r.failed + ', not connected ' + r.not_configured + ' of ' + r.attempted, r.failed === 0);
        window.__csSyncLoad();
      }).catch(function (e) { csSyncStatus('push-all error: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__daLoad = daLoad;
});

var AK_EVENTS = ['*','businesses.created','businesses.updated','businesses.deleted','reviews.created','reviews.approved','reviews.rejected','directories.created','directories.updated','directories.deleted','directory_categories.created','directory_categories.updated','directory_categories.deleted','service_booking_created','contact.created'];

function akEsc(s) { return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]; }); }

function akFmt(dt) { if (!dt) return '—'; try { return new Date(dt).toLocaleString(); } catch (e) { return '—'; } }

function akStatus(id, msg, ok) { var el = document.getElementById(id); if (!el) return; el.textContent = msg || ''; el.style.color = ok ? '#22c55e' : '#ef4444'; }

function loadApiAccess() {
      // §6.4: the MCP panel's key card reads the operator-only directory-key surface, so it shows
      // only to super_admin. Everyone else sees the endpoints but no key card (their own account
      // key lives on the API Access card below).
      var mcpCard = document.getElementById('mcp-key-card');
      if (mcpCard) mcpCard.style.display = akIsOperator() ? '' : 'none';
      // David 2026-11-11: customers (visitor accounts) hold no API key, so the whole card and its
      // nav entry are hidden for them — only business, supplier and staff accounts see a key screen.
      if (user && user.role === 'visitor') {
        var card = document.getElementById('developer-api-section'); if (card) card.style.display = 'none';
        var nav = document.getElementById('nav-developer-api'); if (nav) nav.style.display = 'none';
        return;
      }
      loadApiKeys(); if (akIsOperator()) loadWebhooks();
    }

function akIsOperator() { return !!(user && user.role === 'super_admin'); }

function loadApiKeys() {
      var box = document.getElementById('ak-list'); if (!box) return;
      var isOp = akIsOperator();
      var sub = document.getElementById('ak-subtitle');
      var mk = document.getElementById('ak-create-controls');
      var wh = document.getElementById('wh-block');
      if (sub) sub.textContent = isOp
        ? 'Issue API keys for outside integrations and register webhooks that fire on directory events. This console lists every account\u2019s keys.'
        : 'Your API key lets an outside app (your website, a CRM, a reporting tool) work with your listings using your own permissions. Keep it secret — anyone holding it can act as you. You can show it or replace it here at any time.';
      if (mk) mk.style.display = isOp ? '' : 'none';
      if (wh) wh.style.display = isOp ? '' : 'none';
      var dkb = document.getElementById('dk-block');
      if (dkb) dkb.style.display = isOp ? '' : 'none';
      if (isOp) loadDirectoryKeys();

      // Operator: every account's key rows. Everyone else: strictly their OWN key, which is
      // minted with the account at signup and is otherwise unreachable — /api-keys is
      // operator-guarded, so this card used to answer "Could not load keys: 403" for every
      // customer even though the card was visible to them.
      var req = isOp
        ? apiGet('/api-keys').then(function (rows) { return rows || []; })
        : apiGet('/me/api-keys').then(function (d) { return (d && d.keys) || []; });
      req.then(function (rows) {
        rows = rows || [];
        if (!rows.length) { box.innerHTML = '<p style="font-size:.85rem;color:var(--text-secondary)">' + (isOp ? 'No API keys yet. Every account is created with one; create another above if you need a separate key.' : 'This account has no API key right now. Contact your directory operator to have one issued.') + '</p>'; return; }
        var h = isOp
          ? '<table style="width:100%;border-collapse:collapse;font-size:.82rem"><thead><tr style="text-align:left;color:var(--text-secondary)"><th style="padding:6px 4px">Name</th><th>Key</th><th>Status</th><th>Scopes</th><th>Last used</th><th></th></tr></thead><tbody>'
          : '<table style="width:100%;border-collapse:collapse;font-size:.82rem"><thead><tr style="text-align:left;color:var(--text-secondary)"><th style="padding:6px 4px">Name</th><th>Key</th><th>Status</th><th>Last used</th><th></th></tr></thead><tbody>';
        rows.forEach(function (k) {
          var pfx = k.key_prefix || k.prefix || '';
          h += '<tr style="border-top:1px solid var(--border)">'
            + '<td style="padding:6px 4px">' + akEsc(k.name) + '</td>'
            + '<td><code>' + akEsc(pfx) + '…</code></td>'
            + '<td>' + (k.is_active === false ? '<span style="color:#ef4444">revoked</span>' : '<span style="color:#22c55e">active</span>') + '</td>'
            + (isOp ? '<td>' + akEsc((k.scopes || []).join(', ') || '—') + '</td>' : '')
            + '<td>' + akFmt(k.last_used_at) + '</td>'
            + '<td style="text-align:right;white-space:nowrap">'
              + (k.is_active === false ? '' : '<button class="btn btn-ghost btn-sm" data-akid="' + akEsc(k.id) + '" onclick="window.__akView(this)">View</button> ')
              + (k.is_active === false ? '' : '<button class="btn btn-ghost btn-sm" data-akid="' + akEsc(k.id) + '" onclick="window.__akRegen(this)">Regenerate</button> ')
              + (isOp ? '<button class="btn btn-ghost btn-sm" data-akid="' + akEsc(k.id) + '" onclick="window.__akToggle(this)">' + (k.is_active === false ? 'Enable' : 'Revoke') + '</button> ' : '')
              + (isOp ? '<button class="btn btn-ghost btn-sm" data-akid="' + akEsc(k.id) + '" onclick="window.__akDelete(this)">Delete</button>' : '')
            + '</td></tr>';
        });
        box.innerHTML = h + '</tbody></table>';
      }).catch(function (e) { box.innerHTML = '<p style="font-size:.85rem;color:#ef4444">Could not load keys: ' + akEsc(e.message) + '</p>'; });
    }

MDAdmin.queue(function () {
window.__akCreate = function () {
      var name = (document.getElementById('ak-name').value || '').trim();
      var scopes = (document.getElementById('ak-scopes').value || '').split(',').map(function (s) { return s.trim(); }).filter(Boolean);
      if (!name) { akStatus('ak-status', 'Give the key a name (e.g. "Website integration").', false); return; }
      var body = { name: name }; if (scopes.length) body.scopes = scopes;
      apiPost('/api-keys', body).then(function (k) {
        document.getElementById('ak-name').value = ''; document.getElementById('ak-scopes').value = '';
        var out = document.getElementById('ak-new'); out.style.display = 'block';
        out.innerHTML = '<b>Copy this key now — it is shown only once.</b><div style="margin-top:6px"><code style="word-break:break-all">' + akEsc(k.raw_key || '(no key returned)') + '</code></div>';
        akStatus('ak-status', 'Key created.', true); loadApiKeys();
      }).catch(function (e) { akStatus('ak-status', 'Create failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__akView = function (el) {
      var id = el.getAttribute('data-akid');
      var pw = window.prompt('Enter YOUR account password to show this key. Every view is recorded.');
      if (!pw) return;
      apiPost('/me/api-keys/' + id + '/reveal', { password: pw }).then(function (d) {
        var out = document.getElementById('ak-new'); out.style.display = 'block';
        out.innerHTML = '<b>API key ' + akEsc(d.prefix) + '…</b>'
          + '<div style="margin-top:6px;display:flex;gap:8px;align-items:center">'
          + '<input readonly id="ak-view-val" value="' + akEsc(d.key) + '" style="flex:1;font-family:monospace;font-size:.78rem" onclick="this.select()">'
          + '<button class="btn btn-accent btn-sm" onclick="window.__akCopy()">Copy</button></div>';
        akStatus('ak-status', 'Key shown — the same key as before.', true);
      }).catch(function (e) { akStatus('ak-status', 'Could not show key: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__akCopy = function () {
      var inp = document.getElementById('ak-view-val'); if (!inp) return;
      inp.select();
      try { document.execCommand('copy'); } catch (e) { /* the value stays selected */ }
      if (navigator.clipboard && navigator.clipboard.writeText) { navigator.clipboard.writeText(inp.value); }
      akStatus('ak-status', 'Key copied.', true);
    };
});

MDAdmin.queue(function () {
window.__akRegen = function (el) {
      var id = el.getAttribute('data-akid');
      if (!window.confirm('Regenerate this key? The current key stops working immediately, so anything already using it stops until you paste the new one in.')) return;
      apiPost('/me/api-keys/' + id + '/regenerate', {}).then(function (d) {
        var out = document.getElementById('ak-new'); out.style.display = 'block';
        out.innerHTML = '<b>New key ' + akEsc(d.prefix) + '… — the old one no longer works.</b>'
          + '<div style="margin-top:6px;display:flex;gap:8px;align-items:center">'
          + '<input readonly id="ak-view-val" value="' + akEsc(d.key || '') + '" style="flex:1;font-family:monospace;font-size:.78rem" onclick="this.select()">'
          + '<button class="btn btn-accent btn-sm" onclick="window.__akCopy()">Copy</button></div>';
        akStatus('ak-status', 'Key regenerated.', true); loadApiKeys();
      }).catch(function (e) { akStatus('ak-status', 'Regenerate failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__akToggle = function (el) {
      var id = el.getAttribute('data-akid'); var enable = el.textContent === 'Enable';
      apiPut('/api-keys/' + id, { is_active: enable }).then(function () { akStatus('ak-status', enable ? 'Key enabled.' : 'Key revoked.', true); loadApiKeys(); })
        .catch(function (e) { akStatus('ak-status', 'Update failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__akDelete = function (el) {
      var id = el.getAttribute('data-akid');
      if (!window.confirm('Delete this API key permanently? Anything using it stops working.')) return;
      apiFetch('DELETE', '/api-keys/' + id).then(function () { akStatus('ak-status', 'Key deleted.', true); loadApiKeys(); })
        .catch(function (e) { akStatus('ak-status', 'Delete failed: ' + e.message, false); });
    };
});

var csConnTargets = null;

function csConnMsg(msg, ok) { var el = document.getElementById('cs-conn-msg'); if (!el) return; el.textContent = msg || ''; el.style.color = ok ? '#22c55e' : '#ef4444'; }

var CS_CONN_LISTS = ['users', 'businesses', 'suppliers', 'sponsors', 'claimed', 'newsletter'];

function loadCoreSwiftConnection() {
      var tgt = document.getElementById('cs-conn-target'); if (!tgt) return;
      apiGet('/integrations/coreswift/connection/targets').then(function (r) {
        csConnTargets = r || {};
        window.__csConnScopeChanged();
      }).catch(function (e) { tgt.innerHTML = '<option value="">Could not load</option>'; csConnMsg('Could not load targets: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__csConnScopeChanged = function () {
      var scope = (document.getElementById('cs-conn-scope') || {}).value || 'network';
      var tgt = document.getElementById('cs-conn-target'); if (!tgt || !csConnTargets) return;
      var rows = scope === 'network' ? (csConnTargets.networks || []) : (csConnTargets.directories || []);
      tgt.innerHTML = rows.map(function (o) {
        var badge = o.key_configured ? ' ✓ key' : (o.tenant_id ? ' ✓ tenant' : '');
        return '<option value="' + akEsc(o.id) + '">' + akEsc(o.name || o.slug) + badge + '</option>';
      }).join('') || '<option value="">None</option>';
      window.__csConnLoad();
    };
});

MDAdmin.queue(function () {
window.__csConnLoad = function () {
      var scope = (document.getElementById('cs-conn-scope') || {}).value || 'network';
      var id = (document.getElementById('cs-conn-target') || {}).value;
      var box = document.getElementById('cs-conn-status'); if (!box) return;
      if (!id) { box.innerHTML = '<span style="color:var(--text-secondary)">Nothing to show.</span>'; return; }
      box.innerHTML = '<span style="color:var(--text-secondary)">Loading…</span>';
      apiGet('/integrations/coreswift/connection?scope=' + encodeURIComponent(scope) + '&id=' + encodeURIComponent(id)).then(function (r) {
        var c = (r && r.connection) || {};
        var lists = c.lists || {};
        CS_CONN_LISTS.forEach(function (k) { var el = document.getElementById('cs-conn-l-' + k); if (el) el.value = lists[k] || ''; });
        var tagEl = document.getElementById('cs-conn-tag'); if (tagEl) tagEl.value = c.claimed_tag || '';
        var tEl = document.getElementById('cs-conn-tenant'); if (tEl) tEl.value = (c.effective_tenant_id || c.tenant_id || '');
        var bEl = document.getElementById('cs-conn-base'); if (bEl) bEl.value = c.base_url || '';
        var kEl = document.getElementById('cs-conn-key'); if (kEl) kEl.value = '';
        var inherit = c.inherits_from ? '<div style="font-size:.78rem;color:var(--text-secondary);margin-top:4px">This directory inherits its network\'s connection unless linked here itself.</div>' : '';
        var line = c.linked_here
          ? '<span style="color:#22c55e">● Linked here</span> — tenant <code>' + akEsc(c.tenant_id || '—') + '</code>, key ' + (c.key_configured ? '<b>configured</b> (' + akEsc(c.key_prefix || '') + '…) ' : '<span style="color:#ef4444">not set</span> ')
          : '<span style="color:#f59e0b">● Not linked here</span>' + (c.effective_tenant_id ? ' — effective tenant <code>' + akEsc(c.effective_tenant_id) + '</code>' : ' — no connection; captures stay local');
        box.innerHTML = line + inherit;
      }).catch(function (e) { box.innerHTML = '<span style="color:#ef4444">Could not load: ' + akEsc(e.message) + '</span>'; });
    };
});

MDAdmin.queue(function () {
window.__csConnSave = function () {
      var scope = (document.getElementById('cs-conn-scope') || {}).value || 'network';
      var id = (document.getElementById('cs-conn-target') || {}).value;
      var tenant = (document.getElementById('cs-conn-tenant').value || '').trim();
      if (!id) { csConnMsg('Pick a network or directory first.', false); return; }
      if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(tenant)) { csConnMsg('Enter the CoreSwift tenant id (a uuid).', false); return; }
      var lists = {};
      CS_CONN_LISTS.forEach(function (k) { var el = document.getElementById('cs-conn-l-' + k); var v = el ? (el.value || '').trim() : ''; if (v) lists[k] = v; });
      var body = {
        scope: scope, id: id, tenant_id: tenant,
        base_url: (document.getElementById('cs-conn-base').value || '').trim(),
        personal_key: (document.getElementById('cs-conn-key').value || '').trim(),
        claimed_tag: (document.getElementById('cs-conn-tag').value || '').trim(),
        lists: lists
      };
      csConnMsg('Probing CoreSwift before saving…', true);
      apiPost('/integrations/coreswift/connection', body).then(function (r) {
        var verified = !!(r && r.probe && r.probe.tenant_verified);
        csConnMsg(verified
          ? 'Connected — CoreSwift accepted the tenant.'
          : 'Saved — the CoreSwift hub is reachable, but the tenant id could NOT be verified. Add a personal csk_ key to verify it.', verified);
        window.__csConnLoad();
      }).catch(function (e) { csConnMsg('Refused: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__csConnTest = function () {
      var scope = (document.getElementById('cs-conn-scope') || {}).value || 'network';
      var id = (document.getElementById('cs-conn-target') || {}).value;
      if (!id) { csConnMsg('Pick a network or directory first.', false); return; }
      csConnMsg('Testing the stored link…', true);
      apiPost('/integrations/coreswift/connection/test?scope=' + encodeURIComponent(scope) + '&id=' + encodeURIComponent(id), {}).then(function (r) {
        var ok = !!(r && r.probe && r.probe.ok);
        csConnMsg(ok ? 'Test OK — CoreSwift accepted the stored link.' : 'Test FAILED: ' + ((r && r.probe && r.probe.detail) || 'no detail returned'), ok);
      }).catch(function (e) { csConnMsg('Test failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__csConnDisconnect = function () {
      var scope = (document.getElementById('cs-conn-scope') || {}).value || 'network';
      var id = (document.getElementById('cs-conn-target') || {}).value;
      if (!id) { csConnMsg('Pick a network or directory first.', false); return; }
      if (!window.confirm('Disconnect CoreSwift from this ' + scope + '? Captures continue locally; nothing is deleted.')) return;
      apiFetch('DELETE', '/integrations/coreswift/connection?scope=' + encodeURIComponent(scope) + '&id=' + encodeURIComponent(id)).then(function () {
        csConnMsg('Disconnected. Captures continue locally.', true); window.__csConnLoad();
      }).catch(function (e) { csConnMsg('Disconnect failed: ' + e.message, false); });
    };
});
