/* Module: library — the Library section (fleet standard 2026-12-15).
   Multi-Directory's Library is LEGAL ONLY (no Playbooks/Templates — its "templates" are site
   themes, and the blog/newsletter is a generator, not a library). This Legal tab wires to the
   EXISTING per-account store (migration 224: legal_documents keyed by account_id = directory);
   no second legal store. The backend runs ONE resolver (item override → directory default →
   brand default → empty), so a surface stores a reference, never its own copy. */
MDAdmin.inject("library", `<div class="feature-card" id="legal-library-section">
  <h3>⚖️ Legal
    <a class="pk-guide" style="float:right;font-size:.78rem" href="/guides/legal-library-admin-guide.html" target="_blank" rel="noopener">📘 guide →</a>
  </h3>
  <p class="feature-subtitle">Each directory stores its <b>privacy policy</b>, <b>terms of service</b> and <b>listing rules</b> once here. A listing or deal inherits the directory default — editing the default updates every item still pointing at it, with no redeploy. A blank body means "inherit the network default".</p>
  <div class="pk-controls" style="margin-bottom:12px">
    <label style="font-size:.75rem;display:flex;flex-direction:column;gap:3px">Directory
      <select id="ll-dir" class="pk-input" onchange="llLoad()" style="min-width:260px"></select>
    </label>
    <button class="btn btn-ghost btn-sm" type="button" onclick="llLoad()">↻ Reload</button>
  </div>
  <div id="ll-list"></div>
  <div id="ll-editor" style="display:none;margin-top:14px;border-top:1px dashed var(--border,#1e3a5f);padding-top:12px"></div>
  <div class="feature-status" id="ll-status"></div>
</div>`, 'main');

var LL_LABELS = {
  privacy_policy: 'Privacy Policy',
  terms_of_service: 'Terms of Service',
  listing_rules: 'Listing Rules'
};

var llDocs = [];

function llEsc(s) {
  return String(s == null ? '' : s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

function llStatus(msg, ok) {
  var el = document.getElementById('ll-status');
  if (!el) return;
  el.textContent = msg || '';
  el.style.color = ok ? '#22c55e' : '#f87171';
  if (msg) el.classList.add('show');
}

var llFillTries = 0;
function llFillDirs() {
  var sel = document.getElementById('ll-dir');
  if (!sel) return;
  var dirs = (typeof directories !== 'undefined' && directories.length) ? directories
    : ((window.MDContextBar && window.MDContextBar.state && window.MDContextBar.state.dirs) ? window.MDContextBar.state.dirs : []);
  if (!dirs.length && llFillTries < 8) { llFillTries++; setTimeout(llFillDirs, 300); return; }
  var scoped = '';
  try {
    if (window.MDContextBar && typeof window.MDContextBar.scope === 'function') {
      var s = window.MDContextBar.scope();
      if (s && s.indexOf('dir:') === 0) scoped = s.slice(4);
    }
  } catch (e) {}
  var keep = sel.value || scoped;
  sel.innerHTML = (dirs || []).map(function (d) {
    return '<option value="' + llEsc(d.id) + '">' + llEsc(d.name || d.slug || d.id) + '</option>';
  }).join('');
  if (keep && (dirs || []).some(function (d) { return d.id === keep; })) sel.value = keep;
  llLoad();
}

function llDirId() {
  var sel = document.getElementById('ll-dir');
  return sel && sel.value ? sel.value : '';
}

function llLoad() {
  var id = llDirId();
  var list = document.getElementById('ll-list');
  if (!list) return;
  if (!id) { list.innerHTML = '<div class="empty-state"><p>No directories yet — create one first.</p></div>'; return; }
  list.innerHTML = '<div style="padding:12px;color:var(--text-secondary)">Loading…</div>';
  apiGet('/zaarhub/admin/legal-library?directory_id=' + encodeURIComponent(id))
    .then(function (r) {
      llDocs = (r && r.documents) || [];
      if (!llDocs.length) { list.innerHTML = '<div class="empty-state"><p>No documents returned.</p></div>'; return; }
      list.innerHTML = '<div>' + llDocs.map(function (d) {
        var inherit = (!d.body && !d.ack_line)
          ? ' <span class="badge" title="A blank body falls back to the network default">inherits network</span>' : '';
        return '<div style="display:flex;flex-wrap:wrap;gap:8px;align-items:center;padding:10px 12px;border:1px solid var(--border,#1e3a5f);border-radius:10px;margin-bottom:8px;background:rgba(255,255,255,.02)">' +
          '<div style="flex:1;min-width:200px">' +
            '<div style="font-weight:600;font-size:.92rem">' + llEsc(LL_LABELS[d.doc_key] || d.doc_key) + ' <span class="badge">' + llEsc(d.slug) + '</span></div>' +
            '<div style="font-size:.8rem;color:var(--text-secondary)">' + (d.ack_line ? ('Ack: ' + llEsc(d.ack_line)) : '<span style="opacity:.6">no acknowledgement line</span>') + '</div>' +
            '<div style="font-size:.72rem;color:var(--text-tertiary)">v' + d.version + inherit + '</div>' +
          '</div>' +
          '<button class="btn btn-ghost btn-sm" type="button" onclick="llEdit(\'' + llEsc(d.doc_key) + '\')">✏️ Edit</button>' +
        '</div>';
      }).join('') + '</div>';
      llStatus('', true);
    })
    .catch(function (err) {
      llDocs = [];
      list.innerHTML = '<div class="empty-state"><p>Failed to load the legal library.</p></div>';
      llStatus(err.message || 'Failed to load', false);
    });
}

function llEdit(docKey) {
  var d = null;
  (llDocs || []).forEach(function (x) { if (x.doc_key === docKey) d = x; });
  if (!d) { llStatus('Document not found', false); return; }
  var editor = document.getElementById('ll-editor');
  if (!editor) return;
  editor.style.display = 'block';
  editor.innerHTML =
    '<h4 style="margin:0 0 10px;font-size:.95rem">Edit ' + llEsc(LL_LABELS[docKey] || docKey) + '</h4>' +
    '<div class="em-grid">' +
      '<div class="em-field"><label>Title</label><input id="ll-f-title" value="' + llEsc(d.title || '') + '"></div>' +
      '<div class="em-field"><label>Acknowledgement line (shown beside the agree checkbox)</label><input id="ll-f-ack" value="' + llEsc(d.ack_line || '') + '"></div>' +
    '</div>' +
    '<div class="em-field" style="margin-top:10px"><label>Body</label><textarea id="ll-f-body" rows="10" style="width:100%;padding:8px 10px;border-radius:8px;border:1px solid var(--border,#1e3a5f);background:rgba(0,0,0,.25);color:inherit;font-family:inherit;font-size:.85rem">' + llEsc(d.body || '') + '</textarea></div>' +
    '<div class="pk-controls" style="margin-top:10px">' +
      '<button class="btn btn-accent btn-sm" type="button" onclick="llSave(\'' + llEsc(docKey) + '\')">Save</button>' +
      '<button class="btn btn-ghost btn-sm" type="button" onclick="llCancel()">Cancel</button>' +
      '<span class="feature-status" id="ll-ed-status"></span>' +
    '</div>';
  editor.scrollIntoView({ behavior: 'smooth', block: 'start' });
}

function llCancel() {
  var editor = document.getElementById('ll-editor');
  if (editor) { editor.style.display = 'none'; editor.innerHTML = ''; }
}

function llSave(docKey) {
  var id = llDirId();
  var edStatus = document.getElementById('ll-ed-status');
  var body = {
    title: document.getElementById('ll-f-title').value,
    body: document.getElementById('ll-f-body').value,
    ack_line: document.getElementById('ll-f-ack').value
  };
  if (edStatus) { edStatus.textContent = 'Saving…'; edStatus.style.color = 'var(--text-secondary)'; edStatus.classList.add('show'); }
  apiPut('/zaarhub/admin/legal-library/' + encodeURIComponent(docKey) + '?directory_id=' + encodeURIComponent(id), body)
    .then(function () {
      llStatus('Legal document saved', true);
      llCancel();
      llLoad();
    })
    .catch(function (err) {
      if (edStatus) { edStatus.textContent = err.message || 'Failed to save'; edStatus.style.color = '#f87171'; }
      llStatus(err.message || 'Failed to save', false);
    });
}

MDAdmin.queue(function () { llFillDirs(); });
