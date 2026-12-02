/* Module: responses — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("responses", "  <div style=\"max-width:1200px;margin:24px auto;padding:0 24px\">\n\n  <!-- \u270d\ufe0f Onboarding Questionnaires (card B65) \u2014 the admin authors the questionnaire for each\n       audience here and reads the answers back. In-house: Multi-Directory stores the questions\n       and the answers, credits the reward through its own loyalty engine, and maps the answers\n       into CoreSwift. Adding a question needs no SQL and no code change. -->\n  <div style=\"max-width:1200px;margin:24px auto;padding:0 24px\">\n    <div class=\"section-label\" id=\"onboarding-builder-section\">\u270d\ufe0f Onboarding Questionnaires</div>\n    <p style=\"font-size:.85rem;color:var(--text-secondary);margin:8px 0 0\">\n      The signup questionnaire each audience fills in \u2014 <b>customer</b> (visitors),\n      <b>supplier</b> and <b>business</b>. Author it here, publish it when it is ready, and read\n      every answer in the <b>Responses</b> tab. A <b>draft</b> never reaches the public.\n      Completing a questionnaire credits the network currency (<b>100 units = US$1</b>) through the\n      native loyalty programme, and the answers are pushed to <b>CoreSwift</b> through the\n      connection configured in <b>Provider API Keys</b> \u2014 if the CRM is unreachable the answers and\n      the currency still land, and the reason is recorded on the response.\n    </p>\n\n    <div class=\"ob-tabs\" role=\"tablist\">\n      <button class=\"ob-tab on\" type=\"button\" data-obtab=\"builder\" role=\"tab\" aria-selected=\"true\">\u270d\ufe0f Questionnaire Builder</button>\n      <button class=\"ob-tab\" type=\"button\" data-obtab=\"responses\" role=\"tab\" aria-selected=\"false\">\ud83d\udce5 Responses</button>\n    </div>\n\n    <!-- ===== Tab 1: the builder ===== -->\n    <div class=\"feature-card\" id=\"ob-panel-builder\">\n      <div class=\"em-grid\">\n        <div class=\"em-field\"><label>Directory</label><select id=\"ob-directory\"></select></div>\n        <div class=\"em-field\"><label>Audience</label><select id=\"ob-audience\"></select></div>\n        <div class=\"em-field\"><label>Status</label>\n          <select id=\"ob-status\">\n            <option value=\"draft\">Draft \u2014 not public</option>\n            <option value=\"published\">Published \u2014 live</option>\n          </select>\n        </div>\n        <div class=\"em-field\"><label>Reward units on completion (100 = US$1)</label>\n          <input id=\"ob-reward\" type=\"number\" min=\"0\" step=\"1\" value=\"0\">\n        </div>\n      </div>\n      <div class=\"em-grid\" style=\"margin-top:10px\">\n        <div class=\"em-field\"><label>Questionnaire title</label>\n          <input id=\"ob-title\" placeholder=\"Help us personalize your experience\">\n        </div>\n        <div class=\"em-field\"><label>Description (optional)</label>\n          <input id=\"ob-description\" placeholder=\"One line shown under the title\">\n        </div>\n      </div>\n      <div class=\"em-grid\" style=\"margin-top:10px\">\n        <div class=\"em-field\"><label>Push contacts to a CoreSwift list (segment)</label>\n          <select id=\"ob-cs-list\"><option value=\"none\">\u2014 use CoreSwift's default audience list \u2014</option></select>\n        </div>\n        <div class=\"em-field\"><label>CoreSwift contact data points</label>\n          <span class=\"feature-subtitle\" style=\"font-size:.75rem\">\n            On each question below, pick the CoreSwift field the answer fills (email, company, city \u2026).\n            Any other name you type is auto-created on CoreSwift as a custom data point.\n            Lists come from the CoreSwift connection in <b>Provider API Keys</b>; if CoreSwift is not\n            connected the answers are still stored and the push is skipped and recorded.\n          </span>\n        </div>\n      </div>\n      <datalist id=\"ob-cs-field-list\"></datalist>\n\n      <div class=\"pk-controls\" style=\"margin:12px 0\">\n        <button class=\"btn btn-accent btn-sm\" type=\"button\" id=\"ob-add-q\">\uff0b Add question</button>\n        <button class=\"btn btn-ghost btn-sm\" type=\"button\" id=\"ob-save-draft\">Save draft</button>\n        <button class=\"btn btn-accent btn-sm\" type=\"button\" id=\"ob-publish\">Save &amp; publish</button>\n        <button class=\"btn btn-ghost btn-sm\" type=\"button\" id=\"ob-reload\">Reload</button>\n        <button class=\"btn btn-ghost btn-sm\" type=\"button\" id=\"ob-delete\">Delete questionnaire</button>\n        <span class=\"feature-status\" id=\"ob-msg\"></span>\n      </div>\n\n      <div id=\"ob-questions\"></div>\n      <p style=\"font-size:.78rem;color:var(--text-tertiary);margin-top:8px\">\n        Public form this questionnaire answers on: <input id=\"ob-public-url\" readonly style=\"width:min(420px,60%);font-size:.78rem\" onclick=\"this.select()\">\n        &nbsp;\u00b7&nbsp; <span id=\"ob-count\">0 questions</span>\n      </p>\n    </div>\n\n    <!-- ===== Tab 2: the responses ===== -->\n    <div class=\"feature-card hidden\" id=\"ob-panel-responses\">\n      <div class=\"em-grid\">\n        <div class=\"em-field\"><label>Directory</label><select id=\"obr-directory\"></select></div>\n        <div class=\"em-field\"><label>Questionnaire (audience)</label><select id=\"obr-audience\"></select></div>\n        <div class=\"em-field\"><label>Filter answers / respondent</label><input id=\"obr-q\" placeholder=\"e.g. gmail.com, farmer, newsletter\"></div>\n        <div class=\"em-field\"><label>Limit</label><input id=\"obr-limit\" type=\"number\" min=\"1\" max=\"200\" value=\"50\"></div>\n      </div>\n      <div class=\"pk-controls\" style=\"margin:10px 0\">\n        <button class=\"btn btn-accent btn-sm\" type=\"button\" id=\"obr-load\">Load responses</button>\n        <span class=\"feature-status\" id=\"obr-status\"></span>\n      </div>\n      <div id=\"obr-list\"></div>\n      <div id=\"obr-detail\" class=\"hidden\" style=\"margin-top:12px\"></div>\n    </div>", 'tail');

var obTypes = [];

var obAudiences = ['customer', 'supplier', 'business'];

var obQuestions = [];

var obLoaded = false;

var obCsFields = [];

var obCsLists = [];

function obEsc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c];
      });
    }

function obSetMsg(msg, ok) {
      var el = document.getElementById('ob-msg');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok === false ? '#f87171' : (ok ? '#22c55e' : '');
    }

function obrSetMsg(msg, ok) {
      var el = document.getElementById('obr-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok === false ? '#f87171' : (ok ? '#22c55e' : '');
    }

function obSelectedDirectoryId() {
      var sel = document.getElementById('ob-directory');
      return sel ? sel.value : '';
    }

function obSelectedAudience() {
      var sel = document.getElementById('ob-audience');
      return sel ? sel.value : 'customer';
    }

function obFillSelect(selId, items, valueKey, labelKey, keep) {
      var sel = document.getElementById(selId);
      if (!sel) return;
      var current = keep ? sel.value : '';
      sel.innerHTML = '';
      (items || []).forEach(function (it) {
        var o = document.createElement('option');
        o.value = (typeof it === 'string') ? it : it[valueKey];
        o.textContent = (typeof it === 'string') ? it : it[labelKey];
        sel.appendChild(o);
      });
      if (current) sel.value = current;
    }

function obLoadDirectoriesInto() {
      var list = (directories || []).map(function (d) {
        return { id: d.id, slug: d.slug, label: (d.name || 'Directory') + ' (' + (d.slug || '') + ')' };
      });
      obFillSelect('ob-directory', list, 'id', 'label', true);
      obFillSelect('obr-directory', list, 'id', 'label', true);
    }

function obLoadTypes() {
      if (obTypes.length) return Promise.resolve();
      return apiGet('/admin/onboarding/question-types')
        .then(function (res) {
          obTypes = (res && res.question_types) || [];
          obAudiences = (res && res.audiences) || obAudiences;
          obFillSelect('ob-audience', obAudiences, null, null, true);
          obFillSelect('obr-audience', obAudiences, null, null, true);
        })
        .catch(function (e) {
          obSetMsg('Could not load answer types: ' + e.message, false);
        });
    }

function obEnsureCsFieldList() {
      var dl = document.getElementById('ob-cs-field-list');
      if (!dl) return;
      dl.innerHTML = obCsFields.map(function (f) {
        var k = (typeof f === 'string') ? f : (f.key || '');
        var l = (typeof f === 'string') ? f : (f.label || f.key || '');
        return '<option value="' + obEsc(k) + '">' + obEsc(l) + '</option>';
      }).join('');
    }

function obLoadCsFields() {
      if (obCsFields.length) { obEnsureCsFieldList(); return Promise.resolve(); }
      return apiGet('/admin/onboarding/coreswift-fields').then(function (r) {
        obCsFields = (r && r.contact_fields) || [];
        obEnsureCsFieldList();
      }).catch(function () {});
    }

function obLoadCsLists() {
      var sel = document.getElementById('ob-cs-list');
      if (!sel) return Promise.resolve();
      // The picker lists the CoreSwift lists for ONE directory's effective connection, so the
      // endpoint needs ?scope=directory&id=<dir>. Calling it with no scope 400s (B91, 2026-10-04);
      // and with no directory selected there is nothing to list yet — skip the request entirely.
      var dirId = obSelectedDirectoryId();
      if (!dirId) return Promise.resolve();
      return apiGet('/integrations/coreswift/connection/lists?scope=directory&id=' + encodeURIComponent(dirId)).then(function (r) {
        var lists = (r && r.data && r.data.lists) || (r && r.lists) || (r && r.data) || [];
        if (!Array.isArray(lists)) lists = [];
        obCsLists = lists;
        var cur = sel.value;
        var html = '<option value="none">— use CoreSwift\'s default audience list —</option>';
        lists.forEach(function (l) {
          var id = l.id || l.list_id || '';
          var name = l.name || l.list_name || id;
          if (id) html += '<option value="' + obEsc(id) + '">' + obEsc(name) + '</option>';
        });
        sel.innerHTML = html;
        if (cur) sel.value = cur;
      }).catch(function () {
        // Not connected / hub unreachable: keep the honest default (no list chosen).
      });
    }

function obLoadResponseDetail(responseId) {
      var dirId = document.getElementById('obr-directory').value;
      var audience = document.getElementById('obr-audience').value;
      var box = document.getElementById('obr-detail');
      if (!box || !dirId) return;
      box.classList.remove('hidden');
      box.innerHTML = '<p class="feature-subtitle">loading…</p>';
      return apiGet('/admin/directories/' + dirId + '/questionnaires/' + audience +
        '/responses/' + encodeURIComponent(responseId)).then(function (r) {
          var who = r.respondent || {};
          var rows = (r.answers || []).map(function (a) {
            var v = a.value;
            if (v == null || v === '') v = '—';
            else if (Array.isArray(v)) v = v.join(', ');
            else if (typeof v === 'object') v = JSON.stringify(v);
            var cs = a.coreswift_field
              ? ' <span class="ob-tag">→ ' + obEsc(a.coreswift_field) + '</span>'
              : ' <span style="color:var(--text-tertiary)">custom field</span>';
            return '<tr><td>' + obEsc(a.question) + cs + '</td><td>' + obEsc(v) + '</td></tr>';
          }).join('');
          var hist = (r.person_history || []).map(function (h) {
            return '<li>' + obEsc(new Date(h.completed_at).toLocaleString()) + ' — ' +
              obEsc(h.directory_name || '') + ' · ' + obEsc(h.audience) +
              (h.reward_units_awarded > 0 ? (' · +' + h.reward_units_awarded + ' ' + obEsc(h.currency_name || 'units')) : '') +
              '</li>';
          }).join('');
          box.innerHTML = '<div class="feature-card">' +
            '<div class="pk-head"><div class="pk-title">👤 ' + obEsc(who.name || who.email || 'anonymous respondent') + '</div>' +
            '<div class="pk-desc">' +
              (who.email ? ('email ' + obEsc(who.email) + ' · ') : '') +
              (who.business_type ? ('business type ' + obEsc(who.business_type) + ' · ') : '') +
              'CoreSwift contact ' + obEsc(r.coreswift_contact_id || '—') +
              ' · ' + (r.coreswift_pushed ? '✓ pushed' : 'not pushed') +
            '</div></div>' +
            '<table>' + rows + '</table>' +
            (r.coreswift_push_error ? '<p style="font-size:.75rem;color:#f59e0b">CRM: ' + obEsc(r.coreswift_push_error) + '</p>' : '') +
            (hist ? '<h4 style="margin-top:12px">Everything this person has answered</h4><ul style="font-size:.82rem">' + hist + '</ul>' : '') +
            '<div class="pk-controls" style="margin-top:8px"><button class="btn btn-ghost btn-sm" type="button" id="obr-detail-close">Close</button></div>' +
            '</div>';
          var c = document.getElementById('obr-detail-close');
          if (c) c.addEventListener('click', function () { box.classList.add('hidden'); box.innerHTML = ''; });
        }).catch(function (e) {
          box.innerHTML = '<p class="feature-subtitle" style="color:#f87171">Could not load the response: ' + obEsc(e.message) + '</p>';
        });
    }

function obTypeHasOptions(type) {
      return type === 'single_choice' || type === 'multiple_choice' || type === 'dropdown';
    }

function obSyncFromDom() {
      var wrap = document.getElementById('ob-questions');
      if (!wrap) return;
      Array.prototype.forEach.call(wrap.querySelectorAll('.ob-q'), function (box) {
        var idx = Number(box.getAttribute('data-q'));
        if (!(idx >= 0) || !obQuestions[idx]) return;
        var q = obQuestions[idx];
        var get = function (f) { var el = box.querySelector('[data-f="' + f + '"]'); return el ? el.value : ''; };
        var chk = box.querySelector('[data-f="required"]');
        q.type = get('type') || q.type;
        q.label = get('label');
        q.help_text = get('help_text');
        q.coreswift_field = get('coreswift_field');
        q.required = chk ? !!chk.checked : !!q.required;
        q.scale_min = parseInt(get('scale_min') || '1', 10) || 1;
        q.scale_max = parseInt(get('scale_max') || '5', 10) || 5;
        var opts = box.querySelector('[data-f="options"]');
        if (opts) {
          q._optionsText = opts.value;
          q.options = opts.value.split('\n').map(function (line) {
            return line.trim();
          }).filter(function (line) { return line.length > 0; }).map(function (line) {
            var parts = line.split('|');
            if (parts.length > 1) {
              return { value: parts[0].trim(), label: parts[1].trim() };
            }
            return { value: line, label: line };
          });
        }
      });
    }

function obRenderQuestions() {
      var wrap = document.getElementById('ob-questions');
      if (!wrap) return;
      if (!obQuestions.length) {
        wrap.innerHTML = '<p style="font-size:.85rem;color:var(--text-secondary)">No questions yet — “＋ Add question” starts the questionnaire.</p>';
        document.getElementById('ob-count').textContent = '0 questions';
        return;
      }
      var typeOpts = obTypes.length
        ? obTypes
        : [{ type: 'short_text', label: 'Short text' }, { type: 'long_text', label: 'Long text' },
           { type: 'single_choice', label: 'Single choice' }, { type: 'multiple_choice', label: 'Multiple choice' },
           { type: 'dropdown', label: 'Dropdown' }, { type: 'number', label: 'Number' },
           { type: 'yes_no', label: 'Yes / No' }, { type: 'rating', label: 'Rating scale' }, { type: 'date', label: 'Date' }];

      wrap.innerHTML = obQuestions.map(function (q, i) {
        var type = q.type || 'short_text';
        var optionsText = (q._optionsText != null)
          ? q._optionsText
          : (q.options || []).map(function (o) {
              if (typeof o === 'string') return o;
              return (o.value && o.label && o.value !== o.label) ? (o.value + '|' + o.label) : (o.label || o.value || '');
            }).join('\n');
        var typeSel = '<select data-f="type">' + typeOpts.map(function (t) {
          return '<option value="' + obEsc(t.type) + '"' + (t.type === type ? ' selected' : '') + '>' + obEsc(t.label || t.type) + '</option>';
        }).join('') + '</select>';
        var scale = (type === 'rating')
          ? '<div><span class="ob-lbl">Rating range</span><div style="display:flex;gap:6px;align-items:center">' +
              'min <input type="number" data-f="scale_min" style="width:80px" value="' + (q.scale_min || 1) + '">' +
              'max <input type="number" data-f="scale_max" style="width:80px" value="' + (q.scale_max || 5) + '"></div></div>'
          : '';
        var options = obTypeHasOptions(type)
          ? '<div style="margin-top:8px"><span class="ob-lbl">Options — one per line (write <code>value|Label</code> to set a machine value)</span>' +
              '<textarea data-f="options" rows="4">' + obEsc(optionsText) + '</textarea></div>'
          : '';
        return '<div class="ob-q" data-q="' + i + '">' +
            '<div class="ob-q-head">' +
              '<span class="ob-q-num">Q' + (i + 1) + '</span>' +
              '<span style="min-width:190px;flex:0 1 220px">' + typeSel + '</span>' +
              '<label style="font-size:.8rem;color:var(--text-secondary)"><input type="checkbox" data-f="required"' + (q.required ? ' checked' : '') + '> required</label>' +
              '<span style="flex:1"></span>' +
              '<button class="btn btn-ghost btn-sm" type="button" data-act="up"' + (i === 0 ? ' disabled' : '') + '>↑</button>' +
              '<button class="btn btn-ghost btn-sm" type="button" data-act="down"' + (i === obQuestions.length - 1 ? ' disabled' : '') + '>↓</button>' +
              '<button class="btn btn-ghost btn-sm" type="button" data-act="dup">Duplicate</button>' +
              '<button class="btn btn-ghost btn-sm" type="button" data-act="del">Delete</button>' +
            '</div>' +
            '<div><span class="ob-lbl">Question</span><textarea data-f="label" rows="2">' + obEsc(q.label || '') + '</textarea></div>' +
            '<div class="ob-row" style="margin-top:8px">' +
              '<div><span class="ob-lbl">Help text (optional)</span><input type="text" data-f="help_text" value="' + obEsc(q.help_text || '') + '"></div>' +
              scale +
            '</div>' +
            '<div class="ob-row" style="margin-top:8px">' +
              '<div><span class="ob-lbl">CoreSwift field this answer fills (card B68)</span>' +
                '<input type="text" list="ob-cs-field-list" data-f="coreswift_field" placeholder="e.g. email, company, city — blank stores it as a custom data point" value="' + obEsc(q.coreswift_field || '') + '"></div>' +
            '</div>' +
            options +
          '</div>';
      }).join('');

      document.getElementById('ob-count').textContent = obQuestions.length + ' question' + (obQuestions.length === 1 ? '' : 's');
    }

function obAddQuestion(type) {
      obSyncFromDom();
      obQuestions.push({
        id: 'q_' + Math.random().toString(36).slice(2, 10) + Date.now().toString(36),
        type: type || 'short_text',
        label: '',
        help_text: '',
        required: false,
        options: [],
        scale_min: 1,
        scale_max: 5,
        coreswift_field: ''
      });
      obRenderQuestions();
      var wrap = document.getElementById('ob-questions');
      var last = wrap.querySelector('.ob-q[data-q="' + (obQuestions.length - 1) + '"]');
      if (last) {
        var area = last.querySelector('[data-f="label"]');
        if (area) area.focus();
      }
    }

function obWireQuestionActions() {
      var wrap = document.getElementById('ob-questions');
      if (!wrap) return;
      wrap.addEventListener('change', function (e) {
        // Changing the answer type can add/remove the options + rating editors.
        if (e.target && e.target.getAttribute && e.target.getAttribute('data-f') === 'type') {
          obSyncFromDom();
          obRenderQuestions();
        }
      });
      wrap.addEventListener('click', function (e) {
        var b = e.target.closest ? e.target.closest('[data-act]') : null;
        if (!b) return;
        var box = b.closest('.ob-q');
        var idx = Number(box.getAttribute('data-q'));
        var act = b.getAttribute('data-act');
        obSyncFromDom();
        if (act === 'up' && idx > 0) {
          var tmp = obQuestions[idx - 1];
          obQuestions[idx - 1] = obQuestions[idx];
          obQuestions[idx] = tmp;
        } else if (act === 'down' && idx < obQuestions.length - 1) {
          var tmp2 = obQuestions[idx + 1];
          obQuestions[idx + 1] = obQuestions[idx];
          obQuestions[idx] = tmp2;
        } else if (act === 'del') {
          if (!confirm('Delete question ' + (idx + 1) + '?')) return;
          obQuestions.splice(idx, 1);
        } else if (act === 'dup') {
          var copy = JSON.parse(JSON.stringify(obQuestions[idx]));
          copy.id = 'q_' + Math.random().toString(36).slice(2, 10) + Date.now().toString(36);
          obQuestions.splice(idx + 1, 0, copy);
        } else {
          return;
        }
        obRenderQuestions();
      });
    }

function obLoadQuestionnaire() {
      var dirId = obSelectedDirectoryId();
      var audience = obSelectedAudience();
      if (!dirId) { obSetMsg('No directory selected.', false); return Promise.resolve(); }
      obSetMsg('loading…');
      return Promise.all([
        apiGet('/admin/directories/' + dirId + '/questionnaires/' + audience),
        apiGet('/admin/directories/' + dirId + '/questionnaires')
      ]).then(function (res) {
        var q = res[0] || {};
        var list = (res[1] && res[1].questionnaires) || [];
        obQuestions = (q.questions || []).map(function (x) {
          return Object.assign({}, x, { _optionsText: null });
        });
        document.getElementById('ob-title').value = q.title || '';
        document.getElementById('ob-description').value = q.description || '';
        document.getElementById('ob-status').value = (q.status === 'published') ? 'published' : 'draft';
        document.getElementById('ob-reward').value = (q.reward_units != null) ? q.reward_units : 0;
        var csListSel = document.getElementById('ob-cs-list');
        if (csListSel) csListSel.value = q.coreswift_list_id || 'none';
        // The public endpoint the form actually lives on (by directory slug + audience).
        var dirSel = document.getElementById('ob-directory');
        var slug = dirSel && dirSel.selectedOptions[0] ? dirSel.getAttribute('data-slug') : null;
        var publicUrl = '/api/v1/public/directories/' + (slug || '{slug}') + '/survey?audience=' + audience;
        document.getElementById('ob-public-url').value = window.location.origin + publicUrl;
        obRenderQuestions();
        var summary = list.map(function (x) {
          return x.audience + ': ' + x.status + ' · ' + x.question_count + 'q · ' + x.responses + ' response' + (x.responses === 1 ? '' : 's');
        }).join('  |  ');
        obSetMsg(summary || ('no questionnaire yet for ' + audience), true);
      }).catch(function (e) {
        obSetMsg('Could not load questionnaire: ' + e.message, false);
      });
    }

function obSave(status) {
      var dirId = obSelectedDirectoryId();
      var audience = obSelectedAudience();
      if (!dirId) { obSetMsg('No directory selected.', false); return; }
      obSyncFromDom();
      var questions = obQuestions.map(function (q, i) {
        return {
          id: q.id,
          type: q.type || 'short_text',
          label: q.label || '',
          help_text: q.help_text || null,
          required: !!q.required,
          options: q.options || [],
          scale_min: q.scale_min || 1,
          scale_max: q.scale_max || 5,
          coreswift_field: (q.coreswift_field || '').trim() || null,
          order: i
        };
      });
      var csListEl = document.getElementById('ob-cs-list');
      var body = {
        title: document.getElementById('ob-title').value,
        description: document.getElementById('ob-description').value || null,
        questions: questions,
        reward_units: parseInt(document.getElementById('ob-reward').value || '0', 10) || 0,
        coreswift_list_id: csListEl ? (csListEl.value || 'none') : 'none',
        status: status || document.getElementById('ob-status').value
      };
      obSetMsg('saving…');
      return apiFetch('PUT', '/admin/directories/' + dirId + '/questionnaires/' + audience, body)
        .then(function (r) {
          obSetMsg('saved ✓ ' + (r && r.question_count != null ? r.question_count + ' questions · ' : '') + body.status, true);
          showToast('Questionnaire saved (' + body.status + ')');
          return obLoadQuestionnaire();
        })
        .catch(function (e) {
          obSetMsg('save failed: ' + e.message, false);
        });
    }

function obDeleteQuestionnaire() {
      var dirId = obSelectedDirectoryId();
      var audience = obSelectedAudience();
      if (!dirId) return;
      if (!confirm('Delete the ' + audience + ' questionnaire of this directory? Responses must be zero.')) return;
      apiFetch('DELETE', '/admin/directories/' + dirId + '/questionnaires/' + audience)
        .then(function () {
          showToast('Questionnaire deleted');
          obQuestions = [];
          obLoadQuestionnaire();
        })
        .catch(function (e) { obSetMsg('delete failed: ' + e.message, false); });
    }

function obSetDirSlugAttr() {
      var sel = document.getElementById('ob-directory');
      if (!sel) return;
      var opt = sel.selectedOptions && sel.selectedOptions[0];
      var d = (directories || []).filter(function (x) { return x.id === sel.value; })[0];
      if (opt && d) sel.setAttribute('data-slug', d.slug);
    }

function obLoadResponses() {
      var dirId = document.getElementById('obr-directory').value;
      var audience = document.getElementById('obr-audience').value;
      var box = document.getElementById('obr-list');
      if (!dirId || !box) { obrSetMsg('Pick a directory.', false); return; }
      var q = document.getElementById('obr-q').value.trim();
      var limit = document.getElementById('obr-limit').value || '50';
      var url = '/admin/directories/' + dirId + '/questionnaires/' + audience + '/responses?limit=' +
        encodeURIComponent(limit) + (q ? '&q=' + encodeURIComponent(q) : '');
      obrSetMsg('loading…');
      return apiGet(url).then(function (r) {
        window.__obResponses = r.responses || [];
        obrSetMsg((r.total || 0) + ' response(s) for the ' + audience + ' questionnaire (' +
          (r.questionnaire_status || 'not authored') + ')', true);
        if (!window.__obResponses.length) {
          box.innerHTML = '<p style="font-size:.85rem;color:var(--text-secondary)">No responses yet. Complete the public form to see one here.</p>';
          return;
        }
        box.innerHTML = window.__obResponses.map(function (resp) {
          var answers = (resp.answers || []).map(function (a) {
            var v = a.value;
            if (v == null || v === '') v = '—';
            else if (Array.isArray(v)) v = v.join(', ');
            else if (typeof v === 'object') v = JSON.stringify(v);
            return '<tr><td>' + obEsc(a.question) + '</td><td>' + obEsc(v) + '</td></tr>';
          }).join('');
          var crmBadge = resp.coreswift_pushed
            ? '<span class="pk-badge pk-ok">CoreSwift pushed</span>'
            : '<span class="pk-badge pk-missing">not pushed</span>';
          var reward = (resp.reward_units_awarded > 0)
            ? '<span class="pk-badge pk-ok">+' + resp.reward_units_awarded + ' ' + obEsc(resp.currency_name || 'units') + '</span>'
            : '<span class="pk-badge pk-missing">no reward</span>';
          var tags = (resp.applied_tags || []).map(function (t) {
            return '<span class="ob-tag">' + obEsc(t) + '</span>';
          }).join('');
          return '<div class="ob-resp">' +
              '<div class="pk-head"><div class="pk-title">' +
                '<code>' + obEsc(String(resp.id).slice(0, 8)) + '</code> ' +
                obEsc(resp.respondent_email || resp.respondent_name || 'anonymous') +
                ' <span class="ob-tag">' + obEsc(resp.audience) + '</span>' +
                crmBadge + reward +
              '</div>' +
              '<div class="pk-desc">' + obEsc(new Date(resp.completed_at).toLocaleString()) +
                (resp.business_type ? (' · business type: ' + obEsc(resp.business_type)) : '') + '</div></div>' +
              '<table>' + answers + '</table>' +
              (tags ? '<div style="margin-top:6px">' + tags + '</div>' : '') +
              (resp.coreswift_push_error
                ? '<p style="font-size:.75rem;color:#f59e0b;margin-top:6px">CRM: ' + obEsc(resp.coreswift_push_error) + '</p>'
                : '') +
              '<div class="pk-controls" style="margin-top:6px">' +
                '<button class="btn btn-ghost btn-sm" type="button" data-obr-view="' + obEsc(resp.id) + '">👤 View person &amp; all answers</button>' +
              '</div>' +
            '</div>';
        }).join('');
        Array.prototype.forEach.call(box.querySelectorAll('[data-obr-view]'), function (b) {
          b.addEventListener('click', function () { obLoadResponseDetail(b.getAttribute('data-obr-view')); });
        });
      }).catch(function (e) {
        obrSetMsg('Could not load responses: ' + e.message, false);
      });
    }

function obShowTab(which) {
      Array.prototype.forEach.call(document.querySelectorAll('.ob-tab'), function (b) {
        var on = b.getAttribute('data-obtab') === which;
        b.className = 'ob-tab' + (on ? ' on' : '');
        b.setAttribute('aria-selected', on ? 'true' : 'false');
      });
      var builder = document.getElementById('ob-panel-builder');
      var responses = document.getElementById('ob-panel-responses');
      if (builder) builder.classList.toggle('hidden', which !== 'builder');
      if (responses) responses.classList.toggle('hidden', which !== 'responses');
      if (which === 'responses') {
        var rd = document.getElementById('obr-directory');
        if (rd && !rd.value) rd.value = document.getElementById('ob-directory').value;
        var ra = document.getElementById('obr-audience');
        if (ra) ra.value = document.getElementById('ob-audience').value;
        obLoadResponses();
      }
    }

function obInit() {
      if (obLoaded) return;
      obLoaded = true;
      obWireQuestionActions();
      // This card can initialise before the panel's directory list has arrived (same race the
      // loyalty card handles), so fetch it if the shared list is still empty.
      var ready = (directories && directories.length)
        ? Promise.resolve()
        : apiGet('/directories').then(function (res) {
            var list = (res && (res.directories || res)) || [];
            if (list.length) directories = list;
          }).catch(function () {});
      ready.then(obLoadTypes).then(obLoadCsFields).then(function () {
        obLoadDirectoriesInto();
        obSetDirSlugAttr();
        obLoadQuestionnaire();
        return obLoadCsLists();
      });
      ['ob-directory', 'ob-audience'].forEach(function (id) {
        var el2 = document.getElementById(id);
        if (el2) el2.addEventListener('change', function () {
          if (id === 'ob-directory') { obSetDirSlugAttr(); obLoadCsLists(); }
          obLoadQuestionnaire();
        });
      });
      var addBtn = document.getElementById('ob-add-q');
      if (addBtn) addBtn.addEventListener('click', function () { obAddQuestion('short_text'); });
      var draftBtn = document.getElementById('ob-save-draft');
      if (draftBtn) draftBtn.addEventListener('click', function () { obSave('draft'); });
      var pubBtn = document.getElementById('ob-publish');
      if (pubBtn) pubBtn.addEventListener('click', function () { obSave('published'); });
      var reloadBtn = document.getElementById('ob-reload');
      if (reloadBtn) reloadBtn.addEventListener('click', function () { obLoadQuestionnaire(); });
      var delBtn = document.getElementById('ob-delete');
      if (delBtn) delBtn.addEventListener('click', obDeleteQuestionnaire);
      var rdB = document.getElementById('obr-directory');
      if (rdB) rdB.addEventListener('change', function () { if (rdB.value) { document.getElementById('ob-directory').value = rdB.value; obSetDirSlugAttr(); obLoadResponses(); } });
      var raB = document.getElementById('obr-audience');
      if (raB) raB.addEventListener('change', function () {
        document.getElementById('ob-audience').value = raB.value;
        obLoadQuestionnaire();
        obLoadResponses();
      });
      var rl = document.getElementById('obr-load');
      if (rl) rl.addEventListener('click', obLoadResponses);
      document.querySelectorAll('.ob-tab').forEach(function (b) {
        b.addEventListener('click', function () { obShowTab(b.getAttribute('data-obtab')); });
      });
    }

MDAdmin.queue(function () {
window.__obLoadResponses = obLoadResponses;
});

MDAdmin.queue(function () {
window.__obShowTab = obShowTab;
});

var audSummaryRows = [];

var audMedia = [];

function audEsc(x) { return pkEsc(x); }

function audMsg(id, m, ok) { r8Status(id, m, ok); }

MDAdmin.queue(function () {
window.__audDirSelect = function () {
      var sel = document.getElementById('aud-city');
      if (!sel) return;
      var cur = sel.value;
      sel.innerHTML = (directories || []).map(function (d) {
        return '<option value="' + audEsc(d.slug) + '">' + audEsc(d.name || d.slug) + '</option>';
      }).join('');
      if (cur) sel.value = cur;
    };
});

function audSlug() {
      var sel = document.getElementById('aud-city');
      if (sel && !sel.options.length) window.__audDirSelect();
      return (sel && sel.value) || '';
    }

function audRow() {
      var slug = audSlug();
      for (var i = 0; i < audSummaryRows.length; i++) {
        if (audSummaryRows[i].slug === slug) return audSummaryRows[i];
      }
      return null;
    }

function audNetworkId() {
      var r = audRow();
      if (r && r.network_id) return r.network_id;
      var d = (directories || []).filter(function (x) { return x.slug === audSlug(); })[0];
      return (d && d.network_id) || null;
    }

MDAdmin.queue(function () {
window.__audLoad = function () {
      var summary = document.getElementById('aud-summary');
      if (!summary) return;
      window.__audDirSelect();
      var slug = audSlug();
      audMsg('aud-msg', 'loading…', true);
      // One surface: ask for the whole network so every city of it comes back on one screen.
      var q = audNetworkId() ? ('?network_id=' + encodeURIComponent(audNetworkId())) : '';
      return apiGet('/admin/audience/overview' + q).then(function (r) {
        audSummaryRows = (r && r.cities) || [];
        if (!audSummaryRows.length) {
          summary.innerHTML = '<p class="feature-subtitle">No cities visible to this account.</p>';
          audMsg('aud-msg', '0 cities', false);
          return;
        }
        var html = '<div class="pk-row"><div style="overflow:auto"><table style="width:100%;border-collapse:collapse;font-size:.82rem">' +
          '<thead><tr style="text-align:left;color:var(--text-muted,#8aa0b8)">' +
          '<th style="padding:4px 8px">City</th><th style="padding:4px 8px">Subscribers</th>' +
          '<th style="padding:4px 8px">Business Listings</th><th style="padding:4px 8px">Sponsors</th>' +
          '<th style="padding:4px 8px">CoreSwift lists</th></tr></thead><tbody>';
        audSummaryRows.forEach(function (c) {
          var ids = c.coreswift_lists || {};
          var linked = ['claimed', 'newsletter', 'sponsors'].filter(function (k) { return !!ids[k]; }).length;
          var mine = c.slug === slug;
          html += '<tr style="' + (mine ? 'background:rgba(96,165,250,.10)' : '') + '">' +
            '<td style="padding:4px 8px"><b>' + audEsc(c.name || c.slug) + '</b>' +
              (c.network_name ? ' <span style="color:var(--text-muted,#8aa0b8)">· ' + audEsc(c.network_name) + '</span>' : '') + '</td>' +
            '<td style="padding:4px 8px">' + (c.counts.subscribers || 0) + '</td>' +
            '<td style="padding:4px 8px">' + (c.counts.claimed_businesses || 0) + ' / ' + (c.counts.businesses_total || 0) + '</td>' +
            '<td style="padding:4px 8px">' + (c.counts.sponsors || 0) + '</td>' +
            '<td style="padding:4px 8px">' + linked + '/3 linked</td></tr>';
        });
        var t = (r && r.totals) || {};
        html += '</tbody></table></div><div style="font-size:.75rem;color:var(--text-muted,#8aa0b8);margin-top:6px">' +
          'Network total: ' + (t.cities || 0) + ' cities · ' + (t.subscribers || 0) + ' subscribers · ' +
          (t.claimed_businesses || 0) + ' claimed · ' + (t.sponsors || 0) + ' sponsors</div></div>';
        summary.innerHTML = html;
        audMsg('aud-msg', (t.cities || 0) + ' cities', true);
        window.__audBizSelect();
      }).catch(function (e) {
        summary.innerHTML = '<p class="feature-subtitle" style="color:#f87171">Could not load the list overview: ' + audEsc(e.message) + '</p>';
        audMsg('aud-msg', 'failed', false);
      });
    };
});

MDAdmin.queue(function () {
window.__audCityChanged = function () {
      window.__audLoad();
      window.__medLoad();
      window.__seqLoad();
    };
});

MDAdmin.queue(function () {
window.__audBizSelect = function () {
      var sel = document.getElementById('aud-biz');
      if (!sel) return;
      var slug = audSlug();
      if (!slug) { sel.innerHTML = ''; return; }
      sel.innerHTML = '<option value="">loading…</option>';
      apiGet('/directories/' + encodeURIComponent(slug) + '/businesses?per_page=200').then(function (r) {
        var list = (r && (r.businesses || r.data || r)) || [];
        if (!list.length) { sel.innerHTML = '<option value="">no businesses in this city</option>'; return; }
        sel.innerHTML = '<option value="">— pick a business —</option>' + list.map(function (b) {
          return '<option value="' + audEsc(b.id) + '">' + audEsc(b.name || b.id) + '</option>';
        }).join('');
      }).catch(function (e) {
        sel.innerHTML = '<option value="">could not load businesses</option>';
        audMsg('aud-sponsor-msg', e.message, false);
      });
    };
});

MDAdmin.queue(function () {
window.__audMembers = function (list) {
      var box = document.getElementById('aud-members');
      if (!box) return;
      var slug = audSlug();
      if (!slug) { box.innerHTML = '<p class="feature-subtitle">Pick a city first.</p>'; return; }
      box.innerHTML = '<p class="feature-subtitle">loading ' + audEsc(list) + '…</p>';
      return apiGet('/admin/audience/' + encodeURIComponent(slug) + '/' + encodeURIComponent(list) + '?per_page=100')
        .then(function (r) {
          var rows = (r && r.members) || [];
          if (!rows.length) {
            box.innerHTML = '<p class="feature-subtitle">No members on this list for ' + audEsc(slug) + ' yet.</p>';
            return;
          }
          var head, body;
          if (list === 'subscribers') {
            head = ['Email', 'Name', 'Status', 'Signed up'];
            body = rows.map(function (m) {
              return [m.email, m.name || '', m.status || '', (m.subscribed_at || '').toString().slice(0, 10)];
            });
          } else if (list === 'businesses') {
            head = ['Business', 'Owner email', 'Verified', 'Active'];
            body = rows.map(function (m) {
              return [m.name, m.owner_email || m.email || '', (m.verified_at || '').toString().slice(0, 10), m.is_active ? 'yes' : 'no'];
            });
          } else {
            head = ['Business', 'Slot', 'Active', 'Ends', 'Pushed to CoreSwift', ''];
            body = rows.map(function (m) {
              return [m.name, m.slot_position || 1, m.is_active ? 'yes' : 'no', (m.end_date || ''),
                m.crm_pushed_at ? 'yes' : 'queued/never',
                '<button class="btn btn-ghost btn-sm" data-aud-rm="' + audEsc(m.listing_id) + '">Remove</button>'];
            });
          }
          var html = '<div class="pk-row"><div style="overflow:auto"><table style="width:100%;border-collapse:collapse;font-size:.82rem">' +
            '<thead><tr style="text-align:left;color:var(--text-muted,#8aa0b8)">' +
            head.map(function (h) { return '<th style="padding:4px 8px">' + audEsc(h) + '</th>'; }).join('') +
            '</tr></thead><tbody>';
          body.forEach(function (cells) {
            html += '<tr>' + cells.map(function (c) {
              return '<td style="padding:4px 8px">' + (list === 'sponsors' ? String(c) : audEsc(c)) + '</td>';
            }).join('') + '</tr>';
          });
          html += '</tbody></table></div><div style="font-size:.75rem;color:var(--text-muted,#8aa0b8);margin-top:6px">' +
            rows.length + ' of ' + ((r && r.total) || rows.length) + ' members</div></div>';
          box.innerHTML = html;
          box.querySelectorAll('[data-aud-rm]').forEach(function (b) {
            b.addEventListener('click', function () { window.__audUnsponsor(b.getAttribute('data-aud-rm')); });
          });
        })
        .catch(function (e) {
          box.innerHTML = '<p class="feature-subtitle" style="color:#f87171">Could not load ' + audEsc(list) + ': ' + audEsc(e.message) + '</p>';
        });
    };
});

MDAdmin.queue(function () {
window.__audSponsor = function () {
      var slug = audSlug();
      var biz = (document.getElementById('aud-biz') || {}).value;
      if (!slug || !biz) { audMsg('aud-sponsor-msg', 'pick a city and a business first', false); return; }
      var slot = parseInt((document.getElementById('aud-slot') || {}).value || '1', 10);
      var end = (document.getElementById('aud-end') || {}).value || '';
      var payload = { business_id: biz, slot_position: isNaN(slot) ? 1 : slot };
      if (end) payload.end_date = end;
      audMsg('aud-sponsor-msg', 'moving…', true);
      apiPost('/admin/audience/' + encodeURIComponent(slug) + '/sponsors', payload).then(function (r) {
        audMsg('aud-sponsor-msg',
          (r && r.reactivated ? 'Re-activated on Sponsors — ' : 'Moved to Sponsors — ') +
          'CoreSwift push queued', true);
        showToast('Sponsor added');
        window.__audLoad();
        window.__audMembers('sponsors');
      }).catch(function (e) { audMsg('aud-sponsor-msg', 'Failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__audUnsponsor = function (listingId) {
      var slug = audSlug();
      if (!slug || !listingId) return;
      if (!confirm('Remove this business from Sponsors for ' + slug + '?')) return;
      apiFetch('DELETE', '/admin/audience/' + encodeURIComponent(slug) + '/sponsors/' + encodeURIComponent(listingId))
        .then(function () {
          showToast('Removed from Sponsors');
          window.__audMembers('sponsors');
          window.__audLoad();
        })
        .catch(function (e) { audMsg('aud-msg', 'Remove failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__seqLoad = function () {
      var box = document.getElementById('seq-box');
      if (!box) return;
      var slug = audSlug();
      if (!slug) { box.innerHTML = '<p class="feature-subtitle">Pick a city first.</p>'; return; }
      window.__medLoadSilent();
      // The API takes ids, not slugs — the same reason the create path below resolves dId. Passing
      // the slug made `?directory_id=palm-bay` fail to parse: a city admin got a 403 ("pass
      // directory_id or network_id") so the sequence list never loaded, and an operator fell through
      // to the EVERY-city query. Resolve the city id from the overview row, then the directory list.
      var seqRow = audRow();
      var seqDir = (directories || []).filter(function (x) { return x.slug === slug; })[0];
      var seqCityId = (seqRow && seqRow.directory_id) || (seqDir && (seqDir.directory_id || seqDir.id)) || null;
      if (!seqCityId) { box.innerHTML = '<p class="feature-subtitle">Could not resolve this city\u2019s id.</p>'; return; }
      apiGet('/admin/campaign-sequences?directory_id=' + encodeURIComponent(seqCityId)).then(function (r) {
        var seqs = (r && r.sequences) || [];
        if (!seqs.length) {
          box.innerHTML = '<p class="feature-subtitle">No sequences yet for this city or its network. Create one above.</p>';
          audMsg('seq-msg', '0 sequences', false);
          return;
        }
        box.innerHTML = seqs.map(function (sq) {
          var steps = (sq.steps || []).map(function (st) {
            return '<div style="border-left:2px solid var(--border);padding:6px 10px;margin:6px 0">' +
              '<b>Step ' + (st.step_order || 1) + '</b> · after ' + (st.delay_days || 0) + ' day(s)' +
              '<div style="font-size:.8rem;color:var(--text-muted,#8aa0b8)">' + audEsc(st.subject || '(no subject)') +
              (st.image_url ? ' · 🖼 ' + audEsc(st.image_url) : '') + '</div>' +
              '<div class="pk-controls" style="margin-top:4px">' +
              '<button class="btn btn-ghost btn-sm" data-seqdelstep="' + audEsc(sq.id) + '|' + audEsc(st.id) + '">Delete step</button>' +
              '</div></div>';
          }).join('');
          var imgOpts = audMedia.map(function (m) {
            return '<option value="' + audEsc(m.url) + '">' + audEsc(m.filename) + '</option>';
          }).join('');
          return '<div class="pk-row" style="margin:8px 0">' +
            '<div class="pk-keyline"><b>' + audEsc(sq.name) + '</b>' +
              '<span style="margin-left:8px;font-size:.72rem;padding:2px 8px;border-radius:100px;background:rgba(96,165,250,.15);color:#60a5fa">' +
              audEsc(sq.target_list) + '</span>' +
              '<span style="margin-left:6px;font-size:.72rem;color:var(--text-muted,#8aa0b8)">' +
              (sq.network_id ? 'network-wide' : 'this city') + (sq.is_active ? '' : ' · paused') + '</span></div>' +
            '<div style="font-size:.8rem;color:var(--text-muted,#8aa0b8);margin:2px 0 6px">' +
              ((sq.steps || []).length) + ' step(s) · edited ' + ((sq.updated_at || '').toString().slice(0, 16)) + '</div>' +
            steps +
            '<div class="em-grid" style="margin-top:8px">' +
              '<div class="em-field"><label>Delay (days)</label><input id="ssd-' + audEsc(sq.id) + '" type="number" min="0" value="0"></div>' +
              '<div class="em-field"><label>Subject</label><input id="sss-' + audEsc(sq.id) + '" placeholder="Step subject"></div>' +
              '<div class="em-field"><label>Image (optional)</label><select id="ssi-' + audEsc(sq.id) + '"><option value="">— none —</option>' + imgOpts + '</select></div>' +
            '</div>' +
            '<div class="em-field"><label>Body (HTML allowed)</label><textarea id="ssb-' + audEsc(sq.id) + '" rows="2" placeholder="Hi {{first_name}}, …"></textarea></div>' +
            '<div class="pk-controls" style="margin-top:6px">' +
              '<button class="btn btn-accent btn-sm" data-seqaddstep="' + audEsc(sq.id) + '">＋ Add step</button>' +
              '<button class="btn btn-ghost btn-sm" data-seqtoggle="' + audEsc(sq.id) + '|' + (sq.is_active ? '0' : '1') + '">' + (sq.is_active ? 'Pause' : 'Resume') + '</button>' +
              '<button class="btn btn-ghost btn-sm" data-seqdel="' + audEsc(sq.id) + '">Delete sequence</button>' +
            '</div></div>';
        }).join('');
        audMsg('seq-msg', seqs.length + ' sequence(s)', true);
        box.querySelectorAll('[data-seqaddstep]').forEach(function (b) {
          b.addEventListener('click', function () { window.__seqAddStep(b.getAttribute('data-seqaddstep')); });
        });
        box.querySelectorAll('[data-seqdelstep]').forEach(function (b) {
          b.addEventListener('click', function () {
            var parts = b.getAttribute('data-seqdelstep').split('|');
            window.__seqDelStep(parts[0], parts[1]);
          });
        });
        box.querySelectorAll('[data-seqdel]').forEach(function (b) {
          b.addEventListener('click', function () { window.__seqDel(b.getAttribute('data-seqdel')); });
        });
        box.querySelectorAll('[data-seqtoggle]').forEach(function (b) {
          b.addEventListener('click', function () {
            var parts = b.getAttribute('data-seqtoggle').split('|');
            window.__seqToggle(parts[0], parts[1] === '1');
          });
        });
      }).catch(function (e) {
        box.innerHTML = '<p class="feature-subtitle" style="color:#f87171">Could not load sequences: ' + audEsc(e.message) + '</p>';
      });
    };
});

MDAdmin.queue(function () {
window.__seqCreate = function () {
      var slug = audSlug();
      var name = ((document.getElementById('seq-name') || {}).value || '').trim();
      if (!slug || !name) { audMsg('seq-msg', 'pick a city and give the sequence a name', false); return; }
      var payload = {
        name: name,
        target_list: (document.getElementById('seq-list') || {}).value || 'subscribers'
      };
      var scope = (document.getElementById('seq-scope') || {}).value || 'directory';
      var d = (directories || []).filter(function (x) { return x.slug === slug; })[0];
      var dId = (d && d.id) || null;
      // The API takes ids, not slugs: resolve the city id from the shared directory list.
      var row = audRow();
      dId = dId || (row && row.directory_id) || null;
      if (scope === 'network') {
        payload.network_id = audNetworkId();
        if (!payload.network_id) { audMsg('seq-msg', 'this city has no network', false); return; }
      } else {
        payload.directory_id = dId;
        if (!payload.directory_id) { audMsg('seq-msg', 'could not resolve the city id', false); return; }
      }
      audMsg('seq-msg', 'creating…', true);
      apiPost('/admin/campaign-sequences', payload).then(function () {
        audMsg('seq-msg', 'created \u201c' + name + '\u201d', true);
        showToast('Sequence created');
        document.getElementById('seq-name').value = '';
        window.__seqLoad();
      }).catch(function (e) { audMsg('seq-msg', 'Failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__seqAddStep = function (seqId) {
      var payload = {
        delay_days: parseInt((document.getElementById('ssd-' + seqId) || {}).value || '0', 10) || 0,
        subject: ((document.getElementById('sss-' + seqId) || {}).value || '').trim(),
        body_html: ((document.getElementById('ssb-' + seqId) || {}).value || ''),
        image_url: ((document.getElementById('ssi-' + seqId) || {}).value || null)
      };
      if (!payload.subject) { audMsg('seq-msg', 'give the step a subject', false); return; }
      apiPost('/admin/campaign-sequences/' + encodeURIComponent(seqId) + '/steps', payload)
        .then(function () { showToast('Step added'); window.__seqLoad(); })
        .catch(function (e) { audMsg('seq-msg', 'Step failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__seqDelStep = function (seqId, stepId) {
      if (!confirm('Delete this step?')) return;
      apiFetch('DELETE', '/admin/campaign-sequences/' + encodeURIComponent(seqId) + '/steps/' + encodeURIComponent(stepId))
        .then(function () { window.__seqLoad(); })
        .catch(function (e) { audMsg('seq-msg', 'Delete failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__seqDel = function (seqId) {
      if (!confirm('Delete this sequence and all its steps?')) return;
      apiFetch('DELETE', '/admin/campaign-sequences/' + encodeURIComponent(seqId))
        .then(function () { showToast('Sequence deleted'); window.__seqLoad(); })
        .catch(function (e) { audMsg('seq-msg', 'Delete failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__seqToggle = function (seqId, active) {
      apiPut('/admin/campaign-sequences/' + encodeURIComponent(seqId), { is_active: active })
        .then(function () { window.__seqLoad(); })
        .catch(function (e) { audMsg('seq-msg', 'Update failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__medLoadSilent = function () {
      var slug = audSlug();
      if (!slug) return Promise.resolve();
      return apiGet('/admin/media?directory_id=' + encodeURIComponent((audRow() || {}).directory_id || ''))
        .catch(function () { return null; });
    };
});

MDAdmin.queue(function () {
window.__medLoad = function () {
      var box = document.getElementById('med-list');
      if (!box) return;
      var slug = audSlug();
      var dId = (audRow() || {}).directory_id;
      if (!slug || !dId) { box.innerHTML = '<p class="feature-subtitle">Pick a city first.</p>'; return; }
      apiGet('/admin/media?directory_id=' + encodeURIComponent(dId)).then(function (r) {
        audMedia = (r && r.assets) || [];
        if (!audMedia.length) {
          box.innerHTML = '<p class="feature-subtitle">No images uploaded for this city yet.</p>';
          audMsg('med-msg', '0 images', false);
          return;
        }
        box.innerHTML = audMedia.map(function (m) {
          return '<div class="pk-row"><div class="pk-keyline"><b>' + audEsc(m.filename) + '</b>' +
            '<span style="margin-left:8px;font-size:.72rem;color:var(--text-muted,#8aa0b8)">' +
            Math.round((m.byte_size || 0) / 1024) + ' KB</span></div>' +
            '<div style="font-size:.8rem;margin:2px 0 6px"><code>' + audEsc(m.url) + '</code></div>' +
            '<div class="pk-controls">' +
            '<button class="btn btn-ghost btn-sm" data-medcopy="' + audEsc(m.url) + '">Copy url</button>' +
            '<button class="btn btn-ghost btn-sm" data-meddel="' + audEsc(m.id) + '">Delete</button>' +
            '</div></div>';
        }).join('');
        audMsg('med-msg', audMedia.length + ' image(s)', true);
        box.querySelectorAll('[data-medcopy]').forEach(function (b) {
          b.addEventListener('click', function () {
            var url = b.getAttribute('data-medcopy');
            if (navigator.clipboard) { navigator.clipboard.writeText(url); }
            audMsg('med-msg', 'copied ' + url, true);
          });
        });
        box.querySelectorAll('[data-meddel]').forEach(function (b) {
          b.addEventListener('click', function () {
            if (!confirm('Delete this image?')) return;
            apiFetch('DELETE', '/admin/media/' + encodeURIComponent(b.getAttribute('data-meddel')))
              .then(function () { window.__medLoad(); })
              .catch(function (e) { audMsg('med-msg', 'Delete failed: ' + e.message, false); });
          });
        });
      }).catch(function (e) {
        box.innerHTML = '<p class="feature-subtitle" style="color:#f87171">Could not load images: ' + audEsc(e.message) + '</p>';
      });
    };
});

MDAdmin.queue(function () {
window.__medUpload = function () {
      var input = document.getElementById('med-file');
      var dId = (audRow() || {}).directory_id;
      if (!input || !input.files || !input.files.length) { audMsg('med-msg', 'choose a file first', false); return; }
      if (!dId) { audMsg('med-msg', 'pick a city first', false); return; }
      var file = input.files[0];
      if (file.size > 8 * 1024 * 1024) { audMsg('med-msg', 'file is larger than 8 MB', false); return; }
      audMsg('med-msg', 'uploading ' + file.name + '…', true);
      var reader = new FileReader();
      reader.onload = function () {
        var dataUrl = String(reader.result || '');
        apiPost('/admin/media/upload', {
          directory_id: dId,
          filename: file.name,
          content_base64: dataUrl
        }).then(function (r) {
          audMsg('med-msg', 'uploaded → ' + ((r && r.url) || ''), true);
          showToast('Image uploaded');
          input.value = '';
          window.__medLoad();
        }).catch(function (e) { audMsg('med-msg', 'Upload failed: ' + e.message, false); });
      };
      reader.onerror = function () { audMsg('med-msg', 'could not read the file', false); };
      reader.readAsDataURL(file);
    };
});

MDAdmin.queue(function () {
(function wireAudience() {
      var card = document.getElementById('audience-section');
      if (!card) return;
      // The panel's shared directory list may not have arrived yet (same race the loyalty card
      // handles): fetch it before the first render.
      var ready = (directories && directories.length)
        ? Promise.resolve()
        : apiGet('/directories').then(function (res) {
            var list = (res && (res.directories || res)) || [];
            if (list.length) directories = list;
          }).catch(function () {});
      ready.then(function () {
        window.__audDirSelect();
        return window.__audLoad();
      }).then(function () {
        window.__medLoad();
        window.__seqLoad();
      });
    })();
});
