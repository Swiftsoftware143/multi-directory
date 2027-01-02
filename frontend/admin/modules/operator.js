/* Module: operator — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("operator", "      <!-- \ud83d\udcc4 Legal Pages \u2014 GET|POST /zaarhub/admin/legal, GET|DELETE /zaarhub/admin/legal/:slug.\n           These routes had a live backend and no caller (fleet feature-reachability audit). The\n           public /legal/:slug pages render from zaarhub_legal_pages, so the operator must be able\n           to edit them here, not in SQL. Content may use the platform merge fields; an unknown\n           field is refused on save. -->\n      <div class=\"feature-card\" id=\"legal-pages-section\">\n        <h3>\ud83d\udcc4 Legal Pages\n          <span class=\"pk-badge\" id=\"lp-badge\" style=\"float:right\">loading\u2026</span>\n        </h3>\n        <p class=\"feature-subtitle\">The platform's own legal pages, served at <code>/legal/:slug</code>. The slug is the URL path; pages marked <b>in footer</b> appear on every public page. Edit an existing page or add a new one \u2014 saving by an existing slug updates it.</p>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:10px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:0 1 170px\">Slug (URL path)\n            <input class=\"pk-input\" id=\"lp-slug\" placeholder=\"e.g. about\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:1 1 260px\">Title\n            <input class=\"pk-input\" id=\"lp-title\" placeholder=\"Page title\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;width:90px\">Order\n            <input class=\"pk-input\" id=\"lp-order\" type=\"number\" value=\"0\"></label>\n        </div>\n        <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;margin-bottom:8px\">Body\n          <textarea class=\"pk-input\" id=\"lp-content\" rows=\"5\" placeholder=\"Legal page body\u2026\"></textarea></label>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:10px\">\n          <label style=\"font-size:.78rem;display:flex;align-items:center;gap:6px\"><input type=\"checkbox\" id=\"lp-published\" checked> published</label>\n          <label style=\"font-size:.78rem;display:flex;align-items:center;gap:6px\"><input type=\"checkbox\" id=\"lp-footer\"> show in footer</label>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__lpSave()\">\ud83d\udcbe Save page</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__lpNew()\">New</button>\n          <span class=\"feature-status\" id=\"lp-status\"></span>\n        </div>\n        <div id=\"lp-list\"></div>\n      </div>\n\n      <!-- \u2699\ufe0f Site Config \u2014 GET|PATCH /zaarhub/admin/config. The single-row zaarhub_site_config table\n           had a backend and no caller. One card to edit the network's name, colours, social and\n           contact identity without SQL. -->\n      <div class=\"feature-card\" id=\"site-config-section\">\n        <h3>\u2699\ufe0f Site Config</h3>\n        <p class=\"feature-subtitle\">The network's name, tagline, colours and contact identity (the one row in <code>zaarhub_site_config</code>). Save applies immediately.</p>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:8px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:1 1 220px\">Site name\n            <input class=\"pk-input\" id=\"sc-site-name\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:1 1 260px\">Tagline\n            <input class=\"pk-input\" id=\"sc-tagline\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:0 1 130px\">Primary colour\n            <input class=\"pk-input\" id=\"sc-primary\" placeholder=\"#157D97\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:0 1 130px\">Secondary colour\n            <input class=\"pk-input\" id=\"sc-secondary\" placeholder=\"#16a34a\"></label>\n        </div>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:8px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:1 1 260px\">Logo URL\n            <input class=\"pk-input\" id=\"sc-logo\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:1 1 260px\">Favicon URL\n            <input class=\"pk-input\" id=\"sc-favicon\"></label>\n        </div>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:8px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:1 1 200px\">Google Analytics ID\n            <input class=\"pk-input\" id=\"sc-ga\" placeholder=\"G-XXXXXXX\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:1 1 200px\">Facebook App ID\n            <input class=\"pk-input\" id=\"sc-fb\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:1 1 200px\">Twitter handle\n            <input class=\"pk-input\" id=\"sc-twitter\"></label>\n        </div>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:8px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:1 1 240px\">Contact email\n            <input class=\"pk-input\" id=\"sc-email\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:1 1 200px\">Contact phone\n            <input class=\"pk-input\" id=\"sc-phone\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:1 1 120px\">Copyright year\n            <input class=\"pk-input\" id=\"sc-copy\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;flex:1 1 240px\">Headquarters\n            <input class=\"pk-input\" id=\"sc-hq\"></label>\n        </div>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__scSave()\">\ud83d\udcbe Save config</button>\n          <span class=\"feature-status\" id=\"sc-status\"></span>\n        </div>\n      </div>\n\n      <!-- kanban t_498836c3 \u2014 Operator support sessions (leg 3 of the tenancy rule).\n           The platform operator has a sanctioned way to switch INTO a tenant (a directory buyer's\n           own account) instead of being handed that tenant's password. Operator-only: the card is\n           revealed by script for role super_admin and hidden for everyone else. -->\n      <div class=\"feature-card\" id=\"support-sessions-section\" style=\"display:none\">\n        <h3>\ud83d\udd11 Support Sessions</h3>\n        <p class=\"feature-subtitle\">Sign in <b>as</b> a customer to see exactly what they see and reproduce a support report \u2014 without ever being handed their password. The session is a <b>1-hour</b> token scoped to that one account: it carries <b>their</b> role, never yours, and every switch is logged with both identities.</p>\n        <div class=\"pk-controls\" style=\"margin-bottom:10px\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__mdSupportLoad()\">\u21bb Refresh</button>\n          <span class=\"feature-status\" id=\"ss-status\"></span>\n        </div>\n        <!-- kanban t_b21028e0 \u2014 your own companies are NOT customers: they live apart from the\n             customer list, and each one that has no account of its own says so instead of showing\n             a button that does nothing. kanban t_9479f495 \u2014 the SAME rule now holds on the account\n             side: a company that has been given its own account is marked as yours server-side, so\n             it never appears below unless you tick this box, and then it is badged as yours. -->\n        <div class=\"section-label\">Your companies</div>\n        <div id=\"portfolio-list\"></div>\n        <div class=\"section-label\">Customers</div>\n        <div class=\"pk-controls\" style=\"margin-bottom:10px\">\n          <label style=\"font-size:.85rem;display:flex;align-items:center;gap:6px;cursor:pointer\">\n            <input type=\"checkbox\" id=\"ss-include-portfolio\" onchange=\"window.__mdSupportLoad()\"> Include your own companies&rsquo; accounts (badged)\n          </label>\n        </div>\n        <div id=\"ss-list\"></div>\n      </div>", 'main');
MDAdmin.inject("operator", "<style>\n.sib-operator{--bg:#0f1720;--panel:#16202b;--panel2:#1d2937;--border:#2a3948;--text:#e6edf3;\n        --muted:#8aa0b8;--accent:#38bdf8;--ok:#22c55e;--bad:#ef4444}.sib-operator *{box-sizing:border-box}.sib-operator{margin:0;font:14px/1.45 -apple-system,BlinkMacSystemFont,\"Segoe UI\",Roboto,sans-serif;\n       background:var(--bg);color:var(--text)}.sib-operator header{display:flex;align-items:center;gap:16px;padding:12px 20px;background:var(--panel);\n         border-bottom:1px solid var(--border);position:sticky;top:0;z-index:5;flex-wrap:wrap}.sib-operator header h1{font-size:16px;margin:0;font-weight:600}.sib-operator header .sp{flex:1}.sib-operator header a,.sib-operator header button{color:var(--accent);text-decoration:none;background:none;border:0;\n       font-size:13px;cursor:pointer}.sib-operator main{display:flex;min-height:calc(100vh - 54px)}.sib-operator nav{width:230px;flex:0 0 230px;border-right:1px solid var(--border);padding:12px 0;background:var(--panel)}.sib-operator nav a{display:block;padding:8px 16px;color:var(--text);text-decoration:none;font-size:13px;cursor:pointer}.sib-operator nav a:hover{background:var(--panel2)}.sib-operator nav a.on{background:var(--panel2);border-left:3px solid var(--accent);padding-left:13px}.sib-operator section{flex:1;padding:18px 22px;min-width:0}.sib-operator .bar{display:flex;gap:10px;align-items:center;flex-wrap:wrap;margin-bottom:14px}.sib-operator .card{background:var(--panel);border:1px solid var(--border);border-radius:8px;padding:14px;margin-bottom:12px}.sib-operator .card h3{margin:0 0 4px;font-size:14px}.sib-operator .card .ep{font-family:ui-monospace,Menlo,monospace;font-size:11.5px;color:var(--muted);margin-bottom:10px;\n            word-break:break-all}.sib-operator label{display:block;font-size:11.5px;color:var(--muted);margin:8px 0 3px}.sib-operator input,.sib-operator select,.sib-operator textarea{width:100%;background:var(--panel2);border:1px solid var(--border);color:var(--text);\n       border-radius:5px;padding:6px 8px;font-size:13px;font-family:inherit}.sib-operator textarea{font-family:ui-monospace,Menlo,monospace;font-size:12px;min-height:64px}.sib-operator button.run{margin-top:10px;background:var(--accent);color:#04202c;border:0;border-radius:5px;\n       padding:7px 14px;font-weight:600;cursor:pointer;font-size:13px}.sib-operator button.run[disabled]{opacity:.5;cursor:wait}.sib-operator .out{margin-top:10px;font-size:12.5px}.sib-operator .out pre{background:#0b1219;border:1px solid var(--border);border-radius:5px;padding:8px;overflow:auto;\n       max-height:280px;margin:0;font-size:11.5px}.sib-operator table{border-collapse:collapse;width:100%;font-size:12px}.sib-operator th,.sib-operator td{border:1px solid var(--border);padding:4px 6px;text-align:left;vertical-align:top}.sib-operator th{background:var(--panel2);color:var(--muted);font-weight:600}.sib-operator .status{font-size:11.5px;margin-left:8px}.sib-operator .ok{color:var(--ok)}.sib-operator .bad{color:var(--bad)}.sib-operator .hint{font-size:11.5px;color:var(--muted)}.sib-operator #gate{max-width:420px;margin:60px auto;background:var(--panel);border:1px solid var(--border);\n        border-radius:8px;padding:20px}.sib-operator .hidden{display:none!important}\n\n</style>\n<div class=\"sib-screen sib-operator\" style=\"max-width:1200px;margin:24px auto;padding:0 24px\">\n\n\n<div id=\"gate\">\n  <h3 style=\"margin-top:0\">Operator Console \u2014 sign in</h3>\n  <p class=\"hint\">The console reuses the admin panel session. Enter an operator admin login, or sign in at\n     <a href=\"/admin-panel\" style=\"color:var(--accent)\">/admin-panel</a> first.</p>\n  <label for=\"g-email\">Email</label><input id=\"g-email\" autocomplete=\"username\">\n  <label for=\"g-pass\">Password</label><input id=\"g-pass\" type=\"password\" autocomplete=\"current-password\">\n  <button class=\"run\" id=\"g-btn\">Sign in</button>\n  <div id=\"g-err\" class=\"status bad\"></div>\n</div>\n\n<div id=\"app\" class=\"hidden\">\n<header>\n  <h1>\ud83e\uddf0 Multi-Directory \u2014 Operator Console</h1>\n  <span class=\"hint\" id=\"who\"></span>\n  <span class=\"sp\"></span>\n  <label for=\"dir-sel\" style=\"margin:0\">Directory</label>\n  <select id=\"dir-sel\" style=\"width:260px\"></select>\n  <a href=\"/admin-panel\">\u2190 Admin panel</a>\n  <button id=\"signout\">Sign out</button>\n</header>\n<main>\n  <nav id=\"nav\"></nav>\n  <section id=\"pane\"></section>\n</main>\n</div>\n\n\n\n\n\n</div>", 'tail');



  (function () {
    var API = '/api/v1';
    var OP_TOKEN = 'md_operator_token';
    var OP_USER = 'md_operator_user';
    var SUPPORT_KEY = 'md_support_tenant';

    function ls(k) { try { return localStorage.getItem(k); } catch (e) { return null; } }
    function lsSet(k, v) { try { localStorage.setItem(k, v); } catch (e) {} }
    function lsDel(k) { try { localStorage.removeItem(k); } catch (e) {} }
    function tok() { return ls('md_admin_token'); }
    function meUser() { try { return JSON.parse(ls('md_admin_user') || 'null'); } catch (e) { return null; } }
    function esc(s) { var d = document.createElement('div'); d.textContent = (s == null ? '' : String(s)); return d.innerHTML; }

    function status(msg, bad) {
      var el = document.getElementById('ss-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = bad === false ? 'var(--ok,#3ddc97)' : (bad ? 'var(--warn,#ffb454)' : '');
    }

    function fetchJson(method, path, body) {
      var headers = { 'Content-Type': 'application/json' };
      var t = tok();
      if (t) headers['Authorization'] = 'Bearer ' + t;
      var opts = { method: method, headers: headers };
      if (body) opts.body = JSON.stringify(body);
      return fetch(API + path, opts).then(function (res) {
        return res.json().catch(function () { return {}; }).then(function (data) {
          if (!res.ok) {
            var m = (typeof data.message === 'string' && data.message) ||
                    (typeof data.error === 'string' && data.error) ||
                    ('Request failed (' + res.status + ')');
            throw new Error(m);
          }
          return data;
        });
      });
    }

    // ── The banner: shown whenever a support session is active, whoever is signed in. This is
    //    the only way back to the operator account, so it is rendered before anything else.
    function renderBanner() {
      var existing = document.getElementById('md-support-banner');
      if (existing) existing.parentNode.removeChild(existing);
      var who = ls(SUPPORT_KEY);
      if (!who) return;
      var bar = document.createElement('div');
      bar.id = 'md-support-banner';
      bar.style.cssText = 'position:fixed;top:0;left:0;right:0;z-index:99999;background:#7c2d12;color:#fff;' +
        'font:600 13px/1.4 system-ui,sans-serif;padding:9px 16px;display:flex;gap:12px;align-items:center;' +
        'justify-content:center;box-shadow:0 2px 8px rgba(0,0,0,.35)';
      bar.innerHTML = '<span>🔑 Support session — you are signed in as <b>' + esc(who) + '</b>, not as the operator.</span>';
      var back = document.createElement('button');
      back.type = 'button';
      back.textContent = '← Return to operator';
      back.style.cssText = 'background:#fff;color:#7c2d12;border:0;border-radius:6px;padding:5px 12px;cursor:pointer;font-weight:700';
      back.onclick = returnToOperator;
      bar.appendChild(back);
      document.body.appendChild(bar);
      document.body.style.paddingTop = '42px';
    }

    // Ends the support session on the SERVER (kanban t_a9c33fea): the tenant token is stamped dead
    // in `impersonation_sessions`, and the response carries the operator's own fresh session — which
    // is what lets this device get home even when no saved operator token exists here (another tab,
    // another machine, or a cleared storage). The locally saved operator token stays as the fallback
    // for an older backend that has no stop route.
    function returnToOperator() {
      var support = tok();
      if (!support) { status('No session to end — sign in again.', true); return; }
      status('Ending the support session…');
      fetchJson('POST', '/admin/stop-impersonation', {}).then(function (r) {
        if (!r || !r.token) throw new Error('The server did not return your operator session.');
        lsSet('md_admin_token', r.token);
        lsSet('md_admin_user', JSON.stringify(r.operator || {}));
        lsDel(OP_TOKEN); lsDel(OP_USER); lsDel(SUPPORT_KEY);
        location.reload();
      }).catch(function (e) {
        var t = ls(OP_TOKEN);
        if (!t) { status(e.message || 'Could not end the support session — sign in again.', true); return; }
        lsSet('md_admin_token', t);
        lsSet('md_admin_user', ls(OP_USER) || 'null');
        lsDel(OP_TOKEN); lsDel(OP_USER); lsDel(SUPPORT_KEY);
        location.reload();
      });
    }

    // A row is opened by ITS OWN handle: a portfolio company (kind 'directory') is opened by
    // directory id and the server resolves it to that company's OWN account — never the owner's
    // shared one — while an account row is opened by its tenant id. Sending a directory id as a
    // tenant id is the "button that does nothing" the requirement forbids.
    function switchTo(target, accountName, btn, kind) {
      if (btn) { btn.disabled = true; btn.textContent = 'Switching…'; }
      status('Minting a support session for ' + accountName + '…');
      var body = (kind === 'directory') ? { directory_id: target } : { tenant_id: target };
      fetchJson('POST', '/admin/impersonate', body).then(function (r) {
        if (!r || !r.token) throw new Error('The server did not return a session token.');
        // Save the operator's own session FIRST, then take the tenant's.
        var prev = tok();
        if (prev) { lsSet(OP_TOKEN, prev); lsSet(OP_USER, ls('md_admin_user') || 'null'); }
        lsSet('md_admin_token', r.token);
        lsSet('md_admin_user', JSON.stringify(r.user || {}));
        lsSet(SUPPORT_KEY, (r.tenant && r.tenant.name) || accountName);
        location.reload();
      }).catch(function (e) {
        status(e.message || 'Could not start the support session.', true);
        if (btn) { btn.disabled = false; btn.textContent = 'Sign in as'; }
      });
    }

    function num(v) { return (v === undefined || v === null) ? '—' : esc(v); }

    // The action cell: the operator's own account is not a switch target (they are already in it);
    // a company with no account behind it says so instead of showing a button that would 400
    // (acceptance 4) — and, for one of the owner's OWN companies, offers the ONE door that gives it
    // an account (kanban t_9479f495). That door marks the account `is_portfolio`, so the company
    // never reappears in the Customers list.
    function actionCell(t) {
      if (t.is_platform) return '<span class="feature-subtitle">—</span>';
      if (!t.has_account) {
        if (t.kind === 'directory') {
          return '<span class="feature-subtitle">No account</span> ' +
                 '<button class="btn btn-sm btn-primary" type="button" data-pa-id="' + esc(t.id) +
                 '" data-pa-name="' + esc(t.name) + '">Give it an account</button>';
        }
        return '<span class="feature-subtitle">No account</span>';
      }
      return '<button class="btn btn-sm btn-primary" type="button" data-ss-target="' + esc(t.id) +
             '" data-ss-kind="' + esc(t.kind || 'tenant') + '" data-ss-name="' + esc(t.name) +
             '">Sign in as</button>';
    }

    function tableHtml(rows, showCounts, nameCol) {
      var h = '<div class="table-wrap"><table><tr><th>' + (nameCol || 'Account') + '</th><th>Slug</th>';
      if (showCounts) h += '<th>Accounts</th><th>Directories owned</th>';
      h += '<th></th></tr>';
      rows.forEach(function (t) {
        var badge = t.is_platform ? ' <span class="badge">your account</span>'
                 : ((t.is_portfolio || t.kind === 'directory') ? ' <span class="badge">your company</span>' : '');
        var inactive = (t.is_active === false) ? ' <span class="badge" style="background:rgba(239,68,68,.18);color:#f87171">inactive</span>' : '';
        h += '<tr><td>' + esc(t.name) + badge + inactive + '</td><td>' + esc(t.slug) + '</td>';
        if (showCounts) h += '<td>' + num(t.users) + '</td><td>' + num(t.directories) + '</td>';
        h += '<td>' + actionCell(t) + '</td></tr>';
      });
      h += '</table></div>';
      return h;
    }

    function wireButtons(list) {
      Array.prototype.forEach.call(list.querySelectorAll('button[data-ss-target]'), function (b) {
        b.onclick = function () { switchTo(b.getAttribute('data-ss-target'), b.getAttribute('data-ss-name'), b, b.getAttribute('data-ss-kind')); };
      });
      Array.prototype.forEach.call(list.querySelectorAll('button[data-pa-id]'), function (b) {
        b.onclick = function () { openAccountModal(b.getAttribute('data-pa-id'), b.getAttribute('data-pa-name')); };
      });
    }

    function renderPortfolio(portfolio) {
      var list = document.getElementById('portfolio-list');
      if (!list) return;
      if (!portfolio.length) { list.innerHTML = '<p class="feature-subtitle">No companies yet.</p>'; return; }
      list.innerHTML = tableHtml(portfolio, false, 'Company');
      wireButtons(list);
    }

    function renderCustomers(tenants) {
      var list = document.getElementById('ss-list');
      if (!list) return;
      // The SERVER decides what a customer is (kanban t_9479f495). With the toggle off, portfolio
      // accounts never leave the endpoint at all; with it on they arrive already marked
      // `is_portfolio` and are BADGED, never counted as customers. Nothing is merged here any more:
      // a client-side merge is exactly how the owner's own company would end up back in the
      // Customers list the moment it had an account.
      var rows = tenants.slice();
      if (!rows.length) { list.innerHTML = '<p class="feature-subtitle">No customers yet.</p>'; return; }
      list.innerHTML = tableHtml(rows, true, 'Account');
      wireButtons(list);
    }

    // ── Give one of the owner's own companies its own account (kanban t_9479f495) ──
    // The only door to POST /admin/portfolio/:id/account. The account it mints is marked
    // `is_portfolio` server-side, so pressing this can never put the owner's company back into the
    // Customers list; pressing it twice mints nothing (the server answers created:false).
    function openAccountModal(id, name) {
      var old = document.getElementById('md-pa-overlay');
      if (old) old.remove();
      var overlay = document.createElement('div');
      overlay.id = 'md-pa-overlay';
      overlay.style.cssText = 'position:fixed;inset:0;background:rgba(2,6,23,.72);z-index:9999;display:flex;align-items:center;justify-content:center;padding:16px';
      overlay.innerHTML =
        '<div style="width:100%;max-width:540px;background:var(--bg-card,#0f172a);border:1px solid var(--border,#1e293b);border-radius:14px;padding:22px;color:var(--text,#e2e8f0);max-height:90vh;overflow:auto">' +
          '<h3 style="margin:0 0 4px;font-size:1.15rem">Give &ldquo;' + esc(name) + '&rdquo; its own account</h3>' +
          '<p style="margin:0 0 14px;font-size:.85rem;color:var(--text-secondary,#94a3b8)">Creates an account for this ONE company, with its own admin login. It is <b>your</b> company, so the account is marked as yours and stays out of the Customers list. Pressing this again after it exists changes nothing.</p>' +
          '<input id="md-pa-name" class="pk-input" placeholder="Admin name" style="width:100%;margin-bottom:8px">' +
          '<input id="md-pa-email" class="pk-input" type="email" placeholder="Login email for this company" style="width:100%;margin-bottom:8px">' +
          '<input id="md-pa-pass" class="pk-input" type="password" placeholder="Password (at least 8 characters)" style="width:100%;margin-bottom:8px">' +
          '<input id="md-pa-tenant" class="pk-input" placeholder="Account name (optional — defaults to the company name)" style="width:100%;margin-bottom:12px">' +
          '<div id="md-pa-msg" style="font-size:.82rem;margin-bottom:10px;color:var(--text-secondary,#94a3b8)"></div>' +
          '<div style="display:flex;gap:8px;justify-content:flex-end">' +
            '<button type="button" class="btn btn-ghost" id="md-pa-cancel">Cancel</button>' +
            '<button type="button" class="btn btn-primary" id="md-pa-submit">Create account</button>' +
          '</div>' +
        '</div>';
      document.body.appendChild(overlay);
      document.getElementById('md-pa-cancel').onclick = function () { overlay.remove(); };
      overlay.addEventListener('click', function (e) { if (e.target === overlay) overlay.remove(); });
      document.getElementById('md-pa-submit').onclick = function () { submitAccount(id, overlay); };
    }

    function submitAccount(id, overlay) {
      var name = (document.getElementById('md-pa-name').value || '').trim();
      var email = (document.getElementById('md-pa-email').value || '').trim();
      var pass = document.getElementById('md-pa-pass').value || '';
      var tenant = (document.getElementById('md-pa-tenant').value || '').trim();
      var msg = document.getElementById('md-pa-msg');
      var btn = document.getElementById('md-pa-submit');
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
      btn.textContent = 'Creating…';
      msg.style.color = 'var(--text-secondary,#94a3b8)';
      msg.textContent = 'Creating this company’s own account…';
      var body = { owner_name: name, owner_email: email, owner_password: pass };
      if (tenant) body.tenant_name = tenant;
      fetchJson('POST', '/admin/portfolio/' + encodeURIComponent(id) + '/account', body)
        .then(function (r) {
          overlay.remove();
          status((r && r.created === false)
            ? 'That company already had its own account — nothing was minted.'
            : 'Account created for “' + name + '”. It stays out of the Customers list.', false);
          load();
        })
        .catch(function (err) {
          btn.disabled = false;
          btn.textContent = 'Create account';
          msg.style.color = '#fca5a5';
          msg.textContent = err.message || 'Could not create the account.';
        });
    }
    window.__mdPortfolioAccount = openAccountModal;

    function includePortfolioChecked() {
      var cb = document.getElementById('ss-include-portfolio');
      return !!(cb && cb.checked);
    }

    function load() {
      if (ls(SUPPORT_KEY)) return; // a support session is active: only the banner applies
      var withPortfolio = includePortfolioChecked();
      status(withPortfolio ? 'Loading customers and your own accounts…' : 'Loading accounts…');
      fetchJson('GET', '/admin/tenants' + (withPortfolio ? '?include_portfolio=1' : '')).then(function (d) {
        var tenants = (d && d.tenants) || [];
        var portfolio = (d && d.portfolio) || [];
        renderPortfolio(portfolio);
        renderCustomers(tenants);
        var mine = 0;
        tenants.forEach(function (t) { if (t.is_portfolio) mine++; });
        var customers = tenants.length - mine;
        status(customers + ' customer' + (customers === 1 ? '' : 's') +
               (mine ? ' · ' + mine + ' of your own (badged)' : '') + '.', false);
      }).catch(function (e) {
        status(e.message || 'Could not load accounts.', true);
      });
    }

    var inited = false;
    function init() {
      if (inited) return;
      var card = document.getElementById('support-sessions-section');
      var u = meUser();
      // Nothing to do until the dashboard has rendered and a session exists.
      if (!card || !u) return;
      inited = true;
      renderBanner();
      // The card is for the platform operator only, and only when not already inside a session.
      if (u.role === 'super_admin' && !ls(SUPPORT_KEY)) {
        card.style.display = '';
        load();
      }
    }

    window.__mdSupportLoad = load;
    window.__mdSupportReturn = returnToOperator;
    document.addEventListener('DOMContentLoaded', init);
    if (document.readyState !== 'loading') setTimeout(init, 300);
    // The panel swaps pages (login -> dashboard) without a reload; re-check when that happens.
    document.addEventListener('click', function () { setTimeout(init, 150); }, true);

    // ===== Legal Pages + Site Config (fleet feature-reachability audit t_afaddbda) =====
    // /zaarhub/admin/legal (GET|POST), /zaarhub/admin/legal/:slug (GET|DELETE) and
    // /zaarhub/admin/config (GET|PATCH) all had a live backend and no caller. The public
    // /legal/:slug pages render from zaarhub_legal_pages, so an operator must edit them here.
    //
    // This IIFE has its own `fetchJson` helper but NOT the main panel's `apiGet`/`apiPost`/
    // `apiFetch`/`showToast` (those live inside the dashboard IIFE), so calling them here
    // threw "ReferenceError: apiGet is not defined" and left these controls dead. Alias them
    // onto the local `fetchJson` + the shared #toast element.
    function apiGet(path) { return fetchJson('GET', path); }
    function apiPost(path, body) { return fetchJson('POST', path, body); }
    function apiFetch(method, path, body) { return fetchJson(method, path, body); }
    var lpToastTimer;
    function showToast(msg) {
      var t = document.getElementById('toast');
      var m = document.getElementById('toast-msg');
      if (!t || !m) return;
      m.textContent = msg;
      t.classList.add('show');
      clearTimeout(lpToastTimer);
      lpToastTimer = setTimeout(function () { t.classList.remove('show'); }, 3000);
    }
    function lpStatus(msg, ok) {
      var el = document.getElementById('lp-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : 'var(--text-muted, #8aa0b8)';
    }
    function lpEsc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
      });
    }
    function lpLoad() {
      var list = document.getElementById('lp-list');
      var badge = document.getElementById('lp-badge');
      if (!list) return;
      apiGet('/zaarhub/admin/legal').then(function (data) {
        var pages = (data && data.pages) || [];
        if (badge) badge.textContent = pages.length + ' page(s)';
        if (!pages.length) {
          list.innerHTML = '<div class="empty-state"><p>No legal pages yet.</p></div>';
          lpStatus('0 pages', true);
          return;
        }
        list.innerHTML = pages.map(function (p) {
          return '<div class="pk-row">' +
            '<div class="pk-head">' +
              '<div class="pk-title">' + lpEsc(p.title) +
                (p.is_published ? '' : ' <span class="pk-badge pk-missing">draft</span>') +
                (p.show_in_footer ? ' <span class="pk-badge pk-ok">footer</span>' : '') + '</div>' +
              '<div class="pk-desc">/legal/' + lpEsc(p.slug) + ' · order ' + (p.display_order || 0) + '</div>' +
            '</div>' +
            '<div class="pk-controls">' +
              '<button class="btn btn-ghost btn-sm" onclick="window.__lpEdit(\'' + lpEsc(p.slug) + '\')">Edit</button>' +
              '<button class="btn btn-ghost btn-sm" onclick="window.__lpDelete(\'' + lpEsc(p.slug) + '\')">Delete</button>' +
            '</div></div>';
        }).join('');
        lpStatus(pages.length + ' page(s)', true);
      }).catch(function (e) { lpStatus('Could not load pages: ' + e.message, false); });
    }
    window.__lpNew = function () {
      document.getElementById('lp-slug').value = '';
      document.getElementById('lp-title').value = '';
      document.getElementById('lp-content').value = '';
      document.getElementById('lp-order').value = '0';
      document.getElementById('lp-published').checked = true;
      document.getElementById('lp-footer').checked = false;
      lpStatus('', true);
    };
    window.__lpSave = function () {
      var slug = (document.getElementById('lp-slug').value || '').trim();
      var title = document.getElementById('lp-title').value.trim();
      if (!slug || !title) { lpStatus('Slug and title are required.', false); return; }
      var body = {
        slug: slug,
        title: title,
        content: document.getElementById('lp-content').value,
        is_published: document.getElementById('lp-published').checked,
        show_in_footer: document.getElementById('lp-footer').checked,
        display_order: parseInt(document.getElementById('lp-order').value || '0', 10) || 0
      };
      apiPost('/zaarhub/admin/legal', body).then(function (r) {
        showToast((r.created ? 'Created' : 'Updated') + ' legal page /' + slug);
        lpLoad();
      }).catch(function (e) { lpStatus('Save failed: ' + e.message, false); });
    };
    window.__lpEdit = function (slug) {
      apiGet('/zaarhub/admin/legal/' + encodeURIComponent(slug)).then(function (p) {
        document.getElementById('lp-slug').value = p.slug || '';
        document.getElementById('lp-title').value = p.title || '';
        document.getElementById('lp-content').value = p.content || '';
        document.getElementById('lp-order').value = p.display_order || 0;
        document.getElementById('lp-published').checked = !!p.is_published;
        document.getElementById('lp-footer').checked = !!p.show_in_footer;
        lpStatus('Editing /' + slug, true);
      }).catch(function (e) { lpStatus('Could not open page: ' + e.message, false); });
    };
    window.__lpDelete = function (slug) {
      if (!confirm('Delete legal page /' + slug + '?')) return;
      apiFetch('DELETE', '/zaarhub/admin/legal/' + encodeURIComponent(slug)).then(function () {
        showToast('Deleted /' + slug);
        lpLoad();
      }).catch(function (e) { lpStatus('Delete failed: ' + e.message, false); });
    };

    function scStatus(msg, ok) {
      var el = document.getElementById('sc-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : 'var(--text-muted, #8aa0b8)';
    }
    var SC_FIELDS = { 'sc-site-name': 'site_name', 'sc-tagline': 'site_tagline', 'sc-primary': 'primary_color',
      'sc-secondary': 'secondary_color', 'sc-logo': 'logo_url', 'sc-favicon': 'favicon_url',
      'sc-ga': 'google_analytics_id', 'sc-fb': 'facebook_app_id', 'sc-twitter': 'twitter_handle',
      'sc-email': 'contact_email', 'sc-phone': 'contact_phone', 'sc-copy': 'copyright_year', 'sc-hq': 'headquarters' };
    function scLoad() {
      apiGet('/zaarhub/admin/config').then(function (c) {
        Object.keys(SC_FIELDS).forEach(function (id) {
          var el = document.getElementById(id);
          if (el) el.value = (c && c[SC_FIELDS[id]]) || '';
        });
        scStatus('loaded', true);
      }).catch(function (e) { scStatus('Could not load config: ' + e.message, false); });
    }
    window.__scSave = function () {
      var body = {};
      Object.keys(SC_FIELDS).forEach(function (id) {
        var el = document.getElementById(id);
        body[SC_FIELDS[id]] = el ? el.value : '';
      });
      apiFetch('PATCH', '/zaarhub/admin/config', body).then(function () {
        showToast('Site config saved');
        scLoad();
      }).catch(function (e) { scStatus('Save failed: ' + e.message, false); });
    };

    document.addEventListener('DOMContentLoaded', function () { lpLoad(); scLoad(); });
  })();

/* folded from admin-ops.html */
(function(){

/* ============================================================================
   Multi-Directory Operator Console  (kanban t_5356f3fb)

   Every endpoint below is registered in the backend and was reachable only by
   curl — no shipped surface called it. This page is the missing operator UI:
   one card per capability, real inputs, live result. Nothing here is a mock;
   each card performs the same HTTP request a curl would.

   Body/field specs are taken from the handlers' request structs, so the forms
   send exactly the fields the backend deserialises.
   ========================================================================== */
(function () {
  var API = '/api/v1';
  var token = localStorage.getItem('md_admin_token') || null;
  var dirs = [], curDir = null, bizCache = {};

  function esc(s) {
    return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
      return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
    });
  }

  /* tenant_id on tracked_links / tag_rules / directory_events is a FOREIGN KEY to `tenants`, and
     a directory id is NOT a tenant id (they are different rows) — feeding one a directory id is a
     foreign-key 500. The operator's own JWT carries `tid`, so default every tenant field to it. */
  function sessionTenant() {
    try {
      var t = token || localStorage.getItem('md_admin_token') || '';
      var p = t.split('.')[1];
      if (!p) return '';
      p = p.replace(/-/g, '+').replace(/_/g, '/');
      var c = JSON.parse(decodeURIComponent(escape(atob(p))));
      return c.tid || c.tenant_id || '';
    } catch (e) { return ''; }
  }

  function api(method, path, body) {
    var h = { 'Content-Type': 'application/json' };
    var t = token || localStorage.getItem('md_admin_token');
    if (t) h['Authorization'] = 'Bearer ' + t;
    var o = { method: method, headers: h };
    if (body !== undefined && body !== null) o.body = JSON.stringify(body);
    return fetch(API + path, o).then(function (r) {
      if (r.status === 204) return { _status: 204 };
      return r.text().then(function (txt) {
        var data;
        try { data = JSON.parse(txt); } catch (e) { data = { _raw: txt.slice(0, 500) }; }
        /* A JSON body of null / true / false / a bare number is valid but not an object, so
           `data._status = ...` below would throw a TypeError and the card would hang. Wrap it. */
        if (data === null || typeof data !== 'object') data = { _value: data };
        data._status = r.status;
        return data;
      });
    });
  }

  /* ---------- endpoint registry ----------
     t: field type — text | num | dir | biz | plan | zone | sponsor | json | date | select
     q: true → sent as a query string parameter (GET)
     path: true → substituted into the URL template {name}, never sent in the body
  */
  var GROUPS = [
    { g: 'Admin controls (previously unwired)', items: [
      { t: 'Toggle customer survey (on/off)', m: 'POST', p: '/admin/directories/{dir}/survey/toggle', f: [
        { k: 'dir', l: 'Directory', ty: 'dir', path: true } ] },
      { t: 'List CRM pipelines', m: 'GET', p: '/crm/pipelines' },
      { t: 'Create CRM pipeline', m: 'POST', p: '/crm/pipelines', f: [
        { k: 'name', l: 'Name' },
        { k: 'directory_id', l: 'Directory', ty: 'dir' },
        { k: 'stages', l: 'Stages (JSON array)', ty: 'json', d: '["Lead","Contacted","Qualified","Closed"]' } ] },
      { t: 'Get CRM pipeline', m: 'GET', p: '/crm/pipelines/{id}', f: [
        { k: 'id', l: 'Pipeline id', ty: 'uuid', path: true } ] },
      { t: 'List trap-door pages', m: 'GET', p: '/directories/{dir}/trap-doors/pages', f: [
        { k: 'dir', l: 'Directory', ty: 'dir', path: true } ] },
      { t: 'Edit event', m: 'POST', p: '/events/{id}/edit', f: [
        { k: 'id', l: 'Event id', ty: 'uuid', path: true },
        { k: 'title', l: 'Title' },
        { k: 'description', l: 'Description' },
        { k: 'location', l: 'Location' },
        { k: 'category', l: 'Category' } ] },
    ]},
    { g: 'Content Queue', items: [
      { t: 'List queue', m: 'GET', p: '/admin/content-queue', f: [
        { k: 'page', l: 'Page', ty: 'num', q: true }, { k: 'per_page', l: 'Per page', ty: 'num', q: true } ] },
      { t: 'Add job', m: 'POST', p: '/admin/content-queue', f: [
        { k: 'queue_type', l: 'Queue type', ty: 'select', o: ['blog_post', 'social_post', 'digest'], d: 'blog_post' },
        { k: 'directory_id', l: 'Directory', ty: 'dir' },
        { k: 'keyword', l: 'Keyword' },
        { k: 'template_id', l: 'Template id (optional)', ty: 'uuid' },
        { k: 'merge_fields', l: 'Merge fields (JSON, optional)', ty: 'json' },
        { k: 'scheduled_for', l: 'Scheduled for (RFC3339)', d: '2026-09-22T10:00:00Z' } ] },
      { t: 'Update job', m: 'PUT', p: '/admin/content-queue/{id}', f: [
        { k: 'id', l: 'Queue item id', ty: 'uuid', path: true },
        { k: 'keyword', l: 'Keyword' },
        { k: 'scheduled_for', l: 'Scheduled for (RFC3339)' },
        { k: 'merge_fields', l: 'Merge fields (JSON)', ty: 'json' } ] },
      { t: 'Cancel job', m: 'DELETE', p: '/admin/content-queue/{id}', f: [
        { k: 'id', l: 'Queue item id', ty: 'uuid', path: true } ] },
      { t: 'Bulk add jobs', m: 'POST', p: '/admin/content-queue/bulk', f: [
        { k: 'jobs', l: 'Jobs (JSON array of {queue_type,directory_id,keyword,scheduled_for})', ty: 'json' } ] }
    ]},

    { g: 'Tags & Tracked Links', items: [
      { t: 'List tag rules', m: 'GET', p: '/admin/tag-rules', f: [
        { k: 'tenant_id', l: 'Tenant', ty: 'tenant', q: true },
        { k: 'tag_id', l: 'Tag id', ty: 'uuid', q: true },
        { k: 'trigger_type', l: 'Trigger', ty: 'select', o: ['tag_applied', 'tag_removed', 'workflow_completed'], q: true },
        { k: 'action_type', l: 'Action', ty: 'select', o: ['add_tag', 'remove_tag', 'send_email', 'send_sms', 'webhook', 'pipeline_move', 'scoring_update'], q: true },
        { k: 'is_active', l: 'Active', ty: 'bool', q: true } ] },
      { t: 'Create tag rule', m: 'POST', p: '/admin/tag-rules', f: [
        { k: 'tenant_id', l: 'Tenant', ty: 'tenant' },
        { k: 'name', l: 'Rule name' },
        { k: 'tag_id', l: 'Tag id', ty: 'uuid' },
        { k: 'trigger_type', l: 'Trigger', ty: 'select', o: ['tag_applied', 'tag_removed', 'workflow_completed'], d: 'tag_applied' },
        { k: 'action_type', l: 'Action', ty: 'select', o: ['add_tag', 'remove_tag', 'send_email', 'send_sms', 'webhook', 'pipeline_move', 'scoring_update'], d: 'add_tag' },
        { k: 'action_config', l: 'Action config (JSON, optional)', ty: 'json' },
        { k: 'is_active', l: 'Active', ty: 'bool', d: 'true' } ] },
      { t: 'Update tag rule', m: 'PUT', p: '/admin/tag-rules/{id}', f: [
        { k: 'id', l: 'Rule id', ty: 'uuid', path: true },
        { k: 'name', l: 'Rule name' },
        { k: 'trigger_type', l: 'Trigger' },
        { k: 'action_type', l: 'Action' },
        { k: 'action_config', l: 'Action config (JSON)', ty: 'json' },
        { k: 'is_active', l: 'Active', ty: 'bool', d: 'true' } ] },
      { t: 'Delete tag rule', m: 'DELETE', p: '/admin/tag-rules/{id}', f: [
        { k: 'id', l: 'Rule id', ty: 'uuid', path: true } ] },
      { t: 'Execute rules for a contact', m: 'POST', p: '/admin/tag-rules/execute', f: [
        { k: 'tenant_id', l: 'Tenant', ty: 'tenant' },
        { k: 'tag_id', l: 'Tag id', ty: 'uuid' },
        { k: 'trigger_type', l: 'Trigger' },
        { k: 'contact_id', l: 'Contact id (optional)', ty: 'uuid' } ] },
      { t: 'List tracked links', m: 'GET', p: '/admin/tracked-links', f: [
        { k: 'tenant_id', l: 'Tenant', ty: 'tenant', q: true },
        { k: 'search', l: 'Search name / url / short code', q: true } ] },
      { t: 'Create tracked link', m: 'POST', p: '/admin/tracked-links', f: [
        { k: 'tenant_id', l: 'Tenant', ty: 'tenant' },
        { k: 'name', l: 'Link name' },
        { k: 'url', l: 'Destination URL' },
        { k: 'utm_source', l: 'utm_source' }, { k: 'utm_medium', l: 'utm_medium' },
        { k: 'utm_campaign', l: 'utm_campaign' } ] },
      { t: 'Update tracked link', m: 'PUT', p: '/admin/tracked-links/{id}', f: [
        { k: 'id', l: 'Link id', ty: 'uuid', path: true },
        { k: 'name', l: 'Link name' }, { k: 'url', l: 'Destination URL' },
        { k: 'is_active', l: 'Active', ty: 'bool', d: 'true' } ] },
      { t: 'Delete tracked link', m: 'DELETE', p: '/admin/tracked-links/{id}', f: [
        { k: 'id', l: 'Link id', ty: 'uuid', path: true } ] },
      { t: 'Bulk create links', m: 'POST', p: '/admin/tracked-links/bulk', f: [
        { k: 'links', l: 'Links (JSON array of {tenant_id,name,url})', ty: 'json' } ] },
      { t: 'Link click stats', m: 'GET', p: '/admin/tracked-links/stats/{id}', f: [
        { k: 'id', l: 'Link id', ty: 'uuid', path: true } ] },
      { t: 'Cross-platform tag sync', m: 'POST', p: '/admin/tag-sync', f: [
        { k: 'event', l: 'Event name' },
        { k: 'tenant_id', l: 'Tenant', ty: 'tenant' },
        { k: 'tag_id', l: 'Tag id', ty: 'uuid' },
        { k: 'payload', l: 'Payload (JSON)', ty: 'json' } ] }
    ]},

    { g: 'Event Providers', items: [
      { t: 'List providers for a directory', m: 'GET', p: '/admin/directories/{dir}/event-providers', f: [
        { k: 'dir', l: 'Directory', ty: 'dir', path: true } ] },
      { t: 'Update provider', m: 'PUT', p: '/admin/directories/{dir}/event-providers/{id}', f: [
        { k: 'dir', l: 'Directory', ty: 'dir', path: true },
        { k: 'id', l: 'Provider id', ty: 'uuid', path: true },
        { k: 'api_key', l: 'API key' }, { k: 'city', l: 'City' },
        { k: 'radius_miles', l: 'Radius (miles)', ty: 'num' },
        { k: 'is_active', l: 'Active', ty: 'bool', d: 'true' } ] },
      { t: 'Delete provider', m: 'DELETE', p: '/admin/directories/{dir}/event-providers/{id}', f: [
        { k: 'dir', l: 'Directory', ty: 'dir', path: true },
        { k: 'id', l: 'Provider id', ty: 'uuid', path: true } ] },
      { t: 'Sync one provider now', m: 'POST', p: '/admin/event-providers/{id}/sync', f: [
        { k: 'id', l: 'Provider id', ty: 'uuid', path: true } ] },
      { t: 'Provider sync status', m: 'GET', p: '/admin/event-providers/{id}/sync-status', f: [
        { k: 'id', l: 'Provider id', ty: 'uuid', path: true } ] }
    ]},

    { g: 'City Requests', items: [
      { t: 'Requests for a directory', m: 'GET', p: '/admin/directories/{dir}/city-requests', f: [
        { k: 'dir', l: 'Directory', ty: 'dir', path: true } ] },
      { t: 'Mark a request added', m: 'POST', p: '/admin/directories/{dir}/city-requests/{id}/mark-added', f: [
        { k: 'dir', l: 'Directory', ty: 'dir', path: true },
        { k: 'id', l: 'City request id', ty: 'uuid', path: true } ] },
      { t: 'All city requests (public votes)', m: 'GET', p: '/city-requests' }
    ]},

    { g: 'Approvals & Verifications', items: [
      { t: 'List approvals', m: 'GET', p: '/approvals', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir', q: true },
        { k: 'status', l: 'Status', q: true } ] },
      { t: 'Set approval status', m: 'PUT', p: '/approvals/{id}/status', f: [
        { k: 'id', l: 'Approval id', ty: 'uuid', path: true },
        { k: 'status', l: 'Status', ty: 'select', o: ['approved', 'rejected', 'pending'], d: 'approved' },
        { k: 'notes', l: 'Notes' } ] },
      { t: 'List verifications', m: 'GET', p: '/verifications', f: [
        { k: 'business_id', l: 'Business', ty: 'biz', q: true },
        { k: 'status', l: 'Status', q: true } ] },
      { t: 'Verifications for one business', m: 'GET', p: '/businesses/{biz}/verifications', f: [
        { k: 'biz', l: 'Business', ty: 'biz', path: true } ] },
      { t: 'Get verification', m: 'GET', p: '/verifications/{id}', f: [
        { k: 'id', l: 'Verification id', ty: 'uuid', path: true } ] },
      { t: 'Create verification', m: 'POST', p: '/verifications', f: [
        { k: 'business_id', l: 'Business', ty: 'biz' },
        { k: 'directory_id', l: 'Directory', ty: 'dir' },
        { k: 'method', l: 'Method (phone, postcard, document…)' },
        { k: 'notes', l: 'Notes' } ] },
      { t: 'Update verification', m: 'PUT', p: '/verifications/{id}', f: [
        { k: 'id', l: 'Verification id', ty: 'uuid', path: true },
        { k: 'status', l: 'Status' },
        { k: 'notes', l: 'Notes' } ] }
    ]},

    { g: 'Call Logs & Numbers', items: [
      { t: 'List call logs', m: 'GET', p: '/call-logs', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir', q: true },
        { k: 'business_id', l: 'Business', ty: 'biz', q: true },
        { k: 'lead_status', l: 'Lead status', q: true } ] },
      { t: 'Get call log', m: 'GET', p: '/call-logs/{id}', f: [
        { k: 'id', l: 'Call log id', ty: 'uuid', path: true } ] },
      { t: 'Call logs for a business', m: 'GET', p: '/businesses/{biz}/call-logs', f: [
        { k: 'biz', l: 'Business', ty: 'biz', path: true } ] },
      { t: 'Call logs for a directory', m: 'GET', p: '/directories/{dir}/call-logs', f: [
        { k: 'dir', l: 'Directory', ty: 'dir', path: true } ] },
      { t: 'Assign / update lead', m: 'PUT', p: '/call-logs/{id}/lead', f: [
        { k: 'id', l: 'Call log id', ty: 'uuid', path: true },
        { k: 'lead_name', l: 'Lead name' }, { k: 'lead_email', l: 'Lead email' },
        { k: 'lead_status', l: 'Lead status' }, { k: 'lead_notes', l: 'Notes' } ] },
      { t: 'List phone numbers', m: 'GET', p: '/phone-numbers' },
      { t: 'Get phone number', m: 'GET', p: '/phone-numbers/{id}', f: [
        { k: 'id', l: 'Phone number id', ty: 'uuid', path: true } ] },
      { t: 'Provision phone number', m: 'POST', p: '/phone-numbers/{id}/provision', f: [
        { k: 'id', l: 'Phone number id', ty: 'uuid', path: true },
        { k: 'provider', l: 'Provider (twilio…)' },
        { k: 'area_code', l: 'Area code' } ] }
    ]},

    { g: 'Directory Events & Schedules', items: [
      { t: 'Recent directory events', m: 'GET', p: '/directory-events', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir', q: true },
        { k: 'limit', l: 'Limit', ty: 'num', q: true } ] },
      { t: 'Unprocessed events', m: 'GET', p: '/directory-events/unprocessed', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir', q: true } ] },
      { t: 'Process an event', m: 'POST', p: '/directory-events/{id}/process', f: [
        { k: 'id', l: 'Event id', ty: 'uuid', path: true } ] },
      { t: 'Emit event', m: 'POST', p: '/directory-events', f: [
        { k: 'event_type', l: 'Event type' },
        { k: 'entity_type', l: 'Entity type' },
        { k: 'entity_id', l: 'Entity id', ty: 'uuid' },
        { k: 'directory_id', l: 'Directory', ty: 'dir' },
        { k: 'data', l: 'Data (JSON)', ty: 'json' } ] },
      { t: 'Event attendees', m: 'GET', p: '/events/{id}/attendees', f: [
        { k: 'id', l: 'Event id', ty: 'uuid', path: true } ] },
      { t: 'List ad schedules', m: 'GET', p: '/schedules', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir', q: true } ] },
      { t: 'Create ad schedule', m: 'POST', p: '/schedules', f: [
        { k: 'ad_zone_id', l: 'Ad zone', ty: 'zone' },
        { k: 'sponsor_id', l: 'Sponsor id', ty: 'uuid' },
        { k: 'creative_id', l: 'Creative id', ty: 'uuid' },
        { k: 'start_date', l: 'Start (RFC3339)', d: '2026-10-01T00:00:00Z' },
        { k: 'end_date', l: 'End (RFC3339)', d: '2026-11-01T00:00:00Z' } ] },
      { t: 'Update ad schedule', m: 'PUT', p: '/schedules/{id}', f: [
        { k: 'id', l: 'Schedule id', ty: 'uuid', path: true },
        { k: 'start_date', l: 'Start (RFC3339)' }, { k: 'end_date', l: 'End (RFC3339)' },
        { k: 'status', l: 'Status' } ] },
      { t: 'Delete ad schedule', m: 'DELETE', p: '/schedules/{id}', f: [
        { k: 'id', l: 'Schedule id', ty: 'uuid', path: true } ] }
    ]},

    { g: 'Category Requests', items: [
      { t: 'List category requests', m: 'GET', p: '/category-requests', f: [
        { k: 'status', l: 'Status (defaults to pending)', q: true },
        { k: 'business_id', l: 'Business', ty: 'biz', q: true } ] },
      { t: 'Business asks for a category', m: 'POST', p: '/businesses/{biz}/category-requests', f: [
        { k: 'biz', l: 'Business', ty: 'biz', path: true },
        { k: 'category_id', l: 'Category id', ty: 'uuid' },
        { k: 'notes', l: 'Notes' } ] },
      { t: 'Deny a category request', m: 'POST', p: '/category-requests/{id}/deny', f: [
        { k: 'id', l: 'Request id', ty: 'uuid', path: true } ] }
    ]},

    { g: 'Monetisation', items: [
      { t: 'Subscription plans', m: 'GET', p: '/subscription-plans' },
      { t: 'Upgrade a business', m: 'POST', p: '/subscriptions/upgrade', f: [
        { k: 'business_id', l: 'Business', ty: 'biz' },
        { k: 'plan_id', l: 'Plan', ty: 'plan' },
        { k: 'billing_cycle', l: 'Billing cycle', ty: 'select', o: ['monthly', 'annual'], d: 'monthly' } ] },
      { t: 'Downgrade a business', m: 'POST', p: '/subscriptions/downgrade', f: [
        { k: 'business_id', l: 'Business', ty: 'biz' },
        { k: 'plan_id', l: 'Plan (optional)', ty: 'plan' } ] },
      { t: 'Directory earnings', m: 'GET', p: '/earnings/{dir}', f: [
        { k: 'dir', l: 'Directory', ty: 'dir', path: true } ] },
      { t: 'Sponsor creatives', m: 'GET', p: '/sponsors/{id}/creatives', f: [
        { k: 'id', l: 'Sponsor id', ty: 'uuid', path: true } ] },
      { t: 'Add sponsor creative', m: 'POST', p: '/sponsors/{id}/creatives', f: [
        { k: 'id', l: 'Sponsor id', ty: 'uuid', path: true },
        { k: 'name', l: 'Creative name' }, { k: 'image_url', l: 'Image URL' },
        { k: 'target_url', l: 'Click-through URL' },
        { k: 'width', l: 'Width', ty: 'num', d: '300' }, { k: 'height', l: 'Height', ty: 'num', d: '250' } ] },
      { t: 'List ad zones', m: 'GET', p: '/ad-zones', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir', q: true } ] },
      { t: 'Demand curve', m: 'GET', p: '/analytics/demand-curve', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir', q: true },
        { k: 'city', l: 'City', q: true },
        { k: 'category', l: 'Category (name, slug or id)', q: true },
        { k: 'days', l: 'Days', ty: 'num', d: '90', q: true } ] },
      { t: 'Checkout sessions', m: 'GET', p: '/checkout/sessions' },
      { t: 'Start a checkout', m: 'POST', p: '/checkout/create', f: [
        { k: 'provider_type', l: 'Payment provider', ty: 'select', o: ['stripe', 'paypal'], d: 'stripe' },
        { k: 'purchasable_type', l: 'What is being bought', ty: 'select',
          o: ['plan_subscription', 'sponsored_listing', 'ad_zone', 'credits'], d: 'plan_subscription' },
        { k: 'purchasable_id', l: 'Item id', ty: 'uuid' },
        { k: 'amount', l: 'Amount', ty: 'num', d: '10' },
        { k: 'currency', l: 'Currency', d: 'USD' } ] },
      { t: 'Payment providers', m: 'GET', p: '/payment-providers' },
      { t: 'Remove a payment provider', m: 'DELETE', p: '/payment-providers/{provider_type}', f: [
        { k: 'provider_type', l: 'Provider type (stripe, paypal…)', d: 'stripe', path: true } ] }
    ]},

    { g: 'Content & Blog QA', items: [
      { t: 'Generated keywords', m: 'GET', p: '/blog-qa/keywords', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir', q: true },
        { k: 'page', l: 'Page', ty: 'num', q: true } ] },
      { t: 'Fetch keywords (provider)', m: 'POST', p: '/blog-qa/fetch-keywords', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir' },
        { k: 'seed_keywords', l: 'Seed keywords (JSON array)', ty: 'json', d: '["plumber"]' },
        { k: 'source', l: 'Source', d: 'dataforseo' } ] },
      { t: 'Generate posts', m: 'POST', p: '/blog-qa/generate-posts', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir' },
        { k: 'count', l: 'Count', ty: 'num', d: '1' } ] },
      { t: 'Generate digest', m: 'POST', p: '/blog-qa/generate-digest', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir' } ] },
      { t: 'Send digest', m: 'POST', p: '/blog-qa/send-digest', f: [
        { k: 'digest_id', l: 'Digest id', ty: 'uuid' } ] },
      { t: 'Schedule weekly posts', m: 'POST', p: '/blog-qa/schedule-weekly', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir' },
        { k: 'day_of_week', l: 'Day', ty: 'select', o: ['monday', 'tuesday', 'wednesday', 'thursday', 'friday', 'saturday', 'sunday'], d: 'monday' },
        { k: 'hour', l: 'Hour (0-23)', ty: 'num', d: '9' },
        { k: 'posts_per_week', l: 'Posts per week', ty: 'num', d: '1' } ] },
      { t: 'Search posts & keywords', m: 'GET', p: '/blog-qa/search-all', f: [
        { k: 'q', l: 'Search term', q: true } ] },
      { t: 'Filter options', m: 'GET', p: '/categories/filter-options' },
      { t: 'Trap-door factors', m: 'GET', p: '/directories/{dir}/trap-doors/available-factors', f: [
        { k: 'dir', l: 'Directory', ty: 'dir', path: true } ] },
      { t: 'Generate trap-door pages', m: 'POST', p: '/directories/{dir}/trap-doors/scheduled-generate', f: [
        { k: 'dir', l: 'Directory', ty: 'dir', path: true } ] },
      { t: 'Blog schema for a post', m: 'POST', p: '/blog/schema/generate/{id}', f: [
        { k: 'id', l: 'Blog post id', ty: 'uuid', path: true } ] },
      { t: 'Remove internal link', m: 'DELETE', p: '/blog/internal-links/{post}/{target}', f: [
        { k: 'post', l: 'Post id', ty: 'uuid', path: true },
        { k: 'target', l: 'Target post id', ty: 'uuid', path: true } ] }
    ]},

    { g: 'Integrations & Data', items: [
      { t: 'Integration configs', m: 'GET', p: '/integration-configs' },
      { t: 'Get provider config', m: 'GET', p: '/integration-configs/{provider}', f: [
        { k: 'provider', l: 'Provider', path: true } ] },
      { t: 'Save provider config', m: 'POST', p: '/integration-configs', f: [
        { k: 'provider', l: 'Provider' },
        { k: 'config', l: 'Config (JSON)', ty: 'json' },
        { k: 'is_active', l: 'Active', ty: 'bool', d: 'true' } ] },
      { t: 'Delete provider config', m: 'DELETE', p: '/integration-configs/{provider}', f: [
        { k: 'provider', l: 'Provider', path: true } ] },
      { t: 'Push lead to CoreSwift', m: 'POST', p: '/integrations/coreswift/push', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir' },
        { k: 'email', l: 'Email' }, { k: 'phone', l: 'Phone' },
        { k: 'name', l: 'Name' }, { k: 'company', l: 'Company' } ] },
      { t: 'Ingest lead pipeline item', m: 'POST', p: '/pipeline/ingest', f: [
        { k: 'source', l: 'Source' }, { k: 'directory_id', l: 'Directory', ty: 'dir' },
        { k: 'email', l: 'Email' }, { k: 'name', l: 'Name' } ] },
      { t: 'Portfolio sync', m: 'POST', p: '/portfolio/sync' },
      { t: 'Places autocomplete', m: 'GET', p: '/places/autocomplete', f: [
        { k: 'input', l: 'Input', d: 'pizza', q: true } ] },
      { t: 'ZaarHub activity feed', m: 'GET', p: '/zaarhub/activity', f: [
        { k: 'limit', l: 'Limit', ty: 'num', q: true } ] },
      { t: 'Visitor claims', m: 'GET', p: '/zaarhub/claims/{visitor}', f: [
        { k: 'visitor', l: 'Visitor account id', ty: 'uuid', path: true } ] }
    ]},

    { g: 'B2B & Supplier', items: [
      { t: 'List co-op groups', m: 'GET', p: '/b2b/co-op/groups' },
      { t: 'My co-op groups', m: 'GET', p: '/b2b/co-op/my-groups' },
      { t: 'Co-op group detail', m: 'GET', p: '/b2b/co-op/groups/{id}', f: [
        { k: 'id', l: 'Group id', ty: 'uuid', path: true } ] },
      { t: 'Join co-op group', m: 'POST', p: '/b2b/co-op/groups/{id}/join', f: [
        { k: 'id', l: 'Group id', ty: 'uuid', path: true } ] },
      { t: 'Commit to a co-op deal', m: 'POST', p: '/b2b/co-op/deals/{id}/commit', f: [
        { k: 'id', l: 'Deal id', ty: 'uuid', path: true },
        { k: 'quantity', l: 'Quantity', ty: 'num', d: '1' } ] },
      { t: 'Post a B2B lead', m: 'POST', p: '/b2b/leads', f: [
        { k: 'title', l: 'Title' }, { k: 'description', l: 'Description' },
        { k: 'category', l: 'Category' }, { k: 'budget', l: 'Budget', ty: 'num' } ] },
      { t: 'Feature a supplier product', m: 'PUT', p: '/supplier/featured-product', f: [
        { k: 'product_id', l: 'Product id', ty: 'uuid' },
        { k: 'cta_text', l: 'Call-to-action text', d: 'Shop now' } ] }
    ]},

    { g: 'Members & Visitors', items: [
      { t: 'List members (visitor accounts)', m: 'GET', p: '/members' }
    ]},

    { g: 'Reports & Diagnostics', items: [
      { t: 'Platform report stats', m: 'GET', p: '/admin/reports/stats', f: [
        { k: 'directory_id', l: 'Directory (blank = all)', ty: 'dir', q: true } ] },
      { t: 'Call log stats', m: 'GET', p: '/call-logs/stats' },
      { t: 'Subfolder slug clashes', m: 'GET', p: '/seo/subfolder-clashes' },
      { t: 'Entity export kinds', m: 'GET', p: '/export/entity/kinds' },
      { t: 'Feature access for a business', m: 'GET', p: '/subscriptions/features', f: [
        { k: 'business_id', l: 'Business', ty: 'biz', q: true } ] },
      { t: 'CoreSwift sync kinds', m: 'GET', p: '/integrations/coreswift/sync/kinds' },
      { t: 'CoreSwift pick-lists (lists)', m: 'GET', p: '/integrations/coreswift/lists' },
      { t: 'CoreSwift connection check', m: 'GET', p: '/connected-services/coreswift/check' },
      { t: 'Verify a service key', m: 'POST', p: '/connected-services/verify', f: [
        { k: 'service', l: 'Service', ty: 'select', o: ['coreswift'], d: 'coreswift' },
        { k: 'api_key', l: 'API key (optional)' } ] }
    ]},

    { g: 'Data Enrichment & Intake', items: [
      { t: 'Enrichment log', m: 'GET', p: '/enrich/logs' },
      { t: 'Enrich a business', m: 'POST', p: '/enrich/business', f: [
        { k: 'business_id', l: 'Business', ty: 'biz' },
        { k: 'directory_id', l: 'Directory (optional)', ty: 'dir' },
        { k: 'source', l: 'Source (yelp, google_places…)', d: 'yelp' } ] },
      { t: 'Yelp business details', m: 'GET', p: '/yelp/details', f: [
        { k: 'yelp_id', l: 'Yelp business id' },
        { k: 'directory_id', l: 'Directory (optional)', ty: 'dir', q: true } ] },
      { t: 'Scrape Google Places', m: 'POST', p: '/scraper/google-places', f: [
        { k: 'source', l: 'Source', d: 'google_places' },
        { k: 'directory_id', l: 'Directory (optional)', ty: 'dir' },
        { k: 'location', l: 'Location (city, ST)' },
        { k: 'query', l: 'Query / category' },
        { k: 'max_results', l: 'Max results', ty: 'num', d: '20' } ] },
      { t: 'Import businesses from a source', m: 'POST', p: '/scraper/import', f: [
        { k: 'source', l: 'Source', ty: 'select', o: ['google_places', 'brightlocal', 'yext', 'uberall', 'chamber', 'nextdoor', 'yellowpages', 'manta'], d: 'google_places' },
        { k: 'business_type', l: 'Business type', ty: 'select', o: ['business', 'supplier'], d: 'business' },
        { k: 'location', l: 'Location' },
        { k: 'keyword', l: 'Keyword (optional)' },
        { k: 'directory_id', l: 'Directory (optional)', ty: 'dir' },
        { k: 'max_results', l: 'Max results', ty: 'num', d: '20' },
        { k: 'auto_import', l: 'Auto-import', ty: 'bool', d: 'false' } ] },
      { t: 'Populate a category from Google Places', m: 'POST', p: '/scraper/populate-category', f: [
        { k: 'directory_id', l: 'Directory (uuid or slug)', ty: 'dir' },
        { k: 'category_id', l: 'Category (uuid or slug)' },
        { k: 'location', l: 'Location (city, ST)' },
        { k: 'query', l: 'Query override (optional)' },
        { k: 'max_results', l: 'Max results', ty: 'num', d: '20' } ] }
    ]},

    { g: 'Content Research', items: [
      { t: 'Preview bulk research', m: 'POST', p: '/research/bulk/preview', f: [
        { k: 'topics', l: 'Topics (JSON array of {name,keywords})', ty: 'json', d: '[{"name":"Roof repair","keywords":["roof leak"]}]' },
        { k: 'cities', l: 'Cities (JSON array)', ty: 'json', d: '["Tampa"]' },
        { k: 'directory_id', l: 'Directory (optional)', ty: 'dir' } ] },
      { t: 'Run bulk research', m: 'POST', p: '/research/bulk', f: [
        { k: 'topics', l: 'Topics (JSON array of {name,keywords})', ty: 'json', d: '[{"name":"Roof repair","keywords":["roof leak"]}]' },
        { k: 'cities', l: 'Cities (JSON array)', ty: 'json', d: '["Tampa"]' },
        { k: 'directory_id', l: 'Directory (optional)', ty: 'dir' },
        { k: 'sources', l: 'Sources (JSON array, optional)', ty: 'json' } ] }
    ]},

    { g: 'Notifications, Tier & Bulk', items: [
      { t: 'List directory notifications', m: 'GET', p: '/monetization/notifications', f: [
        { k: 'directory_id', l: 'Directory (optional)', ty: 'dir', q: true } ] },
      { t: 'Create a notification', m: 'POST', p: '/monetization/notifications', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir' },
        { k: 'message', l: 'Message' },
        { k: 'link_text', l: 'Link text (optional)' },
        { k: 'link_url', l: 'Link URL (optional)' },
        { k: 'notification_type', l: 'Type (info, promo…)', d: 'info' },
        { k: 'is_active', l: 'Active', ty: 'bool', d: 'true' },
        { k: 'starts_at', l: 'Starts at (RFC3339, optional)' },
        { k: 'expires_at', l: 'Expires at (RFC3339, optional)' } ] },
      { t: 'Update a notification', m: 'PUT', p: '/monetization/notifications/{id}', f: [
        { k: 'id', l: 'Notification id', ty: 'uuid', path: true },
        { k: 'message', l: 'Message (optional)' },
        { k: 'is_active', l: 'Active (optional)', ty: 'bool', d: 'true' } ] },
      { t: 'Delete a notification', m: 'DELETE', p: '/monetization/notifications/{id}', f: [
        { k: 'id', l: 'Notification id', ty: 'uuid', path: true } ] },
      { t: 'Directory tier by slug', m: 'GET', p: '/monetization/directories/{slug}/tier', f: [
        { k: 'slug', l: 'Directory slug', path: true, d: 'tampa' } ] },
      { t: 'Sponsored listings for a directory', m: 'GET', p: '/monetization/directories/{slug}/sponsored-listings', f: [
        { k: 'slug', l: 'Directory slug', path: true, d: 'tampa' } ] },
      { t: 'Bulk-assign categories', m: 'POST', p: '/businesses/bulk/categories', f: [
        { k: 'business_ids', l: 'Business ids (JSON array)', ty: 'json', d: '[]' },
        { k: 'category_ids', l: 'Category ids (JSON array)', ty: 'json', d: '[]' },
        { k: 'mode', l: 'Mode', ty: 'select', o: ['append', 'replace'], d: 'append' } ] },
      { t: 'Expire stale redemptions', m: 'POST', p: '/deals/redemptions/expire', f: [
        { k: 'days', l: 'Older than (days)', ty: 'num', d: '30', q: true } ] }
    ]},
    /* The answer-first article helper had NO control here even though the operator guide
       (guide.html) documents it, and the `category` it accepts was silently ignored — an
       operator asking for one category got every business in the directory back. */
    { g: 'Answer-First Articles', items: [
      { t: 'Suggest competitors', m: 'POST', p: '/admin/articles/suggest-competitors', f: [
        { k: 'directory_id', l: 'Directory', ty: 'dir' },
        { k: 'business_name', l: 'Business name (optional)' },
        { k: 'city', l: 'City (optional)' },
        { k: 'state', l: 'State (optional)' },
        { k: 'category', l: 'Only this category (optional)' } ] }
    ]}
  ];

  /* ---------- lookups for selects ---------- */
  var LOOKUPS = { plan: [], zone: [] };

  function loadDirectories() {
    return api('GET', '/directories').then(function (d) {
      dirs = d.data || d || [];
      if (!Array.isArray(dirs)) dirs = [];
      var sel = document.getElementById('dir-sel');
      sel.innerHTML = dirs.map(function (x) {
        return '<option value="' + esc(x.id) + '">' + esc(x.name || x.slug) + '</option>';
      }).join('');
      var saved = localStorage.getItem('md_ops_dir');
      if (saved && dirs.some(function (x) { return x.id === saved; })) sel.value = saved;
      curDir = sel.value;
      sel.addEventListener('change', function () {
        curDir = sel.value;
        localStorage.setItem('md_ops_dir', curDir);
        render();
        loadBiz();
      });
    }).catch(function () {});
  }

  function loadLookups() {
    return Promise.all([
      api('GET', '/subscription-plans').then(function (d) { LOOKUPS.plan = d.plans || d.data || []; }).catch(function () {}),
      api('GET', '/ad-zones').then(function (d) { LOOKUPS.zone = Array.isArray(d) ? d : (d.data || []); }).catch(function () {})
    ]);
  }

  function dirSlug(id) {
    var m = dirs.filter(function (x) { return x.id === id; })[0];
    return m ? m.slug : null;
  }

  function loadBiz() {
    var slug = dirSlug(curDir);
    if (!slug) return Promise.resolve([]);
    var fill = function (list) {
      var dl = document.getElementById('biz-list');
      if (dl) {
        dl.innerHTML = list.slice(0, 300).map(function (b) {
          return '<option value="' + esc(b.id) + '">' + esc((b.name || '') + (b.city ? ' — ' + b.city : '')) + '</option>';
        }).join('');
      }
      return list;
    };
    if (bizCache[slug]) return Promise.resolve(fill(bizCache[slug]));
    return api('GET', '/directories/' + encodeURIComponent(slug) + '/businesses?per_page=100')
      .then(function (d) {
        var list = d.businesses || d.data || (Array.isArray(d) ? d : []);
        bizCache[slug] = Array.isArray(list) ? list : [];
        return fill(bizCache[slug]);
      }).catch(function () { return []; });
  }

  /* ---------- rendering ---------- */
  var active = 0;

  function fieldHtml(f, idx) {
    var id = 'f' + idx + '_' + f.k;
    var h = '<label for="' + id + '">' + esc(f.l || f.k) + '</label>';
    if (f.ty === 'select') {
      h += '<select id="' + id + '" data-k="' + esc(f.k) + '" data-ty="select"' +
           (f.path ? ' data-path="1"' : '') + (f.q ? ' data-q="1"' : '') + '>' +
           (f.o || []).map(function (o) {
             return '<option value="' + esc(o) + '"' + (o === f.d ? ' selected' : '') + '>' + esc(o) + '</option>';
           }).join('') + '</select>';
    } else if (f.ty === 'dir') {
      h += '<select id="' + id + '" data-k="' + esc(f.k) + '" data-ty="dir"' +
           (f.path ? ' data-path="1"' : '') + (f.q ? ' data-q="1"' : '') + '>' +
           dirs.map(function (x) {
             var on = (curDir === x.id) ? ' selected' : '';
             return '<option value="' + esc(x.id) + '"' + on + '>' + esc(x.name || x.slug) + '</option>';
           }).join('') + '</select>';
    } else if (f.ty === 'biz') {
      h += '<input id="' + id + '" data-k="' + esc(f.k) + '" data-ty="biz" list="biz-list"' +
           (f.path ? ' data-path="1"' : '') + (f.q ? ' data-q="1"' : '') +
           ' placeholder="business uuid (datalist shows names for the selected directory)">';
    } else if (f.ty === 'plan') {
      h += '<select id="' + id + '" data-k="' + esc(f.k) + '" data-ty="plan"' + (f.path ? ' data-path="1"' : '') + '>' +
           LOOKUPS.plan.map(function (p) {
             return '<option value="' + esc(p.id) + '">' + esc(p.name || p.slug) + '</option>';
           }).join('') + '</select>';
    } else if (f.ty === 'zone') {
      h += '<select id="' + id + '" data-k="' + esc(f.k) + '" data-ty="zone"' + (f.path ? ' data-path="1"' : '') + '>' +
           LOOKUPS.zone.map(function (z) {
             return '<option value="' + esc(z.id) + '">' + esc(z.name || z.zone_name || z.id) + '</option>';
           }).join('') + '</select>';
    } else if (f.ty === 'tenant') {
      h += '<input id="' + id + '" data-k="' + esc(f.k) + '" data-ty="text"' +
           (f.path ? ' data-path="1"' : '') + (f.q ? ' data-q="1"' : '') +
           ' value="' + esc(sessionTenant()) + '">';
    } else if (f.ty === 'json') {
      h += '<textarea id="' + id + '" data-k="' + esc(f.k) + '" data-ty="json">' + esc(f.d || '') + '</textarea>';
    } else if (f.ty === 'bool') {
      /* A real boolean: the backend deserialises Option<bool>/bool and rejects the string "true"
         with a 422, so send a JSON boolean, never the select's string value. */
      h += '<select id="' + id + '" data-k="' + esc(f.k) + '" data-ty="bool"' +
           (f.path ? ' data-path="1"' : '') + (f.q ? ' data-q="1"' : '') + '>' +
           '<option value="true"' + (f.d === 'false' ? '' : ' selected') + '>true</option>' +
           '<option value="false"' + (f.d === 'false' ? ' selected' : '') + '>false</option></select>';
    } else {
      h += '<input id="' + id + '" data-k="' + esc(f.k) + '" data-ty="' + esc(f.ty || 'text') + '"' +
           (f.path ? ' data-path="1"' : '') + (f.q ? ' data-q="1"' : '') +
           ' value="' + esc(f.d || '') + '">';
    }
    return h;
  }

  function render() {
    document.getElementById('nav').innerHTML = GROUPS.map(function (gr, i) {
      return '<a href="#" data-i="' + i + '" class="' + (i === active ? 'on' : '') + '">' + esc(gr.g) + '</a>';
    }).join('');
    var gr = GROUPS[active];
    var html = '<datalist id="biz-list"></datalist>' +
      '<h2 style="margin-top:0;font-size:16px">' + esc(gr.g) + '</h2>' +
      '<p class="hint">Each card calls the live backend with the session you signed in with. ' +
      'Earlier these routes were registered but no screen called them.</p>';
    gr.items.forEach(function (it, i) {
      var fid = 'c_' + active + '_' + i;
      html += '<div class="card" id="' + fid + '">' +
        '<h3>' + esc(it.t) + '</h3>' +
        '<div class="ep">' + esc(it.m) + ' ' + esc(API + it.p) + '</div>' +
        (it.f ? it.f.map(function (f, j) { return fieldHtml(f, active + '_' + i + '_' + j); }).join('') : '') +
        '<button class="run" data-i="' + i + '">Run</button>' +
        '<span class="status"></span><div class="out"></div></div>';
    });
    document.getElementById('pane').innerHTML = html;
  }

  function outHtml(d) {
    var st = d._status;
    var rows = Array.isArray(d) ? d :
      (d && Array.isArray(d.data) ? d.data :
        (d && Array.isArray(d.items) ? d.items :
          (d && Array.isArray(d.sessions) ? d.sessions :
            (d && Array.isArray(d.providers) ? d.providers : null))));
    if (!rows) return '<pre>' + esc(JSON.stringify(d, null, 2)) + '</pre>';
    if (!rows.length) return '<div class="hint">0 rows</div>';
    var keys = Object.keys(rows[0]).slice(0, 12);
    return '<table><thead><tr>' + keys.map(function (k) { return '<th>' + esc(k) + '</th>'; }).join('') +
      '</tr></thead><tbody>' + rows.slice(0, 50).map(function (r) {
        return '<tr>' + keys.map(function (k) {
          var v = r[k];
          return '<td>' + esc(typeof v === 'object' ? JSON.stringify(v) : v) + '</td>';
        }).join('') + '</tr>';
      }).join('') + '</tbody></table>';
  }

  function collect(card) {
    var els = card.querySelectorAll('[data-k]');
    var path = {}, query = {}, body = {}, bad = null;
    for (var i = 0; i < els.length; i++) {
      var el = els[i], k = el.getAttribute('data-k'), ty = el.getAttribute('data-ty');
      var v = el.value;
      if (v === '' || v == null) continue;
      if (ty === 'json') {
        try { v = JSON.parse(v); } catch (e) { bad = 'Invalid JSON in ' + k + ': ' + e.message; continue; }
      } else if (ty === 'num') {
        v = Number(v);
      } else if (ty === 'bool') {
        v = (v === 'true' || v === '1' || v === true);
      }
      if (el.getAttribute('data-path')) path[k] = v;
      else if (el.getAttribute('data-q')) query[k] = v;
      else body[k] = v;
    }
    return { path: path, query: query, body: body, bad: bad };
  }

  function run(card, it) {
    var stEl = card.querySelector('.status'), outEl = card.querySelector('.out');
    var got = collect(card);
    if (got.bad) { stEl.className = 'status bad'; stEl.textContent = got.bad; return; }
    var url = it.p.replace(/\{(\w+)\}/g, function (_, k) {
      return encodeURIComponent(got.path[k] == null ? '' : got.path[k]);
    });
    var qs = Object.keys(got.query).map(function (k) {
      return encodeURIComponent(k) + '=' + encodeURIComponent(got.query[k]);
    }).join('&');
    if (qs) url += (url.indexOf('?') === -1 ? '?' : '&') + qs;
    var send = (it.m === 'GET' || it.m === 'DELETE') ? undefined : got.body;
    stEl.className = 'status'; stEl.textContent = 'running…';
    outEl.innerHTML = '';
    card.querySelector('button.run').disabled = true;
    api(it.m, url, send).then(function (d) {
      var ok = d._status >= 200 && d._status < 300;
      stEl.className = 'status ' + (ok ? 'ok' : 'bad');
      stEl.textContent = 'HTTP ' + d._status;
      outEl.innerHTML = outHtml(d);
    }).catch(function (e) {
      stEl.className = 'status bad';
      stEl.textContent = e.message;
    }).finally(function () { card.querySelector('button.run').disabled = false; });
  }

  document.addEventListener('click', function (ev) {
    var navA = ev.target.closest && ev.target.closest('#nav a');
    if (navA) { ev.preventDefault(); active = Number(navA.getAttribute('data-i')); render(); return; }
    var btn = ev.target.closest && ev.target.closest('button.run');
    if (btn) {
      var card = btn.closest('.card');
      var gr = GROUPS[active];
      var idx = Number(btn.getAttribute('data-i'));
      run(card, gr.items[idx]);
    }
  });

  /* ---------- auth gate ---------- */
  function showApp() {
    document.getElementById('gate').classList.add('hidden');
    document.getElementById('app').classList.remove('hidden');
    var u = JSON.parse(localStorage.getItem('md_admin_user') || 'null');
    document.getElementById('who').textContent = u ? (u.email || u.name || '') : '';
    loadDirectories().then(function () { return loadLookups(); }).then(function () { render(); loadBiz(); });
  }

  document.getElementById('g-btn').addEventListener('click', function () {
    var email = document.getElementById('g-email').value.trim();
    var pass = document.getElementById('g-pass').value;
    var err = document.getElementById('g-err');
    err.textContent = '';
    api('POST', '/auth/login', { email: email, password: pass }).then(function (d) {
      if (!d.token && !d.access_token) throw new Error(d.message || 'Login failed');
      token = d.token || d.access_token;
      localStorage.setItem('md_admin_token', token);
      localStorage.setItem('md_admin_user', JSON.stringify(d.user || { email: email }));
      showApp();
    }).catch(function (e) { err.textContent = e.message || 'Login failed'; });
  });

  document.getElementById('signout').addEventListener('click', function () {
    localStorage.removeItem('md_admin_token');
    localStorage.removeItem('md_admin_user');
    location.reload();
  });

  if (token) { showApp(); }
})();

window.MDMod = window.MDMod || {}; window.MDMod["operator"] = {};

})();
