/* Module: community-mod — the neighborhood moderation queue (David 2026-12-23).
   Resident posts land here pending; a directory admin publishes or rejects them. */
MDAdmin.inject("community-mod", `
  <div style="max-width:1200px;margin:24px auto;padding:0 24px">
    <div class="section-label" id="community-mod-section">🏘️ Neighborhood Posts</div>
    <p class="feature-subtitle">Every resident post lands here before it goes live. Publish the good ones, reject the rest — the neighborhood feed only shows what you approve.</p>
    <div class="pk-controls" style="flex-wrap:wrap;gap:8px;margin-bottom:10px">
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Directory
        <select class="pk-input" id="cm-dir" onchange="window.__cmLoad()"></select></label>
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Status
        <select class="pk-input" id="cm-status" onchange="window.__cmLoad()">
          <option value="pending">Pending</option>
          <option value="published">Published</option>
          <option value="rejected">Rejected</option>
        </select></label>
      <button class="btn btn-ghost btn-sm" onclick="window.__cmLoad()">↻ Reload</button>
    </div>
    <div id="cm-list"></div>
    <div class="feature-status" id="cm-status"></div>
  </div>
`, 'main');

MDAdmin.queue(function () {
  window.__cmLoad = function () {
    var sel = document.getElementById('cm-dir');
    if (!sel || !sel.value) { cmStatus('Pick a directory.', false); return; }
    var status = document.getElementById('cm-status-sel') ? document.getElementById('cm-status').value : 'pending';
    // The endpoint needs directory_id (uuid), not slug; resolve from the global directories list.
    var d = (directories || []).find(function (r) { return (r.slug || r.id) === sel.value; });
    var dirId = d ? (d.id || sel.value) : sel.value;
    apiGet('/admin/community/posts?directory_id=' + encodeURIComponent(dirId) + '&status=' + encodeURIComponent(status))
      .then(function (rows) {
        var list = (rows && rows.length) ? rows : [];
        var host = document.getElementById('cm-list');
        if (!list.length) { host.innerHTML = '<div style="font-size:.8rem;color:var(--text-secondary)">No ' + status + ' posts.</div>'; return; }
        host.innerHTML = list.map(function (p) {
          var actions = p.status === 'pending'
            ? '<button class="btn btn-accent btn-sm" style="margin-right:6px" onclick="window.__cmMod(\'' + p.id + '\',\'publish\')">Publish</button>' +
              '<button class="btn btn-ghost btn-sm" style="margin-right:6px" onclick="window.__cmMod(\'' + p.id + '\',\'reject\')">Reject</button>'
            : '';
          actions += '<button class="btn btn-ghost btn-sm" style="color:#dc2626" onclick="window.__cmMod(\'' + p.id + '\',\'delete\')">Delete</button>';
          var icon = p.kind === 'question' ? '❓' : (p.kind === 'recommendation' ? '👍' : (p.kind === 'announcement' ? '📢' : '📣'));
          return '<div style="border:1px solid var(--border);border-radius:8px;padding:10px;margin-bottom:8px">' +
            '<div style="font-size:.78rem;color:var(--text-secondary)">' + icon + ' ' + (p.kind || '') + ' · ' + (p.author_name || '') +
            (p.topic ? ' · ' + p.topic : '') + '</div>' +
            '<div style="margin:6px 0">' + esc(p.body) + '</div>' +
            '<div style="font-size:.75rem;color:var(--text-tertiary)">' + (p.status || '') + '</div>' + actions + '</div>';
        }).join('');
      })
      .catch(function (e) { cmStatus(e.message, false); });
  };
});

MDAdmin.queue(function () {
  window.__cmMod = function (id, action) {
    var sel = document.getElementById('cm-dir');
    var d = (directories || []).find(function (r) { return (r.slug || r.id) === sel.value; });
    var dirId = d ? (d.id || sel.value) : sel.value;
    // directory_id is resolved server-side from the post; the moderate endpoint only needs the id.
    apiPost('/admin/community/posts/' + id + '/moderate', { action: action })
      .then(function () { showToast(action === 'publish' ? 'Post published' : action === 'delete' ? 'Post deleted' : 'Post rejected'); window.__cmLoad(); })
      .catch(function (e) { cmStatus(e.message, false); });
  };
});

function cmStatus(msg, ok) {
  var el = document.getElementById('cm-status');
  if (!el) return;
  el.textContent = msg || '';
  el.style.color = ok === false ? '#f87171' : '#22c55e';
}
