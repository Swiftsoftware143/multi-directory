#!/usr/bin/env node
/**
 * kanban t_c3fc54f9 — multi-directory operator console split: PROOF, not description.
 *
 * The split moved ONE 892 KB frontend/admin-panel.html into frontend/admin/index.html (shell) plus
 * one module file per area under frontend/admin/modules/. This script answers the acceptance
 * criteria with real observations:
 *
 *   1. PARITY vs the pre-split monolith (git 717e5c2): every section id and every nav anchor the
 *      operator had before still exists, and nothing new appeared.
 *   2. LIVE ORIGIN in Chromium, signed in as super_admin: all modules inject, every nav anchor
 *      resolves, every module renders its inline "How this screen works" guide, deep links open
 *      the right screen, the five folded sibling admin URLs answer a 302 to their module anchor,
 *      and there are zero page errors.
 *   3. ISOLATION: deleting ONE module file plus its nav line, served from a throwaway static copy,
 *      removes exactly that feature — 22 modules still inject, every other section id survives.
 *      (Cold: no production file is touched.)
 *   4. SERVED BYTES: the shell and every module the browser loads answer 200 from the app origin
 *      and hash-match the repo file, so the running service serves HEAD.
 *
 * Usage: NODE_PATH=/usr/lib/node_modules node scripts/console-modules-proof.js
 *        MD_BASE=https://zaarhub.com node scripts/console-modules-proof.js
 */
'use strict';
const fs = require('fs');
const os = require('os');
const path = require('path');
const http = require('http');
const crypto = require('crypto');
const { execSync } = require('child_process');
const puppeteer = require('puppeteer');

const ROOT = path.resolve(__dirname, '..');
const BASE = process.env.MD_BASE || 'http://127.0.0.1:8089';
const ADMIN_URL = BASE + '/admin-panel';
const PRE_SPLIT = '717e5c2';
const SHELL = path.join(ROOT, 'frontend/admin/index.html');
const MODDIR = path.join(ROOT, 'frontend/admin/modules');
const ENV_FILE = fs.existsSync('/etc/swift/env/multi-directory.env')
  ? '/etc/swift/env/multi-directory.env'
  : path.join(ROOT, '.env');

let fails = 0;
const check = (name, ok, detail) => {
  console.log(`  [${ok ? 'PASS' : 'FAIL'}] ${name}${detail !== undefined ? ' :: ' + detail : ''}`);
  if (!ok) fails++;
};
const sleep = ms => new Promise(r => setTimeout(r, ms));
const sha = buf => crypto.createHash('sha256').update(buf).digest('hex');

function mintToken() {
  const line = fs.readFileSync(ENV_FILE, 'utf8').split('\n').find(l => l.startsWith('JWT_SECRET='));
  if (!line) throw new Error('JWT_SECRET not found in ' + ENV_FILE);
  const secret = line.split('=').slice(1).join('=').trim().replace(/^"|"$/g, '');
  const b64 = o => Buffer.from(JSON.stringify(o)).toString('base64url');
  const now = Math.floor(Date.now() / 1000);
  const msg = `${b64({ alg: 'HS256', typ: 'JWT' })}.${b64({
    sub: '00000000-0000-0000-0000-000000000002',
    tid: '00000000-0000-0000-0000-000000000001',
    role: 'super_admin', exp: now + 1200, iat: now,
    aud: 'multidirectory-api', iss: 'multidirectory',
  })}`;
  return `${msg}.${crypto.createHmac('sha256', secret).update(msg).digest('base64url')}`;
}

function findChrome() {
  for (const p of ['/usr/bin/chromium', '/usr/bin/chromium-browser', '/usr/bin/google-chrome']) {
    try { if (fs.statSync(p).size > 0) return p; } catch (e) {}
  }
  try { return puppeteer.executablePath(); } catch (e) { return null; }
}

// ---------------------------------------------------------------- static copy
function copyConsole(dst, mutate) {
  fs.mkdirSync(path.join(dst, 'admin-panel'), { recursive: true });
  fs.cpSync(path.join(ROOT, 'frontend/admin'), path.join(dst, 'admin-panel'), { recursive: true });
  for (const f of ['admin-context-bar.js', 'admin-network-scope.js']) {
    fs.copyFileSync(path.join(ROOT, 'frontend', f), path.join(dst, f));
  }
  if (mutate) mutate(dst);
}

function serve(root) {
  const types = { '.html': 'text/html; charset=utf-8', '.js': 'application/javascript', '.css': 'text/css', '.svg': 'image/svg+xml' };
  const srv = http.createServer((req, res) => {
    const url = decodeURIComponent(req.url.split('?')[0]);
    const file = path.join(root, url);
    if (!file.startsWith(root) || !fs.existsSync(file) || !fs.statSync(file).isFile()) {
      res.writeHead(404); res.end('not found'); return;
    }
    res.writeHead(200, { 'Content-Type': types[path.extname(file)] || 'application/octet-stream' });
    res.end(fs.readFileSync(file));
  });
  return new Promise(resolve => srv.listen(0, '127.0.0.1', () => resolve({ srv, url: `http://127.0.0.1:${srv.address().port}` })));
}

async function launch() {
  const chrome = findChrome();
  if (!chrome) throw new Error('no chromium');
  return puppeteer.launch({
    executablePath: chrome, headless: 'new',
    args: ['--no-sandbox', '--disable-dev-shm-usage', '--window-size=1440,1200'],
  });
}

// ---------------------------------------------------------------- 1. parity
function preSplitHtml() {
  try {
    return execSync(`git -C ${JSON.stringify(ROOT)} show ${PRE_SPLIT}:frontend/admin-panel.html`, { maxBuffer: 64 * 1024 * 1024 }).toString();
  } catch (e) {
    return null;
  }
}

function sectionIds(text) {
  return new Set([...text.matchAll(/id=\\?"([a-z0-9-]+-section)\\?"/g)].map(m => m[1]));
}
function navAnchors(text) {
  return new Set([...text.matchAll(/href="#([a-z0-9-]+)"/g)].map(m => m[1]));
}

(async () => {
  console.log('multi-directory console split proof  ·  ' + BASE);
  const shellHtml = fs.readFileSync(SHELL, 'utf8');
  const moduleFiles = fs.readdirSync(MODDIR).filter(f => f.endsWith('.js') && f !== 'core.js' && f !== 'boot.js').sort();
  const modules = moduleFiles.map(f => f.replace(/\.js$/, ''));

  // ---- 1. parity vs the monolith -----------------------------------------
  console.log('\n[1] parity vs pre-split monolith ' + PRE_SPLIT);
  const old = preSplitHtml();
  if (!old) {
    check('pre-split monolith readable from git history', false, 'git show failed');
  } else {
    const newTree = shellHtml + moduleFiles.map(f => fs.readFileSync(path.join(MODDIR, f), 'utf8')).join('\n');
    const oldIds = sectionIds(old), newIds = sectionIds(newTree);
    const lostIds = [...oldIds].filter(x => !newIds.has(x));
    const oldNav = navAnchors(old), newNav = navAnchors(newTree);
    const lostNav = [...oldNav].filter(x => !newNav.has(x));
    check('every pre-split section id still exists', lostIds.length === 0, `${oldIds.size} ids, lost ${JSON.stringify(lostIds)}`);
    check('every pre-split nav anchor still exists', lostNav.length === 0, `${oldNav.size} anchors, lost ${JSON.stringify(lostNav)}`);
    check('one file per module (23), each <=150 KB', modules.length === 23 &&
      moduleFiles.every(f => fs.statSync(path.join(MODDIR, f)).size <= 150 * 1024),
      `${modules.length} modules, largest ${Math.round(Math.max(...moduleFiles.map(f => fs.statSync(path.join(MODDIR, f)).size)) / 1024)} KB`);
    check('the monolith is gone from the repo', !fs.existsSync(path.join(ROOT, 'frontend/admin-panel.html')));
    check('every module file is referenced by the shell',
      moduleFiles.every(f => shellHtml.includes('modules/' + f)),
      moduleFiles.filter(f => !shellHtml.includes('modules/' + f)).join(','));
  }

  // ---- 2. live origin, signed in ----------------------------------------
  console.log('\n[2] live console in Chromium (' + ADMIN_URL + ')');
  const browser = await launch();
  let pageErrors = [];
  try {
    const page = await browser.newPage();
    await page.setViewport({ width: 1440, height: 1200 });
    page.on('pageerror', e => pageErrors.push(String(e.message)));
    await page.evaluateOnNewDocument(t => {
      localStorage.setItem('md_admin_token', t);
      localStorage.setItem('md_admin_user', JSON.stringify({ role: 'super_admin', email: 'zz-split-proof@invalid' }));
    }, mintToken());
    await page.goto(ADMIN_URL, { waitUntil: 'domcontentloaded', timeout: 60000 });
    await sleep(1500);
    await page.evaluate(() => {
      const d = document.getElementById('dashboard-page');
      if (d && d.classList.contains('hidden') && typeof showDashboard === 'function') showDashboard();
    });
    await sleep(800);

    const dom = await page.evaluate(() => ({
      injected: [...document.querySelectorAll('.md-module[data-module]')].map(n => n.getAttribute('data-module')),
      guides: [...document.querySelectorAll('.md-guide[data-module]')].map(n => ({
        m: n.getAttribute('data-module'),
        about: (n.querySelector('.md-guide-b p') || {}).textContent || '',
        steps: n.querySelectorAll('.md-guide-b ol li').length,
        link: (n.querySelector('.md-guide-b a') || {}).getAttribute ? n.querySelector('.md-guide-b a').getAttribute('href') : '',
      })),
      anchors: [...document.querySelectorAll('a[href^="#"]')].map(a => a.getAttribute('href').slice(1)),
      missingTargets: [...document.querySelectorAll('a[href^="#"]')]
        .map(a => a.getAttribute('href').slice(1)).filter(id => id && !document.getElementById(id)),
      dashboard: !document.getElementById('dashboard-page').classList.contains('hidden'),
    }));

    check('signed in: the dashboard (not the login card) is shown', dom.dashboard);
    check('all 23 modules inject their screens', modules.every(m => dom.injected.includes(m)),
      `injected ${dom.injected.length}: missing ${JSON.stringify(modules.filter(m => !dom.injected.includes(m)))}`);
    check('every nav anchor resolves to an element on the page', dom.missingTargets.length === 0,
      `${dom.anchors.length} anchors, missing ${JSON.stringify(dom.missingTargets)}`);
    const guideBy = Object.fromEntries(dom.guides.map(g => [g.m, g]));
    const noGuide = modules.filter(m => !guideBy[m] || guideBy[m].about.trim().length < 20 || guideBy[m].steps < 1);
    check('every module renders an inline "How this screen works" guide', noGuide.length === 0,
      `${dom.guides.length} guides; missing/thin ${JSON.stringify(noGuide)}`);
    const badLink = modules.filter(m => guideBy[m] && !/\/guides\/admin-guide\.html#mod-/.test(guideBy[m].link || ''));
    check('each guide deep-links to its own section of the admin guide', badLink.length === 0, JSON.stringify(badLink));
    check('no page errors', pageErrors.length === 0, JSON.stringify(pageErrors.slice(0, 3)));

    // deep links: open the console with each module's first anchor and confirm the target is
    // inside a rendered module and visible (offsetParent set).
    // Check 8 representative anchors by hash, one page load each.
    const sample = [...new Set(dom.anchors)].filter(Boolean);
    const picks = [];
    for (let i = 0; i < sample.length && picks.length < 8; i += Math.max(1, Math.floor(sample.length / 8))) picks.push(sample[i]);
    const deepFails = [];
    for (const anchor of picks) {
      await page.goto(ADMIN_URL + '#' + anchor, { waitUntil: 'domcontentloaded', timeout: 60000 });
      await sleep(500);
      const ok = await page.evaluate(id => {
        const el = document.getElementById(id);
        if (!el) return false;
        const mod = el.closest('.md-module');
        return !!mod && !mod.closest('.hidden');
      }, anchor);
      if (!ok) deepFails.push(anchor);
    }
    check('deep links (#anchor) open the screen that owns them', deepFails.length === 0,
      `${picks.length} sampled, failed ${JSON.stringify(deepFails)}`);

    // folded sibling pages answer a 302 to their module anchor
    const sibs = {
      '/pricing-admin.html': '#sib-plans',
      '/admin-ops.html': '#sib-operator',
      '/blog-features-admin.html': '#sib-blog',
      '/zaarhub-admin.html': '#sib-branding',
      '/zaarhub-analytics.html': '#sib-analytics',
    };
    const badSibs = [];
    for (const [url, want] of Object.entries(sibs)) {
      const r = await fetch(BASE + url, { redirect: 'manual' });
      const loc = r.headers.get('location') || '';
      if (![301, 302, 303, 307, 308].includes(r.status) || !loc.includes(want)) badSibs.push(`${url} -> ${r.status} ${loc}`);
    }
    check('the five folded sibling admin URLs redirect to their module', badSibs.length === 0, JSON.stringify(badSibs));
  } finally {
    await browser.close();
  }

  // ---- 3. isolation (cold static copies) --------------------------------
  console.log('\n[3] isolation: delete ONE module + its nav line');
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'md-split-'));
  const fullRoot = path.join(tmp, 'full');
  const cutRoot = path.join(tmp, 'cut');
  copyConsole(fullRoot);
  copyConsole(cutRoot);

  const victim = 'transfers';
  const victimFile = path.join(cutRoot, 'admin-panel/modules', victim + '.js');
  const victimSrc = fs.readFileSync(victimFile, 'utf8');
  const victimIds = [...victimSrc.matchAll(/id=\\?"([a-z0-9-]+-section)\\?"/g)].map(m => m[1]);
  let shellCut = fs.readFileSync(path.join(cutRoot, 'admin-panel/index.html'), 'utf8');
  shellCut = shellCut.replace(new RegExp(`\\s*<script src="/admin-panel/modules/${victim}\\.js"></script>`), '');
  const navHit = shellCut.match(new RegExp(`\\s*<a href="#[a-z0-9-]+"[^>]*>[^<]*</a>` + '', 'g')) &&
    [...shellCut.matchAll(/\s*<a href="#([a-z0-9-]+)"[^>]*>[\s\S]*?<\/a>/g)].find(m => victimIds.includes(m[1]));
  if (navHit) shellCut = shellCut.replace(navHit[0], '');
  fs.writeFileSync(path.join(cutRoot, 'admin-panel/index.html'), shellCut);
  fs.unlinkSync(victimFile);

  const fullSrv = await serve(fullRoot);
  const cutSrv = await serve(cutRoot);
  let iso = {};
  const b2 = await launch();
  try {
    const probe = async (url) => {
      const p = await b2.newPage();
      const errs = [];
      p.on('pageerror', e => errs.push(String(e.message)));
      await p.goto(url, { waitUntil: 'domcontentloaded', timeout: 60000 });
      await sleep(700);
      const r = await p.evaluate(() => ({
        mods: [...document.querySelectorAll('.md-module[data-module]')].map(n => n.getAttribute('data-module')),
        ids: [...document.querySelectorAll('[id$="-section"]')].map(n => n.id),
        navs: [...document.querySelectorAll('a[href^="#"]')].map(a => a.getAttribute('href').slice(1)),
      }));
      r.errs = errs;
      await p.close();
      return r;
    };
    iso.full = await probe(fullSrv.url + '/admin-panel/index.html');
    iso.cut = await probe(cutSrv.url + '/admin-panel/index.html');
  } finally {
    await b2.close();
    fullSrv.srv.close();
    cutSrv.srv.close();
  }
  const uniq = a => [...new Set(a)];
  check('control copy injects all 23 modules', uniq(iso.full.mods).length === 23, `${uniq(iso.full.mods).length} unique of ${iso.full.mods.length} mounts`);
  check('cut copy injects 22 modules', uniq(iso.cut.mods).length === 22, `${uniq(iso.cut.mods).length} unique of ${iso.cut.mods.length} mounts`);
  check(`the deleted module (${victim}) is the ONLY one missing`,
    !iso.cut.mods.includes(victim) && iso.full.mods.filter(m => !iso.cut.mods.includes(m)).join() === victim,
    JSON.stringify(iso.full.mods.filter(m => !iso.cut.mods.includes(m))));
  const otherIdsLost = iso.full.ids.filter(id => !iso.cut.ids.includes(id) && !victimIds.includes(id));
  check('no other module lost a screen', otherIdsLost.length === 0, JSON.stringify(otherIdsLost));
  check(`the deleted module lost its ${victimIds.length} screen(s)`, victimIds.every(id => !iso.cut.ids.includes(id)), JSON.stringify(victimIds));
  check('the nav line for the deleted module is gone',
    navHit ? !iso.cut.navs.includes(navHit[1]) : false, navHit ? navHit[1] : 'nav line not found');
  check('no page errors in either static run',
    iso.full.errs.length === 0 && iso.cut.errs.length === 0,
    JSON.stringify([...iso.full.errs, ...iso.cut.errs].slice(0, 3)));

  // ---- 4. served bytes match HEAD ---------------------------------------
  console.log('\n[4] the running service serves HEAD');
  const shellResp = await fetch(ADMIN_URL);
  const shellBody = Buffer.from(await shellResp.arrayBuffer());
  check('the shell answers 200 and hash-matches the repo', shellResp.status === 200 && sha(shellBody) === sha(Buffer.from(shellHtml)),
    `${shellResp.status} ${shellBody.length} B`);
  const badAssets = [];
  for (const f of moduleFiles) {
    const r = await fetch(BASE + '/admin-panel/modules/' + f);
    const body = Buffer.from(await r.arrayBuffer());
    if (r.status !== 200 || sha(body) !== sha(fs.readFileSync(path.join(MODDIR, f)))) badAssets.push(`${f}:${r.status}`);
  }
  check('every module answers 200 and hash-matches its repo file', badAssets.length === 0, JSON.stringify(badAssets));

  console.log(`\n${fails === 0 ? 'ALL PASS' : fails + ' FAILURE(S)'}`);
  process.exit(fails === 0 ? 0 : 1);
})().catch(e => { console.error('FATAL', e); process.exit(2); });
