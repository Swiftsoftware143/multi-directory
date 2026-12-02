/* Module: loyalty — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("loyalty", "      <!-- \u2b50 ZaarCash Loyalty Messaging (card B92) \u2014 the loyalty programme is the differentiator\n           the big three don't have, so the section must appear on the homepage AND every city\n           page. This is the control: on/off + copy + CTA, per network or per standalone\n           directory (a buyer edits their own programme from the panel, no SQL). The served\n           \"honest state\" is decided by the back end from the live programme rates, so the page\n           can never promise earnings that cannot happen, and never says \"points\". -->\n      <div class=\"feature-card\" id=\"loyalty-messaging-section\">\n        <h3>\u2b50 ZaarCash Loyalty Messaging</h3>\n        <p class=\"feature-subtitle\">The ZaarCash section shown on the homepage and on every city page. Switch it on or off, edit the copy and the call-to-action. The wording stays honest automatically: while no earning rate is set the section says \"how it works\", and switches to the earn wording once a rate is set. The currency is never shown as \"points\".</p>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:10px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Scope\n            <select class=\"pk-input\" id=\"lm-scope\" onchange=\"window.__lmScopeChange()\">\n              <option value=\"network\">Network (all cities)</option>\n              <option value=\"directory\">One directory</option>\n            </select></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Applies to\n            <select class=\"pk-input\" id=\"lm-target\" onchange=\"window.__lmLoad()\"></select></label>\n          <button class=\"btn btn-ghost btn-sm\" onclick=\"window.__lmLoad()\">\u21bb Reload</button>\n        </div>\n        <label style=\"font-size:.8rem;display:flex;align-items:center;gap:6px;margin-bottom:8px\">\n          <input type=\"checkbox\" id=\"lm-enabled\"> Show this section on the homepage and city pages</label>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n          <label style=\"font-size:.75rem;flex:1;min-width:260px;display:flex;flex-direction:column;gap:3px\">Headline\n            <input class=\"pk-input\" id=\"lm-headline\" placeholder=\"Earn ZaarCash when you shop local\"></label>\n          <label style=\"font-size:.75rem;flex:1;min-width:200px;display:flex;flex-direction:column;gap:3px\">CTA label\n            <input class=\"pk-input\" id=\"lm-cta-label\" placeholder=\"See how it works\"></label>\n          <label style=\"font-size:.75rem;flex:1;min-width:200px;display:flex;flex-direction:column;gap:3px\">CTA link\n            <input class=\"pk-input\" id=\"lm-cta-url\" placeholder=\"/visitor\"></label>\n        </div>\n        <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;margin-top:8px\">Subheadline\n          <textarea class=\"pk-input\" id=\"lm-subheadline\" rows=\"2\" placeholder=\"One balance the whole network accepts \u2014 support participating local businesses, then spend your ZaarCash in any city.\"></textarea></label>\n        <label style=\"font-size:.8rem;display:flex;align-items:center;gap:6px;margin-top:8px\">\n          <input type=\"checkbox\" id=\"lm-show-earn\"> Use the earn wording when a rate is set (untick to always show the \"how it works\" wording)</label>\n        <div style=\"border-top:1px solid var(--border);margin-top:12px;padding-top:10px\">\n          <div style=\"font-size:.78rem;color:var(--text-secondary);margin-bottom:8px\">Tokens <code>{city}</code> and <code>{currency}</code> are filled in per page \u2014 a city page carries its own city name (and the subfolder SEO with it). Claims the product cannot yet deliver are never served: no per-job earnings, no \"verified\", no booking promise.</div>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;margin-bottom:8px\">Hero pill / badge\n            <input class=\"pk-input\" id=\"lm-pill\" placeholder=\"Local rewards programme\"></label>\n          <div style=\"font-size:.8rem;font-weight:600;margin:6px 0 4px\">Process cards \u2014 step 2 is replaced by an honest \"opens soon\" line while nothing can be earned</div>\n          <div id=\"lm-steps\"></div>\n          <div style=\"display:flex;gap:8px;flex-wrap:wrap;margin-top:10px\">\n            <label style=\"font-size:.75rem;flex:1;min-width:260px;display:flex;flex-direction:column;gap:3px\">Earn card title\n              <input class=\"pk-input\" id=\"lm-earn-title\" placeholder=\"Earn where you live\"></label>\n            <label style=\"font-size:.75rem;flex:1;min-width:260px;display:flex;flex-direction:column;gap:3px\">Redeem card title\n              <input class=\"pk-input\" id=\"lm-redeem-title\" placeholder=\"Spend where you love\"></label>\n          </div>\n          <div style=\"display:flex;gap:8px;flex-wrap:wrap;margin-top:8px\">\n            <label style=\"font-size:.75rem;flex:1;min-width:260px;display:flex;flex-direction:column;gap:3px\">Earn card body\n              <textarea class=\"pk-input\" id=\"lm-earn-body\" rows=\"2\"></textarea></label>\n            <label style=\"font-size:.75rem;flex:1;min-width:260px;display:flex;flex-direction:column;gap:3px\">Redeem card body\n              <textarea class=\"pk-input\" id=\"lm-redeem-body\" rows=\"2\"></textarea></label>\n          </div>\n          <div style=\"border-top:1px solid var(--border);margin-top:12px;padding-top:10px\">\n            <label style=\"font-size:.8rem;display:flex;align-items:center;gap:6px\">\n              <input type=\"checkbox\" id=\"lm-ticker-enabled\"> Show the live impact ticker (real ledger numbers only \u2014 it hides itself below the threshold)</label>\n            <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;margin-top:6px;max-width:300px\">Hide the ticker below (local dollars reinvested)\n              <input class=\"pk-input\" id=\"lm-ticker-threshold\" type=\"number\" min=\"0\" step=\"1\" placeholder=\"100\"></label>\n            <div id=\"lm-ticker-preview\" style=\"font-size:.78rem;color:var(--text-secondary);margin-top:6px\"></div>\n          </div>\n        </div>\n        <div style=\"margin-top:10px\"><button class=\"btn btn-accent btn-sm\" onclick=\"window.__lmSave()\">Save</button></div>\n        <div class=\"feature-status\" id=\"lm-status\"></div>\n      </div>", 'main');
MDAdmin.inject("loyalty", "  <!-- \u2b50 Loyalty Programmes \u2014 the rates that make the loyalty loop pay out. Before this card the\n       programme config was API-only, so a customer's points-per-redemption could not be set by an\n       admin without curl. -->\n  <div style=\"max-width:1200px;margin:24px auto;padding:0 24px\">\n    <div class=\"section-label\" id=\"loyalty-programme-section\">\u2b50 Loyalty Programmes</div>\n    <p style=\"font-size:.85rem;color:var(--text-secondary);margin:8px 0 0\">\n      <b>One programme for the whole ZaarHub network.</b> ZaarHub is a single directory spread across\n      every city, so <b>ZaarCash \ud83d\udc8e</b> is earned network-wide \u2014 a shopper keeps the same balance in Palm Bay,\n      St Cloud or any city you add later. A member earns <b>ZaarCash per redemption</b> when they redeem\n      a deal, <b>per check-in</b> when they check in, and <b>per visit</b> on visit recognition.\n      Set a rate to 0 to switch that source off.\n      <br><b>Guardrails \u2014 every one a per-programme setting edited right here:</b> <b>per $1 spent</b>\n      is the earn rate on a member's spend, <b>max % of a bill</b> caps how much of a bill the currency\n      may pay, <b>minimum balance to redeem</b> is what a member must hold before spending any, and\n      <b>free items earn nothing</b> stops a 100%-off deal from minting currency.\n      <b>100 units = US$1.00</b>, so each rate below is also shown in dollars.\n    </p>\n\n    <div style=\"background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:20px;margin-top:12px\">\n      <div style=\"display:flex;gap:12px;align-items:center;flex-wrap:wrap\">\n        <span class=\"badge\">\ud83c\udf10 ZaarHub network \u2014 all cities</span>\n        <span id=\"lp-badge\" class=\"badge\">loading\u2026</span>\n        <button class=\"btn btn-accent\" type=\"button\" id=\"lp-new-btn\">\uff0b New programme</button>\n        <!-- The card is network-wide, so no city picker is shown. The API is still addressed by a\n             city slug (any city resolves to the same network programme); this holds the slug the\n             page already knows about, hidden because the choice is meaningless to the admin. -->\n        <select id=\"lp-directory\" style=\"display:none\"></select>\n      </div>\n\n      <div id=\"lp-list\" style=\"margin-top:16px\"></div>\n    </div>\n  </div>\n\n  <!-- Advanced Loyalty Management -->\n  <div style=\"max-width:1200px;margin:24px auto;padding:0 24px\">\n    <div class=\"section-label\" id=\"zaarhub-nav-section\">\ud83e\udde0 ZaarHub \u2014 Loyalty</div>\n    <div style=\"display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:16px;margin-top:12px\">\n      <div style=\"background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:20px\">\n        <h3 style=\"font-size:1rem;margin-bottom:8px\">\ud83c\udfaf Loyalty Management</h3>\n        <p style=\"font-size:.85rem;color:var(--text-secondary);margin-bottom:12px\">Credit rates, purchase PINs, offers, badges, QR codes, and scan history.</p>\n        <a href=\"#loyalty-programme-section\" class=\"btn btn-accent\" style=\"display:inline-block;text-align:center;padding:8px 16px;font-size:.85rem\">Set earning rates \u2192</a>\n        <p style=\"font-size:.75rem;color:var(--text-tertiary);margin-top:8px\">ZaarCash per redemption / check-in / visit are configured above and stored in Multi-Directory.</p>\n      </div>\n      <!-- CoreSwift connection screen shipped (card B67 / B91/B117 gap #5). The link below now\n           points at the real #coreswift-connection-section, which drives\n           /integrations/coreswift/connection[/targets|/test|\u2026] \u2014 no more \"link to nowhere\". -->\n      <div style=\"background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:20px\">\n        <h3 style=\"font-size:1rem;margin-bottom:8px\">\ud83d\udd0c Integrations &amp; CRM (CoreSwift)</h3>\n        <p style=\"font-size:.85rem;color:var(--text-secondary);margin-bottom:12px\">Leads, onboarding answers and qualifying surveys are pushed to <b>CoreSwift</b> \u2014 the only external integration this app connects to \u2014 over a server-side connection. The IncentiveSwift connection flow was retired (loyalty is native Multi-Directory). <b>Link a CoreSwift account per network or directory</b> from the Connection screen: the link is probed before it is saved, so \u201cconnected\u201d is never faked, and an unconfigured scope says so.</p>\n        <a href=\"#coreswift-connection-section\" class=\"btn btn-accent\" style=\"display:inline-block;text-align:center;padding:8px 16px;font-size:.85rem\">Manage CoreSwift connection \u2192</a>\n      </div>\n    </div>\n  </div>", 'tail');

MDAdmin.queue(function () {
window.__planSubSave = psubSave;
});

MDAdmin.queue(function () {
window.__planSubDelete = psubDelete;
});

MDAdmin.queue(function () {
window.__planSubLoad = psubLoad;
});

MDAdmin.queue(function () {
psubFillSelects();
});

MDAdmin.queue(function () {
psubLoadTiers().then(psubLoad);
});

var lmNetworks = [];

function lmStatus(msg, ok) {
      var el = document.getElementById('lm-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : '#f87171';
    }

function lmFillTargets() {
      var scopeEl = document.getElementById('lm-scope');
      var sel = document.getElementById('lm-target');
      if (!scopeEl || !sel) return;
      var scope = scopeEl.value;
      var keep = sel.value;
      sel.innerHTML = '';
      var rows = scope === 'network' ? lmNetworks : directories;
      (rows || []).forEach(function (r) {
        var o = document.createElement('option');
        o.value = r.id;
        o.textContent = (r.name || r.slug || r.id) + (scope === 'network' ? '' : ' (' + (r.slug || '') + ')');
        sel.appendChild(o);
      });
      if (keep) sel.value = keep;
    }

function lmScopeChange() { lmFillTargets(); lmLoad(); }

function lmRenderSteps(steps) {
      var host = document.getElementById('lm-steps');
      if (!host) return;
      var rows = (Array.isArray(steps) ? steps : []).slice(0, 3);
      while (rows.length < 3) rows.push({ title: '', body: '' });
      host.innerHTML = rows.map(function (r, i) {
        return '<div style="display:flex;gap:8px;flex-wrap:wrap;margin-bottom:6px">'
          + '<label style="font-size:.72rem;width:52px;display:flex;align-items:center;color:var(--text-secondary)">Step ' + (i + 1) + '</label>'
          + '<input class="pk-input" id="lm-step-' + i + '-title" style="flex:1;min-width:180px" placeholder="Title" value="' + String(r.title || '').replace(/"/g, '&quot;') + '">'
          + '<input class="pk-input" id="lm-step-' + i + '-body" style="flex:2;min-width:240px" placeholder="Body" value="' + String(r.body || '').replace(/"/g, '&quot;') + '">'
          + '</div>';
      }).join('');
    }

function lmPreviewTicker(t) {
      var el = document.getElementById('lm-ticker-preview');
      if (!el) return;
      t = t || {};
      el.textContent = 'Real ledger: $' + Number(t.dollars || 0).toFixed(2) + ' reinvested · '
        + Number(t.members || 0) + ' members · ticker currently '
        + (t.visible ? 'VISIBLE' : 'hidden') + ' (threshold $' + Number(t.threshold || 0).toFixed(0) + ')';
    }

function lmLoad() {
      var scopeEl = document.getElementById('lm-scope');
      var sel = document.getElementById('lm-target');
      if (!scopeEl || !sel || !sel.value) return;
      var scope = scopeEl.value, id = sel.value;
      lmStatus('Loading…', true);
      apiGet('/loyalty-messaging/settings?scope=' + encodeURIComponent(scope) + '&id=' + encodeURIComponent(id))
        .then(function (d) {
          var row = d.row || {};
          document.getElementById('lm-enabled').checked = d.exists ? !!row.enabled : true;
          document.getElementById('lm-headline').value = row.headline || '';
          document.getElementById('lm-subheadline').value = row.subheadline || '';
          document.getElementById('lm-cta-label').value = row.cta_label || '';
          document.getElementById('lm-cta-url').value = row.cta_url || '';
          document.getElementById('lm-show-earn').checked = d.exists ? !!row.show_earn_claims : true;
          document.getElementById('lm-pill').value = row.pill_text || '';
          document.getElementById('lm-earn-title').value = row.earn_card_title || '';
          document.getElementById('lm-earn-body').value = row.earn_card_body || '';
          document.getElementById('lm-redeem-title').value = row.redeem_card_title || '';
          document.getElementById('lm-redeem-body').value = row.redeem_card_body || '';
          document.getElementById('lm-ticker-enabled').checked = d.exists ? !!row.ticker_enabled : true;
          var thr = d.exists ? row.ticker_threshold : 100;
          document.getElementById('lm-ticker-threshold').value = (thr === null || thr === undefined) ? 100 : thr;
          var steps = (row && row.steps) ? row.steps : ((d.defaults && d.defaults.steps) || []);
          lmRenderSteps(steps);
          lmPreviewTicker(d.ticker);
          var note;
          if (d.exists) {
            note = 'Saved settings for ';
          } else if (d.inherited) {
            note = 'No copy of its own — this page inherits the ' +
              (d.inherited.directory_id ? 'directory' : 'network') + ' copy. Save to give it its own. ';
          } else {
            note = 'No settings yet — built-in defaults shown for ';
          }
          lmStatus(note + scope +
                   (d.currency_name ? ' · currency ' + d.currency_name : ''), true);
        })
        .catch(function (e) { lmStatus('Load failed: ' + e.message, false); });
    }

function lmSave() {
      var scopeEl = document.getElementById('lm-scope');
      var sel = document.getElementById('lm-target');
      if (!scopeEl || !sel || !sel.value) { lmStatus('Pick a scope and a target first', false); return; }
      var steps = [];
      for (var i = 0; i < 3; i++) {
        var t = document.getElementById('lm-step-' + i + '-title');
        var b = document.getElementById('lm-step-' + i + '-body');
        var tv = t ? t.value.trim() : '';
        var bv = b ? b.value.trim() : '';
        if (tv || bv) steps.push({ title: tv, body: bv });
      }
      var thrEl = document.getElementById('lm-ticker-threshold');
      var thr = parseFloat(thrEl ? thrEl.value : '100');
      if (isNaN(thr) || thr < 0) thr = 100;
      var body = {
        scope: scopeEl.value,
        id: sel.value,
        enabled: document.getElementById('lm-enabled').checked,
        headline: document.getElementById('lm-headline').value,
        subheadline: document.getElementById('lm-subheadline').value,
        cta_label: document.getElementById('lm-cta-label').value,
        cta_url: document.getElementById('lm-cta-url').value,
        show_earn_claims: document.getElementById('lm-show-earn').checked,
        pill_text: document.getElementById('lm-pill').value,
        steps: steps,
        earn_card_title: document.getElementById('lm-earn-title').value,
        earn_card_body: document.getElementById('lm-earn-body').value,
        redeem_card_title: document.getElementById('lm-redeem-title').value,
        redeem_card_body: document.getElementById('lm-redeem-body').value,
        ticker_enabled: document.getElementById('lm-ticker-enabled').checked,
        ticker_threshold: thr
      };
      lmStatus('Saving…', true);
      apiPut('/loyalty-messaging/settings', body)
        .then(function () {
          lmStatus('Saved — the homepage and every city page now show this.', true);
          showToast('Loyalty messaging saved');
          lmLoad();
        })
        .catch(function (e) { lmStatus('Save failed: ' + e.message, false); });
    }

function lpSlug() {
      var sel = document.getElementById('lp-directory');
      return sel ? sel.value : '';
    }

function lpEsc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c];
      });
    }

function lpFillDirectories() {
      var sel = document.getElementById('lp-directory');
      if (!sel) return;
      var current = sel.value;
      sel.innerHTML = '';
      (directories || []).forEach(function (d) {
        var o = document.createElement('option');
        o.value = d.slug;
        o.textContent = (d.name || 'Directory') + ' (' + (d.slug || '') + ')';
        sel.appendChild(o);
      });
      if (current) sel.value = current;
    }

var lpDirsTried = false;

function loadLoyaltyPrograms() {
      // This card can initialise before the panel's directory list has arrived; without this the
      // picker renders empty and the card reads "no directory selected" forever.
      if ((!directories || !directories.length) && !lpDirsTried) {
        lpDirsTried = true;
        return apiGet('/directories').then(function (res) {
          var list = (res && (res.directories || res)) || [];
          if (list.length) directories = list;
          return loadLoyaltyPrograms();
        })['catch'](function () { return loadLoyaltyPrograms(); });
      }
      lpFillDirectories();
      var slug = lpSlug();
      var badge = document.getElementById('lp-badge');
      var list = document.getElementById('lp-list');
      if (!badge || !list) return;
      if (!slug) { badge.textContent = 'no directory selected'; return; }
      return apiGet('/directories/' + encodeURIComponent(slug) + '/loyalty/programs')
        .then(function (res) {
          var progs = (res && res.programs) || [];
          badge.textContent = progs.length + ' programme' + (progs.length === 1 ? '' : 's') + ' · network-wide';
          list.innerHTML = progs.length ? progs.map(lpRow).join('')
            : '<p style="font-size:.85rem;color:var(--text-secondary)">No programme yet — "New programme" creates one so customers start earning ZaarCash.</p>';
        })
        .catch(function (e) {
          badge.textContent = 'error';
          list.innerHTML = '<p style="font-size:.85rem;color:#f87171">' + lpEsc(e.message) + '</p>';
        });
    }

var LP_UNITS_PER_DOLLAR = 100;

function lpUsd(units) {
      return 'US$' + (Number(units || 0) / LP_UNITS_PER_DOLLAR).toFixed(2);
    }

function lpNum(v, dflt) {
      var n = Number(v);
      return (v == null || isNaN(n)) ? dflt : n;
    }

function lpRow(p) {
      var cur = lpEsc(p.currency_name || 'ZaarCash');
      var rate = lpNum(p.earn_rate, 1);
      var cap = lpNum(p.redemption_cap_pct, 10);
      var minBal = lpNum(p.min_redeem_balance, 100);
      var noFree = (p.exclude_free_items == null) ? true : !!p.exclude_free_items;
      var tiersOn = !!p.tiers_enabled;
      var msOn = !!p.milestones_enabled;
      return '<div style="border:1px solid var(--border);border-radius:var(--radius);padding:14px;margin-bottom:10px" data-program="' + lpEsc(p.id) + '">' +
        '<div style="display:flex;gap:12px;flex-wrap:wrap;align-items:center">' +
          '<input class="input" style="min-width:200px" value="' + lpEsc(p.name) + '" data-f="name" placeholder="Programme name">' +
          '<label style="font-size:.8rem;color:var(--text-secondary)">' + cur + ' per redemption <input class="input" type="number" min="0" style="width:90px" value="' + (p.points_per_redemption || 0) + '" data-f="points_per_redemption"></label>' +
          '<label style="font-size:.8rem;color:var(--text-secondary)">per check-in <input class="input" type="number" min="0" style="width:90px" value="' + (p.points_per_checkin || 0) + '" data-f="points_per_checkin"></label>' +
          '<label style="font-size:.8rem;color:var(--text-secondary)">per visit <input class="input" type="number" min="0" style="width:90px" value="' + (p.points_per_visit || 0) + '" data-f="points_per_visit"></label>' +
          '<label style="font-size:.8rem;color:var(--text-secondary)"><input type="checkbox" data-f="is_active" ' + (p.is_active ? 'checked' : '') + '> active</label>' +
          '<button class="btn btn-accent" type="button" data-save="' + lpEsc(p.id) + '">Save</button>' +
        '</div>' +
        // The currency itself is per-programme and admin-owned: a buyer running their own brand
        // renames the points, picks the symbol and the colour here — nothing is hard-coded.
        '<div style="display:flex;gap:12px;flex-wrap:wrap;align-items:center;margin-top:8px;padding-top:8px;border-top:1px dashed var(--border)">' +
          '<label style="font-size:.8rem;color:var(--text-secondary)">The currency is called <input class="input" style="width:150px" value="' + lpEsc(p.currency_name || '') + '" data-f="currency_name" placeholder="ZaarCash"></label>' +
          '<label style="font-size:.8rem;color:var(--text-secondary)">Symbol <input class="input" style="width:60px" value="' + lpEsc(p.currency_icon || '') + '" data-f="currency_icon" placeholder="💎"></label>' +
          '<label style="font-size:.8rem;color:var(--text-secondary)">Colour <input type="color" style="width:44px;height:30px;padding:2px" value="' + lpColor(p.currency_color) + '" data-f="currency_color" title="Currency colour"></label>' +
          '<label style="font-size:.8rem;color:var(--text-secondary)"><input type="checkbox" data-f="milestones_enabled" ' + (msOn ? 'checked' : '') + '> milestones on</label>' +
          '<button class="btn btn-ghost btn-sm" type="button" data-ms="' + lpEsc(p.id) + '">🏁 Milestones' + (msOn ? '' : ' (off)') + '</button>' +
        '</div>' +
        '<div style="display:flex;gap:12px;flex-wrap:wrap;align-items:center;margin-top:8px;padding-top:8px;border-top:1px dashed var(--border)">' +
          '<label style="font-size:.8rem;color:var(--text-secondary)">' + cur + ' earned per $1 spent <input class="input" type="number" min="0" step="0.1" style="width:90px" value="' + rate + '" data-f="earn_rate"></label>' +
          '<label style="font-size:.8rem;color:var(--text-secondary)">max % of a bill payable <input class="input" type="number" min="0" max="100" style="width:80px" value="' + cap + '" data-f="redemption_cap_pct"></label>' +
          '<label style="font-size:.8rem;color:var(--text-secondary)">minimum balance to redeem <input class="input" type="number" min="0" style="width:100px" value="' + minBal + '" data-f="min_redeem_balance"></label>' +
          '<label style="font-size:.8rem;color:var(--text-secondary)">lifetime earned before redeeming <input class="input" type="number" min="0" style="width:100px" value="' + lpNum(p.min_lifetime_floor, 0) + '" data-f="min_lifetime_floor"></label>' +
          '<label style="font-size:.8rem;color:var(--text-secondary)"><input type="checkbox" data-f="exclude_free_items" ' + (noFree ? 'checked' : '') + '> free items earn nothing</label>' +
        '</div>' +
        // Membership levels (tiers) had a full API and NO admin control: the operator could see the
        // badge on the scanner but could never create, edit or remove a level from the console.
        '<div style="display:flex;gap:12px;flex-wrap:wrap;align-items:center;margin-top:8px;padding-top:8px;border-top:1px dashed var(--border)">' +
          '<label style="font-size:.8rem;color:var(--text-secondary)"><input type="checkbox" data-f="tiers_enabled" ' + (tiersOn ? 'checked' : '') + '> membership levels on</label>' +
          '<button class="btn btn-ghost btn-sm" type="button" data-tiers="' + lpEsc(p.id) + '">🏅 Membership levels</button>' +
          '<span style="font-size:.75rem;color:var(--text-tertiary)">The ranks a loyal customer climbs — each one unlocks once they earn past a threshold.</span>' +
        '</div>' +
        '<div id="lp-tiers-' + lpEsc(p.id) + '" hidden></div>' +
        '<p style="font-size:.75rem;color:var(--text-tertiary);margin-top:6px">' +
          (p.network_id && !p.directory_id ? '🌐 Network-wide — applies to every city, including new ones. ' : '') +
          'Currency: ' + lpEsc(p.currency_name || 'ZaarCash') + ' ' + lpEsc(p.currency_icon || '') + ' · id ' + lpEsc(String(p.id).slice(0, 8)) +
          '<br>💱 100 ' + cur + ' = US$1.00 — ' + cur + ' per $1 spent = ' + lpUsd(rate) + ' earned, minimum balance = ' +
          minBal + ' (' + lpUsd(minBal) + '), cap = ' + cap + '% of a bill (' + cur + ' pays up to ' + lpUsd(cap * 100) + ' on a $100 bill).</p>' +
        '<div id="lp-ms-' + lpEsc(p.id) + '" hidden></div>' +
      '</div>';
    }

function lpColor(v) {
      return (/^#[0-9a-fA-F]{6}$/.test(String(v || ''))) ? v : '#0ea5e9';
    }

var LP_TRIGGERS = [
      { v: 'checkin_count', label: 'check-ins completed' },
      { v: 'lifetime_points', label: 'currency earned (lifetime)' },
      { v: 'balance', label: 'balance held' }
    ];

function lpTriggerLabel(v) {
      for (var i = 0; i < LP_TRIGGERS.length; i++) { if (LP_TRIGGERS[i].v === v) return LP_TRIGGERS[i].label; }
      return v + ' (treated as currency earned)';
    }

function lpMsRows(pid, ms) {
      var opts = LP_TRIGGERS.map(function (t) { return '<option value="' + t.v + '">' + lpEsc(t.label) + '</option>'; }).join('');
      return '<div style="border:1px dashed var(--border);border-radius:var(--radius);padding:12px;margin-top:8px">' +
        '<div style="font-size:.85rem;font-weight:600;margin-bottom:6px">🏁 Milestones — bonus currency credited automatically the moment a member crosses a threshold</div>' +
        '<p style="font-size:.75rem;color:var(--text-tertiary);margin:0 0 8px">A bonus is paid once per member, on the earn event that crosses it. Milestones must be switched <b>on</b> above or they never fire.</p>' +
        (ms.length ? ms.map(function (m) {
          return '<div style="display:flex;gap:10px;flex-wrap:wrap;align-items:center;padding:6px 0;border-top:1px solid var(--border)">' +
            '<b style="font-size:.85rem;min-width:140px">' + lpEsc(m.name) + '</b>' +
            '<span style="font-size:.8rem;color:var(--text-secondary)">when ' + lpEsc(lpTriggerLabel(m.trigger_type)) + ' reaches <b>' + Number(m.trigger_value || 0) + '</b></span>' +
            '<span class="badge">+' + Number(m.bonus_points || 0) + ' bonus</span>' +
            '<button class="btn btn-ghost btn-sm" type="button" data-msdel="' + lpEsc(m.id) + '" data-msprog="' + lpEsc(pid) + '">Delete</button>' +
          '</div>';
        }).join('') : '<p style="font-size:.82rem;color:var(--text-secondary);margin:4px 0">No milestones yet.</p>') +
        '<div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center;margin-top:10px;padding-top:10px;border-top:1px solid var(--border)">' +
          '<input class="input" id="ms-name-' + lpEsc(pid) + '" placeholder="Milestone name (e.g. 10th visit)" style="min-width:180px">' +
          '<select class="input" id="ms-trig-' + lpEsc(pid) + '">' + opts + '</select>' +
          '<label style="font-size:.8rem;color:var(--text-secondary)">reaches <input class="input" type="number" min="1" value="10" style="width:80px" id="ms-val-' + lpEsc(pid) + '"></label>' +
          '<label style="font-size:.8rem;color:var(--text-secondary)">bonus <input class="input" type="number" min="0" value="50" style="width:80px" id="ms-bonus-' + lpEsc(pid) + '"></label>' +
          '<button class="btn btn-accent btn-sm" type="button" data-msadd="' + lpEsc(pid) + '">＋ Add milestone</button>' +
          '<span class="feature-status" id="ms-status-' + lpEsc(pid) + '"></span>' +
        '</div>' +
      '</div>';
    }

function lpMsLoad(pid) {
      var box = document.getElementById('lp-ms-' + pid);
      var slug = lpSlug();
      if (!box) return;
      box.hidden = false;
      box.innerHTML = '<p style="font-size:.82rem;color:var(--text-secondary)">loading milestones…</p>';
      if (!slug) { box.innerHTML = '<p style="font-size:.82rem;color:#f87171">Pick a directory first.</p>'; return; }
      return apiGet('/directories/' + encodeURIComponent(slug) + '/loyalty/programs/' + encodeURIComponent(pid) + '/milestones')
        .then(function (res) { box.innerHTML = lpMsRows(pid, (res && res.milestones) || []); })
        .catch(function (e) {
          box.innerHTML = '<p style="font-size:.82rem;color:#f87171">Could not load milestones: ' + lpEsc(e.message) + '</p>';
        });
    }

function lpMsStatus(pid, msg) {
      var el = document.getElementById('ms-status-' + pid);
      if (el) el.textContent = msg || '';
    }

function lpMsAdd(pid) {
      var slug = lpSlug();
      var name = (document.getElementById('ms-name-' + pid) || {}).value || '';
      if (!slug) { return; }
      if (!name.trim()) { lpMsStatus(pid, 'Give the milestone a name'); return; }
      lpMsStatus(pid, 'saving…');
      return apiPost('/directories/' + encodeURIComponent(slug) + '/loyalty/programs/' + encodeURIComponent(pid) + '/milestones', {
        name: name,
        trigger_type: (document.getElementById('ms-trig-' + pid) || {}).value || 'checkin_count',
        trigger_value: parseInt((document.getElementById('ms-val-' + pid) || {}).value || '0', 10),
        bonus_points: parseInt((document.getElementById('ms-bonus-' + pid) || {}).value || '0', 10),
        once_per_member: true
      }).then(function () { return lpMsLoad(pid); })
        .then(function () { lpMsStatus(pid, 'added ✓'); })
        .catch(function (e) { lpMsStatus(pid, 'failed: ' + e.message); });
    }

function lpMsDelete(pid, mid) {
      var slug = lpSlug();
      if (!slug) { return; }
      if (!confirm('Delete this milestone? Bonus currency members already earned stays with them.')) { return; }
      lpMsStatus(pid, 'deleting…');
      return apiFetch('DELETE', '/directories/' + encodeURIComponent(slug) + '/loyalty/programs/' + encodeURIComponent(pid) + '/milestones/' + encodeURIComponent(mid))
        .then(function () { return lpMsLoad(pid); })
        .then(function () { lpMsStatus(pid, 'deleted ✓'); })
        .catch(function (e) { lpMsStatus(pid, 'failed: ' + e.message); });
    }

function lpTiersStatus(pid, msg) {
      var el = document.getElementById('tiers-status-' + pid);
      if (el) el.textContent = msg || '';
    }

function lpTiersLoad(pid) {
      var box = document.getElementById('lp-tiers-' + pid);
      var slug = lpSlug();
      if (!box) return;
      box.hidden = false;
      box.innerHTML = '<p style="font-size:.82rem;color:var(--text-secondary)">loading levels…</p>';
      if (!slug) { box.innerHTML = '<p style="font-size:.82rem;color:#f87171">Pick a directory first.</p>'; return; }
      return apiGet('/directories/' + encodeURIComponent(slug) + '/loyalty/programs/' + encodeURIComponent(pid) + '/tiers')
        .then(function (res) { box.innerHTML = lpTiersRows(pid, (res && res.tiers) || []); })
        .catch(function (e) {
          box.innerHTML = '<p style="font-size:.82rem;color:#f87171">Could not load levels: ' + lpEsc(e.message) + '</p>';
        });
    }

function lpTiersRows(pid, tiers) {
      return '<div style="border:1px dashed var(--border);border-radius:var(--radius);padding:12px;margin-top:8px">' +
        '<div style="font-size:.85rem;font-weight:600;margin-bottom:6px">🏅 Membership levels — the rank a customer reaches as their lifetime earnings cross a threshold</div>' +
        '<p style="font-size:.75rem;color:var(--text-tertiary);margin:0 0 8px">Levels only apply while “membership levels on” above is ticked. The threshold counts LIFETIME currency earned (not the balance). Change a level’s name, threshold, colour or reward rate and press its Save.</p>' +
        (tiers.length ? tiers.map(function (t) {
          return '<div class="lp-tier-row" data-tier="' + lpEsc(t.id) + '" style="display:flex;gap:10px;flex-wrap:wrap;align-items:flex-end;padding:8px 0;border-top:1px solid var(--border)">' +
            '<label style="font-size:.75rem;color:var(--text-secondary);display:flex;flex-direction:column;gap:3px">Level name<input class="input" style="min-width:150px" value="' + lpEsc(t.name) + '" data-tf="name"></label>' +
            '<label style="font-size:.75rem;color:var(--text-secondary);display:flex;flex-direction:column;gap:3px">lifetime earned to reach it<input class="input" type="number" min="0" style="width:120px" value="' + lpNum(t.min_points, 0) + '" data-tf="min_points"></label>' +
            '<label style="font-size:.75rem;color:var(--text-secondary);display:flex;flex-direction:column;gap:3px">badge colour<input type="color" style="width:44px;height:30px;padding:2px" value="' + lpColor(t.color) + '" data-tf="color" title="Badge colour"></label>' +
            '<label style="font-size:.75rem;color:var(--text-secondary);display:flex;flex-direction:column;gap:3px">reward rate (currency per $1)<input class="input" type="number" min="0" step="0.1" style="width:110px" value="' + lpNum(t.multiplier, 1) + '" data-tf="multiplier" title="Multiplies what the member earns per $1 spent, from their next purchase once they reach this level"></label>' +
            '<button class="btn btn-accent btn-sm" type="button" data-tiersave="' + lpEsc(pid) + '" data-tierrow="' + lpEsc(t.id) + '">Save</button>' +
            '<button class="btn btn-ghost btn-sm" type="button" data-tierdel="' + lpEsc(t.id) + '" data-tierprog="' + lpEsc(pid) + '">Delete</button>' +
          '</div>';
        }).join('') : '<p style="font-size:.82rem;color:var(--text-secondary);margin:4px 0">No levels yet.</p>') +
        '<div style="display:flex;gap:8px;flex-wrap:wrap;align-items:flex-end;margin-top:10px;padding-top:10px;border-top:1px solid var(--border)">' +
          '<label style="font-size:.75rem;color:var(--text-secondary);display:flex;flex-direction:column;gap:3px">New level name<input class="input" id="tier-name-' + lpEsc(pid) + '" placeholder="e.g. Gold" style="min-width:150px"></label>' +
          '<label style="font-size:.75rem;color:var(--text-secondary);display:flex;flex-direction:column;gap:3px">lifetime earned to reach it<input class="input" type="number" min="0" value="50" style="width:120px" id="tier-min-' + lpEsc(pid) + '"></label>' +
          '<label style="font-size:.75rem;color:var(--text-secondary);display:flex;flex-direction:column;gap:3px">badge colour<input type="color" value="#0ea5e9" style="width:44px;height:30px;padding:2px" id="tier-color-' + lpEsc(pid) + '"></label>' +
          '<label style="font-size:.75rem;color:var(--text-secondary);display:flex;flex-direction:column;gap:3px">reward rate<input class="input" type="number" min="0" step="0.1" value="1" style="width:100px" id="tier-mult-' + lpEsc(pid) + '"></label>' +
          '<button class="btn btn-accent btn-sm" type="button" data-tieradd="' + lpEsc(pid) + '">＋ Add level</button>' +
          '<span class="feature-status" id="tiers-status-' + lpEsc(pid) + '"></span>' +
        '</div>' +
      '</div>';
    }

function lpNumEl(id, dflt) {
      var el = document.getElementById(id);
      return el ? el.value : dflt;
    }

function lpTierAdd(pid) {
      var slug = lpSlug();
      if (!slug) return;
      var name = String(lpNumEl('tier-name-' + pid, '')).trim();
      if (!name) { lpTiersStatus(pid, 'a level needs a name'); return; }
      var body = {
        name: name,
        min_points: parseInt(lpNumEl('tier-min-' + pid, '0') || '0', 10) || 0,
        color: lpNumEl('tier-color-' + pid, '#0ea5e9') || '#0ea5e9',
        multiplier: parseFloat(lpNumEl('tier-mult-' + pid, '1') || '1') || 1
      };
      lpTiersStatus(pid, 'adding…');
      return apiPost('/directories/' + encodeURIComponent(slug) + '/loyalty/programs/' + encodeURIComponent(pid) + '/tiers', body)
        .then(function () { return lpTiersLoad(pid); })
        .then(function () { lpTiersStatus(pid, 'added ✓'); })
        .catch(function (e) { lpTiersStatus(pid, 'failed: ' + e.message); });
    }

function lpTierSave(pid, tid) {
      var slug = lpSlug();
      var row = document.querySelector('.lp-tier-row[data-tier="' + tid + '"]');
      if (!slug || !row) return;
      var nameEl = row.querySelector('[data-tf="name"]');
      var name = nameEl ? String(nameEl.value || '').trim() : '';
      if (!name) { lpTiersStatus(pid, 'a level needs a name'); return; }
      var body = {
        name: name,
        min_points: parseInt((row.querySelector('[data-tf="min_points"]') || {}).value || '0', 10) || 0,
        color: (row.querySelector('[data-tf="color"]') || {}).value || '#0ea5e9',
        multiplier: parseFloat((row.querySelector('[data-tf="multiplier"]') || {}).value || '1') || 1
      };
      lpTiersStatus(pid, 'saving…');
      return apiPut('/directories/' + encodeURIComponent(slug) + '/loyalty/programs/' + encodeURIComponent(pid) + '/tiers/' + encodeURIComponent(tid), body)
        .then(function () { return lpTiersLoad(pid); })
        .then(function () { lpTiersStatus(pid, 'saved ✓'); })
        .catch(function (e) { lpTiersStatus(pid, 'failed: ' + e.message); });
    }

function lpTierDelete(pid, tid) {
      var slug = lpSlug();
      if (!slug) return;
      if (!confirm('Delete this membership level? Customers already on it keep their currency but lose the badge at their next visit.')) return;
      lpTiersStatus(pid, 'deleting…');
      return apiFetch('DELETE', '/directories/' + encodeURIComponent(slug) + '/loyalty/programs/' + encodeURIComponent(pid) + '/tiers/' + encodeURIComponent(tid))
        .then(function () { return lpTiersLoad(pid); })
        .then(function () { lpTiersStatus(pid, 'deleted ✓'); })
        .catch(function (e) { lpTiersStatus(pid, 'failed: ' + e.message); });
    }

function saveLoyaltyProgram(id) {
      var slug = lpSlug();
      var box = document.querySelector('[data-program="' + id + '"]');
      var badge = document.getElementById('lp-badge');
      if (!slug || !box) return;
      var body = {};
      Array.prototype.forEach.call(box.querySelectorAll('[data-f]'), function (el) {
        var f = el.getAttribute('data-f');
        if (el.type === 'checkbox') body[f] = el.checked;
        else if (el.type === 'number') body[f] = (f === 'earn_rate') ? parseFloat(el.value || '0') : parseInt(el.value || '0', 10);
        else body[f] = el.value;
      });
      badge.textContent = 'saving…';
      return apiPut('/directories/' + encodeURIComponent(slug) + '/loyalty/programs/' + encodeURIComponent(id), body)
        .then(function () { badge.textContent = 'saved ✓'; loadLoyaltyPrograms(); })
        .catch(function (e) { badge.textContent = 'save failed'; alert(e.message); });
    }

function createLoyaltyProgram() {
      var slug = lpSlug();
      if (!slug) { alert('Pick a directory first.'); return; }
      var name = prompt('Programme name', 'Loyalty Rewards');
      if (!name) return;
      return apiPost('/directories/' + encodeURIComponent(slug) + '/loyalty/programs', {
        name: name, points_per_redemption: 0, points_per_checkin: 10, points_per_visit: 5, is_active: true,
        earn_rate: 1, redemption_cap_pct: 10, min_redeem_balance: 100, min_lifetime_floor: 0, exclude_free_items: true
      }).then(loadLoyaltyPrograms).catch(function (e) { alert(e.message); });
    }

MDAdmin.queue(function () {
(function wireLoyaltyCard() {
      var sel = document.getElementById('lp-directory');
      if (sel) sel.addEventListener('change', loadLoyaltyPrograms);
      var btn = document.getElementById('lp-new-btn');
      if (btn) btn.addEventListener('click', createLoyaltyProgram);
      var list = document.getElementById('lp-list');
      if (list) {
        list.addEventListener('click', function (e) {
          var b = e.target.closest ? e.target.closest('[data-save]') : null;
          if (b) { saveLoyaltyProgram(b.getAttribute('data-save')); return; }
          var ms = e.target.closest ? e.target.closest('[data-ms]') : null;
          if (ms) { lpMsLoad(ms.getAttribute('data-ms')); return; }
          var add = e.target.closest ? e.target.closest('[data-msadd]') : null;
          if (add) { lpMsAdd(add.getAttribute('data-msadd')); return; }
          var del = e.target.closest ? e.target.closest('[data-msdel]') : null;
          if (del) { lpMsDelete(del.getAttribute('data-msprog'), del.getAttribute('data-msdel')); return; }
          var tks = e.target.closest ? e.target.closest('[data-tiers]') : null;
          if (tks) { lpTiersLoad(tks.getAttribute('data-tiers')); return; }
          var tad = e.target.closest ? e.target.closest('[data-tieradd]') : null;
          if (tad) { lpTierAdd(tad.getAttribute('data-tieradd')); return; }
          var tsv = e.target.closest ? e.target.closest('[data-tiersave]') : null;
          if (tsv) { lpTierSave(tsv.getAttribute('data-tiersave'), tsv.getAttribute('data-tierrow')); return; }
          var tdl = e.target.closest ? e.target.closest('[data-tierdel]') : null;
          if (tdl) { lpTierDelete(tdl.getAttribute('data-tierprog'), tdl.getAttribute('data-tierdel')); return; }
        });
      }
    })();
});
