/* Module: games — per-directory daily-puzzles control (David 2026-12-23).
   Each directory's admin turns daily games on/off. The bonus puzzle is never a toggle:
   it is always offered and unlocks on every 7th day of a streak (server-side). */
MDAdmin.inject("games", `
  <div style="max-width:1200px;margin:24px auto;padding:0 24px">
    <div class="section-label" id="games-section">🎮 Daily Puzzles</div>
    <p class="feature-subtitle">Choose which daily games this directory runs. The Bonus puzzle appears automatically on every 7th day of a streak — it is not a toggle. The list below is what neighbors see in the app.</p>
    <div class="pk-controls" style="flex-wrap:wrap;gap:8px;margin-bottom:10px">
      <label style="font-size:.8rem;display:flex;flex-direction:column;gap:3px">Directory
        <select class="pk-input" id="games-dir" onchange="window.__gamesLoad()"></select></label>
      <button class="btn btn-ghost btn-sm" onclick="window.__gamesLoad()">↻ Reload</button>
    </div>
    <div id="games-toggles"></div>
    <button class="btn btn-accent btn-sm" style="margin-top:12px" onclick="window.__gamesSave()">Save games</button>
    <div class="feature-status" id="games-status"></div>
  </div>
`, 'main');

MDAdmin.queue(function () {
  var GAME_META = { causeway: 'Draw a road through every square', palms: 'Palms & Waves — 3 palms, 3 waves per row/column', blocks: 'City Blocks — 1–6 once per row, column and block' };
  var GAME_LABEL = { causeway: '🧭 Causeway', palms: '🌴 Palms & Waves', blocks: '🏙️ City Blocks' };
  var state = { available: [], enabled: [], slug: null };

  window.__gamesLoad = function () {
    var sel = document.getElementById('games-dir');
    if (!sel) return;
    if (!sel.options.length) {
      (directories || []).forEach(function (d) {
        var o = document.createElement('option');
        o.value = d.slug || d.id;
        o.textContent = d.name || d.slug;
        sel.appendChild(o);
      });
    }
    var slug = sel.value;
    if (!slug) { gamesStatus('Pick a directory.', false); return; }
    state.slug = slug;
    apiGet('/directories/' + encodeURIComponent(slug) + '/games/config').then(function (d) {
      state.available = d.available || ['causeway', 'palms', 'blocks'];
      state.enabled = d.enabled_games || ['causeway'];
      renderToggles();
    }).catch(function (e) { gamesStatus(e.message, false); });
  };

  function renderToggles() {
    var host = document.getElementById('games-toggles');
    if (!host) return;
    var rows = state.available.map(function (g) {
      var on = state.enabled.indexOf(g) >= 0;
      return '<label style="display:flex;align-items:center;gap:10px;padding:10px 0;border-bottom:1px solid var(--border);cursor:pointer">' +
        '<input type="checkbox" data-game="' + g + '" ' + (on ? 'checked' : '') + ' style="width:18px;height:18px">' +
        '<div><div style="font-weight:600">' + (GAME_LABEL[g] || g) + '</div>' +
        '<div style="font-size:.78rem;color:var(--text-secondary)">' + (GAME_META[g] || '') + '</div></div></label>';
    }).join('');
    var bonus = '<div style="display:flex;align-items:center;gap:10px;padding:10px 0;opacity:.7">' +
      '<span style="font-size:18px">🔒</span>' +
      '<div><div style="font-weight:600">🎁 Bonus Causeway</div>' +
      '<div style="font-size:.78rem;color:var(--text-secondary)">Automatic — unlocks every 7th day of a streak (not a toggle)</div></div></div>';
    host.innerHTML = rows + bonus;
  }

  window.__gamesSave = function () {
    if (!state.slug) return gamesStatus('Pick a directory first.', false);
    var checked = Array.prototype.map.call(document.querySelectorAll('#games-toggles input[data-game]:checked'), function (c) { return c.getAttribute('data-game'); });
    if (!checked.length) return gamesStatus('Turn on at least one daily game.', false);
    apiPut('/directories/' + encodeURIComponent(state.slug) + '/games/config', { enabled_games: checked }).then(function (d) {
      state.enabled = d.enabled_games || checked;
      showToast('Games saved');
      gamesStatus('Saved: ' + state.enabled.join(', '), true);
      renderToggles();
    }).catch(function (e) { gamesStatus(e.message, false); });
  };
});

function gamesStatus(msg, ok) {
  var el = document.getElementById('games-status');
  if (!el) return;
  el.textContent = msg || '';
  el.style.color = ok === false ? '#f87171' : '#22c55e';
}
