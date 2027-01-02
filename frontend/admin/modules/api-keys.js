/* Module: api-keys — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("api-keys", "      <div class=\"feature-card\" id=\"provider-keys-section\">\n        <h3>\ud83d\udd0c Integration Center\n          <a class=\"pk-guide\" style=\"float:right;font-size:.78rem\" href=\"/guides/api-keys-setup.html\" target=\"_blank\" rel=\"noopener\">\ud83d\udcd8 Full setup guide \u2014 every provider \u2192</a>\n        </h3>\n        <p class=\"feature-subtitle\"><b>One screen for every external service this directory uses</b> \u2014 enrichment, scraping, maps, listings, messaging, AI and your <b>CoreSwift CRM</b> connection. Paste your own keys here \u2014 encrypted at rest and shown <b>masked</b> (first 4 and last 4 characters only; the full value never leaves the server). <b>Every key can be named</b>, so you can store several accounts for one provider side by side. Every key is also <b>scoped</b>: platform-wide, to one <b>network</b>, or to one <b>directory</b> \u2014 a directory with no key of its own <b>inherits its network's</b>, so one Google Places key set on the ZaarHub network serves all ten cities. New directories appear here automatically. <b>Payment gateways</b> (Stripe, PayPal, NMI, EPD) live in the <a href=\"#payment-gateways-section\">\ud83d\udcb3 Payment Gateways</a> card just below.</p>\n        <div id=\"pk-loading\" class=\"loading-state\"><span class=\"spinner\"></span> Loading providers...</div>\n        <!-- Which Google key goes where (2026-09-23). The single most common setup error is\n             pasting a Maps JavaScript (browser) key into the server-side Places row, so the rule\n             is stated where the key is actually pasted, not only in the guide. -->\n        <div class=\"pk-desc\" style=\"margin:0 0 12px;padding:10px 12px;border:1px solid #b45309;border-left:4px solid #f59e0b;border-radius:8px;background:rgba(245,158,11,.10);line-height:1.6\">\n          <b>\u26a0 Google is <u>two</u> keys, not one.</b>\n          The <b>Google Places</b> key on this card is used by the <b>server</b> for business search, discovery and data enrichment &mdash; restrict it in Google Cloud by <b>server IP address</b>, <b>never</b> by website referrer.\n          A <b>Maps JavaScript API</b> key is only needed when a map is drawn in a visitor's browser; it is visible in the page source, so it must be restricted by <b>website / HTTP referrer</b> to your own domains, it <b>cannot</b> do the search job, and it belongs in the directory's <b>Google Maps API Key</b> (SEO settings) &mdash; <b>not here</b>.\n          Do <b>not</b> create one &ldquo;master&rdquo; key with both APIs enabled: it can be tightened to neither, so one leak exposes everything.\n          Never paste a key into a chat or a ticket &mdash; enter it here. Keys are encrypted and only a <b>masked preview (first 4 + last 4)</b> is shown; a blank field never means &ldquo;no key&rdquo; &mdash; each row says when a key is stored and when it last changed.\n          <a href=\"/guides/admin-guide.html#google-api-keys\" target=\"_blank\" rel=\"noopener\">Which key for which job? \u2192</a>\n        </div>\n        <div id=\"pk-list\"></div>\n        <div class=\"feature-status\" id=\"pk-status\"></div>\n\n        <!-- B39 \u2014 which key is IN FORCE for one directory, and where it comes from. Two defects\n             this closes: an admin could not see the scope of a stored key at all, and nothing\n             showed whether a city was using its own key or inheriting the network's. -->\n        <div style=\"margin-top:16px;border-top:1px solid var(--border,#1e2a3a);padding-top:12px\">\n          <h4 style=\"margin:0 0 6px;font-size:.95rem\">\ud83d\udd0e Which key is in force for a directory</h4>\n          <p class=\"pk-desc\" style=\"margin-bottom:8px\">Pick a directory to see, for every provider, whether a key is in force and whether it is the directory's <b>own</b>, <b>inherited from its network</b>, or the <b>platform</b> key. Values stay masked.</p>\n          <div class=\"pk-controls\" style=\"margin-bottom:10px\">\n            <select class=\"pk-input\" id=\"pk-effective-directory\" onchange=\"window.__pkEffective()\"></select>\n            <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__pkEffective()\">\u21bb Refresh</button>\n          </div>\n          <div id=\"pk-effective\"></div>\n          <div class=\"feature-status\" id=\"pk-effective-status\"></div>\n        </div>\n      </div>\n\n      <!-- \ud83e\udd16 MCP / Bot Access \u2014 the two endpoints a bot needs, plus a pointer to the key it\n           is authorised with. Access is scoped by the key's owner (directory owner -> their\n           directory; operator -> every directory), which the app enforces server-side. -->\n      <div class=\"feature-card\" id=\"mcp-section\">\n        <h3>\ud83e\udd16 MCP / Bot Access</h3>\n        <p class=\"feature-subtitle\">Connect a bot to run the directory. A bot's key only reaches the\n          directory(ies) its owner controls \u2014 it can never touch another owner's directory.</p>\n        <!-- \u00a76.4 (plan docs/fleet-per-account-keys-and-mcp-2026-11-25.md): the MCP panel's key card\n             sits at the TOP with View + Copy ONLY. Rotate/revoke live on the API Access card (the\n             original location); this card never offers a rotate/regenerate control. Operator-only,\n             matching the directory-key surface it reads. -->\n        <div id=\"mcp-key-card\" style=\"display:none;background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:12px;margin:14px 0\">\n          <div style=\"font-weight:600;margin-bottom:4px\">\ud83d\udd11 Your directory key</div>\n          <p style=\"font-size:.8rem;color:var(--text-secondary);margin:0 0 8px\">The server accepts a directory&rsquo;s own API key as the Bearer token. It is listed by prefix only \u2014 press <b>View</b> to see it (one click, every view recorded) or <b>Copy</b> to put it on the clipboard without showing it. To replace a key, use <a href=\"#developer-api-section\" style=\"color:var(--accent)\">API Access &amp; Webhooks</a> \u2014 rotation happens there, never here.</p>\n          <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:8px\">\n            <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;min-width:220px\">City / directory\n              <select class=\"pk-input\" id=\"mcp-dir\" onchange=\"window.__mcpKeyLoad()\"></select></label>\n          </div>\n          <div id=\"mcp-key-list\"></div>\n          <div class=\"feature-status\" id=\"mcp-key-status\"></div>\n        </div>\n        <div style=\"display:grid;grid-template-columns:repeat(auto-fit,minmax(270px,1fr));gap:12px;margin:14px 0\">\n          <div style=\"background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:12px\">\n            <div style=\"font-weight:600;margin-bottom:4px\">Read \u2014 MCP endpoint</div>\n            <code style=\"word-break:break-all;font-size:.8rem\">https://hooks.mcontrol.fyi/mcp</code>\n            <div style=\"margin-top:8px\"><button class=\"btn btn-ghost btn-sm\" onclick=\"window.__copy('https://hooks.mcontrol.fyi/mcp', this)\">Copy</button></div>\n          </div>\n          <div style=\"background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:12px\">\n            <div style=\"font-weight:600;margin-bottom:4px\">Write \u2014 API endpoint</div>\n            <code style=\"word-break:break-all;font-size:.8rem\">https://zaarhub.com/api/v1</code>\n            <div style=\"margin-top:8px\"><button class=\"btn btn-ghost btn-sm\" onclick=\"window.__copy('https://zaarhub.com/api/v1', this)\">Copy</button></div>\n          </div>\n        </div>\n        <p style=\"font-size:.85rem;color:var(--text-secondary)\">Give the bot both endpoints plus an API key \u2014\n          the key is what scopes it. Issue one in <a href=\"#developer-api-section\" style=\"color:var(--accent)\">API Access &amp; Webhooks</a>.\n          A directory owner's key reaches only their own directory; the operator's key reaches every directory.</p>\n      </div>", 'main');

function apiPost(path, body) { return apiFetch('POST', path, body); }

function apiPut(path, body) { return apiFetch('PUT', path, body); }

var pkProviders = [];

var pkKeys = [];

var pkGrouped = {};

var pkNetworks = [];

var dmMappings = [];

var GUIDE_URL = '/guides/api-keys-setup.html';

function pkStatus(msg, ok) {
      var el = document.getElementById('pk-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : 'var(--text-muted, #8aa0b8)';
    }

function pkEsc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
      });
    }

function pkKeysFor(provider) {
      // Primary source is the flat `data[]` (each row carries provider/base_url).
      // `grouped` is only a fallback and its entries are slim — hydrate them so
      // per-key actions always know which provider they belong to.
      var flat = pkKeys.filter(function (k) { return k.provider === provider; });
      if (flat.length) return flat;
      var g = pkGrouped[provider];
      if (!g || !g.length) return [];
      return g.map(function (k) {
        return Object.assign({}, k, { provider: k.provider || provider });
      });
    }

function loadProviderKeys() {
      var loading = document.getElementById('pk-loading');
      var wrap = document.getElementById('pk-list');
      if (!wrap) return;
      // /networks is only used to name the scope of a key; a non-operator gets nothing from it,
      // so its failure must never take the key list down with it.
      Promise.all([apiGet('/available-providers'), apiGet('/provider-keys'),
                   apiGet('/networks').catch(function () { return []; })])
        .then(function (res) {
          pkProviders = (res[0] && res[0].data) || [];
          pkKeys = (res[1] && res[1].data) || [];
          pkGrouped = (res[1] && res[1].grouped) || {};
          pkNetworks = Array.isArray(res[2]) ? res[2] : ((res[2] && res[2].data) || []);
          renderProviderKeys();
          if (loading) loading.classList.add('hidden');
          var named = pkKeys.filter(function (k) { return k.label && k.label !== 'default'; }).length;
          pkStatus(pkKeys.length + ' key(s) saved across ' + pkProviders.length + ' providers' +
                   (named ? ' — ' + named + ' named' : ''), true);
        })
        .catch(function (err) {
          if (loading) loading.classList.add('hidden');
          pkStatus('Could not load providers: ' + err.message, false);
        });
    }

function renderProviderKeys() {
      var wrap = document.getElementById('pk-list');
      if (!wrap) return;
      // Only integrations this app actually consumes carry a category (migration 223);
      // everything else stays off the grid — no provider wall, no coming-soon cards.
      var used = pkProviders.filter(function (p) { return p.category; });
      if (!used.length) {
        wrap.innerHTML = '<div class="empty-state"><p>No providers available.</p></div>';
        return;
      }
      var cats = [];
      used.forEach(function (p) { if (cats.indexOf(p.category) === -1) cats.push(p.category); });
      var connected = used.filter(function (p) { return pkKeysFor(p.key).length > 0; }).length;
      var catbar = '<div class="pk-catbar">' +
        '<button class="pk-cat active" data-pk-cat="all" onclick="window.__pkFilter(this)">All (' + used.length + ')</button>' +
        cats.map(function (c) {
          var n = used.filter(function (p) { return p.category === c; }).length;
          return '<button class="pk-cat" data-pk-cat="' + pkEsc(c) + '" onclick="window.__pkFilter(this)">' + pkEsc(c) + ' (' + n + ')</button>';
        }).join('') +
        '</div>';
      wrap.innerHTML = catbar +
        '<div class="pk-count"><b>' + connected + '</b> of ' + used.length + ' connected</div>' +
        '<div class="pk-grid">' + used.map(renderProviderCard).join('') + '</div>';
    }

function renderProviderCard(p) {
      var key = pkEsc(p.key);
      var rawKey = p.key;
      var mine = pkKeysFor(p.key);
      var connected = mine.length > 0;
      var badge = connected
        ? '<span class="pk-badge pk-ok">' + mine.length + ' key' + (mine.length > 1 ? 's' : '') + '</span>'
        : '<span class="pk-badge pk-missing">Not connected</span>';
      var lines = mine.map(renderKeyLine).join('');
      // The extra input's label comes from the provider row (available_providers.field_label), not
      // from this file: for DataForSEO the value stored in base_url is the HTTP Basic-auth LOGIN
      // (account email), not a URL, so "Base URL" would be a wrong instruction.
      var baseField = p.requires_base_url
        ? '<span class="pk-extra" style="flex:1 1 200px;min-width:200px">' +
            '<input class="pk-input" id="pk-base-' + key + '" placeholder="' + pkEsc(p.field_label || 'Base URL (required for this provider)') + '" title="' + pkEsc(p.field_help || '') + '" style="width:100%">' +
            (p.field_help ? '<span class="pk-hint" style="display:block;font-size:.72rem;opacity:.7;margin-top:2px">' + pkEsc(p.field_help) + '</span>' : '') +
          '</span>'
        : '';
      var signup = p.signup_url
        ? '<a class="pk-signup" href="' + pkEsc(p.signup_url) + '" target="_blank" rel="noopener">Sign up at ' + pkEsc(String(p.signup_url).replace(/^https?:\/\//, '')) + ' ↗</a>'
        : '';
      return '<div class="pk-card" data-pk-cat="' + pkEsc(p.category || '') + '" data-pk-row="' + key + '">' +
          '<div class="pk-card-head">' +
            '<div class="pk-card-title">' + (p.icon ? pkEsc(p.icon) + ' ' : '') + pkEsc(p.name) + ' ' + badge + '</div>' +
            '<div class="pk-card-cat">' + pkEsc(p.category || '') + '</div>' +
          '</div>' +
          '<div class="pk-desc">' + pkEsc(p.description || p.key) +
            ' <span style="opacity:.7">&middot; id <code>' + key + '</code></span>' +
            '<a class="pk-guide" style="margin-left:6px" href="' + GUIDE_URL + '#provider-' + key + '" target="_blank" rel="noopener">How do I get this key? →</a></div>' +
          (p.browser_only ? '<div class="pk-desc" style="color:var(--warning,#fbbf24)">Browser-only key — restrict it by HTTP referrer.</div>' : '') +
          (signup ? '<div style="margin:6px 0">' + signup + '</div>' : '') +
          (mine.length ? '<div class="pk-keylines">' + lines + '</div>' : '') +
          '<div class="pk-card-actions">' +
            '<button class="btn btn-accent btn-sm" type="button" data-pk-toggle="' + rawKey + '">' + (connected ? '＋ Add another' : 'Connect') + '</button>' +
            (connected ? '<button class="btn btn-ghost btn-sm" type="button" data-pk-action="test" data-pk-provider="' + key + '">Test</button>' : '') +
          '</div>' +
          '<div class="pk-form hidden" id="pk-form-' + key + '">' +
            '<div class="pk-desc" style="margin:0 0 8px">Provider <b>' + pkEsc(p.name) + '</b> · ' + pkEsc(p.category || '') + ' · ' + pkEsc((p.description || '').slice(0, 90)) + '</div>' +
            '<div class="pk-controls pk-addrow">' +
              '<input class="pk-input" id="pk-label-' + key + '" placeholder="Name this key (e.g. Primary, Test account)" style="flex:0 1 220px">' +
              '<input class="pk-input" id="pk-key-' + key + '" type="password" placeholder="Paste API key">' +
              baseField +
              '<select class="pk-input" id="pk-scope-' + key + '" title="Where this key applies" style="flex:0 1 250px">' + pkScopeOptions('platform') + '</select>' +
            '</div>' +
            '<div class="pk-form-actions">' +
              '<button class="btn btn-accent btn-sm" type="button" data-pk-action="save" data-pk-provider="' + key + '">Save</button>' +
              '<button class="btn btn-ghost btn-sm" type="button" data-pk-toggle="' + rawKey + '">Cancel</button>' +
            '</div>' +
          '</div>' +
        '</div>';
    }

function __pkToggle(key) {
      var form = document.getElementById('pk-form-' + key);
      if (!form) return;
      form.classList.toggle('hidden');
    }
window.__pkToggle = __pkToggle;

function __pkFilter(btn) {
      var cat = btn.getAttribute('data-pk-cat');
      document.querySelectorAll('.pk-cat').forEach(function (b) { b.classList.toggle('active', b === btn); });
      document.querySelectorAll('.pk-card').forEach(function (c) {
        var show = cat === 'all' || c.getAttribute('data-pk-cat') === cat;
        c.style.display = show ? '' : 'none';
      });
    }
window.__pkFilter = __pkFilter;

MDAdmin.queue(function () {
document.addEventListener('click', function (ev) {
      var b = ev.target.closest ? ev.target.closest('[data-pk-toggle]') : null;
      if (!b) return;
      ev.preventDefault();
      __pkToggle(b.getAttribute('data-pk-toggle'));
    });
});

function pkScopeOptions(selected) {
      var sel = selected || 'platform';
      function o(val, text) {
        return '<option value="' + val + '"' + (val === sel ? ' selected' : '') + '>' + pkEsc(text) + '</option>';
      }
      var html = o('platform', 'Scope: platform-wide');
      if (pkNetworks.length) {
        html += '<optgroup label="A network — every directory in it inherits">';
        pkNetworks.forEach(function (n) {
          html += o('net:' + n.id, (n.name || n.slug) + ' network' + (n.root_domain ? ' (' + n.root_domain + ')' : ''));
        });
        html += '</optgroup>';
      }
      if (directories.length) {
        html += '<optgroup label="One directory — overrides its network">';
        directories.forEach(function (d) {
          html += o('dir:' + d.id, (d.name || d.slug) + ' (' + (d.slug || '') + ')');
        });
        html += '</optgroup>';
      }
      return html;
    }

function pkKeyScopeValue(k) {
      if (k.directory_id) return 'dir:' + k.directory_id;
      if (k.network_id) return 'net:' + k.network_id;
      return 'platform';
    }

function pkScopeBody(value) {
      if (String(value).indexOf('net:') === 0) return { scope: 'network', network_id: String(value).slice(4) };
      if (String(value).indexOf('dir:') === 0) return { scope: 'directory', directory_id: String(value).slice(4) };
      return { scope: 'platform' };
    }

function renderKeyLine(k) {
      var label = k.label && k.label !== 'default' ? k.label : 'Unnamed';
      // Where the key applies, spelled out — an admin must be able to tell an OWN key from one
      // INHERITED from the network without reading the database (B39c).
      var kind = k.scope_kind || 'platform';
      var scopeBadge = kind === 'directory'
        ? '<span class="pk-badge pk-ok">Directory · ' + pkEsc(k.scope_name || '') + '</span>'
        : kind === 'network'
          ? '<span class="pk-badge pk-def">Network · ' + pkEsc(k.scope_name || '') + '</span>'
          : '<span class="pk-badge pk-missing">Platform-wide</span>';
      var changed = k.updated_at ? String(k.updated_at).replace('T', ' ').slice(0, 16) : '';
      var inactive = k.is_active === false;
      return '<div class="pk-keyline">' +
          '<span class="pk-keyname">' + pkEsc(label) + '</span>' +
          (k.is_default ? '<span class="pk-badge pk-def">Default</span>' : '') +
          scopeBadge +
          (inactive ? '<span class="pk-badge pk-missing">Inactive</span>' : '') +
          '<code title="masked preview — the full value is never sent to the browser">' + pkEsc(k.api_key) + '</code>' +
          (k.base_url ? '<code>' + pkEsc(k.base_url) + '</code>' : '') +
          (changed ? '<span class="pk-desc" style="font-size:.72rem">changed ' + pkEsc(changed) + '</span>' : '') +
          '<span class="spacer"></span>' +
          '<input class="pk-input" id="pk-rot-' + k.id + '" type="password" placeholder="paste a new value to replace" style="flex:0 1 230px">' +
          '<button class="btn btn-ghost btn-sm" type="button" data-pk-action="rotate" data-pk-provider="' + pkEsc(k.provider) + '" data-pk-id="' + k.id + '">💾 Save new value</button>' +
          '<select class="pk-input" data-pk-move="' + k.id + '" data-pk-provider="' + pkEsc(k.provider) + '" title="Move this key to another scope" style="flex:0 1 210px">' + pkScopeOptions(pkKeyScopeValue(k)) + '</select>' +
          '<button class="btn btn-ghost btn-sm" type="button" data-pk-action="test" data-pk-provider="' + pkEsc(k.provider) + '">Test</button>' +
          (k.is_default ? '' : '<button class="btn btn-ghost btn-sm" type="button" data-pk-action="default" data-pk-provider="' + pkEsc(k.provider) + '" data-pk-id="' + k.id + '">Set as default</button>') +
          '<button class="btn btn-ghost btn-sm" type="button" data-pk-action="toggleactive" data-pk-provider="' + pkEsc(k.provider) + '" data-pk-id="' + k.id + '" data-pk-active="' + (inactive ? '0' : '1') + '">' + (inactive ? 'Activate' : 'Deactivate') + '</button>' +
          '<button class="btn btn-ghost btn-sm" type="button" data-pk-action="delete" data-pk-provider="' + pkEsc(k.provider) + '" data-pk-id="' + k.id + '" data-pk-label="' + pkEsc(label) + '">Delete</button>' +
        '</div>';
    }

MDAdmin.queue(function () {
document.addEventListener('click', function (ev) {
      var btn = ev.target.closest ? ev.target.closest('[data-pk-action]') : null;
      if (!btn) return;
      ev.preventDefault();
      var provider = btn.getAttribute('data-pk-provider');
      var action = btn.getAttribute('data-pk-action');
      if (action === 'save') pkSave(provider);
      else if (action === 'test') pkTest(provider);
      else if (action === 'default') pkSetDefault(provider, btn.getAttribute('data-pk-id'));
      else if (action === 'rotate') pkRotate(provider, btn.getAttribute('data-pk-id'));
      else if (action === 'toggleactive') pkToggleActive(btn.getAttribute('data-pk-id'), btn.getAttribute('data-pk-active') === '1');
      else if (action === 'delete') pkDelete(provider, btn.getAttribute('data-pk-id'), btn.getAttribute('data-pk-label'));
    });
});

MDAdmin.queue(function () {
document.addEventListener('change', function (ev) {
      var sel = ev.target && ev.target.getAttribute ? ev.target : null;
      if (!sel || !sel.getAttribute('data-pk-move')) return;
      window.__pkMove(sel.getAttribute('data-pk-move'), sel.value);
    });
});

function pkSave(provider) {
      var keyEl = document.getElementById('pk-key-' + provider);
      var labelEl = document.getElementById('pk-label-' + provider);
      var baseEl = document.getElementById('pk-base-' + provider);
      var scopeEl = document.getElementById('pk-scope-' + provider);
      var apiKey = keyEl ? keyEl.value.trim() : '';
      if (!apiKey) { pkStatus('Paste a key for ' + provider + ' first', false); return; }
      var body = { provider: provider, api_key: apiKey };
      if (labelEl && labelEl.value.trim()) body.label = labelEl.value.trim();
      if (baseEl && baseEl.value.trim()) body.base_url = baseEl.value.trim();
      var scopeBody = pkScopeBody(scopeEl ? scopeEl.value : 'platform');
      body.scope = scopeBody.scope;
      if (scopeBody.network_id) body.network_id = scopeBody.network_id;
      if (scopeBody.directory_id) body.directory_id = scopeBody.directory_id;
      apiPost('/provider-keys', body)
        .then(function () {
          pkStatus(provider + ' key saved' + (body.label ? ' as "' + body.label + '"' : '') +
                   ' (' + body.scope + ' scope)', true);
          showToast(provider + ' key saved');
          loadProviderKeys();
        })
        .catch(function (e) { pkStatus('Save failed: ' + e.message, false); showToast('Save failed: ' + e.message); });
    }

function pkRotate(provider, id) {
      var el = document.getElementById('pk-rot-' + id);
      var value = el ? el.value.trim() : '';
      if (!value) { pkStatus('Paste the new value for ' + provider + ' first', false); return; }
      apiPut('/provider-keys/id/' + id, { api_key: value })
        .then(function () {
          pkStatus(provider + ' key replaced and re-encrypted', true);
          showToast(provider + ' key replaced');
          loadProviderKeys();
        })
        .catch(function (e) { pkStatus('Replace failed: ' + e.message, false); });
    }

function pkToggleActive(id, wasActive) {
      apiPost('/provider-keys/id/' + id + '/active', { is_active: !wasActive })
        .then(function () {
          pkStatus(wasActive ? 'Key deactivated — the value is kept' : 'Key activated', true);
          loadProviderKeys();
        })
        .catch(function (e) { pkStatus('Could not change state: ' + e.message, false); });
    }

function pkTest(provider) {
      // Test in the context of the directory picked in the scope-in-force card, so the answer is
      // the key that directory's runtime reads (own -> network -> platform).
      var testDirSel = document.getElementById('pk-effective-directory');
      var testQ = (testDirSel && testDirSel.value)
        ? ('?directory_id=' + encodeURIComponent(testDirSel.value))
        : '';
      pkStatus('Testing the ' + provider + ' key in force'
        + (testQ ? ' for the selected directory' : '') + '...', true);
      apiGet('/provider-keys/' + encodeURIComponent(provider) + '/test' + testQ)
        .then(function (r) {
          // valid === true  -> the vendor accepted the key
          // valid === false -> the vendor REJECTED it (show their reason)
          // valid === null  -> stored only, nothing was proved
          var mark = r.valid === true ? '\u2713 ' : (r.valid === false ? '\u2717 ' : '\u2022 ');
          pkStatus(mark + provider + ': ' + (r.message || 'no answer'), r.valid !== false);
        })
        .catch(function (e) { pkStatus(provider + ' test failed: ' + e.message, false); });
    }

function pkSetDefault(provider, id) {
      apiFetch('POST', '/provider-keys/id/' + id + '/default')
        .then(function () { pkStatus('Default ' + provider + ' key switched', true); showToast('Default key switched'); loadProviderKeys(); })
        .catch(function (e) { pkStatus('Could not set default: ' + e.message, false); });
    }

function pkDelete(provider, id, label) {
      if (!confirm('Delete the "' + label + '" ' + provider + ' key? Other keys for this provider stay.')) return;
      apiFetch('DELETE', '/provider-keys/id/' + id)
        .then(function () { pkStatus(label + ' ' + provider + ' key deleted', true); loadProviderKeys(); })
        .catch(function (e) { pkStatus('Delete failed: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__pkMove = function (id, value) {
      var body = pkScopeBody(value);
      apiPut('/provider-keys/id/' + id, body)
        .then(function () { pkStatus('Key scope updated (' + body.scope + ')', true); showToast('Key scope updated'); loadProviderKeys(); })
        .catch(function (e) { pkStatus('Could not change scope: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__pkEffective = function () {
      var sel = document.getElementById('pk-effective-directory');
      var box = document.getElementById('pk-effective');
      var st = document.getElementById('pk-effective-status');
      if (!sel) return;
      if (!sel.value) { if (st) st.textContent = 'Pick a directory first'; return; }
      if (box) box.innerHTML = '<div class="loading-state"><span class="spinner"></span> Resolving…</div>';
      apiGet('/provider-keys/effective?directory_id=' + encodeURIComponent(sel.value))
        .then(function (r) {
          var net = r.network
            ? ((r.network.name || r.network.slug) + (r.network.root_domain ? ' · ' + r.network.root_domain : ' (no root domain yet)'))
            : 'no network — standalone directory';
          var rows = (r.data || []).map(function (p) {
            var badge;
            if (!p.has_key) badge = '<span class="pk-badge pk-missing">not configured</span>';
            else if (p.source === 'directory') badge = '<span class="pk-badge pk-ok">own key</span>';
            else if (p.source === 'network') badge = '<span class="pk-badge pk-def">inherited from network</span>';
            else badge = '<span class="pk-badge pk-def">platform key</span>';
            return '<tr><td>' + pkEsc(p.name || p.provider) + '</td><td>' + badge + '</td><td><code>' +
              pkEsc(p.masked || '—') + '</code></td><td>' + pkEsc(p.source_label || '') + '</td><td>' +
              pkEsc(p.source_name || '') + '</td></tr>';
          }).join('');
          if (box) {
            box.innerHTML = '<div class="pk-desc" style="margin-bottom:6px">Directory <b>' +
              pkEsc(r.directory ? (r.directory.name || r.directory.slug) : '') + '</b> · network: ' + pkEsc(net) +
              '</div><div class="table-wrap"><table><tr><th>Provider</th><th>Source</th><th>Masked value</th><th>Label</th><th>Supplied by</th></tr>' +
              rows + '</table></div>';
          }
          var n = (r.data || []).filter(function (p) { return p.has_key; }).length;
          if (st) st.textContent = n + ' of ' + (r.data || []).length + ' provider(s) have a key in force here';
        })
        .catch(function (e) { if (box) box.innerHTML = ''; if (st) st.textContent = 'Could not resolve: ' + e.message; });
    };
});

function dirOptionsHtml(selected) {
      return (directories || []).map(function (d) {
        var text = (d.name || d.slug) + ' (' + (d.slug || '') + ')';
        if (d.network_id && pkNetworks.length) {
          var net = pkNetworks.filter(function (n) { return n.id === d.network_id; })[0];
          if (net) text += ' · ' + (net.name || net.slug);
        }
        return '<option value="' + d.id + '"' + (d.id === selected ? ' selected' : '') + '>' + pkEsc(text) + '</option>';
      }).join('');
    }

MDAdmin.queue(function () {
window.__mdFillDirectorySelects = function () {
      var a = document.getElementById('pk-effective-directory');
      if (a && !a.value) a.innerHTML = dirOptionsHtml();
      var b = document.getElementById('dm-directory');
      if (b && !b.value) b.innerHTML = dirOptionsHtml();
      var c = document.getElementById('cs-sync-dir');
      if (c && !c.value) c.innerHTML = dirOptionsHtml();
      // B184: the bulk data-export picker had NO filler at all, so it stayed empty and every
      // Bulk export refused with "Pick a directory for the bulk export." (the routes worked).
      var e = document.getElementById('ex-dir');
      if (e && !e.value) e.innerHTML = dirOptionsHtml();
      // kanban t_421ba945: the per-city MCP-key picker (directory API keys) is filled from the
      // same directory list, so it must populate once the list arrives (not before, when empty).
      var dk = document.getElementById('dk-dir');
      if (dk && !dk.options.length) dk.innerHTML = dirOptionsHtml();
      // §6.4: the MCP panel's key card picks a city from the same list. Fill it, then load the
      // key for the first city so the card is populated the moment the operator opens the panel.
      var mk = document.getElementById('mcp-dir');
      if (mk && !mk.options.length) mk.innerHTML = dirOptionsHtml();
      if (window.__mcpKeyLoad) window.__mcpKeyLoad();
    };
});

function dkStatus(msg, ok) { var el = document.getElementById('dk-status'); if (!el) return; el.textContent = msg || ''; el.style.color = ok ? '#22c55e' : '#ef4444'; }

function dkDirId() {
      var sel = document.getElementById('dk-dir');
      return sel && sel.value ? sel.value : null;
    }

function loadDirectoryKeys() {
      var box = document.getElementById('dk-list'); if (!box) return;
      var sel = document.getElementById('dk-dir');
      if (sel && !sel.options.length) sel.innerHTML = dirOptionsHtml();
      var dirId = dkDirId();
      if (!dirId) { box.innerHTML = '<p style="font-size:.85rem;color:var(--text-secondary)">Pick a city to see its key.</p>'; return; }
      apiGet('/directories/' + dirId + '/api-keys').then(function (d) {
        var rows = (d && d.keys) || [];
        if (!rows.length) { box.innerHTML = '<p style="font-size:.85rem;color:var(--text-secondary)">This city has no key yet — mint one above.</p>'; return; }
        var h = '<table style="width:100%;border-collapse:collapse;font-size:.82rem"><thead><tr style="text-align:left;color:var(--text-secondary)"><th style="padding:6px 4px">Name</th><th>Key</th><th>Status</th><th>Last used</th><th></th></tr></thead><tbody>';
        rows.forEach(function (k) {
          h += '<tr style="border-top:1px solid var(--border)">'
            + '<td style="padding:6px 4px">' + akEsc(k.name) + '</td>'
            + '<td><code>' + akEsc(k.prefix) + '…</code></td>'
            + '<td>' + (k.is_active === false ? '<span style="color:#ef4444">revoked</span>' : '<span style="color:#22c55e">active</span>') + '</td>'
            + '<td>' + akFmt(k.last_used_at) + '</td>'
            + '<td style="text-align:right;white-space:nowrap">'
              + '<button class="btn btn-ghost btn-sm" data-dkid="' + akEsc(k.id) + '" onclick="window.__dkUsage(this)">Usage</button> '
              + (k.is_active === false ? '' : '<button class="btn btn-ghost btn-sm" data-dkid="' + akEsc(k.id) + '" onclick="window.__dkReveal(this)">View</button> '
                + '<button class="btn btn-ghost btn-sm" data-dkid="' + akEsc(k.id) + '" onclick="window.__dkCopyKey(this)">Copy</button> '
                + '<button class="btn btn-ghost btn-sm" data-dkid="' + akEsc(k.id) + '" onclick="window.__dkRotate(this)">Rotate</button> '
                + '<button class="btn btn-ghost btn-sm" data-dkid="' + akEsc(k.id) + '" onclick="window.__dkRevoke(this)">Revoke</button>')
            + '</td></tr>';
        });
        box.innerHTML = h + '</tbody></table>';
      }).catch(function (e) { box.innerHTML = '<p style="font-size:.85rem;color:#ef4444">Could not load: ' + akEsc(e.message) + '</p>'; });
    }

MDAdmin.queue(function () {
window.__dkLoad = loadDirectoryKeys;
});

MDAdmin.queue(function () {
window.__dkUsage = function (el) {
  var id = el.getAttribute('data-dkid'); if (!id) return;
  var out = document.getElementById('dk-new');
  apiGet('/api-keys/' + encodeURIComponent(id) + '/usage').then(function (d) {
    var rows = (d.recent_calls || []).map(function (r) {
      return '<tr style="border-top:1px solid var(--border)"><td><code>' + akEsc(r.endpoint) + '</code></td><td>' + akEsc(r.method) + '</td><td>' + (r.status_code == null ? '—' : r.status_code) + '</td><td>' + akFmt(r.created_at) + '</td></tr>';
    }).join('');
    out.style.display = 'block';
    out.innerHTML = '<div style="font-size:.82rem;line-height:1.6"><b>Usage</b> &mdash; last minute <b>' + (d.minute_usage || 0) + '</b> &middot; last hour <b>' + (d.hour_usage || 0) + '</b> &middot; total <b>' + (d.total_usage || 0) + '</b>' +
      '<table style="width:100%;border-collapse:collapse;font-size:.78rem;margin-top:8px"><thead><tr style="text-align:left;color:var(--text-secondary)"><th>Endpoint</th><th>Method</th><th>Status</th><th>At</th></tr></thead><tbody>' +
      (rows || '<tr><td colspan="4" style="color:var(--text-secondary)">No recent calls.</td></tr>') + '</tbody></table></div>';
  }).catch(function (e) { dkStatus(e.message, false); });
};
});

MDAdmin.queue(function () {
window.__dkMint = function () {
      var dirId = dkDirId(); if (!dirId) { dkStatus('Pick a city first.', false); return; }
      var name = (document.getElementById('dk-name').value || '').trim() || 'directory key';
      apiPost('/directories/' + dirId + '/api-keys', { name: name }).then(function (k) {
        document.getElementById('dk-name').value = '';
        var out = document.getElementById('dk-new'); out.style.display = 'block';
        out.innerHTML = '<b>Copy this key now — it is shown only once.</b><div style="margin-top:6px"><code style="word-break:break-all">' + akEsc(k.key || '(no key returned)') + '</code></div>';
        dkStatus('Key minted for this city.', true); loadDirectoryKeys();
      }).catch(function (e) { dkStatus('Mint failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__dkReveal = function (el) {
      var dirId = dkDirId(); var id = el.getAttribute('data-dkid'); if (!dirId || !id) return;
      // View is ONE CLICK (plan §6.2): a valid operator session is enough, no password re-prompt.
      apiPost('/directories/' + dirId + '/api-keys/' + id + '/reveal', {}).then(function (d) {
        var out = document.getElementById('dk-new'); out.style.display = 'block';
        out.innerHTML = '<b>Directory key ' + akEsc(d.prefix) + '…</b>'
          + '<div style="margin-top:6px;display:flex;gap:8px;align-items:center">'
          + '<input readonly id="dk-view-val" value="' + akEsc(d.key) + '" style="flex:1;font-family:monospace;font-size:.78rem" onclick="this.select()">'
          + '<button class="btn btn-accent btn-sm" onclick="window.__dkCopy()">Copy</button></div>';
        dkStatus('Key shown — the same key as before.', true);
      }).catch(function (e) { dkStatus('Could not show key: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__dkCopy = function () {
      var inp = document.getElementById('dk-view-val'); if (!inp) return;
      inp.select();
      try { document.execCommand('copy'); } catch (e) { /* the value stays selected */ }
      if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(inp.value);
      dkStatus('Key copied.', true);
    };
});

MDAdmin.queue(function () {
window.__dkCopyKey = function (el) {
      var dirId = dkDirId(); var id = el.getAttribute('data-dkid'); if (!dirId || !id) return;
      apiPost('/directories/' + dirId + '/api-keys/' + id + '/reveal', {}).then(function (d) {
        if (!d || !d.key) { dkStatus('Could not read the key — use View.', false); return; }
        var ok = false;
        try { if (navigator.clipboard && navigator.clipboard.writeText) { navigator.clipboard.writeText(d.key); ok = true; } } catch (e) { ok = false; }
        if (!ok) {
          // Fallback that never shows the value: a throwaway off-screen textarea, removed right after.
          try {
            var ta = document.createElement('textarea');
            ta.value = d.key; ta.style.position = 'fixed'; ta.style.left = '-9999px'; ta.setAttribute('aria-hidden', 'true');
            document.body.appendChild(ta); ta.select();
            ok = document.execCommand('copy');
            document.body.removeChild(ta);
          } catch (e) { ok = false; }
        }
        dkStatus(ok ? 'Key copied — not shown on screen.' : 'Could not copy — use View and copy it manually.', ok);
      }).catch(function (e) { dkStatus('Copy failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__dkRotate = function (el) {
      var dirId = dkDirId(); var id = el.getAttribute('data-dkid'); if (!dirId || !id) return;
      if (!window.confirm('Rotate this city\u2019s key? The current key stops working immediately.')) return;
      apiPost('/directories/' + dirId + '/api-keys/' + id + '/rotate', {}).then(function (d) {
        var out = document.getElementById('dk-new'); out.style.display = 'block';
        out.innerHTML = '<b>New key ' + akEsc(d.prefix) + '… — the old one no longer works.</b>'
          + '<div style="margin-top:6px;display:flex;gap:8px;align-items:center">'
          + '<input readonly id="dk-view-val" value="' + akEsc(d.key || '') + '" style="flex:1;font-family:monospace;font-size:.78rem" onclick="this.select()">'
          + '<button class="btn btn-accent btn-sm" onclick="window.__dkCopy()">Copy</button></div>';
        dkStatus('Key rotated.', true); loadDirectoryKeys();
      }).catch(function (e) { dkStatus('Rotate failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__dkRevoke = function (el) {
      var dirId = dkDirId(); var id = el.getAttribute('data-dkid'); if (!dirId || !id) return;
      if (!window.confirm('Revoke this city\u2019s key? Anything using it stops working immediately.')) return;
      apiFetch('DELETE', '/directories/' + dirId + '/api-keys/' + id).then(function () { dkStatus('Key revoked.', true); loadDirectoryKeys(); })
        .catch(function (e) { dkStatus('Revoke failed: ' + e.message, false); });
    };
});

function mcpDirId() {
      var sel = document.getElementById('mcp-dir');
      return sel && sel.value ? sel.value : null;
    }

function loadMcpKey() {
      var box = document.getElementById('mcp-key-list'); if (!box) return;
      var sel = document.getElementById('mcp-dir');
      if (sel && !sel.options.length) sel.innerHTML = dirOptionsHtml();
      var dirId = mcpDirId();
      if (!dirId) { box.innerHTML = '<p style="font-size:.82rem;color:var(--text-secondary)">Pick a city to see its MCP key.</p>'; return; }
      apiGet('/directories/' + dirId + '/api-keys').then(function (d) {
        var rows = (d && d.keys) || [];
        var k = null;
        for (var i = 0; i < rows.length; i++) { if (rows[i].is_active !== false) { k = rows[i]; break; } }
        if (!k) { box.innerHTML = '<p style="font-size:.82rem;color:var(--text-secondary)">This city has no active key.</p>'; return; }
        box.innerHTML = '<div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap">'
          + '<code>' + akEsc(k.prefix) + '…</code>'
          + '<span style="font-size:.8rem;color:var(--text-secondary)">' + akEsc(k.name) + '</span>'
          + '<button class="btn btn-ghost btn-sm" data-mkdir="' + akEsc(dirId) + '" data-mkid="' + akEsc(k.id) + '" onclick="window.__mcpView(this)">View</button>'
          + '<button class="btn btn-ghost btn-sm" data-mkdir="' + akEsc(dirId) + '" data-mkid="' + akEsc(k.id) + '" onclick="window.__mcpCopy(this)">Copy</button>'
          + '</div>';
      }).catch(function (e) { box.innerHTML = '<p style="font-size:.82rem;color:#ef4444">Could not load: ' + akEsc(e.message) + '</p>'; });
    }

MDAdmin.queue(function () {
window.__mcpKeyLoad = loadMcpKey;
});

MDAdmin.queue(function () {
window.__mcpView = function (el) {
      var dirId = el.getAttribute('data-mkdir'); var id = el.getAttribute('data-mkid'); if (!dirId || !id) return;
      apiPost('/directories/' + dirId + '/api-keys/' + id + '/reveal', {}).then(function (d) {
        var box = document.getElementById('mcp-key-list'); if (!box) return;
        box.innerHTML = '<b>Directory key ' + akEsc(d.prefix) + '…</b>'
          + '<div style="margin-top:6px;display:flex;gap:8px;align-items:center">'
          + '<input readonly id="mcp-view-val" value="' + akEsc(d.key) + '" style="flex:1;font-family:monospace;font-size:.78rem" onclick="this.select()">'
          + '<button class="btn btn-accent btn-sm" onclick="window.__mcpViewCopy()">Copy</button>'
          + '<button class="btn btn-ghost btn-sm" onclick="window.__mcpKeyLoad()">Hide</button></div>';
      }).catch(function (e) { var s = document.getElementById('mcp-key-status'); if (s) { s.textContent = 'Could not show key: ' + e.message; s.style.color = '#ef4444'; } });
    };
});

MDAdmin.queue(function () {
window.__mcpViewCopy = function () {
      var inp = document.getElementById('mcp-view-val'); if (!inp) return;
      inp.select();
      try { document.execCommand('copy'); } catch (e) { /* stays selected */ }
      if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(inp.value);
    };
});

MDAdmin.queue(function () {
window.__mcpCopy = function (el) {
      var dirId = el.getAttribute('data-mkdir'); var id = el.getAttribute('data-mkid'); if (!dirId || !id) return;
      var s = document.getElementById('mcp-key-status');
      apiPost('/directories/' + dirId + '/api-keys/' + id + '/reveal', {}).then(function (d) {
        if (!d || !d.key) { if (s) { s.textContent = 'Could not read the key — use View.'; s.style.color = '#ef4444'; } return; }
        var ok = false;
        try { if (navigator.clipboard && navigator.clipboard.writeText) { navigator.clipboard.writeText(d.key); ok = true; } } catch (e) { ok = false; }
        if (!ok) {
          try {
            var ta = document.createElement('textarea');
            ta.value = d.key; ta.style.position = 'fixed'; ta.style.left = '-9999px'; ta.setAttribute('aria-hidden', 'true');
            document.body.appendChild(ta); ta.select();
            ok = document.execCommand('copy');
            document.body.removeChild(ta);
          } catch (e) { ok = false; }
        }
        if (s) { s.textContent = ok ? 'Key copied — not shown on screen.' : 'Could not copy — use View and copy it manually.'; s.style.color = ok ? '#22c55e' : '#ef4444'; }
      }).catch(function (e) { if (s) { s.textContent = 'Copy failed: ' + e.message; s.style.color = '#ef4444'; } });
    };
});

function loadWebhooks() {
      var box = document.getElementById('wh-list'); if (!box) return;
      var ev = document.getElementById('wh-events');
      if (ev && !ev.getAttribute('data-built')) {
        ev.innerHTML = 'Events: ' + AK_EVENTS.map(function (e) { return '<label style="display:inline-flex;align-items:center;gap:4px;margin:2px 10px 2px 0"><input type="checkbox" class="wh-ev" value="' + e + '"' + (e === '*' ? ' checked' : '') + '> ' + (e === '*' ? 'all events' : e) + '</label>'; }).join('');
        ev.setAttribute('data-built', '1');
      }
      apiGet('/webhooks').then(function (rows) {
        rows = rows || [];
        if (!rows.length) { box.innerHTML = '<p style="font-size:.85rem;color:var(--text-secondary)">No webhooks registered.</p>'; return; }
        var h = '<table style="width:100%;border-collapse:collapse;font-size:.82rem"><thead><tr style="text-align:left;color:var(--text-secondary)"><th style="padding:6px 4px">URL</th><th>Events</th><th>Status</th><th>Failures</th><th>Last success</th><th></th></tr></thead><tbody>';
        rows.forEach(function (w) {
          h += '<tr style="border-top:1px solid var(--border)">'
            + '<td style="padding:6px 4px"><input readonly value="' + akEsc(w.url) + '" style="width:100%;min-width:200px;font-size:.78rem" onclick="this.select()"></td>'
            + '<td style="max-width:280px">' + akEsc((w.events || []).map(function (e) { return e === '*' ? 'all events' : e; }).join(', ') || '—') + '</td>'
            + '<td>' + (w.is_active === false
                ? '<span style="color:#ef4444">paused</span>'
                  + ((w.failure_count || 0) >= 20
                     ? '<div style="font-size:.72rem;color:var(--text-secondary);max-width:220px">auto-paused after ' + (w.failure_count || 0) + ' failed in a row — Resume once the endpoint answers</div>'
                     : '')
                : '<span style="color:#22c55e">active</span>') + '</td>'
            + '<td>' + (w.failure_count || 0) + '</td>'
            + '<td>' + akFmt(w.last_success_at) + '</td>'
            + '<td style="text-align:right;white-space:nowrap">'
              + '<button class="btn btn-ghost btn-sm" data-whid="' + akEsc(w.id) + '" onclick="window.__whDeliveries(this)">Deliveries</button> '
              + '<button class="btn btn-ghost btn-sm" data-whid="' + akEsc(w.id) + '" onclick="window.__whToggle(this)">' + (w.is_active === false ? 'Resume' : 'Pause') + '</button> '
              + '<button class="btn btn-ghost btn-sm" data-whid="' + akEsc(w.id) + '" onclick="window.__whDelete(this)">Delete</button>'
            + '</td></tr>';
        });
        box.innerHTML = h + '</tbody></table>';
      }).catch(function (e) { box.innerHTML = '<p style="font-size:.85rem;color:#ef4444">Could not load webhooks: ' + akEsc(e.message) + '</p>'; });
    }

MDAdmin.queue(function () {
window.__whRefresh = function () { loadWebhooks(); akStatus('wh-status', 'Refreshed.', true); };
});

MDAdmin.queue(function () {
window.__whCreate = function () {
      var url = (document.getElementById('wh-url').value || '').trim();
      var events = Array.prototype.slice.call(document.querySelectorAll('.wh-ev:checked')).map(function (c) { return c.value; });
      var secret = (document.getElementById('wh-secret').value || '').trim();
      if (!/^https?:\/\//.test(url)) { akStatus('wh-status', 'Enter a full http(s) endpoint URL.', false); return; }
      if (!events.length) { akStatus('wh-status', 'Pick at least one event.', false); return; }
      var body = { url: url, events: events }; if (secret) body.secret = secret;
      apiPost('/webhooks', body).then(function () {
        document.getElementById('wh-url').value = ''; document.getElementById('wh-secret').value = '';
        akStatus('wh-status', 'Webhook added.', true); loadWebhooks();
      }).catch(function (e) { akStatus('wh-status', 'Add failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__whToggle = function (el) {
      var id = el.getAttribute('data-whid'); var resume = el.textContent === 'Resume';
      apiPut('/webhooks/' + id, { is_active: resume }).then(function () { akStatus('wh-status', resume ? 'Webhook resumed.' : 'Webhook paused.', true); loadWebhooks(); })
        .catch(function (e) { akStatus('wh-status', 'Update failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__whDelete = function (el) {
      var id = el.getAttribute('data-whid');
      if (!window.confirm('Delete this webhook permanently?')) return;
      apiFetch('DELETE', '/webhooks/' + id).then(function () { akStatus('wh-status', 'Webhook deleted.', true); loadWebhooks(); })
        .catch(function (e) { akStatus('wh-status', 'Delete failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__whDeliveries = function (el) {
      var id = el.getAttribute('data-whid');
      var box = document.getElementById('wh-deliveries');
      box.innerHTML = '<p style="font-size:.85rem;color:var(--text-secondary)">Loading deliveries…</p>';
      apiGet('/webhooks/' + id + '/deliveries').then(function (rows) {
        rows = rows || [];
        if (!rows.length) { box.innerHTML = '<p style="font-size:.85rem;color:var(--text-secondary)">No deliveries recorded for this webhook.</p>'; return; }
        var h = '<div style="font-weight:600;font-size:.85rem;margin-bottom:6px">Last ' + rows.length + ' deliveries</div><table style="width:100%;border-collapse:collapse;font-size:.8rem"><thead><tr style="text-align:left;color:var(--text-secondary)"><th style="padding:4px">Event</th><th>Status</th><th>HTTP</th><th>Attempts</th><th>When</th></tr></thead><tbody>';
        rows.forEach(function (d) {
          h += '<tr style="border-top:1px solid var(--border)"><td style="padding:4px">' + akEsc(d.event_type) + '</td><td>' + akEsc(d.status) + '</td><td>' + akEsc(d.response_status_code == null ? '—' : d.response_status_code) + '</td><td>' + akEsc(d.attempt_count == null ? '—' : d.attempt_count) + '</td><td>' + akFmt(d.created_at) + '</td></tr>';
        });
        box.innerHTML = h + '</tbody></table>';
        // The row above was rendered before these deliveries existed; re-read it so "Last success"
        // and "Failures" show what the deliveries view is showing.
        loadWebhooks();
      }).catch(function (e) { box.innerHTML = '<p style="font-size:.85rem;color:#ef4444">Could not load deliveries: ' + akEsc(e.message) + '</p>'; });
    };
});
