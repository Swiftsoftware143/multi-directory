#!/usr/bin/env node
/**
 * kanban t_3d52de1a — multi-directory: the 14 console-wired points + ONE operator entry point.
 * PROOF, not description. Every assertion below is an observation against the LIVE origin.
 *
 *   1. ONE ENTRY POINT: /admin, /admin/, /admin/login all answer 200 with the SAME shell bytes
 *      that /admin-panel serves (no legacy "Clearinghouse Admin" body anywhere); /admin/pricing
 *      still 302s to its module; /admin/mcp still answers 401 without a credential; /guides/*
 *      role gating still refuses an anonymous request and serves with a session cookie.
 *   2. SERVED BYTES: the shell and every module this pass edited answer 200 from the origin and
 *      hash-match the repo file (a stale deploy fails here).
 *   3. CONTROLS IN A REAL BROWSER: signed in, the new cards exist and each control issues its
 *      request to the expected route with a 2xx answer: per-business Ads + Services, B2B requests,
 *      event provider feeds, sponsored listings, community posts, blog facts.
 *   4. WRITE ROUND-TRIPS (evident test rows, created and removed by this script):
 *      a business fact is created, EDITED through the panel's Edit button and DELETED through its
 *      Delete button; a research topic is created, RENAMED through the page's Rename button and
 *      DELETED through its Delete button. Both rows verified via the API, and removed at the end.
 *
 * Usage:
 *   NODE_PATH=/usr/lib/node_modules node scripts/verify-console-wiring-t_3d52de1a.js
 *   MD_BASE=https://zaarhub.com NODE_PATH=/usr/lib/node_modules node scripts/verify-console-wiring-t_3d52de1a.js
 */
'use strict';
const fs = require('fs');
const path = require('path');
const http = require('http');
const https = require('https');
const crypto = require('crypto');
const puppeteer = require('puppeteer');

const ROOT = path.resolve(__dirname, '..');
const BASE = process.env.MD_BASE || 'https://zaarhub.com';
const ENV_FILE = '/etc/swift/env/multi-directory.env';
const STAMP = Date.now();
const PROBE = 'probe-t_3d52de1a-' + STAMP;

let fails = 0;
const results = [];
const check = (name, ok, detail) => {
  results.push({ name, ok, detail });
  console.log(`  [${ok ? 'PASS' : 'FAIL'}] ${name}${detail !== undefined ? ' :: ' + detail : ''}`);
  if (!ok) fails++;
};
const sleep = ms => new Promise(r => setTimeout(r, ms));
const sha = b => crypto.createHash('sha256').update(b).digest('hex');
/*
 * Served HTML is NOT byte-identical to the repo file by design: the app injects a canonical
 * head triple (seo_canonical::seo_headers) and a tracking script before </body>
 * (tracking_script::inject_tracking_script), and Cloudflare appends its own insights beacon on
 * HTTP/1.1 responses. Strip exactly those three injections before hashing, so a real stale deploy
 * still fails but a correct deploy is not flagged for the app's own SEO/tracking middleware.
 */
function normalizeServed(buf) {
  let s = buf.toString('utf8');
  s = s.replace(/\n?<script type="module" src="https:\/\/static\.cloudflareinsights\.com[^"]*"[^>]*><\/script>/g, '');
  s = s.replace(/\n?<script>\s*\(function\(\)\{\s*if\(typeof _vt !== "undefined"\) return;[\s\S]*?<\/script>/g, '');
  s = s.replace(/<link rel="canonical"[^>]*>/g, '');
  s = s.replace(/<meta property="og:url"[^>]*>/g, '');
  s = s.replace(/<meta name="twitter:url"[^>]*>/g, '');
  return Buffer.from(s);
}
const isHtml = p => /\.html?$|\/admin\/?$/.test(p);

function mintToken() {
  const line = fs.readFileSync(ENV_FILE, 'utf8').split('\n').find(l => l.startsWith('JWT_SECRET='));
  if (!line) throw new Error('JWT_SECRET not found');
  const secret = line.split('=').slice(1).join('=').trim().replace(/^"|"$/g, '');
  const b64 = o => Buffer.from(JSON.stringify(o)).toString('base64url');
  const now = Math.floor(Date.now() / 1000);
  const msg = `${b64({ alg: 'HS256', typ: 'JWT' })}.${b64({
    sub: '00000000-0000-0000-0000-000000000002',
    tid: '00000000-0000-0000-0000-000000000001',
    role: 'super_admin', exp: now + 1800, iat: now,
    aud: 'multidirectory-api', iss: 'multidirectory',
  })}`;
  return `${msg}.${crypto.createHmac('sha256', secret).update(msg).digest('base64url')}`;
}

function req(method, url, { token, body, headers } = {}) {
  return new Promise((resolve, reject) => {
    const u = new URL(url);
    const lib = u.protocol === 'https:' ? https : http;
    const h = Object.assign({}, headers || {});
    if (token) h.Authorization = 'Bearer ' + token;
    let payload = null;
    if (body !== undefined) { payload = JSON.stringify(body); h['Content-Type'] = 'application/json'; }
    if (payload) h['Content-Length'] = Buffer.byteLength(payload);
    const r = lib.request({ hostname: u.hostname, port: u.port || undefined, path: u.pathname + u.search, method, headers: h, rejectUnauthorized: false }, res => {
      const chunks = [];
      res.on('data', c => chunks.push(c));
      res.on('end', () => {
        const buf = Buffer.concat(chunks);
        let json = null;
        try { json = JSON.parse(buf.toString()); } catch (e) {}
        resolve({ status: res.statusCode, headers: res.headers, body: buf, json });
      });
    });
    r.on('error', reject);
    if (payload) r.write(payload);
    r.end();
  });
}

async function launch() {
  const cands = ['/usr/bin/chromium', '/usr/bin/chromium-browser', '/usr/bin/google-chrome'];
  let exe = null;
  for (const p of cands) { try { if (fs.statSync(p).size > 0) { exe = p; break; } } catch (e) {} }
  if (!exe) exe = puppeteer.executablePath();
  return puppeteer.launch({ executablePath: exe, headless: 'new', args: ['--no-sandbox', '--disable-dev-shm-usage', '--window-size=1440,1200'] });
}

(async () => {
  const token = mintToken();
  console.log('BASE =', BASE);

  // ───────────────────────────── 1. ONE ENTRY POINT ─────────────────────────────
  console.log('\n1. ONE operator entry point');
  const shellRepo = fs.readFileSync(path.join(ROOT, 'frontend/admin/index.html'));
  const shellHash = sha(shellRepo);

  for (const p of ['/admin', '/admin/', '/admin/login']) {
    const r = await req('GET', BASE + p);
    const body = r.body.toString();
    const got = sha(normalizeServed(r.body));
    check(`${p} answers 200 with the split shell`, r.status === 200 && got === shellHash,
      `status ${r.status} · sha ${got.slice(0, 12)} vs repo ${shellHash.slice(0, 12)}`);
    check(`${p} is NOT the legacy Clearinghouse console`, !/Clearinghouse Admin/.test(body));
  }
  const lr = await req('GET', BASE + '/admin/login');
  check('/admin/login still carries X-Robots-Tag noindex',
    /noindex/i.test(String(lr.headers['x-robots-tag'] || '')), String(lr.headers['x-robots-tag'] || 'none'));

  const pricing = await req('GET', BASE + '/admin/pricing');
  check('/admin/pricing still 302s to its module',
    pricing.status === 302 && String(pricing.headers.location || '').includes('/admin-panel#sib-plans'),
    `${pricing.status} -> ${pricing.headers.location}`);

  const mcp = await req('POST', BASE + '/admin/mcp', { body: { jsonrpc: '2.0', id: 1, method: 'tools/list' } });
  check('/admin/mcp still answers 401 without a credential', mcp.status === 401, 'status ' + mcp.status);

  const guideAnon = await req('GET', BASE + '/guides/admin-guide.html');
  check('/guides/admin-guide.html refuses an anonymous request',
    guideAnon.status === 403 || /not (logged in|authorized)|sign in/i.test(guideAnon.body.toString()),
    'status ' + guideAnon.status);
  const guideAuthed = await req('GET', BASE + '/guides/admin-guide.html', { headers: { Cookie: 'zaarhub_session=' + token } });
  check('/guides/admin-guide.html serves with a session and names the module sections',
    guideAuthed.status === 200 && guideAuthed.body.toString().includes('mod-businesses'),
    'status ' + guideAuthed.status);

  // ───────────────────────────── 2. SERVED BYTES ─────────────────────────────
  console.log('\n2. Served bytes match HEAD for every edited module');
  const files = ['index.html', 'modules/core.js', 'modules/businesses.js', 'modules/blog.js',
    'modules/settings.js', 'modules/ads.js', 'modules/plans.js'];
  for (const f of files) {
    const repoPath = path.join(ROOT, 'frontend/admin', f);
    const repo = fs.readFileSync(repoPath);
    const served = await req('GET', BASE + '/admin-panel/' + f);
    const got = sha(isHtml(f) ? normalizeServed(served.body) : served.body);
    check(`served /admin-panel/${f} == repo file`, served.status === 200 && got === sha(repo),
      `${served.status} sha ${got.slice(0, 12)} vs ${sha(repo).slice(0, 12)}`);
  }
  // the two served pages edited for the buyer order + research topic controls
  for (const f of ['b2b-marketplace.html', 'content-research.html']) {
    const repo = fs.readFileSync(path.join(ROOT, 'frontend', f));
    const served = await req('GET', BASE + '/' + f);
    const got = sha(normalizeServed(served.body));
    check(`served /${f} == repo file`, served.status === 200 && got === sha(repo),
      `${served.status} sha ${got.slice(0, 12)} vs ${sha(repo).slice(0, 12)}`);
  }

  // ───────────────────────────── 3. BROWSER CONTROL PROOF ─────────────────────────────
  console.log('\n3. Controls in a real browser (signed in)');
  const browser = await launch();
  const page = await browser.newPage();
  const pageErrors = [];
  page.on('pageerror', e => pageErrors.push(String(e)));
  page.on('console', m => { if (m.type() === 'error') pageErrors.push('console: ' + m.text()); });
  const seen = [];   // {method,url,status}
  page.on('response', async res => {
    const u = res.url();
    if (u.includes('/api/v1/')) seen.push({ method: res.request().method(), url: u.replace(BASE, ''), status: res.status() });
  });
  let promptAnswer = '';
  const dialogs = [];
  page.on('dialog', async d => {
    dialogs.push({ type: d.type(), message: d.message() });
    if (d.type() === 'prompt') await d.accept(promptAnswer);
    else await d.accept();
  });

  await page.evaluateOnNewDocument((t) => {
    localStorage.setItem('md_admin_token', t);
    localStorage.setItem('md_admin_user', JSON.stringify({ email: 'super_admin@localhost', role: 'super_admin' }));
  }, token);

  await page.setCookie({ name: 'zaarhub_session', value: token, domain: new URL(BASE).hostname, path: '/' });
  await page.goto(BASE + '/admin/', { waitUntil: 'domcontentloaded', timeout: 60000 });
  // modules are injected on the bootstrap timer
  await page.waitForFunction(() => document.querySelectorAll('[data-module]').length >= 20, { timeout: 45000 });
  const moduleCount = await page.evaluate(() => document.querySelectorAll('[data-module]').length);
  check('the shell injected its modules at /admin/', moduleCount >= 20, moduleCount + ' modules');

  const has = sel => page.evaluate(s => !!document.querySelector(s), sel);
  check('B2B requests card exists', await has('#rfq-admin-section'));
  check('Event provider feeds card exists', await has('#event-providers-section'));
  check('Sponsored Listings card exists', await has('#sponsored-listings-section'));
  check('Internal-links remove card exists', await has('#remove-link-card'));
  check('Community posts tab exists', await has('#tab-community'));
  // The business rows (and therefore their per-row Ads/Services buttons) are only rendered once
  // the list is loaded — press the section's own Load control, then assert the buttons exist.
  await page.evaluate(() => { const b = document.getElementById('bz-load'); if (b) b.click(); });
  const bizReady = await page.waitForFunction(
    () => !!document.querySelector('[data-ads-open]') && !!document.querySelector('[data-svc-open]'),
    { timeout: 30000 }).then(() => true).catch(() => false);
  check('business rows carry the Ads and Services buttons', bizReady);

  async function waitForResp(matchPath, method, action, timeout = 20000) {
    const before = seen.length;
    await action();
    const t0 = Date.now();
    while (Date.now() - t0 < timeout) {
      const hit = seen.slice(before).find(r => r.url.includes(matchPath) && (!method || r.method === method));
      if (hit) return hit;
      await sleep(150);
    }
    return null;
  }

  // per-business Ads (cached row buttons are attached per render)
  const adsHit = await waitForResp('/businesses/', 'GET', async () => {
    await page.evaluate(() => document.querySelector('[data-ads-open]').click());
  });
  check('Ads button requests GET /businesses/:id/ads', !!adsHit && /\/businesses\/[^/]+\/ads$/.test(adsHit.url), adsHit && `${adsHit.status} ${adsHit.url}`);
  check('the Ads panel rendered an answer', await page.evaluate(() => {
    const p = document.getElementById('bz-sub-panel');
    return !!p && /Ads —/.test(p.textContent) && !/Loading…/.test(p.textContent);
  }));

  const svcHit = await waitForResp('/services?business_id=', 'GET', async () => {
    await page.evaluate(() => document.querySelector('[data-svc-open]').click());
  });
  check('Services button requests GET /services?business_id=…', !!svcHit && svcHit.status === 200, svcHit && `${svcHit.status} ${svcHit.url}`);
  check('the Services panel rendered an answer', await page.evaluate(() => {
    const p = document.getElementById('bz-sub-panel');
    return !!p && /Services —/.test(p.textContent) && !/Loading…/.test(p.textContent);
  }));

  const rfqHit = await waitForResp('/b2b/rfqs', 'GET', async () => {
    await page.evaluate(() => { const b = document.getElementById('rfq-load'); if (b) b.click(); });
  });
  check('B2B requests Refresh requests GET /b2b/rfqs', !!rfqHit && rfqHit.status === 200, rfqHit && `${rfqHit.status} ${rfqHit.url}`);

  // event provider feeds: pick the first real directory and load
  const evpHit = await waitForResp('/event-providers', 'GET', async () => {
    await page.evaluate(() => {
      const sel = document.getElementById('evp-dir');
      const opt = sel && Array.from(sel.options).find(o => o.value);
      if (opt) { sel.value = opt.value; sel.dispatchEvent(new Event('change')); }
    });
  });
  check('Event provider feeds load GET /admin/directories/:dir/event-providers', !!evpHit && evpHit.status === 200, evpHit && `${evpHit.status} ${evpHit.url}`);

  const splHit = await waitForResp('/monetization/sponsored-listings', 'GET', async () => {
    await page.evaluate(() => window.__slLoad && window.__slLoad());
  });
  check('Sponsored Listings requests GET /monetization/sponsored-listings', !!splHit && splHit.status === 200, splHit && `${splHit.status} ${splHit.url}`);
  check('a sponsored listing row offers Pause/Activate + Delete', await page.evaluate(() => {
    const el = document.getElementById('spl-rows');
    return !!el && /__slToggle|__slDelete/.test(el.innerHTML);
  }));

  const commHit = await waitForResp('/community/posts', 'GET', async () => {
    await page.evaluate(() => { const b = Array.from(document.querySelectorAll('.tab-btn')).find(x => /Community/.test(x.textContent)); if (b) b.click(); });
  });
  check('Community posts tab requests GET /community/posts', !!commHit && commHit.status === 200, commHit && `${commHit.status} ${commHit.url}`);

  // directory id for the facts round-trip
  const dirs = await req('GET', BASE + '/api/v1/directories?per_page=100', { token });
  const dirList = Array.isArray(dirs.json) ? dirs.json : ((dirs.json && (dirs.json.directories || dirs.json.data)) || []);
  const dirId = dirList[0] && (dirList[0].id || dirList[0].directory_id);

  // ───────────────────────────── 4a. BUSINESS FACT round-trip ─────────────────────────────
  console.log('\n4a. Business fact: create → edit through the panel → delete through the panel');
  let factId = null;
  if (!dirId) {
    check('a directory exists to attach a fact', false, 'no directories returned');
  } else {
    const created = await req('POST', BASE + '/api/v1/admin/directories/' + dirId + '/business-facts',
      { token, body: { kind: 'service', content: PROBE + ' original fact text' } });
    factId = created.json && (created.json.id || (created.json.fact && created.json.fact.id));
    check('test fact created (evident probe row)', created.status === 200 || created.status === 201, 'status ' + created.status);
  }
  if (factId) {
    // Open the facts tab (its switchTab handler calls loadFacts, which fills the directory
    // select asynchronously), WAIT for the select to be populated, then choose this directory.
    await page.evaluate(() => {
      const b = Array.from(document.querySelectorAll('.tab-btn')).find(x => /Business facts/i.test(x.textContent));
      if (b) b.click();
    });
    await page.waitForFunction(() => {
      const sel = document.getElementById('f-dir');
      return !!sel && sel.options.length > 0;
    }, { timeout: 20000 }).catch(() => {});
    await page.evaluate((d) => {
      const sel = document.getElementById('f-dir');
      if (sel && sel.value !== d) { sel.value = d; sel.dispatchEvent(new Event('change')); }
    }, dirId);
    await sleep(1200);
    const rowReady = await page.waitForFunction((id) => {
      return !!Array.from(document.querySelectorAll('#f-list button')).find(b => (b.getAttribute('onclick') || '').includes(id));
    }, { timeout: 15000 }, factId).then(() => true).catch(() => false);
    check('the new fact is listed with Edit + Delete buttons', rowReady);

    // Edit → prompt accepted with the edited text
    promptAnswer = PROBE + ' edited fact text';
    let putHit = null;
    const before = seen.length;
    await page.evaluate((id) => {
      const b = Array.from(document.querySelectorAll('#f-list button')).find(x => (x.getAttribute('onclick') || '').includes(id) && /Edit/.test(x.textContent));
      if (b) b.click();
    }, factId);
    for (let i = 0; i < 60 && !putHit; i++) {
      putHit = seen.slice(before).find(r => r.url.includes('/admin/business-facts/') && r.method === 'PUT') || null;
      await sleep(150);
    }
    check('Edit issues PUT /admin/business-facts/:id', !!putHit && putHit.status === 200, putHit && `${putHit.status} ${putHit.url}`);
    await sleep(800);
    const listed = await req('GET', BASE + '/api/v1/admin/directories/' + dirId + '/business-facts', { token });
    const items = (listed.json && listed.json.items) || [];
    const edited = items.find(f => f.id === factId);
    check('the edit landed in the database', !!edited && /edited fact text/.test(edited.content || ''), edited && edited.content);

    // Delete → confirm accepted
    const beforeDel = seen.length;
    await page.evaluate((id) => {
      const b = Array.from(document.querySelectorAll('#f-list button')).find(x => (x.getAttribute('onclick') || '').includes(id) && /Delete/.test(x.textContent));
      if (b) b.click();
    }, factId);
    let delHit = null;
    for (let i = 0; i < 60 && !delHit; i++) {
      delHit = seen.slice(beforeDel).find(r => r.url.includes('/admin/business-facts/') && r.method === 'DELETE') || null;
      await sleep(150);
    }
    check('Delete issues DELETE /admin/business-facts/:id', !!delHit && (delHit.status === 200 || delHit.status === 204), delHit && `${delHit.status} ${delHit.url}`);
    const after = await req('GET', BASE + '/api/v1/admin/directories/' + dirId + '/business-facts', { token });
    const still = ((after.json && after.json.items) || []).find(f => f.id === factId);
    check('the probe fact is gone', !still);
  }

  // ───────────────────────────── 4b. RESEARCH TOPIC round-trip ─────────────────────────────
  console.log('\n4b. Research topic: create → rename through the page → delete through the page');
  let topicId = null;
  await page.goto(BASE + '/research', { waitUntil: 'domcontentloaded', timeout: 60000 });
  // The page now carries its own directory picker; the API refuses a topic without directory_id,
  // so the Add control must send it. Create THROUGH the page (that is what had no working caller).
  const dirsReady = await page.waitForFunction(() => {
    const sel = document.getElementById('topic-dir');
    return !!sel && sel.options.length > 0 && !!sel.value;
  }, { timeout: 20000 }).then(() => true).catch(() => false);
  check('the research page offers a directory picker', dirsReady);
  let createHit = null;
  if (dirsReady) {
    const beforeCreate = seen.length;
    await page.evaluate(({ name, dir }) => {
      const sel = document.getElementById('topic-dir');
      if (sel) sel.value = dir;
      document.getElementById('topic-name').value = name;
      const btn = Array.from(document.querySelectorAll('button')).find(b => /\+ Add/.test(b.textContent));
      if (btn) btn.click();
    }, { name: PROBE + ' topic', dir: dirId });
    for (let i = 0; i < 80 && !createHit; i++) {
      createHit = seen.slice(beforeCreate).find(r => /\/research\/topics$/.test(r.url) && r.method === 'POST') || null;
      await sleep(150);
    }
    check('Add issues POST /research/topics', !!createHit && (createHit.status === 200 || createHit.status === 201),
      createHit && `${createHit.status} ${createHit.url}`);
  }
  const tl0 = await req('GET', BASE + '/api/v1/research/topics', { token });
  const made = ((tl0.json && (tl0.json.topics || tl0.json)) || []).find(t => (t.name || '').startsWith(PROBE + ' topic'));
  topicId = made && made.id || null;
  check('test topic created through the page (evident probe row)', !!topicId, topicId || 'not found');
  if (topicId) {
    await page.reload({ waitUntil: 'domcontentloaded' });
    await sleep(1500);
    const rowReady = await page.waitForFunction((id) => {
      return !!Array.from(document.querySelectorAll('.topic-item')).find(el => (el.innerHTML || '').includes(id));
    }, { timeout: 15000 }, topicId).then(() => true).catch(() => false);
    check('the topic row renders with Rename + Delete', rowReady);

    promptAnswer = PROBE + ' topic renamed';
    const before = seen.length;
    await page.evaluate((id) => {
      const item = Array.from(document.querySelectorAll('.topic-item')).find(el => el.innerHTML.includes(id));
      const b = item && Array.from(item.querySelectorAll('button')).find(x => /Rename/.test(x.textContent));
      if (b) b.click();
    }, topicId);
    let putHit = null;
    for (let i = 0; i < 60 && !putHit; i++) {
      putHit = seen.slice(before).find(r => r.url.includes('/research/topics/') && r.method === 'PUT') || null;
      await sleep(150);
    }
    check('Rename issues PUT /research/topics/:id', !!putHit && putHit.status === 200, putHit && `${putHit.status} ${putHit.url}`);
    await sleep(800);
    const tl = await req('GET', BASE + '/api/v1/research/topics', { token });
    const topics = (tl.json && (tl.json.topics || tl.json)) || [];
    const renamed = topics.find(t => t.id === topicId);
    check('the rename landed', !!renamed && /renamed/.test(renamed.name || ''), renamed && renamed.name);

    const beforeDel = seen.length;
    await page.evaluate((id) => {
      const item = Array.from(document.querySelectorAll('.topic-item')).find(el => el.innerHTML.includes(id));
      const b = item && Array.from(item.querySelectorAll('button')).find(x => /Delete/.test(x.textContent));
      if (b) b.click();
    }, topicId);
    let delHit = null;
    for (let i = 0; i < 60 && !delHit; i++) {
      delHit = seen.slice(beforeDel).find(r => r.url.includes('/research/topics/') && r.method === 'DELETE') || null;
      await sleep(150);
    }
    check('Delete issues DELETE /research/topics/:id', !!delHit && (delHit.status === 200 || delHit.status === 204), delHit && `${delHit.status} ${delHit.url}`);
    const tl2 = await req('GET', BASE + '/api/v1/research/topics', { token });
    const gone = !(((tl2.json && (tl2.json.topics || tl2.json)) || []).find(t => t.id === topicId));
    check('the probe topic is gone', gone);
  }

  check('no page errors in the browser run', pageErrors.length === 0, pageErrors.slice(0, 3).join(' | ') || '0');

  await browser.close();

  console.log('\n────────────────────────────── SUMMARY ──────────────────────────────');
  console.log(`checks: ${results.length} · passed: ${results.filter(r => r.ok).length} · failed: ${fails}`);
  process.exit(fails ? 1 : 0);
})().catch(e => { console.error('PROOF CRASHED:', e); process.exit(2); });
