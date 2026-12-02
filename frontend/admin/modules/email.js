/* Module: email — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("email", "      <!-- \u2709\ufe0f Email / SMTP (Round 6 / U3) -->\n      <div class=\"feature-card\" id=\"email-settings-section\">\n        <h3>\u2709\ufe0f Email / SMTP\n          <a class=\"pk-guide\" style=\"float:right;font-size:.78rem\" href=\"/guides/api-keys-setup.html#email-transport\" target=\"_blank\" rel=\"noopener\">\ud83d\udcd8 Mailgun / SendGrid / Sendiio keys \u2192</a>\n        </h3>\n        <p class=\"feature-subtitle\">Pick the transport the <b>network</b> sends with, save its credentials, verify them for real, then send yourself a test message.\n          <b>One email setup serves every city</b> in the network \u2014 a city never needs its own. The password is write-only and is never sent back to the browser once saved.</p>\n        <div class=\"pk-controls\" style=\"margin-bottom:12px\">\n          <select class=\"pk-input\" id=\"em-directory\" onchange=\"window.__emLoad()\"></select>\n          <span class=\"pk-badge pk-missing\" id=\"em-service-badge\">checking email service\u2026</span>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__emLoadService()\">Refresh service status</button>\n        </div>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>Transport</label><select id=\"em-transport\"></select></div>\n          <div class=\"em-field\"><label>From name</label><input id=\"em-from-name\" placeholder=\"ZaarHub\"></div>\n          <div class=\"em-field\"><label>From email</label><input id=\"em-from-email\" placeholder=\"hello@yourdomain.com\"></div>\n          <div class=\"em-field\"><label>Reply-to (optional)</label><input id=\"em-reply-to\" placeholder=\"support@yourdomain.com\"></div>\n        </div>\n        <div class=\"em-grid\" style=\"margin-top:10px\" id=\"em-smtp-fields\">\n          <div class=\"em-field\"><label>SMTP host</label><input id=\"em-smtp-host\" placeholder=\"smtp.yourprovider.com\"></div>\n          <div class=\"em-field\"><label>SMTP port</label><input id=\"em-smtp-port\" type=\"number\" value=\"587\"></div>\n          <div class=\"em-field\"><label>SMTP username</label><input id=\"em-smtp-username\" placeholder=\"smtp-user\"></div>\n          <div class=\"em-field\"><label>SMTP password <span class=\"pk-badge pk-missing\" id=\"em-pw-badge\">write-only</span></label><input id=\"em-smtp-password\" type=\"password\" placeholder=\"leave blank to keep saved password\"></div>\n          <div class=\"em-field\"><label>Encryption</label><select id=\"em-smtp-encryption\"><option value=\"tls\">STARTTLS (587)</option><option value=\"ssl\">SSL (465)</option><option value=\"none\">None</option></select></div>\n        </div>\n        <p style=\"font-size:.75rem;color:var(--text-muted,#8aa0b8);margin-top:8px\">Mailgun / SendGrid / Sendiio use the API key saved above in <b>Provider API Keys</b> \u2014 SMTP fields are ignored for those transports.</p>\n        <div class=\"pk-controls\" style=\"margin-top:12px\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__emSave()\">Save settings</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__emVerify()\">Verify credentials (real check)</button>\n          <span class=\"feature-status\" id=\"em-saved-badge\"></span>\n        </div>\n        <div class=\"pk-controls\" style=\"margin-top:10px\">\n          <input class=\"pk-input\" id=\"em-test-to\" placeholder=\"Send a real test email to\u2026\" style=\"flex:1 1 260px\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__emTestSend()\">Send test email</button>\n        </div>\n        <div class=\"em-out\" id=\"em-result\"></div>\n        <div class=\"feature-status\" id=\"em-status\"></div>\n\n        <!-- Round 7: email signature (directories.email_signature_html/text) \u2014 backend existed, had no UI -->\n        <div style=\"margin-top:16px;border-top:1px solid var(--border,#1e2a3a);padding-top:12px\">\n          <label style=\"font-size:.82rem;font-weight:600;display:block\">\u270d\ufe0f Email signature\n            <a class=\"pk-guide\" style=\"float:right;font-size:.78rem\" href=\"/guides/api-keys-setup.html#email-transport\" target=\"_blank\" rel=\"noopener\">\ud83d\udcd8 guide \u2192</a>\n          </label>\n          <p class=\"feature-subtitle\" style=\"margin:4px 0 8px\">Appended to mail this directory sends. Stored on the directory itself (separate from the SMTP settings above). HTML renders in rich mail; the text version is the plain-text fallback.</p>\n          <div class=\"em-grid\">\n            <div class=\"em-field\"><label>Signature HTML</label><textarea id=\"em-signature-html\" rows=\"3\" placeholder=\"&lt;p&gt;\u2014 The ZaarHub Team&lt;br&gt;&lt;a href=&quot;https://zaarhub.com&quot;&gt;zaarhub.com&lt;/a&gt;&lt;/p&gt;\"></textarea></div>\n            <div class=\"em-field\"><label>Signature text</label><textarea id=\"em-signature-text\" rows=\"3\" placeholder=\"\u2014 The ZaarHub Team \u00b7 zaarhub.com\"></textarea></div>\n          </div>\n          <div class=\"pk-controls\" style=\"margin-top:8px\">\n            <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__emSaveSignature()\">Save signature</button>\n            <span class=\"feature-status\" id=\"em-signature-status\">signature not loaded yet</span>\n          </div>\n        </div>\n      </div>\n\n      <!-- System email templates \u2014 B100. The transactional mail this directory SENDS to\n           customers. Bulk/campaign mail is CoreSwift's job. Templates scope global -> network ->\n           directory (a city inherits its network's) and the editor refuses any placeholder the\n           system cannot bind, so a raw {{placeholder}} can never reach a customer. -->\n      <div class=\"feature-card\" id=\"email-templates-section\">\n        <h3>\ud83d\udce7 System Email Templates</h3>\n        <p class=\"feature-subtitle\">The transactional mail this directory sends \u2014 password resets, claim and verification codes, signup confirmations, statements and notifications. <b>Bulk and campaign email is handled by CoreSwift</b>, so this is system mail only. Each template is scoped <b>global \u2192 network \u2192 directory</b>; a city inherits its network's template. A template may only use placeholders the system can fill \u2014 the editor refuses an unknown one, so a raw <code>{{placeholder}}</code> can never reach a customer.</p>\n        <div class=\"pk-controls\" style=\"margin-bottom:10px\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__etNew()\">+ New template</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__etLoad()\">Reload</button>\n          <span class=\"feature-status\" id=\"et-status\"></span>\n        </div>\n        <div id=\"et-list\"></div>\n        <div id=\"et-editor\" style=\"display:none;margin-top:14px;border-top:1px solid var(--border,#1e2a3a);padding-top:12px\">\n          <label style=\"font-size:.82rem;font-weight:600\" id=\"et-editor-title\">New template</label>\n          <div class=\"em-grid\" style=\"margin-top:8px\">\n            <div class=\"em-field\"><label>Name</label><input id=\"et-f-name\" placeholder=\"password_reset\"></div>\n            <div class=\"em-field\"><label>Used for system event</label><select id=\"et-f-event\"></select></div>\n            <div class=\"em-field\"><label>Subject</label><input id=\"et-f-subject\" placeholder=\"Reset your password\"></div>\n            <div class=\"em-field\"><label>Category</label><input id=\"et-f-category\" placeholder=\"transactional\"></div>\n          </div>\n          <div class=\"em-grid\" style=\"margin-top:8px\">\n            <div class=\"em-field\"><label>Scope</label><select id=\"et-f-scope\" onchange=\"window.__etScope()\">\n              <option value=\"\">Global \u2014 every directory</option>\n              <option value=\"network\">Network \u2014 inherited by its cities</option>\n              <option value=\"directory\">One directory only</option>\n            </select></div>\n            <div class=\"em-field\" id=\"et-f-network-wrap\" style=\"display:none\"><label>Network</label><select id=\"et-f-network\"></select></div>\n            <div class=\"em-field\" id=\"et-f-dir-wrap\" style=\"display:none\"><label>Directory</label><select id=\"et-f-dir\"></select></div>\n            <div class=\"em-field\"><label>Status</label><select id=\"et-f-active\"><option value=\"true\">Active</option><option value=\"false\">Inactive (not sent)</option></select></div>\n          </div>\n          <div class=\"em-field\" style=\"margin-top:8px\">\n            <label>Placeholders you can use <span style=\"font-weight:400;color:var(--text-muted,#8aa0b8)\">\u2014 click one to insert it into the HTML body</span></label>\n            <div id=\"et-placeholders\" style=\"display:flex;flex-wrap:wrap;gap:6px;margin-top:6px\"></div>\n          </div>\n          <div class=\"em-grid\" style=\"margin-top:8px\">\n            <div class=\"em-field\"><label>Body (HTML)</label><textarea id=\"et-f-body\" rows=\"6\" placeholder=\"&lt;p&gt;Hello {{name}},&lt;/p&gt;\"></textarea></div>\n            <div class=\"em-field\"><label>Body (plain text fallback)</label><textarea id=\"et-f-body-text\" rows=\"6\" placeholder=\"Hello {{name}} \u2014 plain text version\"></textarea></div>\n          </div>\n          <div class=\"pk-controls\" style=\"margin-top:8px\">\n            <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__etSave()\">Save template</button>\n            <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__etPreview()\">Preview</button>\n            <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__etCancel()\">Cancel</button>\n          </div>\n          <div id=\"et-preview\" style=\"display:none;margin-top:12px;border:1px solid var(--border,#1e2a3a);border-radius:8px;padding:12px;background:#fff;color:#111;overflow:auto\"></div>\n        </div>\n      </div>\n\n      <!-- Round 8: Email campaigns \u2014 GET/POST /email/campaigns, /:id/send existed with zero UI -->\n      <div class=\"feature-card\" id=\"email-campaigns-section\">\n        <h3>\ud83d\udce8 Email Campaigns</h3>\n        <p class=\"feature-subtitle\">Bulk sends built on one of the templates above. Create a campaign, schedule it, or send it now \u2014 the sent / opened counters come from the campaign record itself.</p>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>Campaign name</label><input id=\"ec-name\" placeholder=\"September newsletter\"></div>\n          <div class=\"em-field\"><label>Template</label><select id=\"ec-template\"></select></div>\n          <div class=\"em-field\"><label>Directory (blank = global)</label><select id=\"ec-dir\"></select></div>\n          <div class=\"em-field\"><label>Schedule (blank = draft)</label><input id=\"ec-when\" type=\"datetime-local\"></div>\n        </div>\n        <div class=\"pk-controls\" style=\"margin:10px 0\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__ecCreate()\">+ Create campaign</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__ecLoad()\">Reload</button>\n          <span class=\"feature-status\" id=\"ec-status\"></span>\n        </div>\n        <div id=\"ec-list\"></div>\n      </div>\n\n      <!-- The city's three built-in lists, list 1 of 3: Subscribers. GET/POST /directories/:slug/subscribers,\n           /import and /:id/unsubscribe shipped with no UI at all \u2014 a capability reachable only as an\n           endpoint. This is the free newsletter-signup list, per city. -->\n      <div class=\"feature-card\" id=\"subscribers-section\">\n        <h3>\ud83d\udce7 Newsletter Subscribers</h3>\n        <p class=\"feature-subtitle\">\n          <b>List 1 of the city's three built-in lists \u2014 free newsletter signups.</b> Each city keeps its own\n          list: pick the directory to work on. Every signup here is also pushed to <b>CoreSwift</b> as a contact\n          tagged with that city. Add one, paste a CSV to import, unsubscribe, or export the list as CSV.\n        </p>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>Directory (city)</label><select id=\"sub-dir\" onchange=\"window.__subLoad()\"></select></div>\n          <div class=\"em-field\"><label>Status</label>\n            <select id=\"subnl-status\" onchange=\"window.__subLoad()\">\n              <option value=\"active\">Subscribed (active)</option>\n              <option value=\"unsubscribed\">Unsubscribed</option>\n            </select>\n          </div>\n          <div class=\"em-field\"><label>Per page</label><input id=\"sub-per\" type=\"number\" min=\"1\" max=\"200\" value=\"50\"></div>\n        </div>\n        <div class=\"pk-controls\" style=\"margin:10px 0\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__subLoad()\">Reload</button>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__subAdd()\">\uff0b Add subscriber</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__subExport()\">\u2b07 Export CSV</button>\n          <span class=\"feature-status\" id=\"sub-msg\"></span>\n        </div>\n        <div id=\"subnl-list\"></div>\n        <div class=\"em-field\" style=\"margin-top:12px\">\n          <label>Import from CSV <span style=\"font-weight:400;color:var(--text-muted,#8aa0b8)\">\u2014 one per line, <code>email,name</code> or just <code>email</code>. An existing unsubscribed address is re-subscribed.</span></label>\n          <textarea id=\"sub-csv\" rows=\"4\" placeholder=\"jane@example.com,Jane\"></textarea>\n          <div class=\"pk-controls\" style=\"margin-top:6px\">\n            <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__subImport()\">Import pasted CSV</button>\n          </div>\n        </div>\n      </div>\n\n      <!-- kanban t_63ffc2de \u2014 per-city audience lists, campaign sequences, media.\n           Subscribers / Business Listings / Sponsors are the city's THREE built-in CoreSwift lists.\n           Before this card existed: the Sponsors list was never given a member (nothing pushed), the\n           three lists had no per-city view at all, campaign sequences did not exist, and there was no\n           generic image endpoint. One surface, city shown per row (NETWORK ADMIN = ONE SURFACE). -->\n      <div class=\"feature-card\" id=\"audience-section\">\n        <h3>\ud83d\udc65 Audience Lists, Sequences &amp; Media</h3>\n        <p class=\"feature-subtitle\">\n          <b>The city's three built-in lists in one place</b> \u2014 <b>Subscribers</b> (free signups),\n          <b>Business Listings</b> (claimed businesses) and <b>Sponsors</b> (paid placements).\n          Pick a city to see its counts and its members, and move a business up to <b>Sponsors</b>\n          with one click: that also adds it to the city's Sponsors list in <b>CoreSwift</b>, which is\n          what starts the sponsor nurture.<br>\n          A <b>sequence</b> is the content and timing of that nurture (steps with a delay, subject,\n          body and image). Multi-Directory defines it and decides the audience;\n          <b>CoreSwift performs the send</b> \u2014 this panel never sends campaign mail itself.\n        </p>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>City</label><select id=\"aud-city\" onchange=\"window.__audCityChanged()\"></select></div>\n        </div>\n        <div class=\"pk-controls\" style=\"margin:10px 0\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__audLoad()\">\u21bb Reload</button>\n          <span class=\"feature-status\" id=\"aud-msg\"></span>\n        </div>\n        <div id=\"aud-summary\"></div>\n        <div class=\"pk-controls\" style=\"margin:10px 0\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__audMembers('subscribers')\">\ud83d\udce7 Subscribers</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__audMembers('businesses')\">\ud83c\udfe2 Business Listings</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__audMembers('sponsors')\">\u2b50 Sponsors</button>\n        </div>\n        <div id=\"aud-members\"></div>\n\n        <h4 style=\"margin:18px 0 6px;font-size:.9rem\">\u2b50 Move a business to Sponsors</h4>\n        <p class=\"feature-subtitle\">Creates (or re-activates) the paid placement for the selected city and pushes the business into that city's <b>Sponsors</b> list in CoreSwift, tagged for the city.</p>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>Business in this city</label><select id=\"aud-biz\"></select></div>\n          <div class=\"em-field\"><label>Slot</label><input id=\"aud-slot\" type=\"number\" min=\"1\" value=\"1\"></div>\n          <div class=\"em-field\"><label>Ends (YYYY-MM-DD, optional)</label><input id=\"aud-end\" placeholder=\"default: +30 days\"></div>\n        </div>\n        <div class=\"pk-controls\" style=\"margin:10px 0\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__audSponsor()\">\u2b50 Move to Sponsors</button>\n          <span class=\"feature-status\" id=\"aud-sponsor-msg\"></span>\n        </div>\n\n        <h4 style=\"margin:18px 0 6px;font-size:.9rem\">\u2709\ufe0f Campaign sequences (CoreSwift sends)</h4>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>Sequence name</label><input id=\"seq-name\" placeholder=\"e.g. Sponsor welcome\"></div>\n          <div class=\"em-field\"><label>Audience (list)</label>\n            <select id=\"seq-list\">\n              <option value=\"subscribers\">Subscribers</option>\n              <option value=\"claimed\">Business Listings (claimed)</option>\n              <option value=\"sponsors\">Sponsors</option>\n            </select>\n          </div>\n          <div class=\"em-field\"><label>Belongs to</label>\n            <select id=\"seq-scope\">\n              <option value=\"directory\">This city</option>\n              <option value=\"network\">The whole network</option>\n            </select>\n          </div>\n        </div>\n        <div class=\"pk-controls\" style=\"margin:10px 0\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__seqCreate()\">\uff0b Create sequence</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__seqLoad()\">\u21bb Reload</button>\n          <span class=\"feature-status\" id=\"seq-msg\"></span>\n        </div>\n        <div id=\"seq-box\"></div>\n\n        <h4 style=\"margin:18px 0 6px;font-size:.9rem\">\ud83d\uddbc Image library</h4>\n        <p class=\"feature-subtitle\">Upload an image once and paste the returned url into a sequence step, a template or a blog post. The url is stable and publicly fetchable.</p>\n        <div class=\"em-grid\">\n          <div class=\"em-field\"><label>Image file (png / jpg / webp / gif / svg / ico, max 8 MB)</label><input id=\"med-file\" type=\"file\" accept=\"image/*\"></div>\n        </div>\n        <div class=\"pk-controls\" style=\"margin:10px 0\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__medUpload()\">\u2b06 Upload image</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__medLoad()\">\u21bb Reload</button>\n          <span class=\"feature-status\" id=\"med-msg\"></span>\n        </div>\n        <div id=\"med-list\"></div>\n      </div>\n\n      <!-- Round 8: Scrape sources \u2014 GET /scraper/providers reported status with no UI -->\n      <div class=\"feature-card\" id=\"scraper-providers-section\">\n        <h3>\ud83d\udd78 Scrape Sources</h3>\n        <p class=\"feature-subtitle\">Which business-data sources this install can actually pull from. The credentials themselves live in <b>Provider API Keys</b> above \u2014 this card only reports whether each source has a key, nothing is hardcoded.</p>\n        <div class=\"pk-controls\" style=\"margin-bottom:10px\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__spLoad()\">Refresh status</button>\n          <span class=\"feature-status\" id=\"sp-status\"></span>\n        </div>\n        <div id=\"sp-list\"></div>\n      </div>", 'main');

var emDirectories = [];

var emServiceTransports = [];

function emStatus(msg, ok) {
      var el = document.getElementById('em-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : '#f87171';
    }

function emOut(text, ok) {
      var el = document.getElementById('em-result');
      if (!el) return;
      el.textContent = text || '';
      el.className = 'em-out' + (text ? ' show' : '') + (ok === true ? ' em-ok' : ok === false ? ' em-bad' : '');
    }

function emSetBadge(ok, text) {
      var b = document.getElementById('em-service-badge');
      if (!b) return;
      b.className = 'pk-badge ' + (ok ? 'pk-ok' : 'pk-missing');
      b.textContent = text;
    }

function emFillTransports(transports) {
      var sel = document.getElementById('em-transport');
      if (!sel) return;
      var current = sel.value;
      sel.innerHTML = (transports || []).map(function (t) {
        return '<option value="' + pkEsc(t) + '">' + pkEsc(t) + '</option>';
      }).join('') || '<option value="smtp">smtp</option>';
      if (current) sel.value = current;
    }

function loadEmailServiceStatus() {
      return apiGet('/email-service/status').then(function (r) {
        var svc = (r && r.service) || {};
        emServiceTransports = svc.transports || [];
        if (r && r.ok) {
          emSetBadge(true, 'email service ok · ' + emServiceTransports.join(' | '));
          emFillTransports(emServiceTransports);
        } else {
          emSetBadge(false, 'email service unreachable');
          emOut('Email service not reachable: ' + JSON.stringify(r), false);
        }
        return r;
      }).catch(function (e) {
        emSetBadge(false, 'email service error');
        emOut('Could not read email service status: ' + e.message, false);
      });
    }

function emSlug() {
      var sel = document.getElementById('em-directory');
      return sel ? sel.value : '';
    }

function emScope() {
      try { return (window.MDContextBar && window.MDContextBar.scope && window.MDContextBar.scope()) || 'all:'; }
      catch (e) { return 'all:'; }
    }

function emNetworkName(netId) {
      try { if (window.MDContextBar && window.MDContextBar.networkName) return window.MDContextBar.networkName(netId); } catch (e) {}
      return 'network ' + String(netId).slice(0, 8);
    }

function emNetworkCarrier(netId) {
      var cities = emDirectories.filter(function (d) { return String(d.network_id) === String(netId); });
      if (!cities.length) return null;
      var carrier = cities.filter(function (d) { return d.is_primary; })[0] || cities[0];
      return { slug: carrier.slug, name: emNetworkName(netId), count: cities.length };
    }

function loadEmailSettingsDirectories() {
      var sel = document.getElementById('em-directory');
      if (!sel) return;
      return apiGet('/directories?per_page=100').then(function (r) {
        emDirectories = (r && r.data) || [];
        var scope = emScope(), html = '';
        if (scope.indexOf('net:') === 0) {
          var net = emNetworkCarrier(scope.slice(4));
          if (net) {
            html = '<option value="' + pkEsc(net.slug) + '">' + pkEsc(net.name) +
                   ' — whole network (' + net.count + ' cities)</option>';
          }
        }
        if (scope.indexOf('dir:') === 0) {
          var me = emDirectories.filter(function (d) { return String(d.id) === String(scope.slice(4)); })[0];
          if (me && me.network_id) {
            var net1 = emNetworkCarrier(me.network_id);
            if (net1) html = '<option value="' + pkEsc(net1.slug) + '">' + pkEsc(net1.name) +
                             ' — whole network (' + net1.count + ' cities)</option>';
          } else if (me) {
            html = '<option value="' + pkEsc(me.slug) + '">' + pkEsc(me.name || me.slug) + ' (standalone)</option>';
          }
        }
        if (!html) {
          var nets = {};
          emDirectories.forEach(function (d) {
            if (!d.network_id) return;
            var k = String(d.network_id);
            (nets[k] = nets[k] || []).push(d);
          });
          Object.keys(nets).forEach(function (k) {
            var cities = nets[k];
            var carrier = cities.filter(function (d) { return d.is_primary; })[0] || cities[0];
            html += '<option value="' + pkEsc(carrier.slug) + '">' + pkEsc(emNetworkName(k)) +
                    ' network — all ' + cities.length + ' cities</option>';
          });
          emDirectories.filter(function (d) { return !d.network_id; }).forEach(function (d) {
            html += '<option value="' + pkEsc(d.slug) + '">' + pkEsc(d.name || d.slug) + ' (standalone)</option>';
          });
        }
        sel.innerHTML = html || '<option value="">No directories</option>';
        if (html) loadEmailSettings();
      }).catch(function (e) {
        sel.innerHTML = '<option value="">Could not load directories</option>';
        emStatus('Could not load directories: ' + e.message, false);
      });
    }

function emShowNotConfigured(slug) {
      ['em-smtp-host', 'em-smtp-username', 'em-from-name', 'em-from-email', 'em-reply-to'].forEach(function (id) {
        var el = document.getElementById(id);
        if (el) el.value = '';
      });
      var p = document.getElementById('em-smtp-password');
      if (p) p.value = '';
      var port = document.getElementById('em-smtp-port');
      if (port) port.value = 587;
      var enc = document.getElementById('em-smtp-encryption');
      if (enc) enc.value = 'tls';
      var tr = document.getElementById('em-transport');
      if (tr) tr.value = 'smtp';
      var badge = document.getElementById('em-saved-badge');
      if (badge) { badge.textContent = 'Not configured yet'; badge.classList.add('show'); }
      emStatus('no email settings saved yet for this network — fill the form and Save', false);
    }

function loadEmailSettings() {
      var slug = emSlug();
      if (!slug) return;
      emOut('', null);
      loadEmailSignature();
      apiGet('/directories/' + encodeURIComponent(slug) + '/email-settings')
        .then(function (s) {
          if (!s || s.configured === false) { emShowNotConfigured(slug); return; }
          document.getElementById('em-transport').value = s.transport || 'smtp';
          document.getElementById('em-from-name').value = s.from_name || '';
          document.getElementById('em-from-email').value = s.from_email || '';
          document.getElementById('em-reply-to').value = s.reply_to || '';
          document.getElementById('em-smtp-host').value = s.smtp_host || '';
          document.getElementById('em-smtp-port').value = s.smtp_port || 587;
          document.getElementById('em-smtp-username').value = s.smtp_username || '';
          document.getElementById('em-smtp-encryption').value = s.smtp_encryption || 'tls';
          document.getElementById('em-smtp-password').value = '';
          var badge = document.getElementById('em-saved-badge');
          if (s.own === false && s.inherited_from) {
            // Network mail rule: one config serves the whole network. Say so out loud instead of
            // showing the network's values as if the city had saved its own.
            badge.textContent = '↳ Network-wide (saved on ' + s.inherited_from + ')';
            badge.classList.add('show');
            emStatus('One email setup serves every city in the network (saved on ' +
                     s.inherited_from + ').', true);
          } else {
            badge.textContent = '✓ Saved (transport: ' + (s.transport || 'smtp') + ')';
            badge.classList.add('show');
            emStatus('This email setup serves the whole network — every city sends with it ' +
                     '(password is stored and never returned).', true);
          }
          // The row existing is NOT the same as mail working: transport=mailgun with no
          // 'mailgun' key saved means every password reset, claim confirmation and admin
          // notice is refused. Never show a plain "Saved" in that state.
          if (s.mail_ready === false) {
            badge.textContent = '⚠ Saved — but mail cannot send (transport: ' + (s.transport || 'smtp') + ')';
            badge.classList.add('show');
            emStatus('Saved, but mail is NOT leaving the box: ' +
                     (s.mail_ready_reason || 'the chosen transport has no credentials saved') +
                     ' — add the matching provider key, or switch the transport to SMTP and save its credentials.', false);
          }
        })
        .catch(function (e) {
          // A real failure (network, auth, 5xx) still lands here — show it, don't hide it.
          emShowNotConfigured(slug);
          emStatus(slug + ': could not load settings — ' + (e && e.message ? e.message : 'request failed'), false);
        });
    }

function emSigStatus(msg, ok) {
      var el = document.getElementById('em-signature-status');
      if (!el) return;
      el.textContent = msg || '';
      el.classList.add('show');
      el.style.color = ok ? 'var(--ok,#3ddc97)' : 'var(--warn,#ffb454)';
    }

function loadEmailSignature() {
      var slug = emSlug();
      if (!slug) return;
      apiGet('/directories/' + encodeURIComponent(slug))
        .then(function (d) {
          var h = document.getElementById('em-signature-html');
          var t = document.getElementById('em-signature-text');
          if (h) h.value = (d && d.email_signature_html) || '';
          if (t) t.value = (d && d.email_signature_text) || '';
          emSigStatus((d && d.email_signature_html) ? 'signature loaded' : 'no signature saved yet', true);
        })
        .catch(function (e) { emSigStatus('could not load signature: ' + e.message, false); });
    }

function emSaveSignature() {
      var slug = emSlug();
      if (!slug) { emSigStatus('Pick a directory first', false); return; }
      var h = document.getElementById('em-signature-html');
      var t = document.getElementById('em-signature-text');
      emSigStatus('Saving…', true);
      apiFetch('PUT', '/directories/' + encodeURIComponent(slug), {
        email_signature_html: h ? h.value : '',
        email_signature_text: t ? t.value : ''
      }).then(function () {
        emSigStatus('✓ Signature saved for ' + slug, true);
      }).catch(function (e) { emSigStatus('Save failed: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__emSaveSignature = emSaveSignature;
});

function emBody() {
      return {
        transport: document.getElementById('em-transport').value,
        from_name: document.getElementById('em-from-name').value.trim(),
        from_email: document.getElementById('em-from-email').value.trim(),
        reply_to: document.getElementById('em-reply-to').value.trim(),
        smtp_host: document.getElementById('em-smtp-host').value.trim(),
        smtp_port: parseInt(document.getElementById('em-smtp-port').value, 10) || 587,
        smtp_username: document.getElementById('em-smtp-username').value.trim(),
        smtp_password: document.getElementById('em-smtp-password').value,
        smtp_encryption: document.getElementById('em-smtp-encryption').value
      };
    }

function emSave() {
      var slug = emSlug();
      if (!slug) { emStatus('Pick a directory first', false); return; }
      var body = emBody();
      emStatus('Saving…', true);
      apiFetch('PUT', '/directories/' + encodeURIComponent(slug) + '/email-settings', body)
        .then(function (s) {
          emOut(JSON.stringify(s, null, 2), true);
          document.getElementById('em-smtp-password').value = '';
          emStatus('Saved the network email setup (transport: ' + (s.transport || body.transport) +
                   ') — every city in the network sends with it', true);
          showToast('Email settings saved');
          loadEmailSettings();
        })
        .catch(function (e) { emStatus('Save failed: ' + e.message, false); });
    }

function emVerify() {
      var slug = emSlug();
      if (!slug) { emStatus('Pick a directory first', false); return; }
      emStatus('Asking the email service to verify the saved credentials…', true);
      apiFetch('POST', '/directories/' + encodeURIComponent(slug) + '/email-settings/test')
        .then(function (r) {
          var res = (r && r.result) || {};
          var ok = res.status === 'ok';
          emOut('service: ' + (r && r.service_url) + '\n' + JSON.stringify(res, null, 2), ok ? true : false);
          emStatus(slug + ' → ' + (res.status || '?') + ': ' + (res.detail || ''), ok);
        })
        .catch(function (e) { emStatus('Verify failed: ' + e.message, false); });
    }

function emTestSend() {
      var slug = emSlug();
      var to = document.getElementById('em-test-to').value.trim();
      if (!slug) { emStatus('Pick a directory first', false); return; }
      if (!to) { emStatus('Enter the address to send the test email to', false); return; }
      emStatus('Sending a real test email via the email service…', true);
      apiFetch('POST', '/directories/' + encodeURIComponent(slug) + '/email-settings/test-send', { to: to })
        .then(function (r) {
          var res = (r && r.result) || {};
          var ok = res.status === 'sent';
          emOut('service: ' + (r && r.service_url) + '\n' + JSON.stringify(res, null, 2), ok);
          emStatus('Test send → ' + (res.status || '?') + ': ' + (res.detail || ''), ok);
        })
        .catch(function (e) { emStatus('Test send failed: ' + e.message, false); });
    }

function r8Status(id, msg, ok) {
      var el = document.getElementById(id);
      if (!el) return;
      el.textContent = msg || '';
      el.classList.add('show');
      el.style.color = ok ? '#22c55e' : 'var(--warn,#ffb454)';
    }

function r8DirSelect(sel, selected) {
      if (!sel) return;
      var opts = '<option value="">— all directories —</option>';
      opts += (directories || []).map(function (d) {
        return '<option value="' + pkEsc(d.id) + '"' +
          (String(selected || '') === String(d.id) ? ' selected' : '') + '>' +
          pkEsc(d.name || d.slug) + '</option>';
      }).join('');
      sel.innerHTML = opts;
    }

var subRows = [];

MDAdmin.queue(function () {
window.__subDirSelect = function () {
      var sel = document.getElementById('sub-dir');
      if (!sel) return;
      var cur = sel.value;
      sel.innerHTML = (directories || []).map(function (d) {
        return '<option value="' + pkEsc(d.slug) + '">' + pkEsc(d.name || d.slug) + '</option>';
      }).join('');
      if (cur) { sel.value = cur; }
    };
});

function subStatus(msg) {
      var el = document.getElementById('sub-msg');
      if (el) el.textContent = msg || '';
    }

function subSlug() {
      var sel = document.getElementById('sub-dir');
      if (sel && !sel.options.length) window.__subDirSelect();
      return (sel && sel.value) || '';
    }

function subEsc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c];
      });
    }

MDAdmin.queue(function () {
window.__subLoad = function () {
      var box = document.getElementById('subnl-list');
      if (!box) return;
      var slug = subSlug();
      if (!slug) { box.innerHTML = '<p class="feature-subtitle">No directory selected.</p>'; return; }
      var status = (document.getElementById('subnl-status') || {}).value || 'active';
      var per = parseInt((document.getElementById('sub-per') || {}).value || '50', 10);
      subStatus('loading…');
      return apiGet('/directories/' + encodeURIComponent(slug) + '/subscribers?status=' + encodeURIComponent(status) + '&per_page=' + per)
        .then(function (r) {
          subRows = (r && r.subscribers) || [];
          var total = (r && r.total) != null ? r.total : subRows.length;
          subStatus(total + ' ' + status + ' on ' + slug + ' (showing ' + subRows.length + ')');
          if (!subRows.length) {
            box.innerHTML = '<p class="feature-subtitle">No ' + subEsc(status) + ' subscribers on this city yet.</p>';
            return;
          }
          box.innerHTML = subRows.map(function (s) {
            return '<div style="display:flex;gap:10px;flex-wrap:wrap;align-items:center;border:1px solid var(--border);border-radius:var(--radius);padding:8px 10px;margin-bottom:6px">' +
              '<b style="font-size:.85rem;min-width:220px">' + subEsc(s.email) + '</b>' +
              '<span style="font-size:.8rem;color:var(--text-secondary);min-width:140px">' + subEsc(s.name || '—') + '</span>' +
              '<span class="badge">' + subEsc(s.status) + '</span>' +
              '<span style="font-size:.75rem;color:var(--text-tertiary)">' + subEsc(String(s.subscribed_at || '').slice(0, 10)) + '</span>' +
              (s.status === 'active' ? '<button class="btn btn-ghost btn-sm" type="button" data-subunsub="' + subEsc(s.id) + '">Unsubscribe</button>' : '') +
            '</div>';
          }).join('');
        })
        .catch(function (e) {
          subStatus('load failed: ' + e.message);
          box.innerHTML = '<p class="feature-subtitle" style="color:#f87171">Could not load subscribers: ' + subEsc(e.message) + '</p>';
        });
    };
});

MDAdmin.queue(function () {
window.__subAdd = function () {
      var slug = subSlug();
      if (!slug) { alert('Pick a directory first.'); return; }
      var email = prompt('Subscriber email');
      if (!email) return;
      var name = prompt('Name (optional)') || null;
      subStatus('saving…');
      return apiPost('/directories/' + encodeURIComponent(slug) + '/subscribers', { email: email, name: name })
        .then(function () { return window.__subLoad(); })
        .then(function () { subStatus('added ✓'); })
        .catch(function (e) { subStatus('add failed: ' + e.message); });
    };
});

MDAdmin.queue(function () {
window.__subImport = function () {
      var slug = subSlug();
      if (!slug) { alert('Pick a directory first.'); return; }
      var raw = ((document.getElementById('sub-csv') || {}).value || '').trim();
      if (!raw) { subStatus('Nothing to import — paste CSV first.'); return; }
      var subs = raw.split(/\r?\n/).map(function (line) { return line.trim(); }).filter(Boolean).map(function (line) {
        var parts = line.split(',');
        return { email: (parts[0] || '').trim(), name: (parts[1] || '').trim() || null };
      }).filter(function (s) { return s.email.indexOf('@') > 0; });
      if (!subs.length) { subStatus('No valid email addresses found in that CSV.'); return; }
      subStatus('importing ' + subs.length + '…');
      return apiPost('/directories/' + encodeURIComponent(slug) + '/subscribers/import', { subscribers: subs })
        .then(function (r) {
          subStatus('imported ' + ((r && r.added) || 0) + ' of ' + subs.length + ' (' + (((r && r.total) || subs.length) - ((r && r.added) || 0)) + ' already subscribed)');
          return window.__subLoad();
        })
        .catch(function (e) { subStatus('import failed: ' + e.message); });
    };
});

MDAdmin.queue(function () {
window.__subExport = function () {
      if (!subRows.length) { subStatus('Nothing loaded to export — press Reload first.'); return; }
      var csv = 'email,name,status,subscribed_at\n' + subRows.map(function (s) {
        var f = [s.email, s.name || '', s.status, s.subscribed_at || ''].map(function (v) {
          return '"' + String(v).replace(/"/g, '""') + '"';
        });
        return f.join(',');
      }).join('\n');
      var blob = new Blob([csv], { type: 'text/csv' });
      var a = document.createElement('a');
      a.href = URL.createObjectURL(blob);
      a.download = 'subscribers-' + subSlug() + '.csv';
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      URL.revokeObjectURL(a.href);
      subStatus('exported ' + subRows.length + ' rows');
    };
});

MDAdmin.queue(function () {
(function wireSubscribers() {
      var list = document.getElementById('subnl-list');
      if (!list) return;
      list.addEventListener('click', function (e) {
        var b = e.target.closest ? e.target.closest('[data-subunsub]') : null;
        if (!b) return;
        var slug = subSlug();
        if (!slug) return;
        if (!confirm('Unsubscribe this address? The record is kept and can be re-subscribed later.')) return;
        subStatus('unsubscribing…');
        apiPost('/directories/' + encodeURIComponent(slug) + '/subscribers/' + encodeURIComponent(b.getAttribute('data-subunsub')) + '/unsubscribe', {})
          .then(function () { return window.__subLoad(); })
          .then(function () { subStatus('unsubscribed ✓'); })
          .catch(function (err) { subStatus('unsubscribe failed: ' + err.message); });
      });
      window.__subDirSelect();
      // Load once the directory list has arrived (directories is filled by the panel's own bootstrap).
      var tries = 0;
      var t = setInterval(function () {
        tries++;
        if ((directories || []).length) { window.__subDirSelect(); window.__subLoad(); clearInterval(t); }
        else if (tries > 40) { clearInterval(t); }
      }, 250);
    })();
});

var etRows = [];

var etEditingId = null;

var etEvents = [];

var etPlaceholders = [];

var etNetworks = [];

var etCatalogue = null;

function etVal(id) { var el = document.getElementById(id); return el ? el.value : ''; }

function etOptionList(sel, items, selected, blankLabel) {
      if (!sel) return;
      var html = blankLabel ? ('<option value="">' + pkEsc(blankLabel) + '</option>') : '';
      html += items.map(function (o) {
        return '<option value="' + pkEsc(o.value) + '"' +
          (String(selected || '') === String(o.value) ? ' selected' : '') + '>' + pkEsc(o.label) + '</option>';
      }).join('');
      sel.innerHTML = html;
    }

function etEventOptions() {
      return etEvents.map(function (e) { return { value: e.key, label: e.description + ' (' + e.key + ')' }; });
    }

function etScope() {
      var scope = etVal('et-f-scope');
      var nw = document.getElementById('et-f-network-wrap');
      var dw = document.getElementById('et-f-dir-wrap');
      if (nw) nw.style.display = (scope === 'network') ? '' : 'none';
      if (dw) dw.style.display = (scope === 'directory') ? '' : 'none';
    }

MDAdmin.queue(function () {
window.__etScope = etScope;
});

function etRenderPlaceholders() {
      var box = document.getElementById('et-placeholders');
      if (!box) return;
      box.innerHTML = etPlaceholders.map(function (p) {
        return '<button type="button" class="btn btn-ghost btn-sm" style="font-size:.72rem" title="' +
          pkEsc(p.description) + '" onclick="window.__etInsert(\'' + pkEsc(p.name) + '\')">{{' + pkEsc(p.name) + '}}</button>';
      }).join('');
    }

MDAdmin.queue(function () {
window.__etInsert = function (name) {
      var ta = document.getElementById('et-f-body');
      if (!ta) return;
      var token = '{{' + name + '}}';
      var start = (ta.selectionStart != null) ? ta.selectionStart : ta.value.length;
      var end = (ta.selectionEnd != null) ? ta.selectionEnd : start;
      ta.value = ta.value.slice(0, start) + token + ta.value.slice(end);
      ta.focus();
      ta.selectionStart = ta.selectionEnd = start + token.length;
    };
});

function etEnsureCatalogue() {
      if (etCatalogue) return Promise.resolve(etCatalogue);
      return Promise.all([
        apiGet('/email/placeholders').catch(function () { return {}; }),
        apiGet('/networks').catch(function () { return []; })
      ]).then(function (res) {
        var cat = res[0] || {};
        etPlaceholders = cat.placeholders || [];
        etEvents = cat.events || [];
        etNetworks = Array.isArray(res[1]) ? res[1] : ((res[1] && res[1].data) || []);
        etRenderPlaceholders();
        etCatalogue = { placeholders: etPlaceholders, events: etEvents };
        return etCatalogue;
      });
    }

function etFillEditor(t) {
      t = t || {};
      document.getElementById('et-editor-title').textContent = t.id ? ('Edit: ' + (t.name || t.id)) : 'New template';
      document.getElementById('et-f-name').value = t.name || '';
      document.getElementById('et-f-subject').value = t.subject || '';
      document.getElementById('et-f-category').value = t.category || '';
      document.getElementById('et-f-body').value = t.body || '';
      document.getElementById('et-f-body-text').value = t.body_text || '';
      document.getElementById('et-f-active').value = (t.is_active === false) ? 'false' : 'true';
      document.getElementById('et-f-scope').value = t.directory_id ? 'directory' : (t.network_id ? 'network' : '');
      etOptionList(document.getElementById('et-f-event'), etEventOptions(), t.event_key || null, '— not bound to an event —');
      etOptionList(document.getElementById('et-f-network'),
        etNetworks.map(function (n) { return { value: n.id, label: n.name }; }), t.network_id || null, '— pick a network —');
      r8DirSelect(document.getElementById('et-f-dir'), t.directory_id);
      etScope();
      var pv = document.getElementById('et-preview');
      if (pv) { pv.style.display = 'none'; pv.innerHTML = ''; }
      document.getElementById('et-editor').style.display = 'block';
    }

function etScopeLabel(t) {
      if (t.directory_id) {
        var d = (directories || []).filter(function (x) { return x.id === t.directory_id; })[0];
        return 'directory: ' + (d ? (d.name || d.slug) : t.directory_id);
      }
      if (t.network_id) {
        var n = etNetworks.filter(function (x) { return x.id === t.network_id; })[0];
        return 'network: ' + (n ? n.name : t.network_id);
      }
      return 'global';
    }

function loadEmailTemplates() {
      var box = document.getElementById('et-list');
      if (!box) return;
      etEnsureCatalogue().then(function () { return apiGet('/email/templates'); }).then(function (r) {
        etRows = Array.isArray(r) ? r : ((r && r.data) || []);
        var picker = document.getElementById('ec-template');
        if (picker) {
          picker.innerHTML = '<option value="">— pick a template —</option>' + etRows.map(function (t) {
            return '<option value="' + pkEsc(t.id) + '">' + pkEsc(t.name) + '</option>';
          }).join('');
        }
        if (!etRows.length) {
          box.innerHTML = '<p class="feature-subtitle">No system templates yet — “+ New template” creates the first one.</p>';
          r8Status('et-status', '0 templates', false);
          return;
        }
        box.innerHTML = etRows.map(function (t) {
          var active = (t.is_active !== false);
          var badge = active
            ? '<span style="margin-left:8px;font-size:.72rem;padding:2px 8px;border-radius:100px;background:rgba(34,197,94,.15);color:#22c55e">Active</span>'
            : '<span style="margin-left:8px;font-size:.72rem;padding:2px 8px;border-radius:100px;background:rgba(148,163,184,.2);color:#94a3b8">Inactive</span>';
          var ev = t.event_key
            ? '<span style="margin-left:6px;font-size:.72rem;padding:2px 8px;border-radius:100px;background:rgba(96,165,250,.15);color:#60a5fa">' + pkEsc(t.event_key) + '</span>'
            : '';
          return '<div class="pk-row" data-et-row="' + pkEsc(t.id) + '">' +
            '<div class="pk-keyline"><b>' + pkEsc(t.name) + '</b>' + badge + ev +
              '<span style="margin-left:6px;font-size:.72rem;color:var(--text-muted,#8aa0b8)">' + pkEsc(etScopeLabel(t)) + '</span>' +
            '</div>' +
            '<div style="font-size:.8rem;color:var(--text-muted,#8aa0b8);margin:2px 0 6px">' + pkEsc(t.subject) + '</div>' +
            '<div class="pk-controls">' +
              '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__etEdit(\'' + t.id + '\')">Edit</button>' +
              '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__etTestSend(\'' + t.id + '\')">Send test</button>' +
              '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__etToggle(\'' + t.id + '\')">' + (active ? 'Deactivate' : 'Activate') + '</button>' +
              '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__etDelete(\'' + t.id + '\')">Delete</button>' +
            '</div></div>';
        }).join('');
        r8Status('et-status', etRows.length + ' template(s)', true);
      }).catch(function (e) {
        box.innerHTML = '';
        r8Status('et-status', 'Could not load templates: ' + e.message, false);
      });
    }

MDAdmin.queue(function () {
window.__etLoad = loadEmailTemplates;
});

MDAdmin.queue(function () {
window.__etNew = function () {
      etEditingId = null;
      etFillEditor(null);
    };
});

MDAdmin.queue(function () {
window.__etEdit = function (id) {
      var t = etRows.filter(function (x) { return x.id === id; })[0];
      if (!t) return;
      etEditingId = id;
      etFillEditor(t);
    };
});

MDAdmin.queue(function () {
window.__etCancel = function () {
      document.getElementById('et-editor').style.display = 'none';
      document.getElementById('et-preview').style.display = 'none';
      etEditingId = null;
    };
});

function etPayloadFromForm() {
      var scope = etVal('et-f-scope');
      return {
        name: etVal('et-f-name').trim(),
        subject: etVal('et-f-subject').trim(),
        body: etVal('et-f-body'),
        body_text: etVal('et-f-body-text'),
        category: etVal('et-f-category').trim() || null,
        event_key: etVal('et-f-event') || null,
        is_active: etVal('et-f-active') === 'true',
        directory_id: (scope === 'directory') ? (etVal('et-f-dir') || null) : null,
        network_id: (scope === 'network') ? (etVal('et-f-network') || null) : null
      };
    }

function etDeclaredVars(payload) {
      var re = /\{\{\s*([\w.\-]+)\s*\}\}/g;
      var seen = {}, out = [];
      [payload.subject, payload.body, payload.body_text].forEach(function (txt) {
        var m; re.lastIndex = 0;
        while ((m = re.exec(txt || '')) !== null) {
          if (!seen[m[1]]) { seen[m[1]] = 1; out.push(m[1]); }
        }
      });
      return out;
    }

MDAdmin.queue(function () {
window.__etSave = function () {
      var payload = etPayloadFromForm();
      if (!payload.name || !payload.subject || !payload.body) {
        r8Status('et-status', 'Name, subject and the HTML body are required', false);
        return;
      }
      payload.variables = etDeclaredVars(payload);
      var req = etEditingId
        ? apiFetch('PUT', '/email/templates/' + etEditingId, payload)
        : apiPost('/email/templates', payload);
      r8Status('et-status', 'Saving…', true);
      req.then(function (saved) {
        r8Status('et-status', 'Saved “' + (saved && saved.name ? saved.name : payload.name) + '”' + (etEditingId ? ' (updated)' : ' (created)'), true);
        showToast('System email template saved');
        document.getElementById('et-editor').style.display = 'none';
        etEditingId = null;
        loadEmailTemplates();
      }).catch(function (e) {
        // The server refuses a template using an unknown placeholder — show its own words.
        r8Status('et-status', 'Save refused: ' + e.message, false);
      });
    };
});

MDAdmin.queue(function () {
window.__etPreview = function () {
      var p = etPayloadFromForm();
      var pv = document.getElementById('et-preview');
      pv.style.display = 'block';
      pv.innerHTML = '<em>Rendering…</em>';
      apiPost('/email/templates/preview', { subject: p.subject, body: p.body, body_text: p.body_text })
        .then(function (r) {
          var warn = (r && r.unknown_placeholders && r.unknown_placeholders.length)
            ? '<p style="color:#b91c1c;font-weight:600;margin:0 0 8px">⚠ Unknown placeholder(s): ' +
              pkEsc(r.unknown_placeholders.join(', ')) + ' — saving will be refused until you fix them.</p>'
            : '';
          pv.innerHTML = warn +
            '<div style="font-size:.8rem;color:#334155;margin-bottom:6px"><b>Subject:</b> ' + pkEsc(r.subject) + '</div>' +
            '<div style="border:1px solid #e2e8f0;border-radius:6px;padding:10px">' + (r.html || '<em>(no HTML body)</em>') + '</div>' +
            (r.text ? '<pre style="white-space:pre-wrap;font-size:.76rem;color:#475569;margin:8px 0 0">' + pkEsc(r.text) + '</pre>' : '');
        })
        .catch(function (e) { pv.innerHTML = '<span style="color:#b91c1c">Preview failed: ' + pkEsc(e.message) + '</span>'; });
    };
});

MDAdmin.queue(function () {
window.__etTestSend = function (id) {
      var to = prompt('Send a test of this template to which email address?');
      if (!to) return;
      r8Status('et-status', 'Sending test…', true);
      apiPost('/email/templates/' + id + '/test-send', { to: to })
        .then(function (r) {
          if (r && r.sent) {
            r8Status('et-status', 'Test sent to ' + r.to + ' (subject: ' + r.subject + ') — check the inbox.', true);
            showToast('Test email sent');
          } else {
            r8Status('et-status', 'Test NOT sent: ' + ((r && r.error) || 'unknown error'), false);
          }
          // B91: show exactly what the recipient receives — including the directory signature,
          // which the server now applies to every directory-scoped system mail.
          if (r && r.preview_html !== undefined) {
            var pv = document.getElementById('et-preview');
            if (pv) {
              pv.style.display = 'block';
              var note = r.signature_applied
                ? '<p style="font-size:.78rem;color:#166534;margin:0 0 8px">✓ Directory signature applied — this is what the recipient sees.</p>'
                : '<p style="font-size:.78rem;color:#92400e;margin:0 0 8px">No directory signature is set for this template\'s scope.</p>';
              pv.innerHTML = note +
                '<div style="font-size:.8rem;color:#334155;margin-bottom:6px"><b>Subject:</b> ' + pkEsc(r.subject || '') + '</div>' +
                '<div style="border:1px solid #e2e8f0;border-radius:6px;padding:10px">' + (r.preview_html || '') + '</div>' +
                (r.preview_text ? '<pre style="white-space:pre-wrap;font-size:.76rem;color:#475569;margin:8px 0 0">' + pkEsc(r.preview_text) + '</pre>' : '');
            }
          }
        })
        .catch(function (e) { r8Status('et-status', 'Test failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__etToggle = function (id) {
      var t = etRows.filter(function (x) { return x.id === id; })[0];
      if (!t) return;
      var flip = !(t.is_active !== false);
      r8Status('et-status', (flip ? 'Activating…' : 'Deactivating…'), true);
      apiFetch('PUT', '/email/templates/' + id, {
        name: t.name, subject: t.subject, body: t.body, body_text: t.body_text,
        category: t.category, event_key: t.event_key, is_active: flip,
        directory_id: t.directory_id || null, network_id: t.network_id || null
      }).then(function () {
        showToast('Template ' + (flip ? 'activated' : 'deactivated'));
        loadEmailTemplates();
      }).catch(function (e) { r8Status('et-status', 'Could not change status: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__etDelete = function (id) {
      if (!confirm('Delete this system email template?')) return;
      apiFetch('DELETE', '/email/templates/' + id)
        .then(function () { showToast('Email template deleted'); loadEmailTemplates(); })
        .catch(function (e) { r8Status('et-status', 'Delete failed: ' + e.message, false); });
    };
});

var ecRows = [];

function loadEmailCampaigns() {
      var box = document.getElementById('ec-list');
      if (!box) return;
      r8DirSelect(document.getElementById('ec-dir'), null);
      apiGet('/email/campaigns').then(function (r) {
        ecRows = Array.isArray(r) ? r : ((r && r.data) || []);
        if (!ecRows.length) {
          box.innerHTML = '<p class="feature-subtitle">No campaigns yet.</p>';
          r8Status('ec-status', '0 campaigns', false);
          return;
        }
        box.innerHTML = ecRows.map(function (c) {
          var tpl = etRows.filter(function (t) { return t.id === c.template_id; })[0];
          var when = c.sent_at ? ('sent ' + c.sent_at) : (c.scheduled_at ? ('scheduled ' + c.scheduled_at) : 'not scheduled');
          return '<div class="pk-row" data-ec-row="' + pkEsc(c.id) + '">' +
            '<div class="pk-keyline"><b>' + pkEsc(c.name) + '</b>' +
              '<span style="margin-left:8px;font-size:.72rem;padding:2px 8px;border-radius:100px;background:rgba(96,165,250,.15);color:#60a5fa">' + pkEsc(c.status || 'draft') + '</span>' +
            '</div>' +
            '<div style="font-size:.8rem;color:var(--text-muted,#8aa0b8);margin:2px 0 6px">' +
              'template: ' + pkEsc(tpl ? tpl.name : (c.template_id || 'none')) +
              ' · sent ' + (c.sent_count || 0) + ' · opened ' + (c.opened_count || 0) +
              ' · ' + pkEsc(when) +
            '</div>' +
            '<div class="pk-controls">' +
              '<button class="btn btn-accent btn-sm" type="button" onclick="window.__ecSend(\'' + c.id + '\')">Send now</button>' +
              '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__ecDelete(\'' + c.id + '\')">Delete</button>' +
            '</div></div>';
        }).join('');
        r8Status('ec-status', ecRows.length + ' campaign(s)', true);
      }).catch(function (e) {
        box.innerHTML = '';
        r8Status('ec-status', 'Could not load campaigns: ' + e.message, false);
      });
    }

MDAdmin.queue(function () {
window.__ecLoad = function () {
      loadEmailTemplates();
      loadEmailCampaigns();
    };
});

MDAdmin.queue(function () {
window.__ecCreate = function () {
      var name = document.getElementById('ec-name').value.trim();
      if (!name) { r8Status('ec-status', 'Give the campaign a name first', false); return; }
      var whenRaw = document.getElementById('ec-when').value;
      var scheduled = null;
      if (whenRaw) {
        var d = new Date(whenRaw);
        if (isNaN(d.getTime())) { r8Status('ec-status', 'Schedule date is not valid', false); return; }
        scheduled = d.toISOString();
      }
      var payload = {
        name: name,
        template_id: document.getElementById('ec-template').value || null,
        directory_id: document.getElementById('ec-dir').value || null,
        scheduled_at: scheduled,
        status: scheduled ? 'scheduled' : 'draft'
      };
      r8Status('ec-status', 'Creating…', true);
      apiPost('/email/campaigns', payload).then(function (c) {
        r8Status('ec-status', 'Created “' + ((c && c.name) || name) + '” (' + payload.status + ')', true);
        showToast('Campaign created');
        document.getElementById('ec-name').value = '';
        document.getElementById('ec-when').value = '';
        loadEmailCampaigns();
      }).catch(function (e) {
        r8Status('ec-status', 'Create failed: ' + e.message, false);
      });
    };
});

MDAdmin.queue(function () {
window.__ecSend = function (id) {
      if (!confirm('Send this campaign now?')) return;
      r8Status('ec-status', 'Sending…', true);
      apiPost('/email/campaigns/' + id + '/send', {})
        .then(function (c) {
          r8Status('ec-status', 'Campaign “' + ((c && c.name) || id) + '” → ' + ((c && c.status) || 'sent'), true);
          showToast('Campaign sent');
          loadEmailCampaigns();
        })
        .catch(function (e) { r8Status('ec-status', 'Send failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__ecDelete = function (id) {
      if (!confirm('Delete this campaign?')) return;
      apiFetch('DELETE', '/email/campaigns/' + id)
        .then(function () { showToast('Campaign deleted'); loadEmailCampaigns(); })
        .catch(function (e) { r8Status('ec-status', 'Delete failed: ' + e.message, false); });
    };
});

function loadScraperProviders() {
      var box = document.getElementById('sp-list');
      if (!box) return;
      apiGet('/scraper/providers').then(function (r) {
        var rows = (r && r.providers) || [];
        if (!rows.length) {
          box.innerHTML = '<p class="feature-subtitle">No scrape sources registered.</p>';
          return;
        }
        var live = rows.filter(function (p) { return p.configured; }).length;
        box.innerHTML = rows.map(function (p) {
          return '<div class="pk-row">' +
            '<div class="pk-keyline"><b>' + pkEsc(p.name || p.key) + '</b>' +
              '<span style="margin-left:8px;font-size:.72rem;padding:2px 8px;border-radius:100px;' +
                (p.configured ? 'background:rgba(34,197,94,.15);color:#22c55e">configured'
                              : 'background:rgba(248,113,113,.15);color:#f87171">not configured') +
              '</span>' +
              '<span style="margin-left:6px;font-size:.72rem;color:var(--text-muted,#8aa0b8)">' + pkEsc(p.key) + '</span>' +
            '</div>' +
            '<div class="pk-controls">' +
              '<a class="btn btn-ghost btn-sm" href="#provider-keys-section">Configure the key →</a>' +
            '</div></div>';
        }).join('');
        r8Status('sp-status', live + ' of ' + rows.length + ' scrape sources configured', live > 0);
      }).catch(function (e) {
        box.innerHTML = '';
        r8Status('sp-status', 'Could not read scrape sources: ' + e.message, false);
      });
    }
