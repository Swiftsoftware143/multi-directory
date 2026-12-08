/* Tracked Links — purpose-built operator screen for the tracked_links CRUD + public /l/:short_code
   redirect (kanban t_2bfb4cc2). The backend (list/create/update/delete/stats in tag_automation.rs)
   and the live redirect existed, but the ONLY console reference was the generic operator-console
   route runner — no purpose-built served screen. This screen creates a link, reads back its short
   code, lists every link with its click count, and shows the per-link click stats. */
MDAdmin.inject("tracked-links", `
<div class="feature-card" id="tracked-links-section">
  <h3>🔗 Tracked Links</h3>
  <p class="feature-subtitle">Short, trackable links with UTM tags and click analytics. Create a link, share its <code>/l/…</code> short URL on any directory's public domain, then read back how many people clicked, when, and from where.</p>

  <div class="feature-card" style="margin-top:14px;padding:16px">
    <div class="pk-title" id="tl-form-title" style="margin-bottom:12px">Create a tracked link</div>
    <div class="pk-controls" style="flex-wrap:wrap;gap:10px;align-items:flex-end">
      <span class="pk-extra" style="flex:1 1 180px;min-width:160px">
        <label class="pk-hint" style="display:block;font-size:.72rem;opacity:.75;margin-bottom:2px">Link name *</label>
        <input class="pk-input" id="tl-name" placeholder="e.g. Spring promotion" style="width:100%">
      </span>
      <span class="pk-extra" style="flex:2 1 280px;min-width:220px">
        <label class="pk-hint" style="display:block;font-size:.72rem;opacity:.75;margin-bottom:2px">Destination URL *</label>
        <input class="pk-input" id="tl-url" placeholder="https://…" style="width:100%">
      </span>
    </div>
    <div class="pk-controls" style="flex-wrap:wrap;gap:10px;margin-top:10px">
      <span class="pk-extra" style="flex:1 1 130px"><label class="pk-hint" style="display:block;font-size:.72rem;opacity:.75;margin-bottom:2px">utm_source</label><input class="pk-input" id="tl-source" placeholder="newsletter" style="width:100%"></span>
      <span class="pk-extra" style="flex:1 1 130px"><label class="pk-hint" style="display:block;font-size:.72rem;opacity:.75;margin-bottom:2px">utm_medium</label><input class="pk-input" id="tl-medium" placeholder="email" style="width:100%"></span>
      <span class="pk-extra" style="flex:1 1 130px"><label class="pk-hint" style="display:block;font-size:.72rem;opacity:.75;margin-bottom:2px">utm_campaign</label><input class="pk-input" id="tl-campaign" placeholder="spring-2026" style="width:100%"></span>
      <span class="pk-extra" style="flex:1 1 130px"><label class="pk-hint" style="display:block;font-size:.72rem;opacity:.75;margin-bottom:2px">utm_content</label><input class="pk-input" id="tl-content" placeholder="banner" style="width:100%"></span>
    </div>
    <div class="pk-controls" style="flex-wrap:wrap;gap:12px;align-items:center;margin-top:12px">
      <span id="tl-active-wrap" style="display:none">
        <label style="display:flex;align-items:center;gap:6px;font-size:.8rem;color:var(--text-secondary)">
          <input type="checkbox" id="tl-active" checked> Active (link redirects when on)
        </label>
      </span>
      <button class="btn btn-accent btn-sm" type="button" id="tl-submit">＋ Create link</button>
      <button class="btn btn-ghost btn-sm" type="button" id="tl-cancel" style="display:none">Cancel</button>
    </div>
    <div id="tl-form-status" style="margin-top:10px;font-size:.82rem"></div>
    <div id="tl-created" style="display:none;margin-top:12px;padding:10px 12px;border:1px solid rgba(74,222,136,.3);border-radius:8px;background:rgba(74,222,136,.08)"></div>
  </div>

  <div class="pk-controls" style="margin:14px 0 10px;flex-wrap:wrap;gap:10px;align-items:flex-end">
    <span class="pk-extra" style="flex:1 1 260px;min-width:220px">
      <label class="pk-hint" style="display:block;font-size:.72rem;opacity:.75;margin-bottom:2px">Search name, URL or short code</label>
      <input class="pk-input" id="tl-search" placeholder="Type to filter…" style="width:100%" oninput="window.__tlSearch()">
    </span>
    <span id="tl-list-status" style="font-size:.82rem"></span>
  </div>
  <div id="tl-list"></div>

  <div class="feature-card" id="tl-stats" style="display:none;margin-top:16px">
    <div class="pk-title" id="tl-stats-title" style="margin-bottom:12px">📈 Click stats</div>
    <div id="tl-stats-body"></div>
  </div>
</div>
`);

var __tlEditId = null;
var __tlCache = {};

function tlTenant() {
  try {
    var t = localStorage.getItem('md_admin_token') || '';
    var p = t.split('.')[1];
    if (!p) return '';
    p = p.replace(/-/g, '+').replace(/_/g, '/');
    var c = JSON.parse(decodeURIComponent(escape(atob(p))));
    return c.tid || c.tenant_id || '';
  } catch (e) { return ''; }
}

function tlShortUrl(code) {
  return (location.origin || '') + '/l/' + code;
}

function tlFormStatus(msg, ok) {
  var el = document.getElementById('tl-form-status');
  if (!el) return;
  el.textContent = msg || '';
  el.style.color = ok ? '#22c55e' : '#ef4444';
}

function tlListStatus(msg, ok) {
  var el = document.getElementById('tl-list-status');
  if (!el) return;
  el.textContent = msg || '';
  el.style.color = ok ? '#22c55e' : '#8aa0b8';
}

function tlResetForm() {
  __tlEditId = null;
  ['tl-name', 'tl-url', 'tl-source', 'tl-medium', 'tl-campaign', 'tl-content'].forEach(function (id) {
    var el = document.getElementById(id); if (el) el.value = '';
  });
  var act = document.getElementById('tl-active'); if (act) act.checked = true;
  var wrap = document.getElementById('tl-active-wrap'); if (wrap) wrap.style.display = 'none';
  var t = document.getElementById('tl-form-title'); if (t) t.textContent = 'Create a tracked link';
  var s = document.getElementById('tl-submit'); if (s) s.textContent = '＋ Create link';
  var c = document.getElementById('tl-cancel'); if (c) c.style.display = 'none';
  var box = document.getElementById('tl-created'); if (box) box.style.display = 'none';
  tlFormStatus('');
}

function loadTrackedLinks() {
  var list = document.getElementById('tl-list');
  if (!list) return;
  var qs = '?per_page=100';
  var tid = tlTenant();
  if (tid) qs += '&tenant_id=' + encodeURIComponent(tid);
  var q = (document.getElementById('tl-search') || {}).value || '';
  if (q) qs += '&search=' + encodeURIComponent(q);
  list.innerHTML = '<p style="font-size:.85rem;color:var(--text-secondary)">Loading links…</p>';
  apiGet('/admin/tracked-links' + qs).then(function (resp) {
    var rows = (resp && resp.items) || (Array.isArray(resp) ? resp : []);
    __tlCache = {};
    rows.forEach(function (r) { __tlCache[r.id] = r; });
    if (!rows.length) {
      list.innerHTML = '<div style="padding:16px 0;color:var(--text-secondary);font-size:.88rem">No tracked links' + (q ? ' match your search' : ' yet') + '. Create one above.</div>';
      tlListStatus('0 links', true);
      return;
    }
    list.innerHTML = rows.map(tlRow).join('');
    var total = (resp && resp.total !== undefined && resp.total !== null) ? resp.total : rows.length;
    tlListStatus(total + ' link' + (total === 1 ? '' : 's'), true);
  }).catch(function (e) { tlListStatus('Could not load links: ' + e.message, false); });
}

function tlRow(l) {
  var id = pkEsc(l.id);
  var code = l.short_code ? pkEsc(l.short_code) : '';
  var active = l.is_active !== false;
  var badge = active ? '<span class="pk-badge pk-ok">active</span>' : '<span class="pk-badge pk-missing">paused</span>';
  var clicks = (l.total_clicks == null ? 0 : l.total_clicks);
  var dest = String(l.url || '');
  var codeHtml = code
    ? 'Short link <code>/l/' + code + '</code>'
    : '<span class="pk-badge pk-missing">no code</span>';
  return '<div class="pk-row">' +
    '<div class="pk-head">' +
      '<div class="pk-title">' + pkEsc(l.name) + ' ' + badge + '</div>' +
      '<div class="pk-desc">' + codeHtml +
        ' → <span style="opacity:.8">' + pkEsc(dest.length > 90 ? dest.substring(0, 90) + '…' : dest) + '</span>' +
        ' · <b>' + clicks + '</b> click' + (clicks === 1 ? '' : 's') +
        (l.created_at ? ' · ' + pkEsc(new Date(l.created_at).toLocaleDateString()) : '') +
      '</div>' +
    '</div>' +
    '<div class="pk-controls">' +
      (code ? '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__tlCopy(\'' + code + '\', this)">⧉ Copy</button>' : '') +
      '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__tlStats(\'' + id + '\')">📈 Stats</button>' +
      '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__tlEdit(\'' + id + '\')">✏️ Edit</button>' +
      '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__tlDelete(\'' + id + '\')">🗑 Delete</button>' +
    '</div>' +
  '</div>';
}

MDAdmin.queue(function () {
  window.__tlSearch = function () {
    clearTimeout(window.__tlSearchT);
    window.__tlSearchT = setTimeout(loadTrackedLinks, 250);
  };

  window.__tlCopy = function (code, btn) {
    window.__copy((location.origin || '') + '/l/' + code, btn);
  };

  window.__tlSubmit = function () {
    var name = (document.getElementById('tl-name').value || '').trim();
    var url = (document.getElementById('tl-url').value || '').trim();
    if (!name || !url) { tlFormStatus('Name and destination URL are required', false); return; }
    var body = {
      name: name,
      url: url,
      utm_source: (document.getElementById('tl-source').value || '').trim() || null,
      utm_medium: (document.getElementById('tl-medium').value || '').trim() || null,
      utm_campaign: (document.getElementById('tl-campaign').value || '').trim() || null,
      utm_content: (document.getElementById('tl-content').value || '').trim() || null
    };
    if (__tlEditId) {
      body.is_active = document.getElementById('tl-active').checked;
      apiPut('/admin/tracked-links/' + __tlEditId, body).then(function () {
        showToast('Link updated');
        tlResetForm();
        loadTrackedLinks();
      }).catch(function (e) { tlFormStatus('Update failed: ' + e.message, false); });
      return;
    }
    var tid = tlTenant();
    if (!tid) { tlFormStatus('No tenant on this session — sign in as a platform operator', false); return; }
    body.tenant_id = tid;
    apiPost('/admin/tracked-links', body).then(function (l) {
      showToast('Link created');
      tlResetForm();
      loadTrackedLinks();
      var box = document.getElementById('tl-created');
      if (box && l && l.short_code) {
        box.style.display = 'block';
        box.innerHTML = 'Created <code>/l/' + pkEsc(l.short_code) + '</code> → <code>' + pkEsc(tlShortUrl(l.short_code)) + '</code> ' +
          '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__tlCopy(\'' + pkEsc(l.short_code) + '\', this)">⧉ Copy</button>';
      }
    }).catch(function (e) { tlFormStatus('Create failed: ' + e.message, false); });
  };

  window.__tlCancel = function () { tlResetForm(); };

  window.__tlEdit = function (id) {
    var l = __tlCache[id];
    if (!l) { tlFormStatus('Link not in the current list — reload and retry', false); return; }
    __tlEditId = id;
    document.getElementById('tl-name').value = l.name || '';
    document.getElementById('tl-url').value = l.url || '';
    document.getElementById('tl-source').value = l.utm_source || '';
    document.getElementById('tl-medium').value = l.utm_medium || '';
    document.getElementById('tl-campaign').value = l.utm_campaign || '';
    document.getElementById('tl-content').value = l.utm_content || '';
    document.getElementById('tl-active').checked = l.is_active !== false;
    document.getElementById('tl-active-wrap').style.display = '';
    document.getElementById('tl-form-title').textContent = 'Edit link' + (l.short_code ? ' — /l/' + l.short_code : '');
    document.getElementById('tl-submit').textContent = 'Save changes';
    document.getElementById('tl-cancel').style.display = '';
    document.getElementById('tl-created').style.display = 'none';
    tlFormStatus('');
    document.getElementById('tracked-links-section').scrollIntoView({ behavior: 'smooth', block: 'start' });
  };

  window.__tlDelete = function (id) {
    var l = __tlCache[id];
    var label = l ? l.name : id;
    if (!confirm('Delete tracked link "' + label + '" and its click history?')) return;
    apiDelete('/admin/tracked-links/' + id).then(function () {
      showToast('Link deleted');
      if (__tlEditId === id) tlResetForm();
      var st = document.getElementById('tl-stats'); if (st) st.style.display = 'none';
      loadTrackedLinks();
    }).catch(function (e) { showToast('Delete failed: ' + e.message, 'error'); });
  };

  window.__tlStats = function (id) {
    var st = document.getElementById('tl-stats');
    var body = document.getElementById('tl-stats-body');
    var title = document.getElementById('tl-stats-title');
    var l = __tlCache[id];
    if (title) title.textContent = '📈 Click stats' + (l ? ' — ' + l.name : '');
    if (body) body.innerHTML = '<p style="font-size:.85rem;color:var(--text-secondary)">Loading stats…</p>';
    if (st) st.style.display = '';
    apiGet('/admin/tracked-links/stats/' + id).then(function (s) {
      var html = '<div class="pk-controls" style="gap:24px;margin-bottom:14px;flex-wrap:wrap">' +
        '<div><div class="stat-value">' + (s.total_clicks || 0) + '</div><div class="stat-label">Total clicks</div></div>' +
        '<div><div class="stat-value">' + (s.unique_contacts || 0) + '</div><div class="stat-label">Unique contacts</div></div>' +
        '</div>';
      var dates = s.clicks_by_date || [];
      html += '<div class="pk-title" style="margin:14px 0 8px">Clicks by day</div>';
      if (!dates.length) html += '<p style="font-size:.85rem;color:var(--text-secondary)">No clicks recorded yet — share the short URL to start collecting.</p>';
      else html += '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.82rem"><thead><tr style="text-align:left"><th>Date</th><th>Clicks</th></tr></thead><tbody>' +
        dates.map(function (d) { return '<tr><td>' + pkEsc(d.date) + '</td><td>' + d.count + '</td></tr>'; }).join('') +
        '</tbody></table>';
      var refs = s.top_referrers || [];
      html += '<div class="pk-title" style="margin:14px 0 8px">Top referrers</div>';
      if (!refs.length) html += '<p style="font-size:.85rem;color:var(--text-secondary)">No referrers yet.</p>';
      else html += '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.82rem"><thead><tr style="text-align:left"><th>Referrer</th><th>Clicks</th></tr></thead><tbody>' +
        refs.map(function (r) { return '<tr><td>' + pkEsc(r.referer) + '</td><td>' + r.count + '</td></tr>'; }).join('') +
        '</tbody></table>';
      var devs = s.device_breakdown || [];
      html += '<div class="pk-title" style="margin:14px 0 8px">Devices</div>';
      if (!devs.length) html += '<p style="font-size:.85rem;color:var(--text-secondary)">No device data yet.</p>';
      else html += '<table class="pk-table" style="width:100%;border-collapse:collapse;font-size:.82rem"><thead><tr style="text-align:left"><th>Device</th><th>Clicks</th></tr></thead><tbody>' +
        devs.map(function (d) { return '<tr><td>' + pkEsc(d.device_type) + '</td><td>' + d.count + '</td></tr>'; }).join('') +
        '</tbody></table>';
      if (body) body.innerHTML = html;
      if (st) st.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }).catch(function (e) {
      if (body) body.innerHTML = '<p style="color:#ef4444">Could not load stats: ' + pkEsc(e.message) + '</p>';
    });
  };

  document.getElementById('tl-submit').addEventListener('click', window.__tlSubmit);
  document.getElementById('tl-cancel').addEventListener('click', window.__tlCancel);
});
