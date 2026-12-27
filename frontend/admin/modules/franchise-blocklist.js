/* Module: franchise-blocklist — editable franchise / big-chain exclusion list (David 2026-12-27).
   Platform-wide: a name added here is excluded from public listings in every city, and it takes
   effect immediately (no rebuild). Single-word names match whole words only, so "mobil" never
   blocks "mobile grooming". */
MDAdmin.inject("franchise-blocklist", `
  <div style="max-width:1200px;margin:24px auto;padding:0 24px">
    <div class="section-label" id="franchise-blocklist-section">🚫 Franchise / Big-Chain Blocklist</div>
    <p class="feature-subtitle">Chain and franchise names excluded from public listings across the whole platform. Add a name and it is blocked immediately — no code release needed. A single word matches a whole word only (so "mobil" will not block "Mobile Grooming"); a phrase like "burger king" matches as a substring.</p>
    <div class="pk-controls" style="flex-wrap:wrap;gap:8px;margin-bottom:12px">
      <input class="pk-input" id="fb-term" placeholder="Chain name, e.g. starbucks" style="max-width:320px" onkeydown="if(event.key==='Enter'){window.__fbAdd()}">
      <button class="btn btn-accent btn-sm" onclick="window.__fbAdd()">＋ Add to blocklist</button>
      <button class="btn btn-ghost btn-sm" onclick="window.__fbLoad()">↻ Reload</button>
    </div>
    <div class="feature-status" id="fb-status"></div>
    <div id="fb-list"></div>
  </div>
`, 'main');

MDAdmin.queue(function () {
  function fbEsc(s) {
    return String(s).replace(/[&<>"']/g, function (c) {
      return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
    });
  }

  function fbStatus(msg, ok) {
    var el = document.getElementById('fb-status');
    if (!el) return;
    el.textContent = msg || '';
    el.style.color = ok === false ? '#f87171' : '#22c55e';
  }

  window.__fbLoad = function () {
    var host = document.getElementById('fb-list');
    if (!host) return;
    host.innerHTML = '<div style="font-size:.82rem;color:var(--text-secondary)">Loading…</div>';
    apiGet('/admin/franchise-blocklist').then(function (d) {
      var terms = d.terms || [];
      fbStatus(terms.length + ' chain name' + (terms.length === 1 ? '' : 's') + ' on the blocklist', true);
      if (!terms.length) {
        host.innerHTML = '<div style="font-size:.82rem;color:var(--text-secondary)">No names yet — add one above.</div>';
        return;
      }
      host.innerHTML = terms.map(function (t) {
        return '<div style="display:flex;align-items:center;justify-content:space-between;gap:10px;padding:8px 0;border-bottom:1px solid var(--border)">' +
          '<span style="font-weight:600">' + fbEsc(t) + '</span>' +
          '<button class="btn btn-ghost btn-sm fb-remove" data-term="' + fbEsc(t) + '">🗑 Remove</button>' +
          '</div>';
      }).join('');
    }).catch(function (e) { fbStatus(e.message, false); });
  };

  window.__fbAdd = function () {
    var input = document.getElementById('fb-term');
    if (!input) return;
    var term = (input.value || '').trim();
    if (!term) return fbStatus('Type a chain name first.', false);
    apiPost('/admin/franchise-blocklist', { term: term }).then(function () {
      input.value = '';
      showToast('Added "' + term + '" to the blocklist');
      window.__fbLoad();
    }).catch(function (e) { fbStatus(e.message, false); });
  };

  window.__fbRemove = function (term) {
    if (!window.confirm('Remove "' + term + '" from the blocklist?')) return;
    apiDelete('/admin/franchise-blocklist?term=' + encodeURIComponent(term)).then(function () {
      showToast('Removed "' + term + '"');
      window.__fbLoad();
    }).catch(function (e) { fbStatus(e.message, false); });
  };

  // Delegated remove click — avoids quoting a term (which may contain quotes/ampersands)
  // inside an inline onclick attribute.
  (document.getElementById('fb-list') || document.body).addEventListener('click', function (ev) {
    var btn = ev.target && ev.target.closest ? ev.target.closest('.fb-remove') : null;
    if (btn && btn.getAttribute('data-term')) window.__fbRemove(btn.getAttribute('data-term'));
  });

  window.__fbLoad();
});
