/* Module: loyalty-bank — the ZaarCash Reward Bank + Loyalty Rewards admin surface
   (David 2026-12-22). Split out so the reward bank (global inventory) and the loyalty
   rewards (per-directory shelf, where the point price lives) are two clear surfaces.
   The four modes live on the program, chosen once and locked. */
MDAdmin.inject("loyalty-bank", `
  <div style="max-width:1200px;margin:24px auto;padding:0 24px">
    <div class="section-label" id="loyalty-mode-section">🔀 Loyalty Mode</div>
    <p class="feature-subtitle">Choose how this directory runs loyalty, once. This is locked in — changing it later is deliberate, not a casual toggle.</p>
    <div class="pk-controls" style="flex-wrap:wrap;gap:8px">
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Directory
        <select class="pk-input" id="lmode-dir" onchange="window.__lmodeLoad()"></select></label>
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Mode
        <select class="pk-input" id="lmode-mode">
          <option value="reward_bank">💎 Reward Bank — businesses track points, the directory pays rewards (ZaarHub)</option>
          <option value="punch_card">🃏 Punch Card — earn &amp; redeem at the same business</option>
          <option value="directory_funded">🏦 Directory-Funded — points work everywhere, the directory funds rewards</option>
          <option value="clearinghouse">🤝 Clearinghouse — businesses pay in, redeemer is reimbursed</option>
          <option value="offers_only">🎁 Offers Only — no points, rotating perks</option>
        </select></label>
      <button class="btn btn-accent btn-sm" onclick="window.__lmodeSave()">Lock mode</button>
    </div>
    <div class="feature-status" id="lmode-status"></div>

    <div class="section-label" id="loyalty-balance-scope-section" style="margin-top:18px">🌐 Balance scope</div>
    <p class="feature-subtitle">One ZaarCash balance per person across the whole network (default), or a separate balance per city. A traveller earns in one city and spends in another when this is <b>Network-wide</b>.</p>
    <div class="pk-controls" style="flex-wrap:wrap;gap:8px">
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Directory
        <select class="pk-input" id="lscope-dir" onchange="window.__lscopeLoad()"></select></label>
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Scope
        <select class="pk-input" id="lscope-scope">
          <option value="network">🌐 Network-wide — one balance per person</option>
          <option value="directory">📍 Per-directory — separate balance per city</option>
        </select></label>
      <button class="btn btn-accent btn-sm" onclick="window.__lscopeSave()">Save scope</button>
    </div>
    <div class="feature-status" id="lscope-status"></div>
  </div>

  <div style="max-width:1200px;margin:24px auto;padding:0 24px">
    <div class="section-label" id="reward-bank-section">🏦 Reward Bank — inventory</div>
    <p class="feature-subtitle">The global pantry: every certificate type that exists, its fulfiller, value and terms. <b>Nothing here carries a point price</b> — that lives on the Loyalty Rewards shelf below. A bank item stays off the shelf until you verify it exists in your member account.</p>
    <div class="pk-controls" style="flex-wrap:wrap;gap:8px;margin-bottom:10px">
      <button class="btn btn-ghost btn-sm" onclick="window.__bankLoad()">↻ Reload</button>
    </div>
    <div id="bank-providers"></div>
    <div id="bank-list"></div>
    <div class="feature-status" id="bank-status"></div>
  </div>

  <div style="max-width:1200px;margin:24px auto;padding:0 24px">
    <div class="section-label" id="loyalty-rewards-section">🎁 Loyalty Rewards — the shelf</div>
    <p class="feature-subtitle">What customers actually redeem, per directory, with the <b>point price set here</b> (the same $25 dining voucher can cost different points in different directories). Map each reward to a bank item.</p>
    <div class="pk-controls" style="flex-wrap:wrap;gap:8px;margin-bottom:10px">
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Directory
        <select class="pk-input" id="lrw-dir" onchange="window.__lrwLoad()"></select></label>
      <button class="btn btn-ghost btn-sm" onclick="window.__lrwLoad()">↻ Reload</button>
    </div>
    <div id="lrw-list"></div>
    <div class="feature-status" id="lrw-status"></div>
  </div>

  <div style="max-width:1200px;margin:24px auto;padding:0 24px">
    <div class="section-label" id="loyalty-badges-section">💎 Loyalty Badges</div>
    <p class="feature-subtitle">Upload this directory's own badge image per subscription tier — shown on a listing so customers see how much they earn there. ZaarHub's three pills go here; future directories upload their own.</p>
    <div class="pk-controls" style="flex-wrap:wrap;gap:8px;margin-bottom:10px">
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Directory
        <select class="pk-input" id="lb-dir" onchange="window.__lbLoad()"></select></label>
      <button class="btn btn-ghost btn-sm" onclick="window.__lbLoad()">↻ Reload</button>
    </div>
    <div id="lb-list"></div>
    <div class="feature-status" id="lb-status"></div>
  </div>

  <div style="max-width:1200px;margin:24px auto;padding:0 24px">
    <div class="section-label" id="loyalty-businesses-section">🏪 Participating Businesses</div>
    <p class="feature-subtitle">Businesses in the loyalty program, filterable by niche and tier. Bump a business up a tier to raise its multiplier.</p>
    <div class="pk-controls" style="flex-wrap:wrap;gap:8px;margin-bottom:10px">
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Directory
        <select class="pk-input" id="lbiz-dir" onchange="window.__lbizLoad()"></select></label>
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Niche
        <input class="pk-input" id="lbiz-niche" placeholder="restaurant, salon…" onchange="window.__lbizLoad()"></label>
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Tier
        <select class="pk-input" id="lbiz-tier" onchange="window.__lbizLoad()"></select></label>
      <button class="btn btn-ghost btn-sm" onclick="window.__lbizLoad()">↻ Reload</button>
    </div>
    <div class="pk-controls" style="flex-wrap:wrap;gap:8px;margin-bottom:10px">
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Enroll a business
        <select class="pk-input" id="lbiz-cand"></select></label>
      <button class="btn btn-accent btn-sm" onclick="window.__lbizEnroll()">Enroll in loyalty</button>
    </div>
    <div id="lbiz-list"></div>
    <div class="feature-status" id="lbiz-status"></div>
  </div>

  <div style="max-width:1200px;margin:24px auto;padding:0 24px">
    <div class="section-label" id="loyalty-customers-section">👤 Customers</div>
    <p class="feature-subtitle">Members in the program, with balance, earned, redeemed and vouchers. Separate from businesses so each list stays easy to scan.</p>
    <div class="pk-controls" style="flex-wrap:wrap;gap:8px;margin-bottom:10px">
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Directory
        <select class="pk-input" id="lcus-dir" onchange="window.__lcusLoad()"></select></label>
      <button class="btn btn-ghost btn-sm" onclick="window.__lcusLoad()">↻ Reload</button>
    </div>
    <div id="lcus-list"></div>
  </div>
`, 'main');

/* ── behaviour ─────────────────────────────────────────────────────────────── */

function lbStatus(id, msg, ok) {
  var el = document.getElementById(id);
  if (!el) return;
  el.textContent = msg || '';
  el.style.color = ok === false ? '#f87171' : '#22c55e';
}

function lbFillDir(selId) {
  var sel = document.getElementById(selId);
  if (!sel) return;
  var keep = sel.value;
  sel.innerHTML = '';
  (directories || []).forEach(function (r) {
    var o = document.createElement('option');
    o.value = r.slug || r.id;
    o.textContent = (r.name || r.slug || r.id) + ' (' + (r.slug || '') + ')';
    sel.appendChild(o);
  });
  if (keep) sel.value = keep;
}

function lbSlug(selId) {
  var sel = document.getElementById(selId);
  if (!sel || !sel.value) return null;
  return sel.value;
}

/* Mode */
MDAdmin.queue(function () { window.__lmodeLoad = function () { lbFillDir('lmode-dir'); }; });
MDAdmin.queue(function () {
  window.__lmodeSave = function () {
    var slug = lbSlug('lmode-dir');
    var mode = document.getElementById('lmode-mode').value;
    if (!slug) { lbStatus('lmode-status', 'Pick a directory first.', false); return; }
    apiPost('/directories/' + encodeURIComponent(slug) + '/loyalty/mode', { mode: mode })
      .then(function () { lbStatus('lmode-status', 'Mode locked to ' + mode + '.', true); showToast('Loyalty mode saved'); })
      .catch(function (e) { lbStatus('lmode-status', e.message, false); });
  };
});

/* Balance scope (network-wide vs per-directory) */
MDAdmin.queue(function () { window.__lscopeLoad = function () { lbFillDir('lscope-dir'); }; });
MDAdmin.queue(function () {
  window.__lscopeSave = function () {
    var slug = lbSlug('lscope-dir');
    var scope = document.getElementById('lscope-scope').value;
    if (!slug) { lbStatus('lscope-status', 'Pick a directory first.', false); return; }
    apiPut('/directories/' + encodeURIComponent(slug) + '/loyalty/balance-scope', { scope: scope })
      .then(function () { lbStatus('lscope-status', 'Balance scope set to ' + scope + '.', true); showToast('Balance scope saved'); })
      .catch(function (e) { lbStatus('lscope-status', e.message, false); });
  };
});

/* Reward bank inventory */
MDAdmin.queue(function () {
  window.__bankLoad = function () {
    lbStatus('bank-status', 'Loading…', true);
    apiGet('/admin/reward-bank/items').then(function (d) {
      var provs = d.providers || [];
      var items = d.items || [];
      var ph = document.getElementById('bank-providers');
      ph.innerHTML = '<div style="font-size:.8rem;color:var(--text-secondary);margin-bottom:8px"><b>Fulfillers:</b> ' +
        provs.map(function (p) { return p.name + (p.active ? ' ✓' : ' ⏸'); }).join(' · ') + '</div>';
      var host = document.getElementById('bank-list');
      if (!items.length) { host.innerHTML = '<div style="font-size:.8rem;color:var(--text-secondary)">No bank items.</div>'; lbStatus('bank-status', 'Loaded', true); return; }
      host.innerHTML = '<table style="width:100%;font-size:.8rem;border-collapse:collapse"><thead><tr>' +
        ['Reward', 'Fulfiller', 'Value', 'Delivery', 'Stock', 'Given', 'Status', 'Image', 'Codes'].map(function (h) { return '<th style="text-align:left;padding:4px 6px;border-bottom:1px solid var(--border)">' + h + '</th>'; }).join('') +
        '</tr></thead><tbody>' +
        items.map(function (it) {
          var thumb = it.image_url
            ? '<img src="' + it.image_url + '" alt="visual" style="height:32px;border-radius:4px;display:block;margin-bottom:2px">'
            : '<span style="font-size:.7rem;color:var(--text-tertiary)">(none)</span>';
          var imageCell = thumb +
            '<input type="file" accept="image/*" id="bimg-' + it.id + '" style="font-size:.7rem;max-width:120px">' +
            '<div style="margin-top:2px">' +
            '<button type="button" onclick="__bankUploadImage(\'' + it.id + '\')">' + (it.image_url ? 'Replace' : 'Upload') + '</button>' +
            (it.image_url ? ' <button type="button" onclick="__bankRemoveImage(\'' + it.id + '\')">Remove</button>' : '') +
            '</div>';
          return '<tr><td style="padding:4px 6px">' + it.name + '</td>' +
            '<td style="padding:4px 6px">' + (it.provider_id || '') + '</td>' +
            '<td style="padding:4px 6px">' + (it.value_label || '') + '</td>' +
            '<td style="padding:4px 6px">' + (it.delivery || '') + '</td>' +
            '<td style="padding:4px 6px">' + (it.stock == null ? '—' : it.stock) + '</td>' +
            '<td style="padding:4px 6px">' + (it.given || 0) + '</td>' +
            '<td style="padding:4px 6px">' + (it.active ? '🟢 live' : (it.verified_at ? '⏸ paused' : '⭕ unverified')) + '</td>' +
            '<td style="padding:4px 6px">' + imageCell + '</td>' +
            '<td style="padding:4px 6px"><button type="button" class="btn btn-ghost btn-sm" onclick="__bankLoadCodes(\'' + it.id + '\')">Load codes</button></td></tr>';
        }).join('') + '</tbody></table>';
      lbStatus('bank-status', 'Loaded', true);
    }).catch(function (e) { lbStatus('bank-status', e.message, false); });
  };
});

/* Reward Bank item image — upload/replace/remove (kanban t_e46b735d) */
MDAdmin.queue(function () {
  window.__bankUploadImage = function (id) {
    var f = document.getElementById('bimg-' + id);
    if (!f || !f.files.length) { lbStatus('bank-status', 'Choose an image file first.', false); return; }
    var fd = new FormData();
    fd.append('image', f.files[0]);
    var authToken = window.token || localStorage.getItem('md_admin_token');
    fetch(API_BASE + '/admin/reward-bank/items/' + encodeURIComponent(id) + '/image', {
      method: 'POST', headers: { 'Authorization': 'Bearer ' + authToken }, body: fd
    }).then(function (res) {
      if (!res.ok) return res.json().then(function (d) { throw new Error(d.message || ('Failed ' + res.status)); });
      showToast('Item image saved');
      window.__bankLoad();
    }).catch(function (e) { lbStatus('bank-status', e.message, false); });
  };
  window.__bankRemoveImage = function (id) {
    var authToken = window.token || localStorage.getItem('md_admin_token');
    fetch(API_BASE + '/admin/reward-bank/items/' + encodeURIComponent(id) + '/image', {
      method: 'DELETE', headers: { 'Authorization': 'Bearer ' + authToken }
    }).then(function (res) {
      if (!res.ok) return res.json().then(function (d) { throw new Error(d.message || ('Failed ' + res.status)); });
      showToast('Item image removed');
      window.__bankLoad();
    }).catch(function (e) { lbStatus('bank-status', e.message, false); });
  };
  window.__bankLoadCodes = function (id) {
    var raw = prompt('Paste single-use certificate codes, one per line (1\u20135000):');
    if (raw == null) return;
    var codes = raw.split(/\r?\n/).map(function (s) { return s.trim(); }).filter(Boolean);
    if (!codes.length) { lbStatus('bank-status', 'No codes pasted.', false); return; }
    apiPost('/admin/reward-bank/items/' + encodeURIComponent(id) + '/codes', { codes: codes })
      .then(function (d) {
        showToast('Loaded ' + (d.added || 0) + ' codes (' + (d.duplicates || 0) + ' duplicates)');
        window.__bankLoad();
      })
      .catch(function (e) { lbStatus('bank-status', e.message, false); });
  };
});

/* Loyalty rewards shelf */
MDAdmin.queue(function () { window.__lrwLoad = function () { lbFillDir('lrw-dir'); }; });
MDAdmin.queue(function () {
  var lrwRender = function () {
    var slug = lbSlug('lrw-dir');
    if (!slug) { lbStatus('lrw-status', 'Pick a directory.', false); return; }
    apiGet('/directories/' + encodeURIComponent(slug) + '/loyalty/rewards').then(function (rows) {
      var list = (rows && rows.length) ? rows : [];
      var host = document.getElementById('lrw-list');
      if (!list.length) { host.innerHTML = '<div style="font-size:.8rem;color:var(--text-secondary)">No rewards on this shelf yet.</div>'; return; }
      host.innerHTML = list.map(function (r) {
        var its = (r.items || []).map(function (t) { return t.item.name + ' (' + t.item.provider + ')'; }).join(', ');
        return '<div style="border:1px solid var(--border);border-radius:8px;padding:10px;margin-bottom:8px">' +
          '<b>' + r.name + '</b> — ' + r.points + ' pts · min ' + r.min_businesses + ' businesses · ' +
          '<span style="color:' + (r.active ? '#22c55e' : '#f87171') + '">' + (r.active ? 'active' : 'off') + '</span><br>' +
          '<span style="font-size:.75rem;color:var(--text-secondary)">' + its + '</span></div>';
      }).join('');
      lbStatus('lrw-status', 'Loaded', true);
    }).catch(function (e) { lbStatus('lrw-status', e.message, false); });
  };
  window.__lrwLoad = lrwRender;
  window.__lrwRender = lrwRender;
});

/* Badges */
MDAdmin.queue(function () {
  window.__lbLoad = function () {
    lbFillDir('lb-dir');
    var slug = lbSlug('lb-dir');
    if (!slug) { lbStatus('lb-status', 'Pick a directory.', false); return; }
    apiGet('/directories/' + encodeURIComponent(slug) + '/loyalty/badges').then(function (map) {
      var host = document.getElementById('lb-list');
      var tiers = ['zaarhub-listed', 'zaarhub-featured', 'zaarhub-premium'];
      host.innerHTML = tiers.map(function (t) {
        var url = map[t] || '';
        var img = url ? '<img src="' + url + '" alt="badge" style="height:32px;vertical-align:middle;margin-right:8px">' : '<span style="color:var(--text-tertiary)">(none)</span>';
        return '<div style="display:flex;align-items:center;gap:8px;margin-bottom:8px">' +
          '<span style="font-size:.8rem;min-width:130px">' + t + '</span>' + img +
          '<input type="file" accept="image/*" id="lb-file-' + t + '" style="font-size:.75rem">' +
          '<button class="btn btn-ghost btn-sm" onclick="window.__lbUpload(\'' + t + '\')">Upload</button></div>';
      }).join('');
      lbStatus('lb-status', map && Object.keys(map).length ? 'Loaded' : 'No badges yet', true);
    }).catch(function (e) { lbStatus('lb-status', e.message, false); });
  };
});
MDAdmin.queue(function () {
  window.__lbUpload = function (tier) {
    var slug = lbSlug('lb-dir');
    var f = document.getElementById('lb-file-' + tier);
    if (!slug || !f || !f.files.length) { lbStatus('lb-status', 'Pick a directory and a file.', false); return; }
    var fd = new FormData();
    fd.append('tier_slug', tier);
    fd.append('badge', f.files[0]);
    var authToken = window.token || localStorage.getItem('md_admin_token');
    fetch(API_BASE + '/directories/' + encodeURIComponent(slug) + '/loyalty/badges', {
      method: 'POST', headers: { 'Authorization': 'Bearer ' + authToken }, body: fd
    }).then(function (res) {
      if (!res.ok) return res.json().then(function (d) { throw new Error(d.message || ('Failed ' + res.status)); });
      showToast('Badge uploaded');
      window.__lbLoad();
    }).catch(function (e) { lbStatus('lb-status', e.message, false); });
  };
});

/* Businesses (filterable + enroll/de-enroll) */
MDAdmin.queue(function () {
  function besc(s) { return String(s == null ? '' : s).replace(/&/g, '&amp;').replace(/"/g, '&quot;'); }

  window.__lbizCandidates = function () {
    var slug = lbSlug('lbiz-dir');
    var sel = document.getElementById('lbiz-cand');
    if (!slug) { if (sel) sel.innerHTML = '<option value="">Pick a directory…</option>'; return; }
    apiGet('/directories/' + encodeURIComponent(slug) + '/loyalty/businesses/candidates')
      .then(function (rows) {
        var list = (rows && rows.length) ? rows : [];
        if (!sel) return;
        sel.innerHTML = '<option value="">Select a business…</option>' + list.map(function (b) {
          var lab = (b.name || '') + (b.category ? ' — ' + b.category : '');
          return '<option value="' + b.id + '"' + (b.enrolled ? ' disabled' : '') + '>' +
            besc(lab) + (b.enrolled ? ' (already enrolled)' : '') + '</option>';
        }).join('');
      })
      .catch(function () { if (sel) sel.innerHTML = '<option value="">(could not load)</option>'; });
  };

  window.__lbizLoad = function () {
    lbFillDir('lbiz-dir');
    var slug = lbSlug('lbiz-dir');
    if (!slug) { document.getElementById('lbiz-list').innerHTML = ''; window.__lbizCandidates(); return; }
    var tierSel = document.getElementById('lbiz-tier');
    if (tierSel && !tierSel.options.length) {
      ['zaarhub-listed', 'zaarhub-featured', 'zaarhub-premium'].forEach(function (t) {
        var o = document.createElement('option'); o.value = t; o.textContent = t; tierSel.appendChild(o);
      });
    }
    window.__lbizCandidates();
    var q = '/directories/' + encodeURIComponent(slug) + '/loyalty/businesses';
    var niche = document.getElementById('lbiz-niche').value.trim();
    var tier = tierSel.value;
    if (niche) q += '?niche=' + encodeURIComponent(niche);
    if (tier) q += (q.indexOf('?') >= 0 ? '&' : '?') + 'tier=' + encodeURIComponent(tier);
    apiGet(q).then(function (rows) {
      var list = (rows && rows.length) ? rows : [];
      var host = document.getElementById('lbiz-list');
      if (!list.length) { host.innerHTML = '<div style="font-size:.8rem;color:var(--text-secondary)">No participating businesses match. Enroll one above.</div>'; return; }
      host.innerHTML = '<table style="width:100%;font-size:.8rem;border-collapse:collapse"><thead><tr>' +
        ['Business', 'Niche', 'Tier', 'Multiplier', 'Points earned', ''].map(function (h) { return '<th style="text-align:left;padding:4px 6px;border-bottom:1px solid var(--border)">' + h + '</th>'; }).join('') +
        '</tr></thead><tbody>' + list.map(function (b) {
          return '<tr><td style="padding:4px 6px">' + b.name + '</td>' +
            '<td style="padding:4px 6px">' + (b.category || '—') + '</td>' +
            '<td style="padding:4px 6px">' + (b.tier_slug || 'unsubscribed') + '</td>' +
            '<td style="padding:4px 6px">' + (b.multiplier || 1) + '×</td>' +
            '<td style="padding:4px 6px">' + (b.earned || 0) + '</td>' +
            '<td style="padding:4px 6px;text-align:right"><button class="btn btn-ghost btn-sm" data-deenroll="' + b.business_id + '" data-deenroll-name="' + besc(b.name) + '">De-enroll</button></td></tr>';
        }).join('') + '</tbody></table>';
    }).catch(function (e) { /* list is read-only; leave empty */ });
  };

  window.__lbizEnroll = function () {
    var slug = lbSlug('lbiz-dir');
    var id = document.getElementById('lbiz-cand').value;
    if (!slug) { lbStatus('lbiz-status', 'Pick a directory first.', false); return; }
    if (!id) { lbStatus('lbiz-status', 'Select a business to enroll.', false); return; }
    lbStatus('lbiz-status', 'Enrolling…', true);
    apiPost('/directories/' + encodeURIComponent(slug) + '/loyalty/businesses', { business_id: id })
      .then(function () { lbStatus('lbiz-status', 'Enrolled.', true); showToast('Business enrolled in loyalty'); window.__lbizLoad(); })
      .catch(function (e) { lbStatus('lbiz-status', e.message, false); });
  };

  document.addEventListener('click', function (ev) {
    var de = ev.target.closest && ev.target.closest('[data-deenroll]');
    if (!de) return;
    var slug = lbSlug('lbiz-dir');
    var id = de.getAttribute('data-deenroll');
    var name = de.getAttribute('data-deenroll-name') || '';
    if (!slug || !id) return;
    if (!window.confirm('De-enroll "' + name + '" from loyalty? Its ZaarCash badge and earning flip off on the public listing.')) return;
    lbStatus('lbiz-status', 'De-enrolling…', true);
    apiDelete('/directories/' + encodeURIComponent(slug) + '/loyalty/businesses/' + encodeURIComponent(id))
      .then(function () { lbStatus('lbiz-status', 'De-enrolled.', true); showToast('Business de-enrolled'); window.__lbizLoad(); })
      .catch(function (e) { lbStatus('lbiz-status', e.message, false); });
  });
});

/* Customers (filterable) */
MDAdmin.queue(function () {
  window.__lcusLoad = function () {
    lbFillDir('lcus-dir');
    var slug = lbSlug('lcus-dir');
    if (!slug) return;
    apiGet('/directories/' + encodeURIComponent(slug) + '/loyalty/customers').then(function (rows) {
      var list = (rows && rows.length) ? rows : [];
      var host = document.getElementById('lcus-list');
      if (!list.length) { host.innerHTML = '<div style="font-size:.8rem;color:var(--text-secondary)">No customers yet.</div>'; return; }
      host.innerHTML = '<table style="width:100%;font-size:.8rem;border-collapse:collapse"><thead><tr>' +
        ['Member', 'Balance', 'Earned', 'Redeemed', 'Vouchers'].map(function (h) { return '<th style="text-align:left;padding:4px 6px;border-bottom:1px solid var(--border)">' + h + '</th>'; }).join('') +
        '</tr></thead><tbody>' + list.map(function (w) {
          return '<tr><td style="padding:4px 6px">' + (w.user_id || '') + '</td>' +
            '<td style="padding:4px 6px">' + (w.balance || 0) + '</td>' +
            '<td style="padding:4px 6px">' + (w.earned || 0) + '</td>' +
            '<td style="padding:4px 6px">' + (w.redeemed || 0) + '</td>' +
            '<td style="padding:4px 6px">' + (w.vouchers || 0) + '</td></tr>';
        }).join('') + '</tbody></table>';
    }).catch(function (e) { /* read-only */ });
  };
});
