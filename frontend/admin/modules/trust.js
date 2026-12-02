/* Module: trust — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("trust", "      <!-- Trust & Guarantee (card B90) -->\n      <div class=\"feature-card\" id=\"guarantee-section\">\n        <h3>\ud83d\udee1\ufe0f Hiring / Quality Guarantee</h3>\n        <p class=\"feature-subtitle\">An Angie's-List-style trust statement shown to visitors on this directory's city page. Turn it on and write the promise in plain words; it appears as a \ud83d\udee1\ufe0f banner above the listings.</p>\n        <div class=\"feature-grid\">\n          <div class=\"feature-item\">\n            <div class=\"feature-label\">\n              Show the guarantee\n              <small>Renders the banner on the city page</small>\n            </div>\n            <label class=\"toggle-switch\">\n              <input type=\"checkbox\" id=\"guarantee-enabled\">\n              <span class=\"toggle-slider\"></span>\n            </label>\n          </div>\n        </div>\n        <div style=\"margin-top:14px\">\n          <label class=\"feature-label\" style=\"display:block;margin-bottom:6px\">Headline\n            <small>e.g. Our Hiring Guarantee</small>\n          </label>\n          <input type=\"text\" id=\"guarantee-title\" maxlength=\"80\" placeholder=\"Our Guarantee\"\n                 style=\"width:100%;box-sizing:border-box;padding:10px 12px;border:1px solid var(--border,#1e3a5f);border-radius:8px;background:rgba(255,255,255,.03);color:var(--text,#e8eef5);font-size:.9rem\">\n          <label class=\"feature-label\" style=\"display:block;margin:12px 0 6px\">The promise\n            <small>What you guarantee to people who hire through this directory</small>\n          </label>\n          <textarea id=\"guarantee-text\" rows=\"3\" maxlength=\"600\" placeholder=\"Every pro listed here is verified licensed &amp; insured. If a job goes wrong, we'll help make it right.\"\n                    style=\"width:100%;box-sizing:border-box;padding:10px 12px;border:1px solid var(--border,#1e3a5f);border-radius:8px;background:rgba(255,255,255,.03);color:var(--text,#e8eef5);font-size:.9rem;resize:vertical\"></textarea>\n        </div>\n        <div class=\"feature-save-row\">\n          <button class=\"btn btn-accent btn-save\" id=\"save-guarantee\">\n            <span id=\"save-guarantee-text\">Save Guarantee</span>\n          </button>\n          <span class=\"feature-status\" id=\"guarantee-save-status\">\u2713 Saved</span>\n        </div>\n      </div>\n\n      <!-- Cost Guides (card B90) -->\n      <div class=\"feature-card\" id=\"cost-guides-section\">\n        <h3>\ud83d\udcb0 Typical Local Costs (cost guides)</h3>\n        <p class=\"feature-subtitle\">Angie's-List-style price ranges. Each row is one service with a typical low/high shown to visitors on this city's page, and merged across the network on the homepage. A blank row is ignored; clear every row and Save to remove the section.</p>\n        <div class=\"feature-grid\">\n          <div class=\"feature-item\">\n            <div class=\"feature-label\">City / directory\n              <small>The cost guide belongs to this city</small>\n            </div>\n            <select id=\"cg-directory\" style=\"width:100%;padding:8px 12px;border:1px solid var(--border,#1e3a5f);border-radius:8px;background:rgba(255,255,255,.03);color:var(--text,#e8eef5);font-size:.85rem\"></select>\n          </div>\n        </div>\n        <div id=\"cg-rows\" style=\"margin-top:14px\"></div>\n        <div style=\"display:flex;gap:8px;flex-wrap:wrap;margin-top:4px\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" id=\"cg-add\">\uff0b Add a service</button>\n        </div>\n        <div class=\"feature-save-row\">\n          <button class=\"btn btn-accent btn-save\" id=\"save-cost-guides\">\n            <span id=\"save-cost-guides-text\">Save Cost Guides</span>\n          </button>\n          <span class=\"feature-status\" id=\"cost-guides-save-status\">\u2713 Saved</span>\n        </div>\n      </div>\n\n      <!-- Local Notices (card B90) -->\n      <div class=\"feature-card\" id=\"local-notices-section\">\n        <h3>\ud83d\udccc Local Notices</h3>\n        <p class=\"feature-subtitle\">Nextdoor-style short announcements for this city \u2014 road closures, seasonal notices, community updates. Each row is one notice shown to visitors on the city page and merged across the network on the homepage. A blank row is ignored; clear every row and Save to remove the section.</p>\n        <div class=\"feature-grid\">\n          <div class=\"feature-item\">\n            <div class=\"feature-label\">City / directory\n              <small>The notice belongs to this city</small>\n            </div>\n            <select id=\"notice-directory\" style=\"width:100%;padding:8px 12px;border:1px solid var(--border,#1e3a5f);border-radius:8px;background:rgba(255,255,255,.03);color:var(--text,#e8eef5);font-size:.85rem\"></select>\n          </div>\n        </div>\n        <div id=\"notice-rows\" style=\"margin-top:14px\"></div>\n        <div style=\"display:flex;gap:8px;flex-wrap:wrap;margin-top:4px\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" id=\"notice-add\">\uff0b Add a notice</button>\n        </div>\n        <div class=\"feature-save-row\">\n          <button class=\"btn btn-accent btn-save\" id=\"save-notices\">\n            <span id=\"save-notices-text\">Save Notices</span>\n          </button>\n          <span class=\"feature-status\" id=\"notices-save-status\">\u2713 Saved</span>\n        </div>\n      </div>", 'main');

function guaranteeDir() {
      if (Array.isArray(directories)) {
        for (var i = 0; i < directories.length; i++) {
          if (directories[i].is_active !== false) return directories[i];
        }
      }
      return null;
    }

function loadGuarantee() {
      var d = guaranteeDir();
      if (!d || !d.id) return;
      apiGet('/directories/' + d.id + '/features')
        .then(function (data) {
          var g = (data.zaarhub_config && data.zaarhub_config.guarantee) ? data.zaarhub_config.guarantee : {};
          document.getElementById('guarantee-enabled').checked = !!g.enabled;
          document.getElementById('guarantee-title').value = g.title || '';
          document.getElementById('guarantee-text').value = g.text || '';
        })
        .catch(function () {});
    }

MDAdmin.queue(function () {
document.getElementById('save-guarantee').addEventListener('click', function () {
      var d = guaranteeDir();
      var status = document.getElementById('guarantee-save-status');
      if (!d || !d.id) {
        showToast('No active directory found. Create a directory first.', 'error');
        return;
      }
      var btn = document.getElementById('save-guarantee');
      var text = document.getElementById('save-guarantee-text');
      btn.disabled = true;
      text.textContent = 'Saving...';
      if (status) status.classList.remove('show');
      apiFetch('PUT', '/directories/' + d.id + '/features', {
        guarantee_enabled: document.getElementById('guarantee-enabled').checked,
        guarantee_title: document.getElementById('guarantee-title').value,
        guarantee_text: document.getElementById('guarantee-text').value
      })
        .then(function () {
          showToast('Guarantee saved', 'success');
          if (status) { status.classList.add('show'); setTimeout(function () { status.classList.remove('show'); }, 3000); }
        })
        .catch(function (err) { showToast('Failed to save: ' + (err.message || 'Unknown error'), 'error'); })
        .finally(function () { btn.disabled = false; text.textContent = 'Save Guarantee'; });
    });
});

function cgRows() { return document.getElementById('cg-rows'); }

function cgDir() {
      if (Array.isArray(directories)) {
        for (var i = 0; i < directories.length; i++) {
          if (directories[i].is_active !== false) return directories[i];
        }
      }
      return null;
    }

function cgAddRow(cg) {
      cg = cg || {};
      var row = document.createElement('div');
      row.className = 'cg-row';
      row.style.cssText = 'display:grid;grid-template-columns:1.5fr .7fr .7fr 1fr 1.7fr auto;gap:8px;margin-bottom:8px;align-items:center';
      function inp(ph, val, field) {
        var i = document.createElement('input');
        i.className = 'input';
        i.placeholder = ph;
        i.value = (val === null || val === undefined) ? '' : val;
        i.dataset.f = field;
        i.style.cssText = 'width:100%;box-sizing:border-box;padding:8px 10px;border:1px solid var(--border,#1e3a5f);border-radius:8px;background:rgba(255,255,255,.03);color:var(--text,#e8eef5);font-size:.82rem';
        return i;
      }
      row.appendChild(inp('Service (e.g. Plumbing repair)', cg.category, 'category'));
      row.appendChild(inp('Low $', cg.low, 'low'));
      row.appendChild(inp('High $', cg.high, 'high'));
      row.appendChild(inp('Per (e.g. per visit)', cg.unit, 'unit'));
      row.appendChild(inp('Note (optional)', cg.note, 'note'));
      var rm = document.createElement('button');
      rm.type = 'button'; rm.className = 'btn btn-ghost btn-sm'; rm.textContent = '✕'; rm.title = 'Remove this service';
      rm.onclick = function () { row.remove(); };
      row.appendChild(rm);
      cgRows().appendChild(row);
    }

function cgCollect() {
      var out = [];
      var rows = cgRows().querySelectorAll('.cg-row');
      for (var i = 0; i < rows.length; i++) {
        var el = function (f) { var e = rows[i].querySelector('[data-f="' + f + '"]'); return e ? e.value.trim() : ''; };
        var cat = el('category');
        if (!cat) continue;
        var low = el('low'), high = el('high');
        out.push({
          category: cat,
          low: low === '' ? null : Number(low),
          high: high === '' ? null : Number(high),
          unit: el('unit'),
          note: el('note')
        });
      }
      return out;
    }

function cgFillDirs() {
      var sel = document.getElementById('cg-directory');
      if (!sel || !Array.isArray(directories) || !directories.length) return;
      var prev = sel.value;
      sel.innerHTML = '';
      directories.forEach(function (d) {
        var o = document.createElement('option');
        o.value = d.id;
        o.textContent = d.name || d.slug || d.id;
        sel.appendChild(o);
      });
      var target = prev || (cgDir() ? cgDir().id : null);
      if (target) sel.value = target;
      if (!sel.value && directories.length) sel.value = directories[0].id;
    }

function loadCostGuides() {
      var sel = document.getElementById('cg-directory');
      if (!sel || !cgRows()) return;
      cgFillDirs();
      var id = sel.value;
      if (!id) return;
      apiGet('/directories/' + id + '/features')
        .then(function (data) {
          var arr = (data.zaarhub_config && Array.isArray(data.zaarhub_config.cost_guides)) ? data.zaarhub_config.cost_guides : [];
          cgRows().innerHTML = '';
          if (!arr.length) { cgAddRow(); } else { arr.forEach(function (cg) { cgAddRow(cg); }); }
        })
        .catch(function () { cgRows().innerHTML = ''; cgAddRow(); });
    }

MDAdmin.queue(function () {
document.getElementById('cg-add').addEventListener('click', function () { cgAddRow(); });
});

MDAdmin.queue(function () {
document.getElementById('cg-directory').addEventListener('change', loadCostGuides);
});

MDAdmin.queue(function () {
document.getElementById('save-cost-guides').addEventListener('click', function () {
      var sel = document.getElementById('cg-directory');
      var status = document.getElementById('cost-guides-save-status');
      if (!sel || !sel.value) { showToast('No directory found. Create a directory first.', 'error'); return; }
      var btn = document.getElementById('save-cost-guides');
      var text = document.getElementById('save-cost-guides-text');
      btn.disabled = true; text.textContent = 'Saving...';
      if (status) status.classList.remove('show');
      apiFetch('PUT', '/directories/' + sel.value + '/features', { cost_guides: cgCollect() })
        .then(function () {
          showToast('Cost guides saved', 'success');
          if (status) { status.classList.add('show'); setTimeout(function () { status.classList.remove('show'); }, 3000); }
        })
        .catch(function (err) { showToast('Failed to save: ' + (err.message || 'Unknown error'), 'error'); })
        .finally(function () { btn.disabled = false; text.textContent = 'Save Cost Guides'; });
    });
});

function ntRows() { return document.getElementById('notice-rows'); }

function ntDir() {
      if (Array.isArray(directories)) {
        for (var i = 0; i < directories.length; i++) {
          if (directories[i].is_active !== false) return directories[i];
        }
      }
      return null;
    }

function ntAddRow(nt) {
      nt = nt || {};
      var row = document.createElement('div');
      row.className = 'nt-row';
      row.style.cssText = 'display:grid;grid-template-columns:.9fr 1.4fr 2.4fr auto;gap:8px;margin-bottom:8px;align-items:center';
      function inp(ph, val, field) {
        var i = document.createElement('input');
        i.className = 'input';
        i.placeholder = ph;
        i.value = (val === null || val === undefined) ? '' : val;
        i.dataset.f = field;
        i.style.cssText = 'width:100%;box-sizing:border-box;padding:8px 10px;border:1px solid var(--border,#1e3a5f);border-radius:8px;background:rgba(255,255,255,.03);color:var(--text,#e8eef5);font-size:.82rem';
        return i;
      }
      row.appendChild(inp('Date (e.g. Oct 12 or 2026-10-12)', nt.date, 'date'));
      row.appendChild(inp('Title (e.g. Road closure on Main St)', nt.title, 'title'));
      row.appendChild(inp('Details (optional)', nt.body, 'body'));
      var rm = document.createElement('button');
      rm.type = 'button'; rm.className = 'btn btn-ghost btn-sm'; rm.textContent = '✕'; rm.title = 'Remove this notice';
      rm.onclick = function () { row.remove(); };
      row.appendChild(rm);
      ntRows().appendChild(row);
    }

function ntCollect() {
      var out = [];
      var rows = ntRows().querySelectorAll('.nt-row');
      for (var i = 0; i < rows.length; i++) {
        var el = function (f) { var e = rows[i].querySelector('[data-f="' + f + '"]'); return e ? e.value.trim() : ''; };
        var title = el('title');
        if (!title) continue;
        out.push({ date: el('date'), title: title, body: el('body') });
      }
      return out;
    }

function ntFillDirs() {
      var sel = document.getElementById('notice-directory');
      if (!sel || !Array.isArray(directories) || !directories.length) return;
      var prev = sel.value;
      sel.innerHTML = '';
      directories.forEach(function (d) {
        var o = document.createElement('option');
        o.value = d.id;
        o.textContent = d.name || d.slug || d.id;
        sel.appendChild(o);
      });
      var target = prev || (ntDir() ? ntDir().id : null);
      if (target) sel.value = target;
      if (!sel.value && directories.length) sel.value = directories[0].id;
    }

function loadNotices() {
      var sel = document.getElementById('notice-directory');
      if (!sel || !ntRows()) return;
      ntFillDirs();
      var id = sel.value;
      if (!id) return;
      apiGet('/directories/' + id + '/features')
        .then(function (data) {
          var arr = (data.zaarhub_config && Array.isArray(data.zaarhub_config.notices)) ? data.zaarhub_config.notices : [];
          ntRows().innerHTML = '';
          if (!arr.length) { ntAddRow(); } else { arr.forEach(function (nt) { ntAddRow(nt); }); }
        })
        .catch(function () { ntRows().innerHTML = ''; ntAddRow(); });
    }

MDAdmin.queue(function () {
document.getElementById('notice-add').addEventListener('click', function () { ntAddRow(); });
});

MDAdmin.queue(function () {
document.getElementById('notice-directory').addEventListener('change', loadNotices);
});

MDAdmin.queue(function () {
document.getElementById('save-notices').addEventListener('click', function () {
      var sel = document.getElementById('notice-directory');
      var status = document.getElementById('notices-save-status');
      if (!sel || !sel.value) { showToast('No directory found. Create a directory first.', 'error'); return; }
      var btn = document.getElementById('save-notices');
      var text = document.getElementById('save-notices-text');
      btn.disabled = true; text.textContent = 'Saving...';
      if (status) status.classList.remove('show');
      apiFetch('PUT', '/directories/' + sel.value + '/features', { notices: ntCollect() })
        .then(function () {
          showToast('Local notices saved', 'success');
          if (status) { status.classList.add('show'); setTimeout(function () { status.classList.remove('show'); }, 3000); }
        })
        .catch(function (err) { showToast('Failed to save: ' + (err.message || 'Unknown error'), 'error'); })
        .finally(function () { btn.disabled = false; text.textContent = 'Save Notices'; });
    });
});
