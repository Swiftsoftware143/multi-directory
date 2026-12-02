/* Module: transfers — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("transfers", "      <!-- \ud83d\udd04 Ownership Transfers (Round 11 / T2) \u2014 move a listing between owners.\n           Fee, currency, who-pays and whether the host directory stays are entered\n           per transfer (never constants). Accepting moves ownership in ONE\n           transaction and writes the audit trail to business_transfer_events. -->\n      <div class=\"feature-card\" id=\"transfers-section\">\n        <h3>\ud83d\udd04 Ownership Transfers\n          <span class=\"pk-badge pk-missing\" id=\"tr-badge\" style=\"float:right\">loading\u2026</span>\n        </h3>\n        <p class=\"feature-subtitle\">Hand a business listing to a new owner. <b>Fee</b>, <b>who pays it</b> and <b>whether the host directory stays</b> are admin-entered per transfer. Accepting reassigns the owner + claim row atomically (rolled back on any failure) and records the fee in <code>business_transfer_fees</code>; every transition lands in <code>business_transfer_events</code>.</p>\n\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n          <select class=\"pk-input\" id=\"tr-dir\" onchange=\"window.__trLoad()\"><option value=\"\">All directories</option></select>\n          <select class=\"pk-input\" id=\"tr-scope\">\n            <option value=\"all\">All transfers</option>\n            <option value=\"incoming\">Incoming</option>\n            <option value=\"outgoing\">Outgoing</option>\n            <option value=\"history\">History (decided)</option>\n          </select>\n          <select class=\"pk-input\" id=\"tr-status\">\n            <option value=\"\">Any status</option>\n            <option value=\"pending\">pending</option>\n            <option value=\"accepted\">accepted</option>\n            <option value=\"declined\">declined</option>\n            <option value=\"cancelled\">cancelled</option>\n          </select>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__trLoad()\">Reload</button>\n        </div>\n\n        <div style=\"margin-top:14px;border-top:1px solid var(--border,#1e2a3a);padding-top:12px\">\n          <label style=\"font-size:.82rem;font-weight:600;display:block\">\u2795 Start a transfer</label>\n          <div class=\"em-grid\" style=\"margin-top:8px\">\n            <div class=\"em-field\"><label>Business</label><select id=\"tr-biz\"></select></div>\n            <div class=\"em-field\"><label>Incoming owner email</label><input id=\"tr-to-email\" placeholder=\"newowner@example.com\"></div>\n            <div class=\"em-field\"><label>Fee (cents \u2014 0 = free)</label><input id=\"tr-fee\" type=\"number\" min=\"0\" value=\"0\"></div>\n            <div class=\"em-field\"><label>Currency</label><input id=\"tr-currency\" value=\"USD\"></div>\n            <div class=\"em-field\"><label>Who pays the fee</label>\n              <select id=\"tr-fee-direction\">\n                <option value=\"incoming\">Incoming owner pays</option>\n                <option value=\"outgoing\">Outgoing owner pays</option>\n                <option value=\"platform\">Platform absorbs it (waived)</option>\n              </select>\n            </div>\n            <div class=\"em-field\"><label>Host directory</label>\n              <select id=\"tr-host-stays\" onchange=\"window.__trHostToggle()\">\n                <option value=\"true\">Host stays \u2014 listing keeps its directory</option>\n                <option value=\"false\">Re-home the listing</option>\n              </select>\n            </div>\n            <div class=\"em-field\" id=\"tr-target-wrap\" style=\"display:none\"><label>Re-home into directory</label><select id=\"tr-target-dir\"></select></div>\n            <div class=\"em-field\"><label>Notes</label><input id=\"tr-notes\" placeholder=\"optional \u2014 e.g. sale reference\"></div>\n          </div>\n          <div class=\"pk-controls\" style=\"margin-top:8px\">\n            <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__trCreate()\">Start transfer</button>\n            <span class=\"feature-status\" id=\"tr-status-msg\"></span>\n          </div>\n        </div>\n\n        <div id=\"tr-list\" style=\"margin-top:12px\"></div>\n        <div id=\"tr-audit\" style=\"margin-top:12px\"></div>\n      </div>", 'main');

MDAdmin.queue(function () {
window.__chStatements = chStatements;
});

MDAdmin.queue(function () {
window.__chCsv = chCsv;
});

MDAdmin.queue(function () {
window.__chSendStatements = chSendStatements;
});

MDAdmin.queue(function () {
window.__chLoadSchedule = chLoadSchedule;
});

MDAdmin.queue(function () {
window.__chTreasury = chTreasury;
});

var trCfg = { businesses: [], directories: [] };

function trEsc(s) {
      return String(s == null ? '' : s)
        .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
    }

function trMoney(cents, cur) {
      return (cur || 'USD') + ' ' + ((Number(cents) || 0) / 100).toFixed(2);
    }

function trFillSelects() {
      var dirSel = document.getElementById('tr-dir');
      var keep = dirSel.value;
      dirSel.innerHTML = '<option value="">All directories</option>';
      var tgt = document.getElementById('tr-target-dir');
      var keepT = tgt.value;
      tgt.innerHTML = '';
      (trCfg.directories || []).forEach(function (d) {
        var o = document.createElement('option');
        o.value = d.id; o.textContent = d.name;
        dirSel.appendChild(o);
        var o2 = document.createElement('option');
        o2.value = d.id; o2.textContent = d.name;
        tgt.appendChild(o2);
      });
      dirSel.value = keep || '';
      if (keepT) tgt.value = keepT;

      var bizSel = document.getElementById('tr-biz');
      var keepB = bizSel.value;
      bizSel.innerHTML = '<option value="">Select a business…</option>';
      (trCfg.businesses || []).forEach(function (b) {
        var o = document.createElement('option');
        o.value = b.id;
        o.textContent = b.name + (b.owner_email ? ' — owner: ' + b.owner_email : ' — no owner on record');
        bizSel.appendChild(o);
      });
      if (keepB) bizSel.value = keepB;
    }

MDAdmin.queue(function () {
window.__trHostToggle = function () {
      var stays = document.getElementById('tr-host-stays').value === 'true';
      document.getElementById('tr-target-wrap').style.display = stays ? 'none' : '';
    };
});

function loadTransfers() {
      var dir = document.getElementById('tr-dir').value;
      var qs = dir ? '?directory_id=' + encodeURIComponent(dir) : '';
      return apiGet('/transfers/options' + qs)
        .then(function (opt) {
          trCfg = opt || { businesses: [], directories: [] };
          trFillSelects();
          return trFetchList();
        })
        .catch(function (e) {
          document.getElementById('tr-status-msg').textContent = 'options error: ' + e.message;
        });
    }

function trFetchList() {
      var p = [];
      var dir = document.getElementById('tr-dir').value;
      var scope = document.getElementById('tr-scope').value;
      var status = document.getElementById('tr-status').value;
      if (dir) p.push('directory_id=' + encodeURIComponent(dir));
      if (scope) p.push('scope=' + encodeURIComponent(scope));
      if (status) p.push('status=' + encodeURIComponent(status));
      return apiGet('/transfers' + (p.length ? '?' + p.join('&') : '')).then(function (r) {
        var rows = (r && r.transfers) || [];
        var badge = document.getElementById('tr-badge');
        var pending = rows.filter(function (t) { return t.status === 'pending'; }).length;
        badge.textContent = rows.length + ' transfer(s) · ' + pending + ' pending';
        badge.className = 'pk-badge' + (rows.length ? '' : ' pk-missing');
        renderTrRows(rows);
      });
    }

function renderTrRows(rows) {
      var el = document.getElementById('tr-list');
      if (!rows.length) {
        el.innerHTML = '<div class="empty-state">No transfers for this filter. Start one with the form above.</div>';
        return;
      }
      var h = '<table style="width:100%;font-size:.78rem;border-collapse:collapse">';
      h += '<tr style="text-align:left;color:var(--text-secondary)"><th>Business</th><th>From</th><th>To</th><th>Fee</th><th>Host</th><th>Status</th><th>Created</th><th></th></tr>';
      rows.forEach(function (t) {
        h += '<tr style="border-top:1px solid var(--border,#1e2a3a)">';
        h += '<td style="padding:6px 4px">' + trEsc(t.business_name) + '</td>';
        h += '<td>' + trEsc(t.from_email || t.from_user_id || '—') + '</td>';
        h += '<td>' + trEsc(t.to_email || t.to_user_id || '—') + '</td>';
        h += '<td>' + trMoney(t.fee_cents, t.currency) + ' <span style="opacity:.7">' + trEsc(t.fee_direction) + '</span></td>';
        h += '<td>' + (t.host_stays ? 'stays' : 're-home') + '</td>';
        h += '<td>' + trEsc(t.status) + '</td>';
        h += '<td>' + trEsc(String(t.created_at || '').slice(0, 19)) + '</td>';
        h += '<td style="white-space:nowrap">';
        h += '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__trAudit(\'' + t.id + '\')">Audit</button>';
        if (t.status === 'pending') {
          h += ' <button class="btn btn-ghost btn-sm" type="button" onclick="window.__trEdit(\'' + t.id + '\',' + (t.fee_cents || 0) + ',\'' + trEsc(t.fee_direction) + '\',' + (t.host_stays ? 'true' : 'false') + ')">Terms</button>';
          h += ' <button class="btn btn-accent btn-sm" type="button" onclick="window.__trAccept(\'' + t.id + '\')">Accept</button>';
          h += ' <button class="btn btn-ghost btn-sm" type="button" onclick="window.__trDecline(\'' + t.id + '\')">Decline</button>';
          h += ' <button class="btn btn-ghost btn-sm" type="button" onclick="window.__trCancel(\'' + t.id + '\')">Cancel</button>';
        }
        h += '</td></tr>';
        h += '<tr id="tr-edit-row-' + t.id + '" style="display:none"><td colspan="8" style="padding:8px 4px;background:rgba(255,255,255,.02)"></td></tr>';
      });
      h += '</table>';
      el.innerHTML = h;
    }

MDAdmin.queue(function () {
window.__trCreate = function () {
      var msg = document.getElementById('tr-status-msg');
      var body = {
        business_id: document.getElementById('tr-biz').value,
        to_email: document.getElementById('tr-to-email').value.trim(),
        fee_cents: parseInt(document.getElementById('tr-fee').value || '0', 10) || 0,
        currency: document.getElementById('tr-currency').value.trim() || 'USD',
        fee_direction: document.getElementById('tr-fee-direction').value,
        host_stays: document.getElementById('tr-host-stays').value === 'true',
        notes: document.getElementById('tr-notes').value.trim() || null
      };
      if (!body.business_id) { msg.textContent = 'Pick a business first'; return; }
      if (!body.to_email) { msg.textContent = 'Incoming owner email is required'; return; }
      if (!body.host_stays) {
        body.target_directory_id = document.getElementById('tr-target-dir').value || null;
        if (!body.target_directory_id) { msg.textContent = 'Pick the directory to re-home the listing into'; return; }
      }
      msg.textContent = 'starting…';
      apiPost('/transfers', body)
        .then(function (t) {
          msg.textContent = 'transfer ' + t.status + (t.to_user_id ? '' : ' (invitation — the incoming owner must exist before it can be accepted)');
          return trFetchList();
        })
        .catch(function (e) { msg.textContent = 'error: ' + e.message; });
    };
});

MDAdmin.queue(function () {
window.__trEdit = function (id, fee, direction, hostStays) {
      var row = document.getElementById('tr-edit-row-' + id);
      var cell = row.firstChild;
      var dirOpts = '<option value="">— keep —</option>' + (trCfg.directories || []).map(function (d) {
        return '<option value="' + d.id + '">' + trEsc(d.name) + '</option>';
      }).join('');
      cell.innerHTML =
        '<div class="pk-controls" style="flex-wrap:wrap;gap:8px">' +
        '<input class="pk-input" id="tr-e-fee" type="number" min="0" value="' + (fee || 0) + '" style="flex:0 1 130px" title="fee in cents">' +
        '<select class="pk-input" id="tr-e-direction">' +
        '<option value="incoming"' + (direction === 'incoming' ? ' selected' : '') + '>Incoming pays</option>' +
        '<option value="outgoing"' + (direction === 'outgoing' ? ' selected' : '') + '>Outgoing pays</option>' +
        '<option value="platform"' + (direction === 'platform' ? ' selected' : '') + '>Platform absorbs</option>' +
        '</select>' +
        '<select class="pk-input" id="tr-e-host">' +
        '<option value="true"' + (hostStays ? ' selected' : '') + '>Host stays</option>' +
        '<option value="false"' + (!hostStays ? ' selected' : '') + '>Re-home</option>' +
        '</select>' +
        '<select class="pk-input" id="tr-e-target">' + dirOpts + '</select>' +
        '<button class="btn btn-accent btn-sm" type="button" onclick="window.__trSaveTerms(\'' + id + '\')">Save terms</button>' +
        '</div>';
      row.style.display = '';
    };
});

MDAdmin.queue(function () {
window.__trSaveTerms = function (id) {
      var hostStays = document.getElementById('tr-e-host').value === 'true';
      var body = {
        fee_cents: parseInt(document.getElementById('tr-e-fee').value || '0', 10) || 0,
        fee_direction: document.getElementById('tr-e-direction').value,
        host_stays: hostStays
      };
      if (!hostStays) {
        var t = document.getElementById('tr-e-target').value;
        if (!t) { alert('Pick the directory to re-home the listing into'); return; }
        body.target_directory_id = t;
      }
      apiPut('/transfers/' + id, body)
        .then(function () { return trFetchList(); })
        .then(function () { showToast('Transfer terms saved', 'success'); })
        .catch(function (e) { alert('save failed: ' + e.message); });
    };
});

MDAdmin.queue(function () {
window.__trAccept = function (id) {
      if (!confirm('Accept this transfer? Ownership (owner + claim + fee) moves in one transaction.')) return;
      apiPost('/transfers/' + id + '/accept', {})
        .then(function () { showToast('Transfer accepted — ownership moved', 'success'); return trFetchList(); })
        .catch(function (e) { alert('accept failed: ' + e.message); });
    };
});

MDAdmin.queue(function () {
window.__trDecline = function (id) {
      if (!confirm('Decline this transfer? The listing stays with its current owner.')) return;
      apiPost('/transfers/' + id + '/decline', {})
        .then(function () { showToast('Transfer declined', 'success'); return trFetchList(); })
        .catch(function (e) { alert('decline failed: ' + e.message); });
    };
});

MDAdmin.queue(function () {
window.__trCancel = function (id) {
      if (!confirm('Cancel this transfer?')) return;
      apiPost('/transfers/' + id + '/cancel', {})
        .then(function () { showToast('Transfer cancelled', 'success'); return trFetchList(); })
        .catch(function (e) { alert('cancel failed: ' + e.message); });
    };
});

MDAdmin.queue(function () {
window.__trAudit = function (id) {
      apiGet('/transfers/' + id)
        .then(function (r) {
          var h = '<div style="border:1px solid var(--border,#1e2a3a);border-radius:10px;padding:10px">';
          h += '<b style="font-size:.85rem">Audit trail — ' + trEsc(r.transfer && r.transfer.business_name) + '</b>';
          h += '<div style="font-size:.78rem;margin-top:6px">';
          (r.events || []).forEach(function (ev) {
            h += '<div>' + trEsc(String(ev.created_at || '').slice(0, 19)) + ' · <b>' + trEsc(ev.event) + '</b> · ' +
              trEsc(ev.from_status || '—') + ' → ' + trEsc(ev.to_status || '—') +
              ' · by ' + trEsc(ev.actor_user_id || 'system') + ' (' + trEsc(ev.actor_role || '—') + ')';
            if (ev.metadata && ev.metadata.host_stays !== undefined) {
              h += ' · host_stays=' + ev.metadata.host_stays + ' · fee=' + trMoney(ev.metadata.fee_cents, ev.metadata.currency);
            }
            h += '</div>';
          });
          if (!(r.events || []).length) h += '<div>no events recorded</div>';
          if ((r.fees || []).length) {
            h += '<div style="margin-top:6px">fee rows: ';
            r.fees.forEach(function (f) { h += trMoney(f.amount_cents, f.currency) + ' (' + trEsc(f.status) + ') '; });
            h += '</div>';
          }
          h += '</div></div>';
          document.getElementById('tr-audit').innerHTML = h;
        })
        .catch(function (e) { document.getElementById('tr-audit').textContent = 'audit error: ' + e.message; });
    };
});
