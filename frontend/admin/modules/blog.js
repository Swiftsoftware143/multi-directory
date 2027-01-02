MDAdmin.inject("blog", "<style>\n.sib-blog *,.sib-blog *::before,.sib-blog *::after{ box-sizing: border-box; margin: 0; padding: 0; }.sib-blog{ font-size: 16px; }.sib-blog{\n      font-family: 'Inter', ui-sans-serif, system-ui, sans-serif;\n      background: #12121a; color: #eef4f8; min-height: 100vh;\n    }.sib-blog{\n      --bg-card: #1A1A23; --bg-input: #14141c;\n      --border: rgba(255,255,255,0.08); --border-hover: rgba(255,255,255,0.18);\n      --text-secondary: #9fb0bd; --text-tertiary: #6b7d8a;\n      --accent: #8bd3ff; --accent-hover: #66c2ff;\n      --danger: #f87171; --success: #4ade80; --warning: #fbbf24;\n      --radius: 8px;\n    }.sib-blog .header{\n      background: #0d0d14; border-bottom: 1px solid var(--border);\n      position: sticky; top: 0; z-index: 100;\n    }.sib-blog .header-inner{\n      max-width: 1280px; margin: 0 auto; padding: 0 24px; height: 56px;\n      display: flex; align-items: center; justify-content: space-between;\n    }.sib-blog .header-brand{ font-weight: 700; font-size: 1rem; color: var(--accent); text-decoration: none; }.sib-blog .header-user{ font-size: 0.8125rem; color: var(--text-secondary); }.sib-blog .container{ max-width: 1280px; margin: 0 auto; padding: 24px; }.sib-blog .tabs{ display: flex; gap: 2px; margin-bottom: 20px; border-bottom: 1px solid var(--border); }.sib-blog .tab-btn{\n      padding: 10px 20px; background: none; border: none; color: var(--text-secondary);\n      cursor: pointer; font-weight: 500; font-size: 0.85rem; border-bottom: 2px solid transparent;\n      transition: all .2s;\n    }.sib-blog .tab-btn:hover{ color: #eef4f8; }.sib-blog .tab-btn.active{ color: var(--accent); border-bottom-color: var(--accent); }.sib-blog .tab-content{ display: none; }.sib-blog .tab-content.active{ display: block; }.sib-blog .card{\n      background: var(--bg-card); border: 1px solid var(--border);\n      border-radius: var(--radius); padding: 20px; margin-bottom: 16px;\n    }.sib-blog .card h2{ font-size: 1.1rem; font-weight: 700; margin-bottom: 4px; }.sib-blog .card .sub{ font-size: 0.8rem; color: var(--text-secondary); margin-bottom: 16px; }.sib-blog button{\n      padding: 8px 16px; border-radius: var(--radius); border: none; cursor: pointer;\n      font-size: 0.85rem; font-weight: 600; transition: all .2s;\n    }.sib-blog .btn-primary{ background: var(--accent); color: #12121a; }.sib-blog .btn-primary:hover{ background: var(--accent-hover); }.sib-blog .btn-danger{ background: var(--danger); color: #fff; }.sib-blog .btn-danger:hover{ opacity: .9; }.sib-blog .btn-sm{ padding: 5px 12px; font-size: 0.78rem; }.sib-blog .stats-row{ display: grid; grid-template-columns: repeat(auto-fill, minmax(160px, 1fr)); gap: 12px; margin-bottom: 20px; }.sib-blog .stat-card{ background: var(--bg-card); border: 1px solid var(--border); border-radius: var(--radius); padding: 16px; text-align: center; }.sib-blog .stat-card .num{ font-size: 1.8rem; font-weight: 800; }.sib-blog .stat-card .label{ font-size: 0.75rem; color: var(--text-secondary); margin-top: 4px; }.sib-blog .stat-card.high .num{ color: var(--danger); }.sib-blog .stat-card.med .num{ color: var(--warning); }.sib-blog .stat-card.low .num{ color: var(--success); }.sib-blog table{ width: 100%; border-collapse: collapse; font-size: 0.85rem; }.sib-blog th{ text-align: left; padding: 10px 8px; border-bottom: 1px solid var(--border); color: var(--text-tertiary); font-weight: 600; font-size: 0.75rem; text-transform: uppercase; }.sib-blog td{ padding: 10px 8px; border-bottom: 1px solid rgba(255,255,255,0.04); }.sib-blog tr:hover{ background: rgba(255,255,255,0.02); }.sib-blog .badge{ display: inline-block; padding: 2px 8px; border-radius: 100px; font-size: 0.72rem; font-weight: 600; }.sib-blog .badge-high{ background: rgba(248,113,113,.15); color: var(--danger); }.sib-blog .badge-med{ background: rgba(251,191,36,.15); color: var(--warning); }.sib-blog .badge-low{ background: rgba(74,222,128,.15); color: var(--success); }.sib-blog .badge-rising{ background: rgba(74,222,128,.15); color: var(--success); }.sib-blog .badge-stable{ background: rgba(139,211,255,.15); color: var(--accent); }.sib-blog .badge-declining{ background: rgba(248,113,113,.15); color: var(--danger); }.sib-blog .toast{ position: fixed; bottom: 24px; right: 24px; padding: 12px 20px; border-radius: var(--radius); font-size: 0.85rem; z-index: 9999; animation: fadeIn .3s ease; font-weight: 500; }.sib-blog .toast.success{ background: var(--success); color: #12121a; }.sib-blog .toast.error{ background: var(--danger); color: #fff; }@keyframes fadeIn{ from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }.sib-blog .loading{ text-align: center; padding: 40px; color: var(--text-tertiary); }.sib-blog .empty{ text-align: center; padding: 30px; color: var(--text-tertiary); font-size: 0.9rem; }.sib-blog .form-row{ display: flex; gap: 8px; margin-bottom: 12px; align-items: center; }.sib-blog input,.sib-blog select,.sib-blog textarea{ background: var(--bg-input); border: 1px solid var(--border); border-radius: var(--radius); padding: 8px 12px; color: #eef4f8; font-size: 0.85rem; font-family: inherit; }.sib-blog input:focus,.sib-blog select:focus,.sib-blog textarea:focus{ outline: none; border-color: var(--accent); }.sib-blog .link-item{ display: flex; align-items: center; gap: 8px; padding: 6px 0; border-bottom: 1px solid rgba(255,255,255,0.04); font-size: 0.82rem; }.sib-blog .link-item:last-child{ border-bottom: none; }.sib-blog .schema-preview{ background: #0d0d14; border: 1px solid var(--border); border-radius: var(--radius); padding: 16px; font-family: monospace; font-size: 0.78rem; max-height: 400px; overflow: auto; white-space: pre-wrap; color: #9fb0bd; }\n  \n</style>\n<div class=\"sib-screen sib-blog\" style=\"max-width:1200px;margin:24px auto;padding:0 24px\">\n\n<div class=\"header\">\n  <div class=\"header-inner\">\n    <a href=\"#\" class=\"header-brand\">\ud83c\udf10 Blog Features \u2014 Multi-Directory Admin</a>\n    <span class=\"header-user\" id=\"user-info\"></span>\n  </div>\n</div>\n<div class=\"container\">\n  <div class=\"tabs\">\n    <button class=\"tab-btn active\" onclick=\"MDMod.blog.switchTab('decay')\">\ud83d\udcc9 Content Decay</button>\n    <button class=\"tab-btn\" onclick=\"MDMod.blog.switchTab('links')\">\ud83d\udd17 Internal Links</button>\n    <button class=\"tab-btn\" onclick=\"MDMod.blog.switchTab('aeo')\">\ud83d\udcca AEO Scoring</button>\n    <button class=\"tab-btn\" onclick=\"MDMod.blog.switchTab('schema')\">\ud83c\udfd7\ufe0f Schema Markup</button>\n    <button class=\"tab-btn\" onclick=\"MDMod.blog.switchTab('guardrails')\">\ud83d\udee1\ufe0f Guardrails</button>\n    <button class=\"tab-btn\" onclick=\"MDMod.blog.switchTab('facts')\">\ud83d\udccc Business facts</button>\n    <button class=\"tab-btn\" onclick=\"MDMod.blog.switchTab('search')\">\ud83d\udd0e Search Console & GA4</button>\n  </div>\n\n  <!-- DECAY TAB -->\n  <div id=\"tab-decay\" class=\"tab-content active\">\n    <div class=\"card\">\n      <h2>Content Decay Detection</h2>\n      <p class=\"sub\">Flag stale posts (>6 months without refresh) and prioritize content updates.</p>\n      <button class=\"btn-primary\" onclick=\"MDMod.blog.scanDecay()\">\ud83d\udd0d Scan All Posts</button>\n      <span style=\"margin-left:12px;font-size:.8rem;color:var(--text-secondary)\" id=\"decay-status\"></span>\n    </div>\n    <div class=\"stats-row\" id=\"decay-stats\" style=\"display:none\"></div>\n    <div class=\"card\" id=\"decay-table-card\" style=\"display:none\">\n      <h2>Decaying Posts</h2>\n      <table>\n        <thead><tr><th>Title</th><th>Last Refreshed</th><th>Views</th><th>Trend</th><th>Priority</th><th>Action</th></tr></thead>\n        <tbody id=\"decay-table-body\"></tbody>\n      </table>\n    </div>\n  </div>\n\n  <!-- INTERNAL LINKS TAB -->\n  <div id=\"tab-links\" class=\"tab-content\">\n    <div class=\"card\">\n      <h2>Internal Link Suggestions</h2>\n      <p class=\"sub\">Analyze content overlap and suggest internal links between posts.</p>\n      <button class=\"btn-primary\" onclick=\"MDMod.blog.getLinkSuggestions()\">\ud83d\udd0d Analyze Content</button>\n      <span style=\"margin-left:12px;font-size:.8rem;color:var(--text-secondary)\" id=\"links-status\"></span>\n    </div>\n    <div class=\"card\" id=\"links-table-card\" style=\"display:none\">\n      <h2>Suggestions</h2>\n      <table>\n        <thead><tr><th>From</th><th>Suggested Link To</th><th>Anchor</th><th>Match</th><th>Action</th></tr></thead>\n        <tbody id=\"links-table-body\"></tbody>\n      </table>\n    </div>\n  </div>\n\n  <!-- AEO TAB -->\n  <div id=\"tab-aeo\" class=\"tab-content\">\n    <div class=\"card\">\n      <h2>AEO (Answer Engine Optimization) Scoring</h2>\n      <p class=\"sub\">Score content for AI/voice search readiness based on structure, schema, and depth.</p>\n      <button class=\"btn-primary\" onclick=\"MDMod.blog.scanAllAeo()\">\ud83d\udcca Re-Scan All Posts</button>\n      <span style=\"margin-left:12px;font-size:.8rem;color:var(--text-secondary)\" id=\"aeo-status\"></span>\n    </div>\n    <div class=\"stats-row\" id=\"aeo-stats\" style=\"display:none\"></div>\n    <div class=\"card\" id=\"aeo-table-card\" style=\"display:none\">\n      <h2>AEO Scores</h2>\n      <table>\n        <thead><tr><th>Title</th><th>AEO Score</th><th>Schema</th><th>Traffic</th><th>Views</th><th>Action</th></tr></thead>\n        <tbody id=\"aeo-table-body\"></tbody>\n      </table>\n    </div>\n  </div>\n\n  <!-- SCHEMA TAB -->\n  <div id=\"tab-schema\" class=\"tab-content\">\n    <div class=\"card\">\n      <h2>Schema Markup Generation</h2>\n      <p class=\"sub\">Auto-generate schema.org JSON for blog posts (Article, FAQ, HowTo, etc.)</p>\n      <div class=\"form-row\">\n        <select id=\"schema-type\" style=\"width:200px\">\n          <option value=\"Article\">Article</option>\n          <option value=\"BlogPosting\">BlogPosting</option>\n          <option value=\"NewsArticle\">NewsArticle</option>\n          <option value=\"FAQPage\">FAQPage</option>\n          <option value=\"HowTo\">HowTo</option>\n        </select>\n        <button class=\"btn-primary\" onclick=\"MDMod.blog.generateAllSchema()\">Generate for All Posts</button>\n      </div>\n      <span style=\"font-size:.8rem;color:var(--text-secondary)\" id=\"schema-status\"></span>\n    </div>\n    <div class=\"card\" id=\"schema-preview-card\" style=\"display:none\">\n      <h2>Preview \u2014 Last Generated Schema</h2>\n      <div class=\"schema-preview\" id=\"schema-preview-content\"></div>\n    </div>\n  </div>\n</div>\n\n\n  <div id=\"tab-guardrails\" class=\"tab-content\">\n    <div class=\"card\">\n      <h2>Publishing guardrails</h2>\n      <p style=\"color:var(--text-secondary);font-size:.85rem\">Every draft is checked. Review is the default; auto-publish only ever publishes a post that passed, and never more than the daily cap.</p>\n      <label style=\"display:block;margin:10px 0\">Directory <select id=\"g-dir\" onchange=\"MDMod.blog.loadGuardrails()\"></select></label>\n      <label style=\"display:block;margin:10px 0\">Publish mode\n        <select id=\"g-mode\">\n          <option value=\"review\">Review first (default)</option>\n          <option value=\"auto\">Auto-publish posts that pass</option>\n        </select>\n      </label>\n      <label style=\"display:block;margin:10px 0\">Byline shown on every post\n        <input id=\"g-editorial\" type=\"text\" placeholder=\"ZaarHub Editorial Team\" style=\"width:260px\">\n        <span style=\"display:block;color:var(--text-secondary);font-size:.8rem\">The publishing credit and the author in structured data. Leave blank to use \"&lt;brand&gt; Editorial Team\".</span>\n      </label>\n      <label style=\"display:block;margin:10px 0\">Auto-publish daily cap <input id=\"g-cap\" type=\"number\" min=\"0\" max=\"50\" style=\"width:80px\"></label>\n      <label style=\"display:block;margin:10px 0\">Minimum quality score <input id=\"g-min\" type=\"number\" min=\"0\" max=\"100\" style=\"width:80px\"></label>\n      <label style=\"display:block;margin:10px 0\"><input id=\"g-ai\" type=\"checkbox\"> Add an AI-assistance note to published posts</label>\n      <label style=\"display:block;margin:10px 0\">Plagiarism checker\n        <select id=\"g-plag\">\n          <option value=\"\">Not connected</option>\n          <option value=\"winston\">Winston AI</option>\n          <option value=\"copyleaks\">Copyleaks</option>\n          <option value=\"originality\">Originality.ai</option>\n          <option value=\"plagiarismcheck\">PlagiarismCheck.org</option>\n          <option value=\"copyscape\">Copyscape</option>\n        </select>\n      </label>\n      <label style=\"display:block;margin:10px 0\">Hold over <input id=\"g-hold\" type=\"number\" min=\"1\" max=\"100\" style=\"width:70px\">% matching</label>\n      <label style=\"display:block;margin:10px 0\">Block over <input id=\"g-block\" type=\"number\" min=\"1\" max=\"100\" style=\"width:70px\">% matching</label>\n      <button class=\"btn-primary\" onclick=\"MDMod.blog.saveGuardrails()\">Save settings</button>\n      <span style=\"margin-left:12px;font-size:.8rem;color:var(--text-secondary)\" id=\"g-status\"></span>\n    </div>\n    <div class=\"card\">\n      <h2>Review queue</h2>\n      <table><thead><tr><th>Post</th><th>Outcome</th><th>Score</th><th></th></tr></thead>\n      <tbody id=\"g-queue\"><tr><td colspan=\"4\" style=\"color:var(--text-secondary)\">Nothing held.</td></tr></tbody></table>\n    </div>\n  </div>\n\n\n  <div id=\"tab-facts\" class=\"tab-content\">\n    <div class=\"card\">\n      <h2>Business facts</h2>\n      <p style=\"color:var(--text-secondary);font-size:.85rem\">Real details drafting must use \u2014 services, areas served, prices, jobs done, owner quotes, credentials. Two or more go into every draft, and the quality score checks they were used.</p>\n      <label style=\"display:block;margin:10px 0\">Directory <select id=\"f-dir\" onchange=\"MDMod.blog.loadFacts()\"></select></label>\n      <label style=\"display:block;margin:10px 0\">Kind\n        <select id=\"f-kind\">\n          <option value=\"service\">Service</option>\n          <option value=\"area\">Area served</option>\n          <option value=\"price\">Price / rate</option>\n          <option value=\"job\">Real job</option>\n          <option value=\"quote\">Owner quote</option>\n          <option value=\"credential\">Credential / licence</option>\n          <option value=\"differentiator\">What makes them different</option>\n          <option value=\"photo\">Photo note</option>\n        </select>\n      </label>\n      <label style=\"display:block;margin:10px 0\">Fact<br><textarea id=\"f-content\" rows=\"3\" style=\"width:100%;max-width:620px\" placeholder=\"e.g. Emergency call-outs within 60 minutes across Apopka and Altamonte Springs\"></textarea></label>\n      <label style=\"display:block;margin:10px 0\">Source (optional) <input id=\"f-source\" style=\"width:320px\" placeholder=\"owner interview, invoice, Google profile\u2026\"></label>\n      <button class=\"btn-primary\" onclick=\"MDMod.blog.addFact()\">Add fact</button>\n      <span style=\"margin-left:12px;font-size:.8rem;color:var(--text-secondary)\" id=\"f-status\"></span>\n    </div>\n    <div class=\"card\">\n      <h2>Recorded facts</h2>\n      <table><thead><tr><th>Kind</th><th>Fact</th><th></th></tr></thead>\n      <tbody id=\"f-list\"><tr><td colspan=\"3\" style=\"color:var(--text-secondary)\">None yet.</td></tr></tbody></table>\n    </div>\n  </div>\n\n\n  <div id=\"tab-search\" class=\"tab-content\">\n    <div class=\"card\">\n      <h2>Connect Search Console + GA4</h2>\n      <p style=\"color:var(--text-secondary);font-size:.85rem\">One connection per city. Credentials are encrypted and tested before they are stored. Search Console gives real queries, positions and decay; GA4 gives real traffic.</p>\n      <label style=\"display:block;margin:8px 0\">Directory <select id=\"s-dir\" onchange=\"MDMod.blog.loadSearchStatus()\"></select></label>\n      <label style=\"display:block;margin:8px 0\">Search Console property <input id=\"s-site\" style=\"width:320px\" placeholder=\"sc-domain:zaarhub.com\"></label>\n      <label style=\"display:block;margin:8px 0\">GA4 property id (optional) <input id=\"s-ga4\" style=\"width:160px\" placeholder=\"123456789\"></label>\n      <label style=\"display:block;margin:8px 0\">OAuth client id <input id=\"s-cid\" style=\"width:420px\"></label>\n      <label style=\"display:block;margin:8px 0\">OAuth client secret <input id=\"s-secret\" type=\"password\" style=\"width:320px\"></label>\n      <label style=\"display:block;margin:8px 0\">Refresh token <input id=\"s-refresh\" type=\"password\" style=\"width:420px\"></label>\n      <button class=\"btn-primary\" onclick=\"MDMod.blog.connectSearch()\">Connect</button>\n      <button class=\"btn-secondary\" onclick=\"MDMod.blog.syncSearch()\">Sync now</button>\n      <span style=\"margin-left:12px;font-size:.8rem;color:var(--text-secondary)\" id=\"s-status\"></span>\n    </div>\n    <div class=\"card\">\n      <h2>What the data says</h2>\n      <div id=\"s-summary\" style=\"font-size:.85rem;color:var(--text-secondary)\">Connect and sync to see queries, opportunities and traffic.</div>\n    </div>\n  </div>\n\n\n\n\n\n</div>", 'tail');
/* Module: blog */

/* folded from blog-features-admin.html */
(function(){

const API = '/api/v1';
let token = '';

// Try to get token from localStorage (set by the admin panel at /admin-panel)
try { token = localStorage.getItem('md_admin_token') || ''; } catch(e) {}

document.getElementById('user-info').textContent = token ? '🔑 Authenticated' : '⚠️ Not logged in';

async function api(method, path, body) {
  const opts = { method, headers: {} };
  if (token) opts.headers['Authorization'] = 'Bearer ' + token;
  if (body) {
    opts.headers['Content-Type'] = 'application/json';
    opts.body = JSON.stringify(body);
  }
  const res = await fetch(API + path, opts);
  if (!res.ok) {
    const err = await res.json().catch(() => ({ message: res.statusText }));
    throw new Error(err.message || err.error || 'Request failed');
  }
  return res.json();
}

function toast(msg, type) {
  const t = document.createElement('div');
  t.className = 'toast ' + type;
  t.textContent = msg;
  document.body.appendChild(t);
  setTimeout(() => t.remove(), 3000);
}

function switchTab(name) {
  document.querySelectorAll('.tab-content').forEach(el => el.classList.remove('active'));
  document.querySelectorAll('.tab-btn').forEach(el => el.classList.remove('active'));
  document.getElementById('tab-' + name).classList.add('active');
  event.target.classList.add('active');
  if (name === 'decay' && !document.getElementById('decay-stats').style.display || document.getElementById('decay-stats').style.display === 'none') {
    scanDecay();
  } else if (name === 'aeo') {
    loadAeoReport();
  } else if (name === 'guardrails') {
    loadGuardrails();
  } else if (name === 'facts') {
    loadFacts();
  } else if (name === 'search') {
    loadSearchStatus();
  } else if (name === 'community') {
    loadCommunity();
  } else if (name === 'posts') {
    loadPosts(); loadScheduled(); loadPostsDirs();
  }
}




// ── SEARCH CONSOLE + GA4 ──
async function loadSearchDirs() {
  const sel = document.getElementById('s-dir');
  if (sel.options.length) return;
  try {
    const data = await apiFetch('GET', '/directories');
    const list = Array.isArray(data) ? data : (data.directories || data.items || data.data || []);
    sel.innerHTML = list.map(d => `<option value="${d.id}">${d.name || d.slug}</option>`).join('');
  } catch (e) {}
}

async function loadSearchStatus() {
  await loadSearchDirs();
  const id = document.getElementById('s-dir').value;
  if (!id) return;
  try {
    const st = await apiFetch('GET', `/admin/directories/${id}/search-insights`);
    document.getElementById('s-status').textContent = st.connected
      ? `connected to ${st.site_url} · ${st.query_rows} query rows · last sync ${st.last_sync_at || 'never'}`
      : 'not connected';
    if (st.connected) loadSearchSummary();
  } catch (e) { document.getElementById('s-status').textContent = e.message; }
}

async function connectSearch() {
  const id = document.getElementById('s-dir').value;
  const body = {
    site_url: document.getElementById('s-site').value.trim(),
    ga4_property_id: document.getElementById('s-ga4').value.trim() || null,
    client_id: document.getElementById('s-cid').value.trim(),
    client_secret: document.getElementById('s-secret').value,
    refresh_token: document.getElementById('s-refresh').value,
  };
  if (!body.site_url || !body.client_id || !body.client_secret || !body.refresh_token) {
    document.getElementById('s-status').textContent = 'Fill in the property, client id, secret and refresh token.';
    return;
  }
  try {
    const r = await apiFetch('POST', `/admin/directories/${id}/search-insights/connect`, body);
    document.getElementById('s-status').textContent = 'connected — property access: ' + (r.property_access && r.property_access.ok ? 'yes' : JSON.stringify(r.property_access));
    document.getElementById('s-secret').value = '';
    document.getElementById('s-refresh').value = '';
    loadSearchStatus();
  } catch (e) { document.getElementById('s-status').textContent = e.message; }
}

async function syncSearch() {
  const id = document.getElementById('s-dir').value;
  if (!id) return;
  document.getElementById('s-status').textContent = 'syncing…';
  try {
    const r = await apiFetch('POST', `/admin/directories/${id}/search-insights/sync?days=28`);
    document.getElementById('s-status').textContent = `synced: ${r.gsc_rows} query rows, ${r.ga4_rows} GA4 rows, ${r.opportunities_queued} queued, ${r.posts_flagged_for_refresh} flagged` + (r.errors && r.errors.length ? ' — ' + r.errors.join(' | ') : '');
    loadSearchSummary();
  } catch (e) { document.getElementById('s-status').textContent = e.message; }
}

async function loadSearchSummary() {
  const id = document.getElementById('s-dir').value;
  if (!id) return;
  try {
    const s = await apiFetch('GET', `/admin/directories/${id}/search-insights/summary`);
    const q = (s.top_queries || []).slice(0, 8).map(x => `<li>${x.query} — ${x.clicks} clicks, pos ${Number(x.position).toFixed(1)}</li>`).join('');
    const o = (s.opportunities || []).slice(0, 8).map(x => `<li>${x.query} — pos ${Number(x.position).toFixed(1)}, ${x.impressions} impressions</li>`).join('');
    const t = (s.top_pages_by_sessions || []).slice(0, 8).map(x => `<li>${x.page} — ${x.sessions} sessions</li>`).join('');
    document.getElementById('s-summary').innerHTML =
      `<h3>Top queries (28d)</h3><ul>${q || '<li>none yet</li>'}</ul>` +
      `<h3>Opportunities (position 8-20)</h3><ul>${o || '<li>none yet</li>'}</ul>` +
      `<h3>Top pages by sessions</h3><ul>${t || '<li>none yet</li>'}</ul>`;
  } catch (e) {}
}

// ── BUSINESS FACTS ──
async function loadFactDirs() {
  const sel = document.getElementById('f-dir');
  if (sel.options.length) return;
  try {
    const data = await apiFetch('GET', '/directories');
    const list = Array.isArray(data) ? data : (data.directories || data.items || data.data || []);
    sel.innerHTML = list.map(d => `<option value="${d.id}">${d.name || d.slug}</option>`).join('');
  } catch (e) {}
}

async function loadFacts() {
  await loadFactDirs();
  const id = document.getElementById('f-dir').value;
  if (!id) return;
  const body = document.getElementById('f-list');
  try {
    const r = await apiFetch('GET', `/admin/directories/${id}/business-facts`);
    if (!r.items || !r.items.length) {
      body.innerHTML = '<tr><td colspan="3" style="color:var(--text-secondary)">None yet.</td></tr>';
      return;
    }
    body.innerHTML = r.items.map(f => `<tr>
      <td>${f.kind}</td><td>${(f.content || '').slice(0, 110)}</td>
      <td><button class="btn-secondary" onclick="editFact('${f.id}','${encodeURIComponent(f.kind || '').replace(/'/g, "\\'")}','${encodeURIComponent(f.content || '').replace(/'/g, "\\'")}')">Edit</button>
      <button class="btn-secondary" onclick="deleteFact('${f.id}')">Delete</button></td></tr>`).join('');
  } catch (e) { body.innerHTML = `<tr><td colspan="3">${e.message}</td></tr>`; }
}

async function addFact() {
  const id = document.getElementById('f-dir').value;
  const content = document.getElementById('f-content').value.trim();
  if (!id || content.length < 8) { document.getElementById('f-status').textContent = 'Write the fact first.'; return; }
  try {
    await apiFetch('POST', `/admin/directories/${id}/business-facts`, {
      kind: document.getElementById('f-kind').value,
      content,
      source: document.getElementById('f-source').value.trim() || null,
    });
    document.getElementById('f-content').value = '';
    document.getElementById('f-source').value = '';
    document.getElementById('f-status').textContent = 'Added';
    loadFacts();
  } catch (e) { document.getElementById('f-status').textContent = e.message; }
}

async function deleteFact(fid) {
  try { await apiFetch('DELETE', `/admin/business-facts/${fid}`); loadFacts(); }
  catch (e) { toast(e.message, 'error'); }
}

// ── GUARDRAILS ──
async function loadDirs() {
  const sel = document.getElementById('g-dir');
  if (sel.options.length) return;
  try {
    const data = await apiFetch('GET', '/directories');
    const list = Array.isArray(data) ? data : (data.directories || data.items || data.data || []);
    sel.innerHTML = list.map(d => `<option value="${d.id}">${d.name || d.slug}</option>`).join('');
  } catch (e) { /* the panel opens without a directory list */ }
}

async function loadGuardrails() {
  await loadDirs();
  const id = document.getElementById('g-dir').value;
  if (!id) return;
  try {
    const s = await apiFetch('GET', `/admin/directories/${id}/blog-guardrails`);
    document.getElementById('g-mode').value = s.publish_mode;
    document.getElementById('g-cap').value = s.auto_publish_daily_cap;
    document.getElementById('g-min').value = s.min_quality_score;
    document.getElementById('g-ai').checked = !!s.ai_disclosure;
    document.getElementById('g-editorial').value = s.editorial_name || '';
    const gs = s.guardrail_settings || {};
    document.getElementById('g-plag').value = gs.plagiarism_provider || '';
    document.getElementById('g-hold').value = gs.plagiarism_hold_pct ?? 5;
    document.getElementById('g-block').value = gs.plagiarism_block_pct ?? 15;
    document.getElementById('g-status').textContent = '';
  } catch (e) { document.getElementById('g-status').textContent = e.message; }
  loadQueue();
}

async function saveGuardrails() {
  const id = document.getElementById('g-dir').value;
  if (!id) return;
  try {
    await apiFetch('PUT', `/admin/directories/${id}/blog-guardrails`, {
      publish_mode: document.getElementById('g-mode').value,
      auto_publish_daily_cap: Number(document.getElementById('g-cap').value),
      min_quality_score: Number(document.getElementById('g-min').value),
      ai_disclosure: document.getElementById('g-ai').checked,
      editorial_name: document.getElementById('g-editorial').value,
      guardrail_settings: {
        plagiarism_provider: document.getElementById('g-plag').value,
        plagiarism_hold_pct: Number(document.getElementById('g-hold').value),
        plagiarism_block_pct: Number(document.getElementById('g-block').value),
      },
    });
    document.getElementById('g-status').textContent = 'Saved';
    toast('Guardrail settings saved', 'success');
  } catch (e) { document.getElementById('g-status').textContent = e.message; }
}

async function loadQueue() {
  const id = document.getElementById('g-dir').value;
  if (!id) return;
  const body = document.getElementById('g-queue');
  try {
    const q = await apiFetch('GET', `/admin/blog/review-queue?directory_id=${id}`);
    if (!q.items || !q.items.length) {
      body.innerHTML = '<tr><td colspan="4" style="color:var(--text-secondary)">Nothing held.</td></tr>';
      return;
    }
    body.innerHTML = q.items.map(i => `<tr>
      <td>${(i.title || '(untitled)').slice(0, 70)}</td>
      <td>${i.outcome}</td><td>${i.quality_score ?? ''}</td>
      <td><button class="btn-primary" onclick="reviewPost('${i.id}','approve')">Approve</button>
          <button class="btn-secondary" onclick="reviewPost('${i.id}','reject')">Reject</button></td></tr>`).join('');
  } catch (e) {
    body.innerHTML = `<tr><td colspan="4">${e.message}</td></tr>`;
  }
}

async function reviewPost(id, decision) {
  try {
    await apiFetch('POST', `/blog-posts/${id}/review`, { decision });
    toast(decision === 'approve' ? 'Approved' : 'Sent back to draft', 'success');
    loadQueue();
  } catch (e) { toast(e.message, 'error'); }
}

// ── DECAY ──
async function scanDecay() {
  document.getElementById('decay-status').textContent = 'Scanning...';
  try {
    const data = await apiFetch('POST', '/blog/decay/scan');
    renderDecay(data);
    document.getElementById('decay-status').textContent = '✅ Done';
    toast('Scanned ' + data.total_posts + ' posts', 'success');
  } catch(e) {
    document.getElementById('decay-status').textContent = '❌ ' + e.message;
    toast(e.message, 'error');
  }
}

function renderDecay(data) {
  const stats = document.getElementById('decay-stats');
  stats.style.display = 'grid';
  stats.innerHTML = `
    <div class="stat-card"><div class="num">${data.total_posts}</div><div class="label">Total Posts</div></div>
    <div class="stat-card high"><div class="num">${data.decayed_posts}</div><div class="label">Decayed</div></div>
    <div class="stat-card high"><div class="num">${data.high_priority}</div><div class="label">High Priority</div></div>
    <div class="stat-card med"><div class="num">${data.medium_priority}</div><div class="label">Medium</div></div>
    <div class="stat-card low"><div class="num">${data.low_priority}</div><div class="label">Low Priority</div></div>
  `;

  const card = document.getElementById('decay-table-card');
  card.style.display = 'block';
  const tbody = document.getElementById('decay-table-body');
  tbody.innerHTML = data.posts.map(p => `
    <tr>
      <td>${esc(p.title)}</td>
      <td>${p.days_since_refresh != null ? p.days_since_refresh + 'd ago' : 'Never'}</td>
      <td>${p.page_views}</td>
      <td><span class="badge badge-${p.traffic_trend||'stable'}">${p.traffic_trend||'stable'}</span></td>
      <td><span class="badge badge-${p.refresh_priority||'low'}">${p.refresh_priority||'low'}</span></td>
      <td><button class="btn-sm btn-primary" onclick="refreshPost('${p.id}')">Refresh</button></td>
    </tr>
  `).join('');
}

async function refreshPost(id) {
  try {
    await apiFetch('POST', '/blog/decay/refresh/' + id);
    toast('Post refreshed', 'success');
    scanDecay();
  } catch(e) { toast(e.message, 'error'); }
}

// ── INTERNAL LINKS ──
async function getLinkSuggestions() {
  document.getElementById('links-status').textContent = 'Analyzing...';
  try {
    const data = await apiFetch('GET', '/blog/internal-links/suggestions');
    renderLinks(data);
    document.getElementById('links-status').textContent = '✅ ' + data.total_suggestions + ' suggestions found';
    toast(data.total_suggestions + ' suggestions', 'success');
  } catch(e) {
    document.getElementById('links-status').textContent = '❌ ' + e.message;
    toast(e.message, 'error');
  }
}

function renderLinks(data) {
  const card = document.getElementById('links-table-card');
  card.style.display = 'block';
  const tbody = document.getElementById('links-table-body');
  tbody.innerHTML = data.suggestions.map(s => `
    <tr>
      <td>${esc(s.source_title)}</td>
      <td>${esc(s.target_title)}</td>
      <td><code>${esc(s.anchor_text)}</code></td>
      <td>${s.match_type}</td>
      <td><button class="btn-sm btn-primary" onclick="addLink('${s.source_post_id}','${s.target_post_id}','${esc(s.anchor_text)}')">Add Link</button></td>
    </tr>
  `).join('');
}

async function addLink(source, target, anchor) {
  try {
    await apiFetch('POST', '/blog/internal-links/add', { source_post_id: source, target_post_id: target, anchor_text: anchor });
    toast('Link added', 'success');
  } catch(e) { toast(e.message, 'error'); }
}

// ── AEO ──
async function loadAeoReport() {
  document.getElementById('aeo-status').textContent = 'Loading...';
  try {
    const data = await apiFetch('GET', '/blog/aeo/report');
    renderAeo(data);
    document.getElementById('aeo-status').textContent = '';
  } catch(e) {
    document.getElementById('aeo-status').textContent = '❌ ' + e.message;
  }
}

async function scanAllAeo() {
  document.getElementById('aeo-status').textContent = 'Scoring all posts...';
  try {
    const data = await apiFetch('POST', '/blog/aeo/scan-all');
    renderAeo(data.summary);
    document.getElementById('aeo-status').textContent = '✅ Scored ' + data.scored + ' posts';
    toast('Scored ' + data.scored + ' posts', 'success');
  } catch(e) {
    document.getElementById('aeo-status').textContent = '❌ ' + e.message;
    toast(e.message, 'error');
  }
}

function renderAeo(data) {
  const stats = document.getElementById('aeo-stats');
  stats.style.display = 'grid';
  stats.innerHTML = `
    <div class="stat-card"><div class="num">${Math.round(data.average_score)}</div><div class="label">Avg AEO Score</div></div>
    <div class="stat-card low"><div class="num">${data.high_aeo_count}</div><div class="label">High (80-100)</div></div>
    <div class="stat-card med"><div class="num">${data.medium_aeo_count}</div><div class="label">Medium (50-79)</div></div>
    <div class="stat-card high"><div class="num">${data.low_aeo_count}</div><div class="label">Low (0-49)</div></div>
  `;

  const card = document.getElementById('aeo-table-card');
  card.style.display = 'block';
  const tbody = document.getElementById('aeo-table-body');
  tbody.innerHTML = data.posts.map(p => {
    const scoreBadge = p.aeo_score >= 80 ? 'low' : p.aeo_score >= 50 ? 'med' : 'high';
    return `<tr>
      <td>${esc(p.title)}</td>
      <td><span class="badge badge-${scoreBadge}">${p.aeo_score}</span></td>
      <td>${p.schema_type||'None'}</td>
      <td><span class="badge badge-${p.traffic_trend||'stable'}">${p.traffic_trend||'stable'}</span></td>
      <td>${p.page_views}</td>
      <td><button class="btn-sm btn-primary" onclick="scorePost('${p.id}')">Re-score</button></td>
    </tr>`;
  }).join('');
}

async function scorePost(id) {
  try {
    const data = await apiFetch('POST', '/blog/aeo/score/' + id);
    toast('Scored: ' + data.aeo_score + '/100', 'success');
    loadAeoReport();
  } catch(e) { toast(e.message, 'error'); }
}

// ── SCHEMA ──
async function generateAllSchema() {
  const schemaType = document.getElementById('schema-type').value;
  document.getElementById('schema-status').textContent = 'Generating...';
  try {
    const data = await apiFetch('POST', '/blog/schema/generate-all', { schema_type: schemaType });
    document.getElementById('schema-status').textContent = '✅ Generated for ' + data.generated + ' posts';
    toast('Schema generated for ' + data.generated + ' posts', 'success');
  } catch(e) {
    document.getElementById('schema-status').textContent = '❌ ' + e.message;
    toast(e.message, 'error');
  }
}

async function editFact(id, encKind, encContent) {
  const kind = decodeURIComponent(encKind || '');
  const current = decodeURIComponent(encContent || '');
  const content = prompt('Edit this fact (at least 8 characters):', current);
  if (content === null) return;
  if (content.trim().length < 8) { toast('A fact needs at least 8 characters', 'error'); return; }
  try {
    await apiFetch('PUT', '/admin/business-facts/' + id, { kind: kind || 'service', content: content.trim() });
    toast('Fact updated', 'success');
    loadFacts();
  } catch (e) { toast(e.message, 'error'); }
}

async function removeLink(source, target) {
  if (!confirm('Remove this internal link from the post?')) return;
  try {
    await apiFetch('DELETE', '/blog/internal-links/' + source + '/' + target);
    toast('Link removed', 'success');
  } catch (e) { toast(e.message, 'error'); }
}

// ── COMMUNITY POSTS (t_3d52de1a) ──
// /community/posts lists PUBLISHED community posts publicly; /community/posts/:id is the
// authenticated record (title, body, status) and had no caller anywhere. Read-only here: the
// operator opens a post to read exactly what visitors see.
async function loadCommunity() {
  const box = document.getElementById('community-list');
  if (!box) return;
  box.innerHTML = '<div class="loading">Loading community posts…</div>';
  try {
    const rows = await apiGet('/community/posts');
    const list = Array.isArray(rows) ? rows : ((rows && rows.posts) || []);
    if (!list.length) { box.innerHTML = '<div class="empty">No published community posts yet.</div>'; return; }
    box.innerHTML = '<table><thead><tr><th>Title</th><th>Published</th><th></th></tr></thead><tbody>' +
      list.map(p => '<tr><td>' + esc(p.title || '') + '</td><td>' + esc(String(p.created_at || '').slice(0, 10)) +
        '</td><td><button class="btn-sm btn-primary" onclick="openCommunityPost(\'' + p.id + '\')">Open</button></td></tr>').join('') +
      '</tbody></table><div id="community-detail" style="margin-top:12px"></div>';
  } catch (e) { box.innerHTML = '<div class="empty">Could not load community posts: ' + esc(e.message) + '</div>'; }
}

async function openCommunityPost(id) {
  const box = document.getElementById('community-detail');
  if (!box) return;
  box.innerHTML = 'Loading…';
  try {
    const p = await apiGet('/community/posts/' + id);
    box.innerHTML = '<div class="card"><h2>' + esc(p.title || '') + '</h2>' +
      '<p class="sub">status: ' + esc(p.status || '—') + ' · ' + esc(String(p.updated_at || p.created_at || '').slice(0, 19)) + '</p>' +
      '<div style="white-space:pre-wrap;font-size:.86rem">' + esc(p.content || p.excerpt || '') + '</div></div>';
  } catch (e) { box.innerHTML = '<div class="empty">Could not open the post: ' + esc(e.message) + '</div>'; }
}

function initExtraCards() {
  // Remove-an-existing-link card at the top of the Internal Links tab.
  const linksTab = document.getElementById('tab-links');
  if (linksTab && !document.getElementById('remove-link-card')) {
    const card = document.createElement('div');
    card.className = 'card';
    card.id = 'remove-link-card';
    card.innerHTML = '<h2>Remove an existing link</h2>' +
      '<p class="sub">Pick the post that carries the link and the post it points at, then remove it. Existing links are stored on the source post.</p>' +
      '<div class="form-row"><select id="rl-source" style="min-width:260px"></select>' +
      '<span>→</span><select id="rl-target" style="min-width:260px"></select>' +
      '<button class="btn-primary" onclick="doRemoveLink()">Remove link</button></div>' +
      '<span style="font-size:.8rem;color:var(--text-secondary)" id="rl-status"></span>';
    linksTab.insertBefore(card, linksTab.firstChild);
    apiGet('/blog/aeo/report').then(d => {
      const posts = (d && d.posts) || [];
      const opts = '<option value="">— pick a post —</option>' +
        posts.map(p => '<option value="' + p.id + '">' + esc(p.title || p.id) + '</option>').join('');
      const s = document.getElementById('rl-source'); if (s) s.innerHTML = opts;
      const t = document.getElementById('rl-target'); if (t) t.innerHTML = opts;
    }).catch(() => {});
  }
  // Community tab — its own screen, because the route is its own backend family.
  const tabs = document.querySelector('.sib-blog .tabs');
  const container = document.querySelector('.sib-blog .container');
  if (tabs && container && !document.getElementById('tab-community')) {
    const btn = document.createElement('button');
    btn.className = 'tab-btn';
    btn.textContent = '🗣️ Community posts';
    btn.setAttribute('onclick', "MDMod.blog.switchTab('community')");
    tabs.appendChild(btn);
    const div = document.createElement('div');
    div.className = 'tab-content';
    div.id = 'tab-community';
    div.innerHTML = '<div class="card"><h2>Community posts</h2>' +
      '<p class="sub">Published posts from the community feed. Open one to read exactly what a visitor sees — the operator never edits a community post here.</p>' +
      '<div id="community-list"></div></div>';
    container.appendChild(div);
  }
  // Posts tab — list / scheduled / edit / AI draft (previously-unwired blog routes).
  if (tabs && container && !document.getElementById('tab-posts')) {
    const btn = document.createElement('button');
    btn.className = 'tab-btn';
    btn.textContent = '📝 Posts';
    btn.setAttribute('onclick', "MDMod.blog.switchTab('posts')");
    tabs.appendChild(btn);
    const div = document.createElement('div');
    div.className = 'tab-content';
    div.id = 'tab-posts';
    div.innerHTML =
      '<div class="card"><h2>All posts</h2><p class="sub">Every blog post (extended fields).</p>' +
      '<button class="btn-primary" onclick="MDMod.blog.loadPosts()">Reload</button>' +
      '<div id="posts-list"></div></div>' +
      '<div class="card"><h2>Scheduled</h2><div id="posts-scheduled"></div></div>' +
      '<div class="card"><h2>Edit post</h2>' +
      '<input id="post-id" placeholder="post id" style="width:100%;margin-bottom:6px">' +
      '<input id="post-title" placeholder="title" style="width:100%;margin-bottom:6px">' +
      '<textarea id="post-content" placeholder="content" style="width:100%;min-height:140px;margin-bottom:6px"></textarea>' +
      '<input id="post-category" placeholder="category" style="width:100%;margin-bottom:6px">' +
      '<button class="btn-primary" onclick="MDMod.blog.savePost()">Save post</button></div>' +
      '<div class="card"><h2>AI draft</h2><p class="sub">Generate a draft prompt for a post in one directory.</p>' +
      '<select id="posts-dir" style="width:100%;margin-bottom:6px"></select>' +
      '<input id="draft-title" placeholder="title" style="width:100%;margin-bottom:6px">' +
      '<input id="draft-keyword" placeholder="target keyword (optional)" style="width:100%;margin-bottom:6px">' +
      '<button class="btn-primary" onclick="MDMod.blog.aiDraft()">Generate draft</button>' +
      '<div id="draft-out" style="margin-top:8px"></div></div>';
    container.appendChild(div);
  }
}

async function doRemoveLink() {
  const s = document.getElementById('rl-source');
  const t = document.getElementById('rl-target');
  const st = document.getElementById('rl-status');
  if (!s || !t) return;
  if (!s.value || !t.value) { if (st) st.textContent = 'Pick both posts first.'; return; }
  if (s.value === t.value) { if (st) st.textContent = 'Source and target must differ.'; return; }
  await removeLink(s.value, t.value);
  if (st) st.textContent = 'Request sent.';
}

function esc(s) { return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;'); }

function renderPostRows(posts, scheduled) {
  if (!posts || !posts.length) return '<p style="color:var(--text-secondary)">none</p>';
  return '<table style="width:100%;font-size:.8rem;border-collapse:collapse"><thead><tr style="text-align:left;color:var(--text-secondary)"><th>Title</th><th>Slug</th><th>Status</th><th>Category</th><th>At</th><th></th></tr></thead><tbody>' +
    posts.map(function (p) {
      return '<tr style="border-top:1px solid var(--border)"><td>' + esc(p.title) + '</td><td>' + esc(p.slug) + '</td><td>' + (p.published ? 'published' : 'draft') + '</td><td>' + esc(p.blog_category) + '</td><td>' + esc(scheduled ? (p.scheduled_at || '') : (p.created_at || '')) + '</td>' +
        '<td><button class="btn-primary" onclick="MDMod.blog.fillPost(\'' + p.id + '\')">Edit</button></td></tr>';
    }).join('') + '</tbody></table>';
}

async function loadPosts() {
  try {
    const posts = await apiFetch('GET', '/blog-posts/ext');
    const list = Array.isArray(posts) ? posts : [];
    document.getElementById('posts-list').innerHTML = renderPostRows(list, false);
  } catch (e) { document.getElementById('posts-list').innerHTML = '<p style="color:var(--danger)">' + esc(e.message) + '</p>'; }
}

async function loadScheduled() {
  try {
    const posts = await apiFetch('GET', '/blog-posts/scheduled');
    const list = Array.isArray(posts) ? posts : [];
    document.getElementById('posts-scheduled').innerHTML = renderPostRows(list, true);
  } catch (e) { document.getElementById('posts-scheduled').innerHTML = '<p style="color:var(--danger)">' + esc(e.message) + '</p>'; }
}

function fillPost(id) {
  document.getElementById('post-id').value = id;
}

async function savePost() {
  const id = (document.getElementById('post-id').value || '').trim();
  if (!id) { toast('Pick a post to edit first (or paste its id)', 'error'); return; }
  const body = {};
  const title = (document.getElementById('post-title').value || '').trim();
  if (title) body.title = title;
  const content = document.getElementById('post-content').value;
  if (content) body.content = content;
  const category = (document.getElementById('post-category').value || '').trim();
  if (category) body.blog_category = category;
  try {
    await apiFetch('PUT', '/blog-posts/' + encodeURIComponent(id) + '/ext', body);
    toast('Post saved', 'success');
    loadPosts(); loadScheduled();
  } catch (e) { toast(e.message, 'error'); }
}

async function loadPostsDirs() {
  const sel = document.getElementById('posts-dir');
  if (!sel || sel.options.length) return;
  try {
    const data = await apiFetch('GET', '/directories');
    const list = Array.isArray(data) ? data : (data.directories || data.items || data.data || []);
    sel.innerHTML = list.map(function (d) { return '<option value="' + d.id + '">' + esc(d.name || d.slug) + '</option>'; }).join('');
  } catch (e) {}
}

async function aiDraft() {
  await loadPostsDirs();
  const dir = document.getElementById('posts-dir').value || '';
  const title = (document.getElementById('draft-title').value || '').trim();
  if (!dir || !title) { toast('Pick a directory and enter a title', 'error'); return; }
  const body = { title: title };
  const kw = (document.getElementById('draft-keyword').value || '').trim();
  if (kw) body.target_keyword = kw;
  try {
    const d = await apiFetch('POST', '/directories/' + encodeURIComponent(dir) + '/ai-draft', body);
    document.getElementById('draft-out').innerHTML = '<pre style="white-space:pre-wrap;font-size:.8rem">' + esc(d.prompt || JSON.stringify(d)) + '</pre>';
  } catch (e) { document.getElementById('draft-out').innerHTML = '<p style="color:var(--danger)">' + esc(e.message) + '</p>'; }
}

// Auto-load on tab switch
loadAeoReport();
scanDecay();
initExtraCards();

// The tab HTML calls these by name from inline onclick handlers; they live inside this IIFE, so
// without this export every one of those buttons is a ReferenceError at click time.
window.editFact = editFact;
window.deleteFact = deleteFact;
window.scorePost = scorePost;
window.refreshPost = refreshPost;
window.addLink = addLink;
window.openCommunityPost = openCommunityPost;
window.doRemoveLink = doRemoveLink;
window.loadCommunity = loadCommunity;

window.MDMod = window.MDMod || {}; window.MDMod["blog"] = {api:apiFetch,toast:toast,switchTab:switchTab,loadSearchDirs:loadSearchDirs,loadSearchStatus:loadSearchStatus,connectSearch:connectSearch,syncSearch:syncSearch,loadSearchSummary:loadSearchSummary,loadFactDirs:loadFactDirs,loadFacts:loadFacts,addFact:addFact,editFact:editFact,deleteFact:deleteFact,loadDirs:loadDirs,loadGuardrails:loadGuardrails,saveGuardrails:saveGuardrails,loadQueue:loadQueue,reviewPost:reviewPost,scanDecay:scanDecay,renderDecay:renderDecay,refreshPost:refreshPost,getLinkSuggestions:getLinkSuggestions,renderLinks:renderLinks,addLink:addLink,removeLink:removeLink,loadCommunity:loadCommunity,openCommunityPost:openCommunityPost,loadAeoReport:loadAeoReport,scanAllAeo:scanAllAeo,renderAeo:renderAeo,scorePost:scorePost,generateAllSchema:generateAllSchema,esc:esc,loadPosts:loadPosts,loadScheduled:loadScheduled,fillPost:fillPost,savePost:savePost,aiDraft:aiDraft};

})();
