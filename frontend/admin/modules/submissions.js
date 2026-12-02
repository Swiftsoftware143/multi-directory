/* Module: submissions — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("submissions", "      <!-- Submission Queue -->\n      <div class=\"feature-card\" id=\"submissions-section\">\n        <h3>\ud83d\udce5 Submission Queue</h3>\n        <p class=\"feature-subtitle\">Businesses submitted from the public \"Add your business\" form. Approving a submission creates the business record.</p>\n        <div id=\"subq-list\"></div>\n        <div class=\"feature-status\" id=\"subq-status\"></div>\n      </div>\n\n      <!-- \u2b50 Reviews moderation (card B123). The routes POST /reviews/:id/approve and\n           POST /reviews/:id/reject have existed on the backend and were called by NOBODY \u2014\n           a review could only ever be deleted, never published or hidden. This is that\n           missing surface: see the queue, approve (which recomputes the business's rating\n           from its approved reviews) or reject a review, and filter by status/directory. -->\n      <div class=\"feature-card\" id=\"reviews-moderation-section\">\n        <h3>\u2b50 Reviews</h3>\n        <p class=\"feature-subtitle\">Customer reviews across your directories. <b>Approve</b> a review to publish it and update the business's star rating; <b>reject</b> it to hide it. Only approved reviews count toward a listing's rating.</p>\n        <div class=\"pk-controls\" style=\"margin:10px 0;display:flex;flex-wrap:wrap;gap:10px;align-items:flex-end\">\n          <div class=\"em-field\"><label>Show</label>\n            <select id=\"rvmod-status-filter\" onchange=\"window.__rvmodLoad()\">\n              <option value=\"\">All reviews</option>\n              <option value=\"pending\">Waiting for moderation</option>\n              <option value=\"approved\">Published (approved)</option>\n              <option value=\"rejected\">Hidden (rejected)</option>\n            </select>\n          </div>\n          <div class=\"em-field\"><label>Directory</label>\n            <select id=\"rvmod-directory\" onchange=\"window.__rvmodLoad()\">\n              <option value=\"\">Every directory</option>\n            </select>\n          </div>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__rvmodLoad()\">Reload</button>\n          <span id=\"rvmod-status\" style=\"font-size:.82rem;color:var(--text-muted,#8aa0b8)\"></span>\n        </div>\n        <div id=\"rvmod-list\"></div>\n      </div>", 'main');

function subqStatus(msg, ok) {
      var el = document.getElementById('subq-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : 'var(--text-muted, #8aa0b8)';
    }

function loadSubmissions() {
      var list = document.getElementById('subq-list');
      if (!list) return;
      apiGet('/submissions')
        .then(function (data) {
          var subs = (data && data.data) || data || [];
          subs = Array.isArray(subs) ? subs : [];
          if (!subs.length) {
            list.innerHTML = '<div class="empty-state"><p>No submissions yet.</p></div>';
            subqStatus('0 submissions', true);
            return;
          }
          list.innerHTML = subs.slice(0, 50).map(function (s) {
            var id = pkEsc(s.id);
            var pending = (s.status || 'pending') === 'pending';
            return '<div class="pk-row">' +
                '<div class="pk-head">' +
                  '<div class="pk-title">' + pkEsc(s.business_name) +
                    ' <span class="pk-badge ' + (pending ? 'pk-missing' : 'pk-ok') + '">' + pkEsc(s.status || 'pending') + '</span></div>' +
                  '<div class="pk-desc">' + pkEsc([s.city, s.state, s.phone, s.email].filter(Boolean).join(' · ') || 'no contact details') +
                    (s.submitter_email ? ' · from <code>' + pkEsc(s.submitter_email) + '</code>' : '') + '</div>' +
                '</div>' +
                '<div class="pk-controls">' +
                  (pending ? '<button class="btn btn-accent btn-sm" onclick="window.__subApprove(\'' + id + '\')">Approve → create business</button>' +
                             '<button class="btn btn-ghost btn-sm" onclick="window.__subReject(\'' + id + '\')">Reject</button>' : '') +
                  '<button class="btn btn-ghost btn-sm" onclick="window.__subDelete(\'' + id + '\')">Delete</button>' +
                '</div>' +
              '</div>';
          }).join('');
          subqStatus(subs.length + ' submission(s)', true);
        })
        .catch(function (e) { subqStatus('Could not load submissions: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__subApprove = function (id) {
      apiPost('/submissions/' + id + '/approve', {})
        .then(function () { showToast('Submission approved'); loadSubmissions(); })
        .catch(function (e) { subqStatus('Approve failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__subReject = function (id) {
      apiPost('/submissions/' + id + '/reject', { admin_notes: 'Rejected from admin panel' })
        .then(function () { showToast('Submission rejected'); loadSubmissions(); })
        .catch(function (e) { subqStatus('Reject failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__subDelete = function (id) {
      if (!confirm('Delete this submission?')) return;
      apiFetch('DELETE', '/submissions/' + id)
        .then(function () { showToast('Submission deleted'); loadSubmissions(); })
        .catch(function (e) { subqStatus('Delete failed: ' + e.message, false); });
    };
});

function rvmodStatus(msg, ok) {
      var el = document.getElementById('rvmod-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : 'var(--text-muted, #8aa0b8)';
    }

function rvmodFillDirectories() {
      var sel = document.getElementById('rvmod-directory');
      if (!sel || !directories || !directories.length) return;
      var keep = sel.value;
      sel.innerHTML = '<option value="">Every directory</option>' +
        directories.map(function (d) {
          return '<option value="' + pkEsc(d.id) + '">' + pkEsc(d.name || d.slug || d.id) + '</option>';
        }).join('');
      if (keep) sel.value = keep;
    }

MDAdmin.queue(function () {
window.__rvmodFillDirs = rvmodFillDirectories;
});

function loadReviewModeration() {
      var list = document.getElementById('rvmod-list');
      if (!list) return;
      rvmodFillDirectories();
      var status = (document.getElementById('rvmod-status-filter') || {}).value || '';
      var dirId = (document.getElementById('rvmod-directory') || {}).value || '';
      var qs = '?per_page=50';
      if (status) qs += '&status=' + encodeURIComponent(status);
      if (dirId) qs += '&directory_id=' + encodeURIComponent(dirId);
      list.innerHTML = '<p style="font-size:.85rem;color:var(--text-secondary)">Loading reviews\u2026</p>';
      apiGet('/reviews' + qs).then(function (resp) {
        var rows = (resp && resp.data) || (Array.isArray(resp) ? resp : []);
        if (!rows.length) {
          list.innerHTML = '<div class="empty-state"><p>No reviews here yet.</p></div>';
          rvmodStatus('0 reviews', true);
          return;
        }
        list.innerHTML = rows.map(function (r) {
          var id = pkEsc(r.id);
          var st = r.status || 'pending';
          var cls = st === 'approved' ? 'pk-ok' : 'pk-missing';
          var stars = '';
          for (var i = 1; i <= 5; i++) stars += (i <= (r.rating || 0)) ? '\u2605' : '\u2606';
          var title = r.title ? '<b>' + pkEsc(r.title) + '</b> ' : '';
          var body = r.content || r.review_text || '';
          var who = r.reviewer_name || 'Anonymous';
          var when = r.created_at ? new Date(r.created_at).toLocaleDateString() : '';
          var reply = r.owner_response
            ? '<div style="font-size:.78rem;color:var(--text-secondary);margin-top:4px">Owner reply: ' + pkEsc(String(r.owner_response).substring(0, 160)) + '</div>'
            : '';
          return '<div class="pk-row">' +
              '<div class="pk-head">' +
                '<div class="pk-title">' + stars + ' ' + title +
                  '<span class="pk-badge ' + cls + '">' + pkEsc(st) + '</span></div>' +
                '<div class="pk-desc">' + pkEsc(who) + (when ? ' \u00b7 ' + pkEsc(when) : '') +
                  (r.business_id ? ' \u00b7 listing ' + pkEsc(String(r.business_id).substring(0, 8)) : '') + '</div>' +
                (body ? '<div style="font-size:.85rem;margin-top:6px;white-space:pre-wrap">' + pkEsc(String(body).substring(0, 400)) + '</div>' : '') +
                reply +
              '</div>' +
              '<div class="pk-controls">' +
                (st !== 'approved' ? '<button class="btn btn-accent btn-sm" onclick="window.__rvmodApprove(\'' + id + '\')">Approve &amp; publish</button>' : '') +
                (st !== 'rejected' ? '<button class="btn btn-ghost btn-sm" onclick="window.__rvmodReject(\'' + id + '\')">Reject &amp; hide</button>' : '') +
                '<button class="btn btn-ghost btn-sm" onclick="window.__rvmodDelete(\'' + id + '\')">Delete</button>' +
              '</div>' +
            '</div>';
        }).join('');
        var total = (resp && resp.total !== undefined) ? resp.total : rows.length;
        rvmodStatus(total + ' review(s)' + (status ? ' \u00b7 ' + status : ''), true);
      }).catch(function (e) { rvmodStatus('Could not load reviews: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__rvmodLoad = loadReviewModeration;
});

MDAdmin.queue(function () {
window.__rvmodApprove = function (id) {
      apiPost('/reviews/' + id + '/approve', {})
        .then(function () { showToast('Review approved'); loadReviewModeration(); })
        .catch(function (e) { rvmodStatus('Approve failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__rvmodReject = function (id) {
      apiPost('/reviews/' + id + '/reject', {})
        .then(function () { showToast('Review rejected'); loadReviewModeration(); })
        .catch(function (e) { rvmodStatus('Reject failed: ' + e.message, false); });
    };
});

MDAdmin.queue(function () {
window.__rvmodDelete = function (id) {
      if (!confirm('Delete this review permanently?')) return;
      apiFetch('DELETE', '/reviews/' + id)
        .then(function () { showToast('Review deleted'); loadReviewModeration(); })
        .catch(function (e) { rvmodStatus('Delete failed: ' + e.message, false); });
    };
});
