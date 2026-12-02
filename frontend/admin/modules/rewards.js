/* Module: rewards — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("rewards", "      <!-- \ud83c\udf81 Referral programme (card B48) \u2014 a member's code is minted on the visitor side\n           (POST /visitor/referrals/generate); this is the operator half: the pending queue,\n           verify/reject, and the per-directory reward amounts. Amounts live on the directory\n           (zaarhub_config.referral_rewards) with working defaults, so a buyer tunes their own\n           programme from the panel \u2014 no SQL, no hardcoding. -->\n      <div class=\"feature-card\" id=\"referral-section\">\n        <h3>\ud83c\udf81 Referral Programme</h3>\n        <p class=\"feature-subtitle\">A member shares their code (visitor portal \u2192 Refer a friend); every signup that uses it lands here as <b>pending</b>. Verifying a referral pays the referrer this directory's own reward \u2014 in the directory's currency \u2014 and records it on the row. Amounts are per directory and editable below.</p>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:10px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Directory\n            <select class=\"pk-input\" id=\"rf-dir\" onchange=\"window.__rfLoad()\"></select></label>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__rfLoad()\">\u21bb Reload</button>\n        </div>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Visitor \u2192 visitor\n            <input class=\"pk-input\" id=\"rf-v2v\" type=\"number\" min=\"0\" step=\"1\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Business \u2192 business\n            <input class=\"pk-input\" id=\"rf-b2b\" type=\"number\" min=\"0\" step=\"1\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Business \u2192 visitor\n            <input class=\"pk-input\" id=\"rf-b2v\" type=\"number\" min=\"0\" step=\"1\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Visitor \u2192 business\n            <input class=\"pk-input\" id=\"rf-v2b\" type=\"number\" min=\"0\" step=\"1\"></label>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__rfSaveRewards()\">Save amounts</button>\n        </div>\n        <h4 style=\"margin:16px 0 6px;font-size:.95rem\">Referrals for this directory</h4>\n        <div class=\"pk-controls\" style=\"margin-bottom:8px;gap:8px\">\n          <select class=\"pk-input\" id=\"rf-status-filter\" onchange=\"window.__rfLoad()\">\n            <option value=\"\">All statuses</option>\n            <option value=\"pending\">Pending</option>\n            <option value=\"paid\">Paid</option>\n            <option value=\"expired\">Expired</option>\n          </select>\n        </div>\n        <div id=\"rf-list\"></div>\n        <div class=\"feature-status\" id=\"rf-status-msg\"></div>\n      </div>\n\n      <!-- \ud83e\ude99 Signup rewards (card B49) \u2014 ONE per-directory rule fired by EVERY signup path\n           (customer register, supplier register, business claim). Amounts live on the\n           directory (zaarhub_config.signup_rewards); 0 = off, so nothing is promised until\n           the admin sets a number. No SQL, no hardcoding. -->\n      <div class=\"feature-card\" id=\"signup-reward-section\">\n        <h3>\ud83e\ude99 Signup Rewards</h3>\n        <p class=\"feature-subtitle\">What a new account is credited, in this directory's currency, the moment it signs up \u2014 on <b>every</b> path: a customer registering, a supplier registering, or a business owner claiming a listing. Each value is per directory; <b>0 = off</b>. Nothing is credited until you set a number here.</p>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:10px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Directory\n            <select class=\"pk-input\" id=\"sr-dir\" onchange=\"window.__srLoad()\"></select></label>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__srLoad()\">\u21bb Reload</button>\n        </div>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Customer signup\n            <input class=\"pk-input\" id=\"sr-visitor\" type=\"number\" min=\"0\" step=\"1\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Supplier signup\n            <input class=\"pk-input\" id=\"sr-supplier\" type=\"number\" min=\"0\" step=\"1\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Business claim\n            <input class=\"pk-input\" id=\"sr-business\" type=\"number\" min=\"0\" step=\"1\"></label>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__srSave()\">Save rewards</button>\n        </div>\n        <div class=\"feature-status\" id=\"sr-status-msg\"></div>\n      </div>", 'main');

MDAdmin.queue(function () {
window.__lmScopeChange = lmScopeChange;
});

MDAdmin.queue(function () {
window.__lmLoad = lmLoad;
});

MDAdmin.queue(function () {
window.__lmSave = lmSave;
});

function rfStatus(msg, ok) {
      var el = document.getElementById('rf-status-msg');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : '#f87171';
    }

function rfFillDirs() {
      var sel = document.getElementById('rf-dir');
      if (!sel) return;
      var keep = sel.value;
      sel.innerHTML = '';
      (directories || []).forEach(function (r) {
        var o = document.createElement('option');
        o.value = r.id;
        o.textContent = (r.name || r.slug || r.id) + ' (' + (r.slug || '') + ')';
        sel.appendChild(o);
      });
      if (keep) sel.value = keep;
    }

function rfLoad() {
      var dir = document.getElementById('rf-dir');
      if (!dir) return;
      if (!dir.options.length) rfFillDirs();
      if (!dir.value) { rfStatus('No directory selected yet', false); return; }
      rfStatus('Loading…', true);
      apiGet('/admin/referral-settings?directory_id=' + encodeURIComponent(dir.value))
        .then(function (d) {
          var r = d.rewards || {};
          document.getElementById('rf-v2v').value = r.visitor_to_visitor;
          document.getElementById('rf-b2b').value = r.business_to_business;
          document.getElementById('rf-b2v').value = r.business_to_visitor;
          document.getElementById('rf-v2b').value = r.visitor_to_business;
        })
        .catch(function (e) { rfStatus('Amounts load failed: ' + e.message, false); });
      var st = document.getElementById('rf-status-filter');
      var q = '/admin/referrals?directory_id=' + encodeURIComponent(dir.value);
      if (st && st.value) q += '&status=' + encodeURIComponent(st.value);
      apiGet(q)
        .then(function (d) {
          var host = document.getElementById('rf-list');
          var rows = d.referrals || [];
          if (!rows.length) {
            host.innerHTML = '<div style="font-size:.8rem;color:var(--text-secondary)">No referrals for this directory yet.</div>';
            rfStatus('Loaded', true);
            return;
          }
          host.innerHTML = rows.map(function (x) {
            var actions = (x.status === 'paid')
              ? ''
              : (x.used
                ? '<button class="btn btn-accent btn-sm" type="button" onclick="window.__rfVerify(\'' + x.id + '\')">Verify &amp; pay</button> '
                  + '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__rfReject(\'' + x.id + '\')">Reject</button>'
                : '<span style="font-size:.75rem;color:var(--text-secondary)">code not used yet</span>');
            return '<div style="display:flex;flex-wrap:wrap;gap:10px;align-items:center;border-bottom:1px solid var(--border);padding:6px 0">'
              + '<code>' + (x.referral_code || '') + '</code>'
              + '<span>' + (x.referee_email || '') + '</span>'
              + '<span style="color:var(--text-secondary)">' + (x.referee_name || '') + '</span>'
              + '<span style="font-weight:600">' + (x.status || '') + '</span>'
              + '<span>' + (x.zaarcash_earned || 0) + ' awarded</span>'
              + '<span style="margin-left:auto">' + actions + '</span>'
              + '</div>';
          }).join('');
          rfStatus('Loaded ' + rows.length + ' referral(s)', true);
        })
        .catch(function (e) { rfStatus('Referrals load failed: ' + e.message, false); });
    }

function rfSaveRewards() {
      var dir = document.getElementById('rf-dir');
      if (!dir || !dir.value) { rfStatus('No directory selected', false); return; }
      var num = function (id) {
        var el = document.getElementById(id);
        var v = parseInt(el ? el.value : '', 10);
        return isNaN(v) || v < 0 ? 0 : v;
      };
      rfStatus('Saving…', true);
      apiPut('/admin/referral-settings', {
        directory_id: dir.value,
        visitor_to_visitor: num('rf-v2v'),
        business_to_business: num('rf-b2b'),
        business_to_visitor: num('rf-b2v'),
        visitor_to_business: num('rf-v2b')
      }).then(function () {
        rfStatus('Reward amounts saved for this directory.', true);
        showToast('Referral rewards saved');
        rfLoad();
      }).catch(function (e) { rfStatus('Save failed: ' + e.message, false); });
    }

function rfVerify(id) {
      rfStatus('Verifying…', true);
      apiPost('/admin/referrals/' + id + '/verify', {})
        .then(function (d) {
          rfStatus('Verified — ' + (d.reward || 0) + ' awarded to the referrer.', true);
          showToast('Referral verified');
          rfLoad();
        })
        .catch(function (e) { rfStatus('Verify failed: ' + e.message, false); });
    }

function rfReject(id) {
      rfStatus('Rejecting…', true);
      apiPost('/admin/referrals/' + id + '/reject', {})
        .then(function () { rfStatus('Referral rejected.', true); rfLoad(); })
        .catch(function (e) { rfStatus('Reject failed: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__rfLoad = rfLoad;
});

MDAdmin.queue(function () {
window.__rfSaveRewards = rfSaveRewards;
});

MDAdmin.queue(function () {
window.__rfVerify = rfVerify;
});

MDAdmin.queue(function () {
window.__rfReject = rfReject;
});

function srStatus(msg, ok) {
      var el = document.getElementById('sr-status-msg');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : '#f87171';
    }

function srFillDirs() {
      var sel = document.getElementById('sr-dir');
      if (!sel) return;
      var keep = sel.value;
      sel.innerHTML = '';
      (directories || []).forEach(function (r) {
        var o = document.createElement('option');
        o.value = r.id;
        o.textContent = (r.name || r.slug || r.id) + ' (' + (r.slug || '') + ')';
        sel.appendChild(o);
      });
      if (keep) sel.value = keep;
    }

function srLoad() {
      var dir = document.getElementById('sr-dir');
      if (!dir) return;
      if (!dir.options.length) srFillDirs();
      if (!dir.value) { srStatus('No directory selected yet', false); return; }
      srStatus('Loading…', true);
      apiGet('/admin/signup-reward-settings?directory_id=' + encodeURIComponent(dir.value))
        .then(function (d) {
          var r = d.rewards || {};
          document.getElementById('sr-visitor').value = r.visitor;
          document.getElementById('sr-supplier').value = r.supplier;
          document.getElementById('sr-business').value = r.business;
          srStatus('Loaded — 0 means that path awards nothing.', true);
        })
        .catch(function (e) { srStatus('Load failed: ' + e.message, false); });
    }

function srSave() {
      var dir = document.getElementById('sr-dir');
      if (!dir || !dir.value) { srStatus('No directory selected', false); return; }
      var num = function (id) {
        var el = document.getElementById(id);
        var v = parseInt(el ? el.value : '', 10);
        return isNaN(v) || v < 0 ? 0 : v;
      };
      srStatus('Saving…', true);
      apiPut('/admin/signup-reward-settings', {
        directory_id: dir.value,
        visitor: num('sr-visitor'),
        supplier: num('sr-supplier'),
        business: num('sr-business')
      }).then(function () {
        srStatus('Signup rewards saved for this directory.', true);
        showToast('Signup rewards saved');
        srLoad();
      }).catch(function (e) { srStatus('Save failed: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__srLoad = srLoad;
});

MDAdmin.queue(function () {
window.__srSave = srSave;
});

function srInit() {
      srFillDirs();
      var d = document.getElementById('sr-dir');
      if (d && d.value) srLoad();
    }

MDAdmin.queue(function () {
if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', function () { setTimeout(srInit, 1500); });
    } else {
      setTimeout(srInit, 1500);
    }
});
