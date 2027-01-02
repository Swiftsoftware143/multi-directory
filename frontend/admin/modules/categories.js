/* Module: categories — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("categories", "  <!-- \ud83c\udfed Industries \u2014 the `template_categories` taxonomy a directory is built on. Before this card\n       the list was SQL-only: a buyer could not add, rename, reorder or switch off an industry\n       without a psql session (a defect under the sellable standard). Edited here end to end;\n       `is_active` is the publish switch the consumer list reads. -->\n  <div style=\"max-width:1200px;margin:24px auto;padding:0 24px\">\n    <div class=\"section-label\" id=\"industries-section\">\ud83c\udfed Industries</div>\n    <p style=\"font-size:.85rem;color:var(--text-secondary);margin:8px 0 0\">\n      The verticals a directory can be built on \u2014 the list your signup and directory templates pick\n      from. Add, rename, re-icon, reorder or switch one off here; <b>no database work and no code change</b>.\n      Switching an industry <b>off</b> removes it from the published list\n      without deleting anything.\n    </p>\n\n    <div style=\"background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:20px;margin-top:12px\">\n      <div style=\"display:flex;gap:12px;align-items:center;flex-wrap:wrap\">\n        <span id=\"ic-badge\" class=\"badge\">loading\u2026</span>\n        <button class=\"btn btn-accent\" type=\"button\" id=\"ic-new-btn\">\uff0b Add industry</button>\n        <button class=\"btn btn-ghost btn-sm\" type=\"button\" id=\"ic-preview-btn\">\ud83d\udc41 Preview published list</button>\n        <span id=\"ic-status\" style=\"font-size:.8rem;color:var(--text-secondary)\"></span>\n      </div>\n\n      <div id=\"ic-add\" style=\"display:none;margin-top:14px;padding:14px;border:1px dashed var(--border);border-radius:var(--radius)\">\n        <div style=\"display:flex;gap:10px;flex-wrap:wrap;align-items:center\">\n          <input class=\"input\" id=\"ic-add-name\" placeholder=\"Industry name (e.g. HVAC Services)\" style=\"min-width:240px\">\n          <input class=\"input\" id=\"ic-add-icon\" placeholder=\"Icon\" style=\"width:70px\" value=\"\ud83d\udcc1\">\n          <input class=\"input\" id=\"ic-add-desc\" placeholder=\"Short description (optional)\" style=\"min-width:280px\">\n          <button class=\"btn btn-accent\" type=\"button\" id=\"ic-add-save\">Create</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" id=\"ic-add-cancel\">Cancel</button>\n        </div>\n        <p style=\"font-size:.75rem;color:var(--text-tertiary);margin-top:6px\">The web address (slug) is generated from the name \u2014 you never type it.</p>\n      </div>\n\n      <div id=\"ic-published\" style=\"display:none;margin-top:12px;padding:12px;border:1px solid var(--border);border-radius:var(--radius)\"></div>\n      <div id=\"ic-list\" style=\"margin-top:16px\"></div>\n    </div>\n  </div>", 'tail');

var icData = [];

function icEsc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c];
      });
    }

function icStatus(msg) {
      var el = document.getElementById('ic-status');
      if (el) el.textContent = msg || '';
    }

function icRow(r) {
      return '<div style="display:flex;gap:10px;flex-wrap:wrap;align-items:center;border:1px solid var(--border);border-radius:var(--radius);padding:12px;margin-bottom:8px" data-industry="' + icEsc(r.slug) + '">' +
        '<span style="font-size:1.3rem;width:32px;text-align:center" title="Icon">' + icEsc(r.icon || '📁') + '</span>' +
        '<input class="input" style="width:70px" value="' + icEsc(r.icon || '') + '" data-f="icon" aria-label="Icon" title="Icon (emoji)">' +
        '<input class="input" style="min-width:200px" value="' + icEsc(r.name) + '" data-f="name" aria-label="Name" title="Name">' +
        '<input class="input" style="min-width:240px;flex:1" value="' + icEsc(r.description || '') + '" data-f="description" aria-label="Description" title="Description" placeholder="Description">' +
        '<input class="input" type="number" style="width:70px" value="' + Number(r.sort_order || 0) + '" data-f="sort_order" aria-label="Sort order" title="Sort order (lower shows first)">' +
        '<label style="font-size:.8rem;color:var(--text-secondary)"><input type="checkbox" data-f="is_active" ' + (r.is_active ? 'checked' : '') + '> published</label>' +
        '<button class="btn btn-ghost btn-sm" type="button" data-move="-1" title="Move up">↑</button>' +
        '<button class="btn btn-ghost btn-sm" type="button" data-move="1" title="Move down">↓</button>' +
        '<button class="btn btn-accent btn-sm" type="button" data-save="1">Save</button>' +
        '<code style="font-size:.7rem;color:var(--text-tertiary);width:100%">' + icEsc(r.slug) + '</code>' +
      '</div>';
    }

function icLoad() {
      var list = document.getElementById('ic-list');
      var badge = document.getElementById('ic-badge');
      if (!list || !badge) return;
      return apiGet('/industries/catalogue')
        .then(function (rows) {
          icData = (rows || []).slice();
          var pub = icData.filter(function (r) { return r.is_active; }).length;
          badge.textContent = icData.length + ' industr' + (icData.length === 1 ? 'y' : 'ies') + ' · ' + pub + ' published';
          list.innerHTML = icData.length ? icData.map(icRow).join('')
            : '<p style="font-size:.85rem;color:var(--text-secondary)">No industries yet — "Add industry" creates the first one.</p>';
        })
        .catch(function (e) {
          badge.textContent = 'error';
          list.innerHTML = '<p style="font-size:.85rem;color:#f87171">' + icEsc(e.message) + '</p>';
        });
    }

function icSave(slug) {
      var box = document.querySelector('[data-industry="' + slug + '"]');
      if (!box) return;
      var body = {};
      Array.prototype.forEach.call(box.querySelectorAll('[data-f]'), function (el) {
        var f = el.getAttribute('data-f');
        if (el.type === 'checkbox') body[f] = el.checked;
        else if (el.type === 'number') body[f] = parseInt(el.value || '0', 10);
        else body[f] = el.value;
      });
      icStatus('saving…');
      return apiPut('/industries/catalogue/' + encodeURIComponent(slug), body)
        .then(function () { icStatus('saved ✓'); icLoad(); })
        .catch(function (e) { icStatus('save failed'); alert(e.message); });
    }

function icMove(slug, dir) {
      var rows = icData.slice();
      var i = -1;
      for (var k = 0; k < rows.length; k++) { if (rows[k].slug === slug) { i = k; break; } }
      var j = i + dir;
      if (i < 0 || j < 0 || j >= rows.length) return;
      var tmp = rows[i]; rows[i] = rows[j]; rows[j] = tmp;
      // Re-number every row to its display index so the order is unambiguous, then PUT only the
      // rows that actually changed. Canonicalising 0..n-1 also repairs any duplicate sort_order.
      var reqs = [];
      rows.forEach(function (r, idx) {
        if (Number(r.sort_order) !== idx) {
          reqs.push(apiPut('/industries/catalogue/' + encodeURIComponent(r.slug), { sort_order: idx }));
        }
      });
      if (!reqs.length) return;
      icStatus('saving…');
      Promise.all(reqs)
        .then(function () { icStatus('saved ✓'); icLoad(); })
        .catch(function (e) { icStatus('save failed'); alert(e.message); });
    }

function icAdd() {
      var name = document.getElementById('ic-add-name');
      var icon = document.getElementById('ic-add-icon');
      var desc = document.getElementById('ic-add-desc');
      if (!name || !name.value.trim()) { alert('Give the industry a name.'); return; }
      icStatus('creating…');
      return apiPost('/industries/catalogue', {
        name: name.value.trim(),
        icon: icon ? icon.value.trim() : '',
        description: desc ? desc.value.trim() : ''
      }).then(function () {
        name.value = '';
        if (desc) desc.value = '';
        icStatus('created ✓');
        document.getElementById('ic-add').style.display = 'none';
        icLoad();
      }).catch(function (e) { icStatus('create failed'); alert(e.message); });
    }

function icPreview() {
      var box = document.getElementById('ic-published');
      if (!box) return;
      box.style.display = 'block';
      box.innerHTML = '<span style="font-size:.8rem;color:var(--text-secondary)">Loading published list…</span>';
      return apiGet('/industries/available')
        .then(function (rows) {
          rows = rows || [];
          box.innerHTML = '<div style="font-size:.8rem;color:var(--text-secondary);margin-bottom:8px">' +
            'Published list (' + rows.length + '):</div>' +
            (rows.map(function (r) {
              return '<span class="badge" style="margin:2px">' + icEsc(r.icon || '📁') + ' ' + icEsc(r.name) + '</span>';
            }).join('') || '<span style="font-size:.8rem;color:var(--text-tertiary)">(empty)</span>');
        })
        .catch(function (e) { box.innerHTML = '<span style="font-size:.8rem;color:#f87171">' + icEsc(e.message) + '</span>'; });
    }

MDAdmin.queue(function () {
(function wireIndustriesCard() {
      var list = document.getElementById('ic-list');
      if (list) {
        list.addEventListener('click', function (e) {
          var t = e.target.closest ? e.target.closest('[data-save],[data-move]') : null;
          if (!t) return;
          var box = t.closest('[data-industry]');
          if (!box) return;
          var slug = box.getAttribute('data-industry');
          if (t.hasAttribute('data-save')) icSave(slug);
          else icMove(slug, parseInt(t.getAttribute('data-move'), 10));
        });
      }
      var addBtn = document.getElementById('ic-new-btn');
      if (addBtn) addBtn.addEventListener('click', function () {
        var a = document.getElementById('ic-add');
        if (a) a.style.display = (a.style.display === 'none' ? 'block' : 'none');
      });
      var addSave = document.getElementById('ic-add-save');
      if (addSave) addSave.addEventListener('click', icAdd);
      var addCancel = document.getElementById('ic-add-cancel');
      if (addCancel) addCancel.addEventListener('click', function () {
        var a = document.getElementById('ic-add'); if (a) a.style.display = 'none';
      });
      var pv = document.getElementById('ic-preview-btn');
      if (pv) pv.addEventListener('click', icPreview);
    })();
});

function chSlug() {
      var sel = document.getElementById('ch-directory');
      return sel ? sel.value : '';
    }

function chFillDirectories() {
      var sel = document.getElementById('ch-directory');
      if (!sel) return;
      var current = sel.value;
      sel.innerHTML = '';
      (directories || []).forEach(function (d) {
        // B97 follow-up: settlement/clearinghouse is a NETWORK feature. A standalone directory has
        // no network, so it has no settlement settings; offering it here called
        // /networks/<slug>/settlement/settings with a non-network identifier and logged a 400.
        // Only directories that belong to a network are offered.
        if (!d.network_id) return;
        var o = document.createElement('option');
        o.value = d.slug;
        o.textContent = (d.name || 'Directory') + ' (' + (d.slug || '') + ')';
        sel.appendChild(o);
      });
      if (!sel.options.length) {
        var none = document.createElement('option');
        none.value = '';
        none.textContent = 'No network directory available';
        sel.appendChild(none);
      }
      if (current) sel.value = current;
    }

function chOrUndef(id) {
      var v = document.getElementById(id);
      return (v && v.value !== '') ? v.value : undefined;
    }

function chPeriodBody() {
      var start = document.getElementById('ch-period-start').value;
      var end = document.getElementById('ch-period-end').value;
      if (start && end) return { period_start: start, period_end: end };
      return {};
    }

function chUsd(v) {
      var n = parseFloat(v);
      if (isNaN(n)) return '—';
      return (n / 100).toLocaleString('en-US', { style: 'currency', currency: 'USD' });
    }

function loadClearinghouse() {
      chFillDirectories();
      chEnsureCapsCard();
      chLoadCaps();
      var slug = chSlug();
      var badge = document.getElementById('ch-badge');
      if (!slug) {
        badge.textContent = 'no network selected';
        return;
      }
      return apiGet('/networks/' + encodeURIComponent(slug) + '/settlement/settings')
        .then(function (res) {
          var s = res.settings || {};
          document.getElementById('ch-issue-rate').value = s.issuance_rate;
          document.getElementById('ch-redeem-rate').value = s.redemption_rate;
          document.getElementById('ch-cycle-day').value = s.cycle_day;
          document.getElementById('ch-currency').value = s.currency;
          document.getElementById('ch-min-payout').value = s.minimum_payout_cents;
          document.getElementById('ch-expiry-days').value = s.default_expiry_days;
          document.getElementById('ch-min-float').value = s.minimum_float;
          document.getElementById('ch-float-coverage').value = s.float_coverage_pct;
          document.getElementById('ch-float-burn').value = s.float_burn_months;
          document.getElementById('ch-overage-rate').value = s.overage_rate_per_point;
          document.getElementById('ch-overage-mode').value = s.overage_mode || 'bill';
          document.getElementById('ch-overage-cap').value = (s.overage_cap_points == null ? '' : s.overage_cap_points);
          // The provider choices come from the API's own authoritative list (`known_providers`:
          // only providers with a real payout adapter), never a hardcoded list in this page.
          var provSel = document.getElementById('ch-provider');
          var known = (res.provider && res.provider.known_providers) || [];
          provSel.innerHTML = '<option value="">Auto (first configured provider)</option>' +
            known.map(function (k) {
              return '<option value="' + pkEsc(k) + '">' + pkEsc(k.charAt(0).toUpperCase() + k.slice(1)) + '</option>';
            }).join('');
          provSel.value = s.payment_provider || '';
          document.getElementById('ch-payout-destination').value = s.payout_destination || '';
          document.getElementById('ch-enabled').value = s.settlement_enabled ? 'true' : 'false';

          var p = res.provider || {};
          var pb = document.getElementById('ch-provider-badge');
          pb.textContent = p.configured
            ? ('provider: ' + p.effective + ' (live)')
            : ('provider: none — runs stay pending_provider until a ' + (known[0] || 'payment') + ' key is saved in Provider Keys');
          pb.className = 'pk-badge ' + (p.configured ? 'pk-ok' : 'pk-missing');

          var rates = res.effective_rates || {};
          badge.textContent = 'spread ' + rates.spread_per_point + ' ' + (s.currency || '') + '/point';
          badge.className = 'pk-badge pk-ok';
          document.getElementById('ch-status').textContent =
            'rates: issue ' + rates.issue_per_point + ' · redeem ' + rates.redeem_per_point +
            ' · cycle day ' + s.cycle_day + ' · min payout ' + s.minimum_payout_cents + 'c' +
            ' · settlement ' + (s.settlement_enabled ? 'enabled' : 'disabled');
          chLoadSchedule();
          chTreasury();
          return chLoadRuns();
        })
        .catch(function (e) {
          badge.textContent = 'error: ' + e.message;
          badge.className = 'pk-badge pk-missing';
        });
    }

function chSaveSettings() {
      var status = document.getElementById('ch-settings-status');
      var slug = chSlug();
      if (!slug) { status.textContent = 'pick a network first'; return; }
      var body = {
        issuance_rate: document.getElementById('ch-issue-rate').value,
        redemption_rate: document.getElementById('ch-redeem-rate').value,
        cycle_day: parseInt(document.getElementById('ch-cycle-day').value, 10) || 1,
        currency: document.getElementById('ch-currency').value,
        minimum_payout_cents: parseInt(document.getElementById('ch-min-payout').value, 10) || 0,
        default_expiry_days: parseInt(document.getElementById('ch-expiry-days').value, 10) || 365,
        overage_rate_per_point: document.getElementById('ch-overage-rate').value,
        overage_mode: document.getElementById('ch-overage-mode').value,
        overage_cap_points: parseInt(document.getElementById('ch-overage-cap').value, 10) || 0,
        // Float rule. A blank field is left out of the body so it keeps its current value — an
        // empty box must never be read as "no floor".
        minimum_float: chOrUndef('ch-min-float'),
        float_coverage_pct: chOrUndef('ch-float-coverage'),
        float_burn_months: chOrUndef('ch-float-burn'),
        payment_provider: document.getElementById('ch-provider').value,
        payout_destination: document.getElementById('ch-payout-destination').value,
        settlement_enabled: document.getElementById('ch-enabled').value === 'true'
      };
      status.textContent = 'saving…';
      return apiFetch('PUT', '/networks/' + encodeURIComponent(slug) + '/settlement/settings', body)
        .then(function () {
          status.textContent = 'saved';
          return loadClearinghouse();
        })
        .catch(function (e) { status.textContent = 'save error: ' + e.message; });
    }

function chPreview() {
      var slug = chSlug();
      var status = document.getElementById('ch-status');
      var host = document.getElementById('ch-preview');
      if (!slug) { status.textContent = 'pick a network first'; return; }
      status.textContent = 'running preview (no writes)…';
      return apiFetch('POST', '/networks/' + encodeURIComponent(slug) + '/settlement/preview', chPeriodBody())
        .then(function (r) {
          var t = r.totals || {};
          var p = r.period || {};
          status.textContent = 'preview ' + p.key + ' (' + p.start + ' → ' + p.end + ') — no writes made';
          var html = '<div style="font-size:.82rem;font-weight:600;margin:10px 0 4px">Preview ' + daEsc(p.key) + ' — ' +
            t.points_issued + ' ZaarCash issued (' + chUsd(t.invoiced_cents) + ' invoiced) · ' +
            t.points_redeemed + ' ZaarCash redeemed (' + chUsd(t.payout_cents) + ' reimbursed) · platform spread ' +
            chUsd(t.platform_spread_cents) + '</div>';
          html += daRollupTable('Invoices (issuing businesses owe)', ['Business', 'ZaarCash issued', 'Amount'],
            r.invoices, function (x) { return [x.business_name, x.points_issued, chUsd(x.amount_cents)]; });
          html += daRollupTable('Payouts (redeeming businesses are reimbursed)', ['Business', 'ZaarCash redeemed', 'Amount', 'Below minimum'],
            r.payouts, function (x) { return [x.business_name, x.points_redeemed, chUsd(x.amount_cents), x.below_minimum ? 'yes' : 'no']; });
          host.innerHTML = html;
        })
        .catch(function (e) { status.textContent = 'preview error: ' + e.message; });
    }

function chRun() {
      var slug = chSlug();
      var status = document.getElementById('ch-status');
      if (!slug) { status.textContent = 'pick a network first'; return; }
      status.textContent = 'running settlement…';
      return apiFetch('POST', '/networks/' + encodeURIComponent(slug) + '/settlement/run', chPeriodBody())
        .then(function (r) {
          if (r.already_existed) {
            status.textContent = 'this period was already settled — existing run returned, nothing was billed twice.';
          } else if (r.status === 'disabled') {
            status.textContent = r.message;
          } else {
            var run = r.run || {};
            status.textContent = 'run ' + (run.period_key || '') + ' status ' + (run.status || '') +
              ' · invoices ' + r.invoices_created + ' · payouts ' + r.payouts_created +
              ' (paid ' + r.payouts_paid + ', failed ' + r.payouts_failed + ')' +
              (r.provider_configured ? '' : ' · no payment provider configured → pending_provider, ledger recorded');
          }
          return chLoadRuns();
        })
        .catch(function (e) { status.textContent = 'run error: ' + e.message; });
    }

function chExpire() {
      var slug = chSlug();
      var status = document.getElementById('ch-status');
      if (!slug) { status.textContent = 'pick a network first'; return; }
      status.textContent = 'expiring ZaarCash per policy…';
      return apiFetch('POST', '/networks/' + encodeURIComponent(slug) + '/clear/expire', {})
        .then(function (r) { status.textContent = 'expiry sweep: ' + JSON.stringify(r).slice(0, 300); })
        .catch(function (e) { status.textContent = 'expiry error: ' + e.message; });
    }

function chTreasury() {
      var slug = chSlug();
      var host = document.getElementById('ch-treasury');
      var status = document.getElementById('ch-treasury-status');
      if (!slug || !host) return Promise.resolve();
      return apiGet('/networks/' + encodeURIComponent(slug) + '/clear/treasury')
        .then(function (t) {
          var cells = [
            ['ZaarCash issued', t.total_points_issued],
            ['ZaarCash redeemed', t.total_points_redeemed],
            ['Revenue collected', t.revenue_collected],
            ['Reimbursements paid', t.reimbursements_paid],
            ['Position (collected − paid)', t.position],
            ['Outstanding liability', t.outstanding_liability],
            ['Float floor (minimum)', t.minimum_float],
            ['Float rule', (t.float ? (t.float.coverage_pct + '% · ' + t.float.burn_months + ' month(s) · $' + t.float.minimum_float) : '—')],
            ['Issue / redeem rate', t.issuance_rate + ' / ' + t.redemption_rate],
            ['Spread per point', t.spread_per_point]
          ];
          host.innerHTML = '<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:6px;font-size:.78rem">' +
            cells.map(function (c) {
              return '<div style="border:1px solid var(--border,#1e2a3a);border-radius:6px;padding:6px 8px">' +
                '<div style="opacity:.65">' + c[0] + '</div><div style="font-weight:600">' + daEsc(String(c[1])) + '</div></div>';
            }).join('') + '</div>';
          // The float verdict is computed by the engine (coverage, burn, floor) and rendered as
          // given: the console must never re-do the arithmetic, or it could claim a behaviour the
          // code does not perform.
          var f = t.float;
          if (!f) {
            status.textContent = 'float rule: no treasury row for this network yet';
            status.style.color = '';
            return;
          }
          var rows = (f.conditions || []).map(function (c) {
            return '<div style="border:1px solid ' + (c.passed ? 'var(--border,#1e2a3a)' : '#e5484d') +
              ';border-radius:6px;padding:6px 8px;margin-top:6px">' +
              '<div style="font-weight:600">' + (c.passed ? '✅ ' : '⛔ ') + daEsc(c.label) + '</div>' +
              '<div style="opacity:.75">' + daEsc(c.sentence) + '</div></div>';
          }).join('');
          status.innerHTML = '<div style="font-weight:600;color:' + (f.safe ? '' : '#e5484d') + '">' +
            daEsc(f.sentence) + '</div>' + rows;
          status.style.color = '';
        })
        .catch(function (e) {
          host.innerHTML = '<div class="feature-status">could not load treasury: ' + daEsc(e.message) + '</div>';
        });
    }

function chLoadRuns() {
      var slug = chSlug();
      var host = document.getElementById('ch-runs');
      if (!slug || !host) return Promise.resolve();
      return apiGet('/networks/' + encodeURIComponent(slug) + '/settlement/runs')
        .then(function (r) {
          var runs = r.runs || [];
          if (!runs.length) {
            host.innerHTML = '<div class="empty-state"><p>No settlement runs yet — use “Preview (dry run)” then “Run settlement”.</p></div>';
            return;
          }
          var html = '<div style="font-size:.82rem;font-weight:600;margin:0 0 4px">Run history</div>' +
            '<table style="width:100%;border-collapse:collapse;font-size:.78rem"><thead><tr>' +
            ['Period', 'Status', 'ZaarCash in', 'ZaarCash out', 'Invoiced', 'Paid out', 'Spread', 'Provider', '']
              .map(function (c) { return '<th style="text-align:left;padding:5px;border-bottom:1px solid var(--border,#1e2a3a)">' + c + '</th>'; }).join('') +
            '</tr></thead><tbody>';
          runs.forEach(function (x) {
            html += '<tr>' +
              '<td style="padding:4px 5px">' + daEsc(x.period_key) + '</td>' +
              '<td style="padding:4px 5px">' + daEsc(x.status) + '</td>' +
              '<td style="padding:4px 5px">' + x.total_points_issued + '</td>' +
              '<td style="padding:4px 5px">' + x.total_points_redeemed + '</td>' +
              '<td style="padding:4px 5px">' + daEsc(chUsd(x.total_invoiced_cents)) + '</td>' +
              '<td style="padding:4px 5px">' + daEsc(chUsd(x.total_payout_cents)) + '</td>' +
              '<td style="padding:4px 5px">' + daEsc(chUsd(x.platform_spread_cents)) + '</td>' +
              '<td style="padding:4px 5px">' + daEsc(x.provider || '—') + '</td>' +
              '<td style="padding:4px 5px">' +
                '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__chStatements(\'' + x.id + '\')">Statements</button> ' +
                '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__chCsv(\'' + x.id + '\')">CSV</button>' +
              '</td>' +
              '</tr>';
          });
          html += '</tbody></table><div id="ch-statements" style="margin-top:10px"></div>';
          host.innerHTML = html;
        })
        .catch(function (e) {
          host.innerHTML = '<div class="feature-status">could not load runs: ' + daEsc(e.message) + '</div>';
        });
    }

function chStatements(runId) {
      var slug = chSlug();
      var host = document.getElementById('ch-statements');
      if (!slug || !host) return;
      host.innerHTML = '<div class="feature-status">loading statements…</div>';
      return apiGet('/networks/' + encodeURIComponent(slug) + '/settlement/runs/' + runId + '/statements')
        .then(function (r) {
          var rows = r.statements || [];
          var html = '<div style="font-size:.82rem;font-weight:600;margin:0 0 4px">Statements — ' +
            daEsc((r.run && r.run.period_key) || '') + '</div>';
          if (!rows.length) {
            host.innerHTML = html + '<div class="empty-state"><p>No statements for this run (no ZaarCash moved in the period).</p></div>';
            return;
          }
          html += daRollupTable('Per-business position', ['Business', 'Issued', 'Invoiced', 'Redeemed', 'Reimbursed', 'Net', 'Invoice', 'Payout'],
            rows, function (x) {
              return [x.business_name, x.points_issued, chUsd(x.invoiced_cents), x.points_redeemed,
                chUsd(x.reimbursed_cents), chUsd(x.net_position_cents), x.invoice_status || '—', x.payout_status || '—'];
            });
          host.innerHTML = html;
        })
        .catch(function (e) { host.innerHTML = '<div class="feature-status">statements error: ' + daEsc(e.message) + '</div>'; });
    }

function chLoadSchedule() {
      var slug = chSlug();
      var host = document.getElementById('ch-schedule');
      if (!slug || !host) return Promise.resolve();
      host.innerHTML = '<div class="feature-status">loading schedule…</div>';
      return apiGet('/networks/' + encodeURIComponent(slug) + '/settlement/schedule')
        .then(function (sc) {
          var lr = sc.last_run;
          var exp = sc.expiry || {};
          var next = sc.next_period || {};
          var last = lr
            ? (daEsc(lr.period_key) + ' · ' + daEsc(lr.status) +
               ' · ' + (lr.triggered_by === 'scheduler' ? 'ran automatically' : 'run manually') +
               ' · ' + daEsc(String(lr.created_at || '').slice(0, 16).replace('T', ' ')) +
               (lr.statements_sent_at
                  ? ' · statements ' + lr.statements_sent + ' sent / ' + lr.statements_skipped + ' skipped'
                  : ' · statements not sent yet'))
            : 'never — no settlement run yet';
          var html = '<div style="border:1px solid var(--border,#1e2a3a);border-radius:8px;padding:10px 12px;font-size:.8rem;line-height:1.6">' +
            '<div style="font-weight:600;margin-bottom:4px">🕒 The money loop runs itself</div>' +
            '<div><b>Scheduler:</b> ' + (sc.enabled ? 'ARMED' : 'OFF — settlement is disabled for this network') +
              ' — wakes ' + daEsc((sc.scheduler || {}).kind || 'hourly') +
              ', settles when today\'s day-of-month equals the cycle day (<b>' + sc.cycle_day + '</b>)</div>' +
            '<div><b>Last run:</b> ' + last + '</div>' +
            '<div><b>Next scheduled run:</b> ' + daEsc(sc.next_run_at) +
              ' — settles period ' + daEsc(next.key || '') + ' (' + daEsc(next.start || '') + ' → ' + daEsc(next.end || '') + ')</div>' +
            '<div><b>Point expiry policy:</b> ' + exp.policy_days + ' days · last sweep ' +
              (exp.last_run_at ? daEsc(String(exp.last_run_at).slice(0, 16).replace('T', ' ')) : 'not yet') + '</div>' +
            (lr && lr.statements_message
              ? '<div style="color:var(--text-muted,#8aa0b8)"><b>Last statement delivery:</b> ' + daEsc(lr.statements_message) + '</div>'
              : '') +
            '</div>';
          host.innerHTML = html;
        })
        .catch(function (e) {
          host.innerHTML = '<div class="feature-status">could not load schedule: ' + daEsc(e.message) + '</div>';
        });
    }

function chEnsureCapsCard() {
      var section = document.getElementById('clearinghouse-section');
      if (!section || document.getElementById('ch-caps-card')) return;
      var card = document.createElement('div');
      card.id = 'ch-caps-card';
      card.innerHTML = '<h3 style="margin:0 0 8px">Category redeem caps</h3>' +
        '<p style="font-size:.8rem;color:var(--text-secondary);margin:0 0 8px">Per-category max redeem percentage for this network.</p>' +
        '<button type="button" onclick="window.__chCaps()">Load caps</button>' +
        '<div id="ch-caps-list" style="margin-top:8px"></div>';
      section.appendChild(card);
    }

function chLoadCaps() {
      var slug = chSlug();
      var host = document.getElementById('ch-caps-list');
      if (!slug) { if (host) host.innerHTML = '<div class="feature-status">pick a network first</div>'; return; }
      if (host) host.innerHTML = '<div class="feature-status">loading caps…</div>';
      return apiGet('/networks/' + encodeURIComponent(slug) + '/clear/caps')
        .then(function (res) {
          var caps = (res && res.caps) || [];
          if (!host) return;
          if (!caps.length) { host.innerHTML = '<div class="feature-status">no category caps set</div>'; return; }
          host.innerHTML = '<table style="width:100%;font-size:.8rem;border-collapse:collapse"><thead><tr style="text-align:left;color:var(--text-secondary)"><th>Category</th><th>Max redeem %</th><th>Description</th></tr></thead><tbody>' +
            caps.map(function (c) {
              return '<tr style="border-top:1px solid var(--border)"><td style="padding:4px 6px">' + daEsc(c.category) + '</td><td style="padding:4px 6px">' + (c.max_redeem_percent == null ? '—' : c.max_redeem_percent) + '</td><td style="padding:4px 6px">' + daEsc(c.description || '') + '</td></tr>';
            }).join('') + '</tbody></table>';
        })
        .catch(function (e) { if (host) host.innerHTML = '<div class="feature-status">error: ' + daEsc(e.message) + '</div>'; });
    }

function chSendStatements() {
      var slug = chSlug();
      var status = document.getElementById('ch-status');
      var host = document.getElementById('ch-schedule');
      if (!slug) { status.textContent = 'pick a network first'; return; }
      status.textContent = 'sending statements for the latest run…';
      return apiFetch('POST', '/networks/' + encodeURIComponent(slug) + '/settlement/send-statements', {})
        .then(function (r) {
          var x = r.result || {};
          status.textContent = 'statements: ' + (x.message || 'done');
          if (host) {
            host.insertAdjacentHTML('beforeend',
              '<div class="feature-status">' + daEsc(x.message || '') + '</div>');
          }
          return chLoadSchedule();
        })
        .catch(function (e) { status.textContent = 'send statements error: ' + e.message; });
    }

function chCsv(runId) {
      var slug = chSlug();
      if (!slug) return;
      var authToken = token || localStorage.getItem('md_admin_token');
      var headers = {};
      if (authToken) headers['Authorization'] = 'Bearer ' + authToken;
      return fetch(API_BASE + '/networks/' + encodeURIComponent(slug) + '/settlement/runs/' + runId + '/statements.csv',
        { headers: headers })
        .then(function (res) {
          if (!res.ok) throw new Error('CSV export failed (' + res.status + ')');
          return res.text();
        })
        .then(function (txt) {
          var blob = new Blob([txt], { type: 'text/csv' });
          var a = document.createElement('a');
          a.href = URL.createObjectURL(blob);
          a.download = 'settlement_' + runId + '.csv';
          document.body.appendChild(a);
          a.click();
          a.remove();
          setTimeout(function () { URL.revokeObjectURL(a.href); }, 4000);
        })
        .catch(function (e) {
          document.getElementById('ch-status').textContent = 'csv error: ' + e.message;
        });
    }

MDAdmin.queue(function () {
window.__chLoad = loadClearinghouse;
});

MDAdmin.queue(function () {
window.__chSaveSettings = chSaveSettings;
});

MDAdmin.queue(function () {
window.__chPreview = chPreview;
});

MDAdmin.queue(function () {
window.__chRun = chRun;
});

MDAdmin.queue(function () {
window.__chExpire = chExpire;
});

MDAdmin.queue(function () {
window.__chCaps = chLoadCaps;
});
