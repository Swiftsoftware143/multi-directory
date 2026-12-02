/* Module: ads — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("ads", "      <!-- Ad Zones -->\n      <div class=\"feature-card\" id=\"ad-zones-section\">\n        <h3>\ud83d\udce2 Ad Zones</h3>\n        <p class=\"feature-subtitle\">The 6 standard ad slots per directory. Create, edit, price and rotate each slot; the public pages render slots through <code>/ads/active/:directory</code>.</p>\n        <div class=\"pk-controls\" style=\"margin-bottom:10px\">\n          <select class=\"pk-input\" id=\"az-directory\" onchange=\"window.__azLoad()\"></select>\n          <button class=\"btn btn-accent btn-sm\" onclick=\"window.__azCreate()\">+ Add Zone</button>\n          <button class=\"btn btn-ghost btn-sm\" onclick=\"window.__azProvision()\" title=\"Fill every per-directory default this directory needs (standard ad zones, and email templates for a standalone directory) in one press\">\u26a1 Provision standard defaults</button>\n        </div>\n        <div id=\"az-list\"></div>\n        <div class=\"feature-status\" id=\"az-status\"></div>\n      </div>\n\n      <!-- \ud83d\udcb0 Ad Revenue &amp; Sponsor Creatives (kanban t_14927725) \u2014 these two capabilities\n           (GET /earnings/:directory_id, GET|POST /sponsors/:id/creatives) were reachable only\n           by curl, then only from the operator console. They are the directory owner's own\n           numbers and banners, so the owner gets the controls here. -->\n      <div class=\"feature-card\" id=\"ad-revenue-section\">\n        <h3>\ud83d\udcb0 Ad Revenue &amp; Sponsor Creatives</h3>\n        <p class=\"feature-subtitle\">What each ad slot has actually earned for this directory, and the banner files the sponsors behind it submitted. A creative must match a live ad-slot size \u2014 pick the slot and its size fills the request.</p>\n        <div class=\"pk-controls\" style=\"margin-bottom:10px\">\n          <select class=\"pk-input\" id=\"rev-directory\" onchange=\"window.__revLoad()\"></select>\n          <button class=\"btn btn-accent btn-sm\" onclick=\"window.__revLoad()\">\u21bb Refresh</button>\n        </div>\n        <div id=\"rev-earnings\"></div>\n        <h4 style=\"margin:18px 0 6px;font-size:.95rem\">Sponsor creatives</h4>\n        <div class=\"pk-controls\" style=\"margin-bottom:10px;flex-wrap:wrap;gap:8px\">\n          <select class=\"pk-input\" id=\"rev-sponsor\" onchange=\"window.__revCreatives()\"></select>\n          <select class=\"pk-input\" id=\"rev-slot\"></select>\n          <input class=\"pk-input\" id=\"rev-name\" placeholder=\"Creative name (e.g. Summer banner)\">\n          <input class=\"pk-input\" id=\"rev-image\" placeholder=\"https://\u2026/banner.png\">\n          <input class=\"pk-input\" id=\"rev-target\" placeholder=\"https://\u2026/page (optional)\">\n          <button class=\"btn btn-accent btn-sm\" onclick=\"window.__revCreateCreative()\">+ Add creative</button>\n        </div>\n        <div id=\"rev-creatives\"></div>\n        <h4 style=\"margin:18px 0 6px;font-size:.95rem\">Pending approvals</h4>\n        <div id=\"rev-approvals\"></div>\n        <div class=\"feature-status\" id=\"rev-status\"></div>\n      </div>\n\n      <!-- \ud83d\udcc5 Ad Bookings \u2014 GET|POST /ad-bookings, GET /ad-bookings/:id, POST /ad-bookings/:id/activate.\n           A booking groups N schedule positions (one per ad slot in a takeover); approving it in the\n           approval queue confirms it, and activation publishes the confirmed booking. Backend live,\n           no caller until now. -->\n      <div class=\"feature-card\" id=\"ad-bookings-section\">\n        <h3>\ud83d\udcc5 Ad Bookings</h3>\n        <p class=\"feature-subtitle\">An ad booking groups the schedule positions a sponsor buys. Create a booking, then confirm it from the <b>Pending approvals</b> queue in Ad Revenue (approving a booking confirms it), then <b>Activate</b> it here to publish every position.</p>\n        <div class=\"pk-controls\" style=\"margin-bottom:10px\">\n          <select class=\"pk-input\" id=\"bk-directory\" onchange=\"window.__bkLoad()\"></select>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__bkLoad()\">\u21bb Refresh</button>\n        </div>\n        <div class=\"pk-controls\" style=\"margin-bottom:10px;flex-wrap:wrap;gap:8px\">\n          <select class=\"pk-input\" id=\"bk-sponsor\"></select>\n          <select class=\"pk-input\" id=\"bk-creative\"></select>\n          <input class=\"pk-input\" id=\"bk-start\" type=\"date\" title=\"Start date\">\n          <input class=\"pk-input\" id=\"bk-end\" type=\"date\" title=\"End date\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__bkCreate()\">+ Create booking</button>\n        </div>\n        <div id=\"bk-list\"></div>\n        <div class=\"feature-status\" id=\"bk-status\"></div>\n      </div>\n\n      <!-- \ud83d\uddf3\ufe0f Polls \u2014 GET|POST /polls, POST /polls/:id/close. Micro-polls visitors vote on\n           (create/list/close were backend-only; list+vote live in the visitor portal). -->\n      <div class=\"feature-card\" id=\"polls-section\">\n        <h3>\ud83d\uddf3\ufe0f Polls</h3>\n        <p class=\"feature-subtitle\">Micro-polls visitors vote on. Create a poll with 2\u201320 options, then close it when done. Votes are visitor-scoped and upserted \u2014 re-voting replaces the earlier vote.</p>\n        <div class=\"pk-controls\" style=\"margin-bottom:10px\">\n          <select class=\"pk-input\" id=\"pl-directory\" onchange=\"window.__plLoad()\"></select>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__plLoad()\">\u21bb Refresh</button>\n        </div>\n        <div class=\"pk-controls\" style=\"margin-bottom:10px;flex-wrap:wrap;gap:8px\">\n          <input class=\"pk-input\" id=\"pl-question\" placeholder=\"Question\" style=\"flex:1 1 300px\">\n          <input class=\"pk-input\" id=\"pl-ends\" type=\"date\" title=\"Ends at (optional)\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__plCreate()\">+ Create poll</button>\n        </div>\n        <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;margin-bottom:10px\">Options (one per line, 2\u201320)\n          <textarea class=\"pk-input\" id=\"pl-options\" rows=\"3\" placeholder=\"Yes&#10;No&#10;Maybe\"></textarea></label>\n        <div id=\"pl-list\"></div>\n        <div class=\"feature-status\" id=\"pl-status\"></div>\n      </div>", 'main');

var AZ_SLOTS = [
      { key: 'sidebar_top', name: 'Sidebar Top', w: 300, h: 250, price: 75 },
      { key: 'sidebar_bottom', name: 'Sidebar Bottom', w: 300, h: 600, price: 50 },
      { key: 'header_banner', name: 'Header Banner', w: 728, h: 90, price: 150 },
      { key: 'between_listings', name: 'Between Listings', w: 468, h: 60, price: 40 },
      { key: 'footer_banner', name: 'Footer Banner', w: 728, h: 90, price: 60 },
      { key: 'mobile_interstitial', name: 'Mobile Interstitial', w: 320, h: 100, price: 100 }
    ];

var adZones = [];

function azStatus(msg, ok) {
      var el = document.getElementById('az-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : 'var(--text-muted, #8aa0b8)';
    }

function fillAzDirectories() {
      var sel = document.getElementById('az-directory');
      if (!sel) return;
      var current = sel.value;
      sel.innerHTML = '';
      (directories || []).forEach(function (d) {
        var o = document.createElement('option');
        o.value = d.id;
        o.textContent = (d.name || 'Directory') + ' (' + (d.slug || '') + ')';
        sel.appendChild(o);
      });
      if (current) sel.value = current;
    }

function loadAdZones() {
      fillAzDirectories();
      var sel = document.getElementById('az-directory');
      var list = document.getElementById('az-list');
      if (!sel || !list) return;
      var did = sel.value;
      // Directories load asynchronously — don't render another tenant's zones.
      if (!did) {
        list.innerHTML = '<div class="empty-state"><p>Select a directory.</p></div>';
        azStatus('Waiting for the directory list…', false);
        return;
      }
      apiGet('/ad-zones')
        .then(function (data) {
          var all = (data && data.data) || data || [];
          all = Array.isArray(all) ? all : [];
          adZones = all.filter(function (z) { return z.directory_id === did; });
          renderAdZones();
          azStatus(adZones.length + ' zone(s) for this directory', true);
        })
        .catch(function (e) { azStatus('Could not load ad zones: ' + e.message, false); });
    }

function renderAdZones() {
      var list = document.getElementById('az-list');
      if (!list) return;
      if (!adZones.length) {
        list.innerHTML = '<div class="empty-state"><p>No ad zones for this directory yet — use “+ Add Zone”.</p></div>';
        return;
      }
      list.innerHTML = adZones.map(function (z) {
        var id = pkEsc(z.id);
        return '<div class="pk-row">' +
            '<div class="pk-head">' +
              '<div class="pk-title">' + pkEsc(z.name) + ' <span class="pk-badge pk-missing">' + pkEsc(z.zone_key) + '</span>' +
              ' <span class="pk-badge ' + (z.status === 'available' ? 'pk-missing' : 'pk-ok') + '">' + pkEsc(z.status || 'available') + '</span></div>' +
              '<div class="pk-desc">' + (z.width || '?') + '×' + (z.height || '?') + ' · $' + (z.price_monthly || 0) + '/mo' +
                (z.current_ad_url ? ' · current ad: <code>' + pkEsc(z.current_ad_url) + '</code>' : '') + '</div>' +
            '</div>' +
            '<div class="pk-controls">' +
              '<input class="pk-input" id="az-price-' + id + '" type="number" step="0.01" style="flex:0 1 110px" value="' + (z.price_monthly || 0) + '" title="Monthly price">' +
              '<select class="pk-input" id="az-status-' + id + '" style="flex:0 1 140px">' +
                ['available', 'occupied', 'paused'].map(function (s) {
                  return '<option value="' + s + '"' + ((z.status || 'available') === s ? ' selected' : '') + '>' + s + '</option>';
                }).join('') +
              '</select>' +
              '<input class="pk-input" id="az-url-' + id + '" placeholder="Ad click URL" value="' + pkEsc(z.current_ad_url || '') + '">' +
              '<input class="pk-input" id="az-img-' + id + '" placeholder="Ad image URL" value="' + pkEsc(z.current_ad_image || '') + '">' +
              '<button class="btn btn-accent btn-sm" onclick="window.__azSave(\'' + id + '\')">Save</button>' +
              '<button class="btn btn-ghost btn-sm" onclick="window.__azClear(\'' + id + '\')">Unsell</button>' +
              '<button class="btn btn-ghost btn-sm" onclick="window.__azDelete(\'' + id + '\')">Delete</button>' +
            '</div>' +
          '</div>';
      }).join('');
    }

MDAdmin.queue(function () {
window.__azLoad = loadAdZones;
});

var revSponsors = [], revSlots = [];

function revStatus(msg, ok) {
      var el = document.getElementById('rev-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? 'var(--ok, #22c55e)' : 'var(--err, #ef4444)';
    }

function revFillDirectories() {
      var sel = document.getElementById('rev-directory');
      if (!sel) return;
      var current = sel.value;
      sel.innerHTML = '';
      (directories || []).forEach(function (d) {
        var o = document.createElement('option');
        o.value = d.id;
        o.textContent = (d.name || 'Directory') + ' (' + (d.slug || '') + ')';
        sel.appendChild(o);
      });
      if (current) sel.value = current;
    }

function revRenderEarnings(rows) {
      var box = document.getElementById('rev-earnings');
      if (!box) return;
      if (!rows.length) { box.innerHTML = '<div class="empty-state"><p>No ad slots for this directory yet — add one under Ad Zones.</p></div>'; return; }
      var total = 0, pending = 0;
      var html = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.85rem">' +
        '<thead><tr><th style="text-align:left;padding:6px 8px">Ad slot</th><th style="text-align:right;padding:6px 8px">Earned</th><th style="text-align:right;padding:6px 8px">Active</th><th style="text-align:right;padding:6px 8px">Pending</th></tr></thead><tbody>';
      rows.forEach(function (r) {
        total += parseFloat(r.total_earned || 0);
        pending += parseFloat(r.pending_amount || 0);
        html += '<tr><td style="padding:6px 8px;border-top:1px solid var(--border)">' + pkEsc(r.zone_name) + '</td>' +
          '<td style="padding:6px 8px;border-top:1px solid var(--border);text-align:right">$' + parseFloat(r.total_earned || 0).toFixed(2) + '</td>' +
          '<td style="padding:6px 8px;border-top:1px solid var(--border);text-align:right">' + (r.active_schedules || 0) + '</td>' +
          '<td style="padding:6px 8px;border-top:1px solid var(--border);text-align:right">$' + parseFloat(r.pending_amount || 0).toFixed(2) + '</td></tr>';
      });
      html += '<tr><td style="padding:6px 8px;border-top:2px solid var(--border);font-weight:600">Total</td>' +
        '<td style="padding:6px 8px;border-top:2px solid var(--border);text-align:right;font-weight:600">$' + total.toFixed(2) + '</td><td style="border-top:2px solid var(--border)"></td>' +
        '<td style="padding:6px 8px;border-top:2px solid var(--border);text-align:right">$' + pending.toFixed(2) + '</td></tr>';
      html += '</tbody></table>';
      box.innerHTML = html;
    }

function revRenderCreatives(rows) {
      var box = document.getElementById('rev-creatives');
      if (!box) return;
      if (!rows.length) { box.innerHTML = '<div class="empty-state"><p>This sponsor has no creatives yet — add one above.</p></div>'; return; }
      box.innerHTML = rows.map(function (c) {
        return '<div class="pk-row"><div class="pk-head">' +
            '<div class="pk-title">' + pkEsc(c.name) + ' <span class="pk-badge ' + (c.status === 'approved' ? 'pk-ok' : 'pk-missing') + '">' + pkEsc(c.status) + '</span>' +
            (c.is_active === false ? ' <span class="pk-badge pk-missing">inactive</span>' : '') + '</div>' +
            '<div class="pk-desc">' + (c.width || '?') + '×' + (c.height || '?') + (c.target_url ? ' · <code>' + pkEsc(c.target_url) + '</code>' : '') + '</div></div>' +
          '<div class="pk-desc" style="margin-top:4px"><a href="' + pkEsc(c.image_url) + '" target="_blank" rel="noopener">' + pkEsc(c.image_url) + '</a></div>' +
          '<div class="pk-controls" style="margin-top:6px">' +
            '<button class="btn btn-ghost btn-sm" onclick="window.__revEditCreative(\'' + pkEsc(c.id) + '\')">Edit</button>' +
            '<button class="btn btn-ghost btn-sm" onclick="window.__revDeleteCreative(\'' + pkEsc(c.id) + '\')">Delete</button>' +
          '</div></div>';
      }).join('');
    }

function loadAdRevenue() {
      revFillDirectories();
      var sel = document.getElementById('rev-directory');
      var did = sel ? sel.value : '';
      if (!did) { revStatus('Waiting for the directory list…', false); return; }
      revStatus('Loading…', true);
      Promise.all([apiGet('/earnings/' + did), apiGet('/sponsors?directory_id=' + did), apiGet('/ad-zones')])
        .then(function (res) {
          var earnings = res[0] || [];
          revSponsors = res[1] || [];
          var allZones = (res[2] && res[2].data) || res[2] || [];
          if (!Array.isArray(allZones)) allZones = [];
          var seen = {};
          revSlots = [];
          allZones.filter(function (z) { return z.directory_id === did; }).forEach(function (z) {
            var key = z.width + 'x' + z.height;
            if (seen[key]) return;
            seen[key] = true;
            revSlots.push({ key: key, label: z.name + ' — ' + z.width + '×' + z.height, width: z.width, height: z.height });
          });
          revRenderEarnings(earnings);

          var ssel = document.getElementById('rev-sponsor');
          if (ssel) {
            ssel.innerHTML = revSponsors.length ? '' : '<option value="">— no sponsors for this directory —</option>';
            revSponsors.forEach(function (sp) {
              var o = document.createElement('option');
              o.value = sp.id;
              o.textContent = (sp.business_name || 'Business') + ' · ' + (sp.status || 'pending');
              ssel.appendChild(o);
            });
          }
          var lsel = document.getElementById('rev-slot');
          if (lsel) {
            lsel.innerHTML = revSlots.length ? '' : '<option value="">— no ad slot sizes —</option>';
            revSlots.forEach(function (s) {
              var o = document.createElement('option');
              o.value = s.key;
              o.textContent = s.label;
              lsel.appendChild(o);
            });
          }
          revStatus(revSponsors.length + ' sponsor(s) · ' + revSlots.length + ' slot size(s)', true);
          window.__revCreatives();
          loadApprovals();
        })
        .catch(function (e) { revStatus('Could not load ad revenue: ' + e.message, false); });
    }

function loadCreatives() {
      var ssel = document.getElementById('rev-sponsor');
      var sid = ssel ? ssel.value : '';
      var box = document.getElementById('rev-creatives');
      if (!sid) { if (box) box.innerHTML = '<div class="empty-state"><p>No sponsor selected — a creative belongs to a sponsor.</p></div>'; return Promise.resolve(); }
      return apiGet('/sponsors/' + sid + '/creatives')
        .then(function (rows) { revRenderCreatives(rows || []); })
        .catch(function (e) { revStatus('Could not load creatives: ' + e.message, false); });
    }

function createCreative() {
      var ssel = document.getElementById('rev-sponsor');
      var lsel = document.getElementById('rev-slot');
      var name = (document.getElementById('rev-name').value || '').trim();
      var image = (document.getElementById('rev-image').value || '').trim();
      var target = (document.getElementById('rev-target').value || '').trim();
      var sid = ssel ? ssel.value : '', key = lsel ? lsel.value : '';
      if (!sid) { revStatus('Pick a sponsor first.', false); return; }
      if (!name) { revStatus('Give the creative a name.', false); return; }
      if (!image) { revStatus('A creative needs an image URL.', false); return; }
      var slot = null;
      for (var i = 0; i < revSlots.length; i++) { if (revSlots[i].key === key) slot = revSlots[i]; }
      if (!slot) { revStatus('Pick a live ad-slot size — creatives must match a slot.', false); return; }
      apiPost('/sponsors/' + sid + '/creatives', {
        name: name, image_url: image, target_url: target || null, width: slot.width, height: slot.height
      })
        .then(function () {
          revStatus('Creative "' + name + '" saved (' + slot.width + '×' + slot.height + ').', true);
          document.getElementById('rev-name').value = '';
          document.getElementById('rev-image').value = '';
          document.getElementById('rev-target').value = '';
          return loadCreatives();
        })
        .catch(function (e) { revStatus('Could not save creative: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__revLoad = loadAdRevenue;
});

MDAdmin.queue(function () {
window.__revCreatives = loadCreatives;
});

MDAdmin.queue(function () {
window.__revCreateCreative = createCreative;
});

MDAdmin.queue(function () {
window.__revEditCreative = function (id) {
      var name = prompt('Creative name:', '');
      if (name === null) return;
      var target = prompt('Target URL (optional):', '');
      if (target === null) return;
      var body = {};
      if (name.trim()) body.name = name.trim();
      if (target.trim()) body.target_url = target.trim();
      apiPut('/creatives/' + id, body).then(function () {
        showToast('Creative updated');
        return loadCreatives();
      }).catch(function (e) { revStatus('Update failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
// Edit / delete a creative — PUT /creatives/:id and DELETE /creatives/:id. The two halves of the
// creative record: rename/retarget it, or retire it. Both refresh the sponsor's list on success.
window.__revDeleteCreative = function (id) {
      if (!confirm('Delete this creative?')) return;
      apiFetch('DELETE', '/creatives/' + id).then(function () {
        showToast('Creative deleted');
        return loadCreatives();
      }).catch(function (e) { revStatus('Delete failed: ' + e.message, false); });
    };
});

function loadApprovals() {
      var box = document.getElementById('rev-approvals');
      if (!box) return;
      var sel = document.getElementById('rev-directory');
      var did = sel ? sel.value : '';
      if (!did) { box.innerHTML = '<div class="empty-state"><p>Select a directory to see its pending approvals.</p></div>'; return; }
      apiGet('/approvals?directory_id=' + encodeURIComponent(did) + '&status=pending').then(function (rows) {
        rows = Array.isArray(rows) ? rows : [];
        if (!rows.length) { box.innerHTML = '<div class="empty-state"><p>No pending approvals.</p></div>'; return; }
        box.innerHTML = rows.map(function (a) {
          return '<div class="pk-row"><div class="pk-head">' +
            '<div class="pk-title">' + pkEsc(a.item_type || 'item') + ' <span class="pk-badge pk-missing">pending</span></div>' +
            '<div class="pk-desc">item ' + pkEsc(a.item_id) + ' · ' + pkEsc(a.submitted_at || '') + '</div></div>' +
            '<div class="pk-controls">' +
              '<button class="btn btn-accent btn-sm" onclick="window.__revApprove(\'' + pkEsc(a.id) + '\')">Approve</button>' +
              '<button class="btn btn-ghost btn-sm" onclick="window.__revReject(\'' + pkEsc(a.id) + '\')">Reject</button>' +
            '</div></div>';
        }).join('');
      }).catch(function (e) { box.innerHTML = '<div class="empty-state"><p>Could not load approvals: ' + pkEsc(e.message) + '</p></div>'; });
    }

MDAdmin.queue(function () {
window.__revApprove = function (id) {
      apiPut('/approvals/' + id + '/status', { status: 'approved' }).then(function () {
        showToast('Approved');
        loadApprovals();
        window.__revCreatives();
      }).catch(function (e) { revStatus('Approve failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__revReject = function (id) {
      apiPut('/approvals/' + id + '/status', { status: 'rejected' }).then(function () {
        showToast('Rejected');
        loadApprovals();
      }).catch(function (e) { revStatus('Reject failed: ' + e.message, false); });
    };
});

function bkStatus(msg, ok) {
      var el = document.getElementById('bk-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : 'var(--text-muted, #8aa0b8)';
    }

function bkFillDirectories() {
      var sel = document.getElementById('bk-directory');
      if (!sel) return;
      var current = sel.value;
      sel.innerHTML = '';
      (directories || []).forEach(function (d) {
        var o = document.createElement('option');
        o.value = d.id;
        o.textContent = (d.name || 'Directory') + ' (' + (d.slug || '') + ')';
        sel.appendChild(o);
      });
      if (current) sel.value = current;
    }

function bkLoadSponsors() {
      var sel = document.getElementById('bk-sponsor');
      var did = document.getElementById('bk-directory').value;
      if (!sel || !did) { if (sel) sel.innerHTML = ''; return; }
      apiGet('/sponsors?directory_id=' + encodeURIComponent(did)).then(function (rows) {
        sel.innerHTML = (rows.length ? '' : '<option value="">— no sponsors —</option>');
        rows.forEach(function (sp) {
          var o = document.createElement('option');
          o.value = sp.id;
          o.textContent = (sp.business_name || 'Business') + ' · ' + (sp.status || 'pending');
          sel.appendChild(o);
        });
        bkLoadCreatives();
      }).catch(function (e) { bkStatus('Could not load sponsors: ' + e.message, false); });
    }

function bkLoadCreatives() {
      var sel = document.getElementById('bk-creative');
      var sid = document.getElementById('bk-sponsor').value;
      if (!sel || !sid) { if (sel) sel.innerHTML = ''; return; }
      apiGet('/sponsors/' + sid + '/creatives').then(function (rows) {
        sel.innerHTML = (rows.length ? '' : '<option value="">— no creatives —</option>');
        rows.forEach(function (c) {
          var o = document.createElement('option');
          o.value = c.id;
          o.textContent = (c.name || 'creative') + ' (' + (c.width || '?') + '×' + (c.height || '?') + ')';
          sel.appendChild(o);
        });
      }).catch(function (e) { bkStatus('Could not load creatives: ' + e.message, false); });
    }

function bkRender(list) {
      var box = document.getElementById('bk-list');
      if (!box) return;
      if (!list.length) { box.innerHTML = '<div class="empty-state"><p>No ad bookings for this directory yet.</p></div>'; return; }
      box.innerHTML = list.map(function (b) {
        var st = b.status || 'pending';
        var cls = st === 'active' ? 'pk-ok' : (st === 'confirmed' ? 'pk-ok' : 'pk-missing');
        return '<div class="pk-row"><div class="pk-head">' +
          '<div class="pk-title">Booking <span class="pk-badge ' + cls + '">' + pkEsc(st) + '</span>' +
            (b.external_payment_ref ? ' <span class="pk-desc">ref <code>' + pkEsc(b.external_payment_ref) + '</code></span>' : '') + '</div>' +
          '<div class="pk-desc">' + pkEsc(b.created_at || '') + ' · sponsor ' + pkEsc(b.sponsor_id) + '</div></div>' +
          (st === 'confirmed' ? '<div class="pk-controls"><button class="btn btn-accent btn-sm" onclick="window.__bkActivate(\'' + pkEsc(b.id) + '\')">Activate</button></div>' : '') +
          '</div>';
      }).join('');
      bkStatus(list.length + ' booking(s)', true);
    }

function loadBookings() {
      bkFillDirectories();
      var did = document.getElementById('bk-directory').value;
      var box = document.getElementById('bk-list');
      if (!did) { if (box) box.innerHTML = '<div class="empty-state"><p>Select a directory.</p></div>'; return; }
      bkLoadSponsors();
      apiGet('/ad-bookings?directory_id=' + encodeURIComponent(did)).then(function (rows) {
        bkRender(Array.isArray(rows) ? rows : []);
      }).catch(function (e) { bkStatus('Could not load bookings: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__bkLoad = loadBookings;
});

MDAdmin.queue(function () {
window.__bkCreate = function () {
      var did = document.getElementById('bk-directory').value;
      var sid = document.getElementById('bk-sponsor').value;
      var cid = document.getElementById('bk-creative').value;
      var start = document.getElementById('bk-start').value;
      var end = document.getElementById('bk-end').value;
      if (!did || !sid || !cid) { bkStatus('Directory, sponsor and creative are required.', false); return; }
      if (!start || !end) { bkStatus('Start and end dates are required.', false); return; }
      apiPost('/ad-bookings', {
        directory_id: did, sponsor_id: sid, creative_id: cid,
        start_date: new Date(start + 'T00:00:00Z').toISOString(),
        end_date: new Date(end + 'T23:59:59Z').toISOString()
      }).then(function () {
        showToast('Booking created — confirm it from Pending approvals, then activate it.');
        loadBookings();
      }).catch(function (e) { bkStatus('Create failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__bkActivate = function (id) {
      if (!confirm('Activate this confirmed booking?')) return;
      apiPost('/ad-bookings/' + id + '/activate', {}).then(function () {
        showToast('Booking activated');
        loadBookings();
      }).catch(function (e) { bkStatus('Activate failed: ' + e.message, false); });
    };
});

function plStatus(msg, ok) {
      var el = document.getElementById('pl-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : 'var(--text-muted, #8aa0b8)';
    }

function plFillDirectories() {
      var sel = document.getElementById('pl-directory');
      if (!sel) return;
      var current = sel.value;
      sel.innerHTML = '';
      (directories || []).forEach(function (d) {
        var o = document.createElement('option');
        o.value = d.id;
        o.textContent = (d.name || 'Directory') + ' (' + (d.slug || '') + ')';
        sel.appendChild(o);
      });
      if (current) sel.value = current;
    }

function plRender(list) {
      var box = document.getElementById('pl-list');
      if (!box) return;
      if (!list.length) { box.innerHTML = '<div class="empty-state"><p>No polls for this directory yet.</p></div>'; return; }
      box.innerHTML = list.map(function (p) {
        var st = p.status || 'active';
        var opts = (p.options || []).map(function (o, i) {
          var votes = (p.option_votes && p.option_votes[i]) || 0;
          return '<div class="pk-desc">' + pkEsc(o) + ' — <b>' + votes + '</b> vote(s)</div>';
        }).join('');
        return '<div class="pk-row"><div class="pk-head">' +
          '<div class="pk-title">' + pkEsc(p.question) + ' <span class="pk-badge ' + (st === 'active' ? 'pk-ok' : 'pk-missing') + '">' + pkEsc(st) + '</span></div>' +
          '<div class="pk-desc">' + (p.total_votes || 0) + ' total votes' + (p.ends_at ? ' · ends ' + pkEsc(p.ends_at) : '') + '</div></div>' +
          opts +
          (st === 'active' ? '<div class="pk-controls"><button class="btn btn-ghost btn-sm" onclick="window.__plClose(\'' + pkEsc(p.id) + '\')">Close poll</button></div>' : '') +
          '</div>';
      }).join('');
      plStatus(list.length + ' poll(s)', true);
    }

function loadPolls() {
      plFillDirectories();
      var did = document.getElementById('pl-directory').value;
      var box = document.getElementById('pl-list');
      if (!did) { if (box) box.innerHTML = '<div class="empty-state"><p>Select a directory.</p></div>'; return; }
      apiGet('/polls?directory_id=' + encodeURIComponent(did)).then(function (data) {
        plRender((data && data.polls) || []);
      }).catch(function (e) { plStatus('Could not load polls: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__plLoad = loadPolls;
});

MDAdmin.queue(function () {
window.__plCreate = function () {
      var did = document.getElementById('pl-directory').value;
      var question = document.getElementById('pl-question').value.trim();
      var options = (document.getElementById('pl-options').value || '').split('\n').map(function (s) { return s.trim(); }).filter(Boolean);
      var ends = document.getElementById('pl-ends').value;
      if (!did || !question) { plStatus('Directory and question are required.', false); return; }
      if (options.length < 2) { plStatus('At least 2 options are required.', false); return; }
      var body = { directory_id: did, question: question, options: options };
      if (ends) body.ends_at = new Date(ends + 'T23:59:59Z').toISOString();
      apiPost('/polls', body).then(function () {
        showToast('Poll created');
        document.getElementById('pl-question').value = '';
        document.getElementById('pl-options').value = '';
        document.getElementById('pl-ends').value = '';
        loadPolls();
      }).catch(function (e) { plStatus('Create failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__plClose = function (id) {
      if (!confirm('Close this poll?')) return;
      apiPost('/polls/' + id + '/close', {}).then(function () {
        showToast('Poll closed');
        loadPolls();
      }).catch(function (e) { plStatus('Close failed: ' + e.message, false); });
    };
});

/* ── t_3d52de1a: Sponsored listings (monetization) ───────────────────────────
   GET/PUT/DELETE /monetization/sponsored-listings/:id had no operator control: a
   sponsorship could only be paused, re-dated or removed with curl. This card lists
   every sponsored slot and gives each row an activate/pause and a remove action. */
(function () {
  function slEsc(v) {
    return String(v == null ? '' : v).replace(/[&<>"']/g, function (c) {
      return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
    });
  }
  function slStatus(msg, ok) {
    var s = document.getElementById('spl-status');
    if (!s) return;
    s.textContent = msg || '';
    s.style.color = ok ? 'var(--ok,#3ddc97)' : 'var(--warn,#ffb454)';
  }
  function slMoney(v) {
    if (v == null || v === '') return '—';
    var n = Number(v);
    return isNaN(n) ? slEsc(v) : '$' + n.toFixed(2);
  }
  function loadSponsored() {
    var el = document.getElementById('spl-rows');
    if (!el) return;
    slStatus('Loading…', true);
    apiGet('/monetization/sponsored-listings').then(function (rows) {
      var list = Array.isArray(rows) ? rows : ((rows && rows.data) || []);
      var h = '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.8rem"><thead><tr>' +
        '<th>Slot</th><th>Business</th><th>Directory</th><th>Runs</th><th>Paid</th><th>State</th><th></th></tr></thead><tbody>';
      if (!list.length) h += '<tr><td colspan="7" style="opacity:.6">No sponsored listings yet.</td></tr>';
      list.forEach(function (s) {
        h += '<tr><td>' + slEsc(s.slot_position == null ? '—' : s.slot_position) + '</td>' +
          '<td class="mono" style="font-size:.72rem">' + slEsc(s.business_id) + '</td>' +
          '<td class="mono" style="font-size:.72rem">' + slEsc(s.directory_id) + '</td>' +
          '<td>' + slEsc(s.start_date || '—') + ' → ' + slEsc(s.end_date || '—') + '</td>' +
          '<td>' + slMoney(s.price_paid) + ' ' + slEsc(s.currency || '') + '</td>' +
          '<td>' + (s.is_active ? '<span class="badge badge-active">active</span>' : '<span class="badge badge-inactive">paused</span>') + '</td>' +
          '<td><button class="btn btn-ghost btn-sm" type="button" onclick="window.__slToggle(\'' + slEsc(s.id) + '\',' + (s.is_active ? 'false' : 'true') + ')">' +
          (s.is_active ? 'Pause' : 'Activate') + '</button> ' +
          '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__slDelete(\'' + slEsc(s.id) + '\')">Delete</button></td></tr>';
      });
      h += '</tbody></table>';
      el.innerHTML = h;
      slStatus(list.length + ' sponsored listing' + (list.length === 1 ? '' : 's'), true);
    }).catch(function (e) { slStatus('Could not load: ' + e.message, false); });
  }
  window.__slLoad = loadSponsored;
  window.__slToggle = function (id, active) {
    slStatus('Saving…', true);
    apiPut('/monetization/sponsored-listings/' + id, { is_active: !!active }).then(function () {
      showToast(active ? 'Sponsored listing activated' : 'Sponsored listing paused');
      loadSponsored();
    }).catch(function (e) { slStatus('Failed: ' + e.message, false); });
  };
  window.__slDelete = function (id) {
    if (!confirm('Remove this sponsored listing? The business keeps its listing; the paid slot record is deleted.')) return;
    apiDelete('/monetization/sponsored-listings/' + id).then(function () {
      showToast('Sponsored listing removed');
      loadSponsored();
    }).catch(function (e) { slStatus('Failed: ' + e.message, false); });
  };
  function init() {
    var anchor = document.getElementById('ad-bookings-section');
    if (!anchor || document.getElementById('sponsored-listings-section')) return;
    var card = document.createElement('div');
    card.className = 'feature-card';
    card.id = 'sponsored-listings-section';
    card.innerHTML = '<h3>🏆 Sponsored Listings</h3>' +
      '<p class="feature-subtitle">Every paid placement sold into a directory slot. Pause a sponsorship without deleting it, or remove it once the run is over. Changes are live on the public page immediately.</p>' +
      '<div class="pk-controls" style="margin-bottom:10px">' +
      '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__slLoad()">↻ Refresh</button>' +
      '<span class="feature-status" id="spl-status"></span></div><div id="spl-rows"></div>';
    anchor.parentNode.insertBefore(card, anchor.nextSibling);
    loadSponsored();
  }
  document.addEventListener('DOMContentLoaded', init);
  if (document.readyState === 'complete' || document.readyState === 'interactive') setTimeout(init, 400);
})();
