/* Best of — the directory side of the CoreSwift dispatch doors (Builds' lane).
 *
 * Three panels, all read-only except the "dispatch a booking" control that creates a
 * job (idempotent per booking id):
 *   1. The 15 Neighbor niches — which categories exist + the "Best of" umbrella badge.
 *   2. The subcontractor list — live GET /api/v1/contractors. Click a name (or the
 *      📜 history button) to open that subcontractor's work history — jobs given /
 *      finished / mean rating (null until rated, never 0 stars) and their jobs,
 *      newest first, from GET /api/v1/contractors/:id and /:id/jobs.
 *   3. The dispatch queue — the directory's LOCAL job ledger (jobs created here +
 *      status events CoreSwift pushed through the job.status_changed webhook).
 *
 * Everything reflects the honest OFF state: no connection -> "not set up yet", a 503 /
 * empty contractor list -> "Dispatch is not switched on for this account yet."
 */
(function () {
  'use strict';
  if (!window.MDAdmin || window.MDAdmin._dispatchBestOfLoaded) return;
  window.MDAdmin._dispatchBestOfLoaded = true;

  function esc(s) {
    return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
      return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
    });
  }

  var html =
    '<div style="max-width:1200px;margin:24px auto;padding:0 24px">' +
    '  <div class="section-label" id="best-of-section">⭐ Best of — Neighbor Dispatch</div>' +
    '  <p style="font-size:.85rem;color:var(--text-secondary);margin:4px 0 16px">' +
    '    The directory side of CoreSwift&rsquo;s dispatch doors. Subcontractors and the queue reflect' +
    '    CoreSwift&rsquo;s live state &mdash; while dispatch is switched off for the account, they say so.' +
    '  </p>' +
    '  <div class="feature-card" style="margin-bottom:14px">' +
    '    <h3>🏷️ Directory scope</h3>' +
    '    <p class="feature-subtitle">Which directory&rsquo;s dispatch you&rsquo;re reading. Defaults to the console&rsquo;s current scope.</p>' +
    '    <select id="bo-dir" style="min-width:320px"></select>' +
    '  </div>' +
    '  <div class="feature-card" style="margin-bottom:14px">' +
    '    <h3>🧭 The 15 Neighbor niches</h3>' +
    '    <p class="feature-subtitle">The five with a ⭐ Best-of umbrella brand are the launched Neighbor services; &ldquo;category created&rdquo; means the directory category already exists (migration 263).</p>' +
    '    <div id="bo-niches" style="display:grid;grid-template-columns:repeat(auto-fill,minmax(220px,1fr));gap:8px"></div>' +
    '  </div>' +
    '  <div class="feature-card" style="margin-bottom:14px">' +
    '    <h3>👷 Subcontractors</h3>' +
    '    <p class="feature-subtitle">Live from CoreSwift <code>GET /api/v1/contractors</code>.</p>' +
    '    <div id="bo-contractors"></div>' +
    '    <div id="bo-contractor-detail" style="display:none"></div>' +
    '  </div>' +
    '  <div class="feature-card">' +
    '    <h3>📋 Dispatch queue</h3>' +
    '    <p class="feature-subtitle">Jobs this directory has dispatched (or learned about via the <code>job.status_changed</code> webhook). Status refreshes from CoreSwift live.</p>' +
    '    <div id="bo-jobs"></div>' +
    '  </div>' +
    '</div>';

  window.MDAdmin.inject('best-of', html);

  window.MDAdmin.guides = window.MDAdmin.guides || {};
  window.MDAdmin.guides['best-of'] = {
    about: 'CoreSwift owns the dispatch jobs; Multi-Directory is a spoke that creates a job from a booking and watches it move through the status machine. The 15 niches are the data; the five launched Best-of umbrella brands already have directory categories.',
    steps: [
      'Pick a directory (defaults to the console scope).',
      'Read the niches, the live subcontractor list, and the dispatch queue.',
      'Dispatch a booking to create a job — the same booking id twice returns the same job (idempotent).',
      'If it says "not switched on", CoreSwift\'s dispatch doors are OFF for that account.'
    ]
  };

  function allDirs() {
    var d = (window.MDContextBar && window.MDContextBar.state && window.MDContextBar.state.dirs) || [];
    if (!d.length && typeof directories !== 'undefined' && Array.isArray(directories)) d = directories;
    return d;
  }

  function scopeDirId() {
    var s = (window.MDContextBar && window.MDContextBar.scope()) || 'all:';
    var dirs = allDirs();
    if (s.indexOf('dir:') === 0) return s.slice(4);
    if (s.indexOf('net:') === 0) {
      var nid = s.slice(4);
      var d = dirs.filter(function (x) { return x.network_id === nid; })[0];
      if (d) return d.id;
    }
    return dirs.length ? dirs[0].id : null;
  }

  function selectedDirId() {
    var sel = document.getElementById('bo-dir');
    if (sel && sel.value) return sel.value;
    return scopeDirId();
  }

  function populateDirs() {
    var sel = document.getElementById('bo-dir');
    if (!sel) return;
    var dirs = allDirs();
    var opts = '';
    dirs.forEach(function (d) {
      opts += '<option value="' + esc(d.id) + '">' + esc(d.name || d.slug || d.id) + '</option>';
    });
    sel.innerHTML = opts || '<option value="">— no directories —</option>';
    var want = scopeDirId();
    if (want && dirs.some(function (d) { return d.id === want; })) sel.value = want;
  }

  function stateBanner(r) {
    if (!r) return '';
    if (r.state === 'off') return '<p style="color:#f59e0b;margin:8px 0">🟡 ' + esc(r.message || 'Dispatch is not switched on for this account yet.') + '</p>';
    if (r.state === 'not_connected') return '<p style="color:#f59e0b;margin:8px 0">🔌 ' + esc(r.message || 'No CoreSwift connection for this directory.') + '</p>';
    if (r.state === 'not_found') return '<p style="color:#ef4444;margin:8px 0">❓ ' + esc(r.message || 'Not found on CoreSwift.') + '</p>';
    if (r.state === 'error') return '<p style="color:#ef4444;margin:8px 0">🔴 ' + esc(r.message || 'CoreSwift dispatch call failed.') + '</p>';
    return '';
  }

  function loadNiches() {
    var el = document.getElementById('bo-niches');
    if (!el) return;
    el.innerHTML = '<p style="color:var(--text-secondary)">Loading niches…</p>';
    apiGet('/integrations/coreswift/dispatch/niches').then(function (r) {
      if (!r || !Array.isArray(r.niches)) throw new Error('bad niches reply');
      el.innerHTML = r.niches.map(function (n) {
        var badge = n.best_of
          ? '<span style="background:#f59e0b;color:#111;font-size:.68rem;font-weight:700;padding:2px 7px;border-radius:9px">⭐ Best of</span>'
          : '';
        var created = n.category_created
          ? '<span style="color:#16a34a;font-size:.72rem">✓ category created</span>'
          : '<span style="color:var(--text-tertiary);font-size:.72rem">category not created yet</span>';
        var brand = n.umbrella_brand ? '<div style="font-size:.72rem;color:var(--text-secondary)">' + esc(n.umbrella_brand) + '</div>' : '';
        return '<div style="border:1px solid var(--border);border-radius:9px;padding:10px">' +
          '<div style="font-size:1.4rem">' + esc(n.icon || '') + '</div>' +
          '<div style="font-weight:600;font-size:.85rem;margin:2px 0">' + esc(n.name) + '</div>' +
          brand + badge + '<div style="margin-top:4px">' + created + '</div>' +
          '<div style="font-size:.68rem;color:var(--text-tertiary)">' + esc(n.slug) + '</div>' +
          '</div>';
      }).join('');
    }).catch(function (e) {
      el.innerHTML = '<p style="color:#ef4444">Failed to load niches: ' + esc(e.message) + '</p>';
    });
  }

  function loadContractors() {
    var el = document.getElementById('bo-contractors');
    if (!el) return;
    el.innerHTML = '<p style="color:var(--text-secondary)">Loading subcontractors…</p>';
    apiGet('/integrations/coreswift/dispatch/contractors?directory_id=' + encodeURIComponent(selectedDirId()))
      .then(function (r) {
        var banner = stateBanner(r);
        var rows = (r && Array.isArray(r.contractors)) ? r.contractors : [];
        if (!rows.length) {
          el.innerHTML = banner + '<p style="color:var(--text-secondary)">No subcontractors.</p>';
          return;
        }
        var head = Object.keys(rows[0]);
        el.innerHTML = banner +
          '<table class="md-table" style="width:100%;font-size:.82rem"><thead><tr>' +
          head.map(function (h) { return '<th style="text-align:left;padding:6px 8px">' + esc(h) + '</th>'; }).join('') +
          '<th style="text-align:left;padding:6px 8px"></th>' +
          '</tr></thead><tbody>' +
          rows.map(function (c) {
            return '<tr>' + head.map(function (h) {
              var v = c[h];
              if (h === 'name') {
                return '<td style="padding:6px 8px;border-top:1px solid var(--border)">' +
                  '<button type="button" data-bo-contractor="' + esc(c.id) + '" data-bo-name="' + esc(c.name || '') + '" style="background:none;border:none;padding:0;color:var(--link,#2563eb);font-weight:600;cursor:pointer;font-size:inherit">' + esc(v == null ? '' : v) + '</button></td>';
              }
              var s = (v == null) ? '' : (typeof v === 'object' ? JSON.stringify(v) : String(v));
              return '<td style="padding:6px 8px;border-top:1px solid var(--border)">' + esc(s) + '</td>';
            }).join('') +
              '<td style="padding:6px 8px;border-top:1px solid var(--border)"><button type="button" class="md-btn" data-bo-contractor="' + esc(c.id) + '" data-bo-name="' + esc(c.name || '') + '">📜 history</button></td>' +
              '</tr>';
          }).join('') +
          '</tbody></table>';
        bindContractorClicks();
      }).catch(function (e) {
        el.innerHTML = '<p style="color:#ef4444">Failed to load subcontractors: ' + esc(e.message) + '</p>';
      });
  }

  function jobCell(j, key) {
    var v = j[key];
    if (v == null) return '';
    if (key === 'status') {
      var colour = { 'booked': '#94a3b8', 'assigned': '#38bdf8', 'accepted': '#a78bfa', 'en_route': '#fbbf24', 'in_progress': '#f59e0b', 'done': '#16a34a', 'paid': '#0ea5e9' }[String(v)] || '#94a3b8';
      return '<span style="color:' + colour + ';font-weight:600">' + esc(String(v)) + '</span>';
    }
    var s = typeof v === 'object' ? JSON.stringify(v) : String(v);
    return esc(s);
  }

  function loadJobs() {
    var el = document.getElementById('bo-jobs');
    if (!el) return;
    var createForm =
      '<div style="border:1px dashed var(--border);border-radius:9px;padding:10px;margin-bottom:12px">' +
      '  <div style="font-weight:600;font-size:.85rem;margin-bottom:6px">Dispatch a booking → job</div>' +
      '  <div style="display:flex;flex-wrap:wrap;gap:6px">' +
      '    <select id="bo-niche" style="min-width:180px"></select>' +
      '    <input id="bo-cust-name" placeholder="Customer name" style="min-width:150px">' +
      '    <input id="bo-cust-phone" placeholder="Phone" style="min-width:120px">' +
      '    <input id="bo-cust-addr" placeholder="Address" style="min-width:180px">' +
      '    <input id="bo-when" type="datetime-local">' +
      '    <button type="button" id="bo-dispatch" class="md-btn md-btn-primary">🚚 Dispatch</button>' +
      '  </div>' +
      '  <div style="font-size:.72rem;color:var(--text-tertiary);margin-top:6px">Booking id (idempotency key) is generated per booking; the same one twice returns the same job.</div>' +
      '</div>';
    el.innerHTML = createForm + '<div id="bo-jobs-table"><p style="color:var(--text-secondary)">Loading queue…</p></div>';
    bindCreateForm();

    apiGet('/integrations/coreswift/dispatch/jobs?directory_id=' + encodeURIComponent(selectedDirId()))
      .then(function (r) {
        var jobs = (r && Array.isArray(r.jobs)) ? r.jobs : [];
        var t = document.getElementById('bo-jobs-table');
        if (!t) return;
        if (!jobs.length) {
          t.innerHTML = '<p style="color:var(--text-secondary)">No dispatched jobs yet.</p>';
          return;
        }
        t.innerHTML = '<table style="width:100%;font-size:.82rem"><thead><tr>' +
          '<th style="text-align:left;padding:6px 8px">Niche</th>' +
          '<th style="text-align:left;padding:6px 8px">Status</th>' +
          '<th style="text-align:left;padding:6px 8px">Scheduled</th>' +
          '<th style="text-align:left;padding:6px 8px">Customer</th>' +
          '<th style="text-align:left;padding:6px 8px">Job id</th>' +
          '<th style="text-align:left;padding:6px 8px"></th>' +
          '</tr></thead><tbody>' +
          jobs.map(function (j) {
            var cust = (j.customer && typeof j.customer === 'object') ? (j.customer.name || j.customer.email || '') : String(j.customer || '');
            var when = j.scheduled_at ? String(j.scheduled_at).replace('T', ' ').slice(0, 16) : '—';
            var jobId = j.coreswift_job_id || j.id || '';
            return '<tr data-job="' + esc(jobId) + '">' +
              '<td style="padding:6px 8px;border-top:1px solid var(--border)">' + jobCell(j, 'niche') + '</td>' +
              '<td style="padding:6px 8px;border-top:1px solid var(--border)">' + jobCell(j, 'status') + '</td>' +
              '<td style="padding:6px 8px;border-top:1px solid var(--border)">' + esc(when) + '</td>' +
              '<td style="padding:6px 8px;border-top:1px solid var(--border)">' + esc(cust) + '</td>' +
              '<td style="padding:6px 8px;border-top:1px solid var(--border);font-size:.72rem;color:var(--text-tertiary)">' + esc(jobId) + '</td>' +
              '<td style="padding:6px 8px;border-top:1px solid var(--border)"><button type="button" class="md-btn" data-refresh="' + esc(jobId) + '">↻ status</button></td>' +
              '</tr>';
          }).join('') +
          '</tbody></table>';
        bindRefresh();
      }).catch(function (e) {
        var t = document.getElementById('bo-jobs-table');
        if (t) t.innerHTML = '<p style="color:#ef4444">Failed to load queue: ' + esc(e.message) + '</p>';
      });
  }

  function bindCreateForm() {
    var sel = document.getElementById('bo-niche');
    if (sel && !sel.__boBound) {
      sel.__boBound = true;
      var nicheNames = [
        'Trash Valet', 'Pressure Washing', 'Junk Removal', 'Gutter Cleaning',
        'Furniture Assembly', 'Mobile Car Detailing', 'Lawn Care', 'Handyman',
        'Window Cleaning', 'Residential Maid Service', 'Commercial Janitorial',
        'Apartment Turnkey / Make-Ready Cleaning', 'Porter & Groundskeeping',
        'Bulk Junk / Eviction Cleanouts', 'Dryer Vent & Air Duct Cleaning'
      ];
      sel.innerHTML = nicheNames.map(function (n) { return '<option>' + esc(n) + '</option>'; }).join('');
    }
    var btn = document.getElementById('bo-dispatch');
    if (btn && !btn.__boBound) {
      btn.__boBound = true;
      btn.addEventListener('click', function () {
        var niche = document.getElementById('bo-niche').value;
        var name = document.getElementById('bo-cust-name').value.trim();
        var phone = document.getElementById('bo-cust-phone').value.trim();
        var addr = document.getElementById('bo-cust-addr').value.trim();
        var when = document.getElementById('bo-when').value;
        if (!niche) { showToast('Pick a niche first', 'error'); return; }
        var bookingId = 'bk-' + Date.now().toString(36) + '-' + Math.random().toString(36).slice(2, 8);
        var customer = { name: name || 'Unnamed', phone: phone || null, address: addr || null };
        var body = {
          directory_id: selectedDirId(),
          booking_id: bookingId,
          niche: niche,
          customer: customer,
          location: { address: addr || null }
        };
        if (when) body.scheduled_at = new Date(when).toISOString();
        btn.disabled = true;
        apiPost('/integrations/coreswift/dispatch/jobs', body)
          .then(function (r) {
            showToast(r && r.switched_on === false
              ? ((r.message || 'Dispatch is not switched on for this account yet.'))
              : ('Job dispatched — ' + ((r.job && r.job.status) || 'booked')), r && r.switched_on === false ? 'error' : 'success');
            loadJobs();
          }).catch(function (e) {
            showToast('Dispatch failed: ' + e.message, 'error');
          }).finally(function () { btn.disabled = false; });
      });
    }
  }

  function bindRefresh() {
    Array.prototype.forEach.call(document.querySelectorAll('#bo-jobs-table [data-refresh]'), function (b) {
      if (b.__boBound) return;
      b.__boBound = true;
      b.addEventListener('click', function () {
        var id = b.getAttribute('data-refresh');
        if (!id) return;
        b.disabled = true;
        apiGet('/integrations/coreswift/dispatch/jobs/' + encodeURIComponent(id) + '?directory_id=' + encodeURIComponent(selectedDirId()))
          .then(function (r) {
            var banner = stateBanner(r);
            var j = r && r.job;
            showToast((j && j.status) ? ('Status: ' + j.status) : (r && r.message) || 'off', 'info');
            loadJobs();
          }).catch(function (e) {
            showToast('Status refresh failed: ' + e.message, 'error');
          }).finally(function () { b.disabled = false; });
      });
    });
  }

  function renderRating(stats) {
    var avg = (stats && stats.average_rating != null) ? Number(stats.average_rating) : null;
    var rated = (stats && stats.ratings_given) || 0;
    // null until somebody rates them — NEVER render a 0-star rating, which would read
    // as "bad" rather than "not rated yet".
    if (avg == null || rated === 0) return '<span style="color:var(--text-tertiary)">No ratings yet</span>';
    return '<span style="color:#f59e0b;font-weight:700">★ ' + avg.toFixed(1) + '</span>' +
      '<span style="color:var(--text-tertiary);font-size:.72rem;margin-left:5px">(' + rated + ' rating' + (rated === 1 ? '' : 's') + ')</span>';
  }

  function openContractor(id, name) {
    var el = document.getElementById('bo-contractor-detail');
    if (!el || !id) return;
    el.style.display = 'block';
    el.innerHTML =
      '<div style="border:1px solid var(--border);border-radius:9px;padding:12px;margin-top:4px">' +
      '  <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px">' +
      '    <div style="font-weight:600;font-size:.9rem">📜 ' + esc(name || id) + ' &mdash; work history</div>' +
      '    <button type="button" id="bo-contractor-close" class="md-btn">✕ close</button>' +
      '  </div>' +
      '  <div id="bo-contractor-stats" style="display:flex;flex-wrap:wrap;gap:18px;margin-bottom:12px"><p style="color:var(--text-secondary)">Loading…</p></div>' +
      '  <div id="bo-contractor-jobs"><p style="color:var(--text-secondary)">Loading jobs…</p></div>' +
      '</div>';
    var close = document.getElementById('bo-contractor-close');
    if (close) close.addEventListener('click', function () { el.style.display = 'none'; });
    loadContractorStats(id);
    loadContractorJobs(id);
  }

  function loadContractorStats(id) {
    var box = document.getElementById('bo-contractor-stats');
    if (!box) return;
    apiGet('/integrations/coreswift/dispatch/contractors/' + encodeURIComponent(id) + '?directory_id=' + encodeURIComponent(selectedDirId()))
      .then(function (r) {
        var banner = stateBanner(r);
        var c = (r && r.contractor) || {};
        var stats = c.stats || {};
        var given = (stats.jobs_total == null) ? '—' : String(stats.jobs_total);
        var finished = (stats.jobs_completed == null) ? '—' : String(stats.jobs_completed);
        var donePct = (stats.job_done_percent == null || stats.jobs_total === 0) ? '' : ' · ' + String(stats.job_done_percent) + '% finished';
        box.innerHTML = banner +
          '<div style="min-width:130px"><div style="font-size:.68rem;color:var(--text-tertiary)">Jobs given</div><div style="font-size:1.35rem;font-weight:700">' + esc(given) + '</div></div>' +
          '<div style="min-width:150px"><div style="font-size:.68rem;color:var(--text-tertiary)">Jobs finished</div><div style="font-size:1.35rem;font-weight:700">' + esc(finished) + '</div><div style="font-size:.72rem;color:var(--text-tertiary)">' + esc(donePct) + '</div></div>' +
          '<div style="min-width:170px"><div style="font-size:.68rem;color:var(--text-tertiary)">Mean rating</div><div style="font-size:1.35rem;font-weight:700">' + renderRating(stats) + '</div></div>';
      }).catch(function (e) {
        box.innerHTML = '<p style="color:#ef4444">Failed to load contractor: ' + esc(e.message) + '</p>';
      });
  }

  function loadContractorJobs(id) {
    var box = document.getElementById('bo-contractor-jobs');
    if (!box) return;
    apiGet('/integrations/coreswift/dispatch/contractors/' + encodeURIComponent(id) + '/jobs?directory_id=' + encodeURIComponent(selectedDirId()) + '&limit=50')
      .then(function (r) {
        var banner = stateBanner(r);
        var jobs = (r && Array.isArray(r.jobs)) ? r.jobs : [];
        if (!jobs.length) {
          box.innerHTML = banner + '<p style="color:var(--text-secondary)">No jobs on file yet.</p>';
          return;
        }
        // CoreSwift already orders these newest-first (scheduled_at/created_at DESC).
        box.innerHTML = banner +
          '<table style="width:100%;font-size:.82rem"><thead><tr>' +
          '<th style="text-align:left;padding:6px 8px">Niche</th>' +
          '<th style="text-align:left;padding:6px 8px">Status</th>' +
          '<th style="text-align:left;padding:6px 8px">Scheduled</th>' +
          '<th style="text-align:left;padding:6px 8px">Customer</th>' +
          '<th style="text-align:left;padding:6px 8px">Rating</th>' +
          '</tr></thead><tbody>' +
          jobs.map(function (j) {
            var cust = (j.customer && typeof j.customer === 'object') ? (j.customer.name || j.customer.email || '') : String(j.customer || '');
            var when = j.scheduled_at ? String(j.scheduled_at).replace('T', ' ').slice(0, 16) : '—';
            var rating = (j.signoff_rating == null) ? '<span style="color:var(--text-tertiary)">—</span>' : '<span style="color:#f59e0b">★ ' + Number(j.signoff_rating).toFixed(1) + '</span>';
            return '<tr>' +
              '<td style="padding:6px 8px;border-top:1px solid var(--border)">' + jobCell(j, 'niche') + '</td>' +
              '<td style="padding:6px 8px;border-top:1px solid var(--border)">' + jobCell(j, 'status') + '</td>' +
              '<td style="padding:6px 8px;border-top:1px solid var(--border)">' + esc(when) + '</td>' +
              '<td style="padding:6px 8px;border-top:1px solid var(--border)">' + esc(cust) + '</td>' +
              '<td style="padding:6px 8px;border-top:1px solid var(--border)">' + rating + '</td>' +
              '</tr>';
          }).join('') +
          '</tbody></table>';
      }).catch(function (e) {
        box.innerHTML = '<p style="color:#ef4444">Failed to load history: ' + esc(e.message) + '</p>';
      });
  }

  function bindContractorClicks() {
    Array.prototype.forEach.call(document.querySelectorAll('#bo-contractors [data-bo-contractor]'), function (b) {
      if (b.__boBound) return;
      b.__boBound = true;
      b.addEventListener('click', function () {
        var id = b.getAttribute('data-bo-contractor');
        var name = b.getAttribute('data-bo-name');
        if (!id) return;
        openContractor(id, name);
      });
    });
  }

  function loadAll() {
    populateDirs();
    loadNiches();
    loadContractors();
    loadJobs();
  }

  window.loadDispatchBestOf = function () {
    var sel = document.getElementById('bo-dir');
    if (sel) {
      sel.addEventListener('change', function () { loadContractors(); loadJobs(); });
    }
    document.addEventListener('md-context-change', function () { loadAll(); });
    loadAll();
  };
})();
