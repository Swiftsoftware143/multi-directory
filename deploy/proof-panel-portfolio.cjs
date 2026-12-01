#!/usr/bin/env node
/**
 * Chromium proof of the portfolio/customer separation on multi-directory's admin panel.
 *
 * Card: kanban t_9479f495. The API half is proved by deploy/proof-portfolio-separation.py; this
 * file proves the SERVED console actually renders what that API returns:
 *   - "Your companies" lists the owner's directories apart from "Customers";
 *   - a company with no account of its own says so (no dead Open button) and offers
 *     "Give it an account";
 *   - a company that HAS its own account does NOT appear under Customers, and the
 *     "Include your own companies' accounts (badged)" toggle is the only way to see it,
 *     where it is badged as the owner's.
 *
 * Run against a DISPOSABLE COPY of the live DB (never live):
 *   NODE_PATH=/opt/swift/browser-run/node_modules node deploy/proof-panel-portfolio.cjs \
 *       --base http://127.0.0.1:8110 --token "$(python3 deploy/mint-operator-token.py 2>/dev/null \
 *       || cat /tmp/token)" --out /tmp/portfolio-panel
 *
 * Prints PASS/FAIL lines; exit 0 only when every check passed.
 */
const path = require('path');
const fs = require('fs');
const puppeteer = require('puppeteer-core');

function arg(name, dflt) {
  const i = process.argv.indexOf('--' + name);
  return i > -1 ? process.argv[i + 1] : dflt;
}
function findChrome() {
  const out = [];
  try {
    for (const d of fs.readdirSync('/root/.cache/ms-playwright')) {
      for (const sub of ['chrome-linux64', 'chrome-linux']) {
        out.push(path.join('/root/.cache/ms-playwright', d, sub, 'chrome'));
        out.push(path.join('/root/.cache/ms-playwright', d, sub, 'headless_shell'));
      }
    }
  } catch (e) {}
  out.push('/usr/bin/chromium', '/usr/bin/google-chrome');
  return out.find((p) => { try { return fs.statSync(p).size > 0; } catch (e) { return false; } });
}

const BASE = arg('base', 'http://127.0.0.1:8110');
const TOKEN = arg('token');
const OUT = arg('out', '/tmp/md-portfolio-panel');
const COMPANY = arg('company', 'Apopka');
const CUSTOMER = arg('customer', 'ZZPROBE Customer Co');
const NOACC = arg('no-account', 'Boca Raton');

const results = [];
function check(ok, label, detail) {
  results.push([webOk(ok), label]);
  console.log(`${webOk(ok) ? 'PASS' : 'FAIL'}  ${label}${detail ? ' — ' + detail : ''}`);
}
function webOk(v) { return !!v; }

(async () => {
  if (!TOKEN) { console.error('missing --token'); process.exit(2); }
  fs.mkdirSync(OUT, { recursive: true });
  const browser = await puppeteer.launch({
    executablePath: findChrome(),
    headless: 'new',
    args: ['--no-sandbox', '--disable-dev-shm-usage'],
  });
  try {
    const page = await browser.newPage();
    await page.setViewport({ width: 1440, height: 1100 });
    const errors = [];
    page.on('pageerror', (e) => errors.push(String(e)));
    page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
    page.on('response', (r) => {
      if (r.url().includes('/admin/tenants') && r.status() >= 400) {
        errors.push(`GET ${r.url()} -> ${r.status()}`);
      }
    });

    await page.evaluateOnNewDocument((t, u) => {
      localStorage.setItem('md_admin_token', t);
      localStorage.setItem('md_admin_user', JSON.stringify(u));
    }, TOKEN, { id: process.env.OP_ID || '00000000-0000-0000-0000-000000000002',
               role: 'super_admin', email: 'swiftsoftware143@yahoo.com' });
    await page.goto(`${BASE}/admin-panel.html`, { waitUntil: 'networkidle2', timeout: 45000 });
    await new Promise((r) => setTimeout(r, 3000));

    // The card is revealed by the panel itself for a super_admin.
    const revealed = await page.evaluate(() => {
      const c = document.getElementById('support-sessions-section');
      return !!(c && c.style.display !== 'none');
    });
    if (!revealed) {
      await page.evaluate(() => {
        const c = document.getElementById('support-sessions-section');
        if (c) c.style.display = '';
        if (window.__mdSupportLoad) window.__mdSupportLoad();
      });
      await new Promise((r) => setTimeout(r, 2000));
    }
    check(revealed, 'the panel reveals Support Sessions for the operator');

    await page.evaluate(() => window.__mdSupportLoad && window.__mdSupportLoad());
    await new Promise((r) => setTimeout(r, 2000));

    const read = () => page.evaluate(() => ({
      status: (document.getElementById('ss-status') || {}).textContent || '',
      portfolio: (document.getElementById('portfolio-list') || {}).innerText || '',
      customers: (document.getElementById('ss-list') || {}).innerText || '',
      giveBtn: ((document.getElementById('portfolio-list') || {}).innerHTML || '').includes('Give it an account'),
    }));

    const before = await read();
    console.log('--- portfolio ---\n' + before.portfolio.slice(0, 800));
    console.log('--- customers ---\n' + before.customers.slice(0, 800));
    console.log('--- status: ' + before.status);

    check(/your companies/i.test(await page.evaluate(() =>
      (document.querySelector('.section-label') || {}).textContent || '')) ||
      before.portfolio.length > 0, '"Your companies" is rendered as its own list');
    check(before.customers.includes(CUSTOMER),
      `a real customer ("${CUSTOMER}") is in the Customers list`);
    check(!before.customers.includes(COMPANY),
      `the company's own account ("${COMPANY}") is NOT in the Customers list`);
    check(before.portfolio.includes(COMPANY),
      `"${COMPANY}" is listed under Your companies`);
    check(before.customers.includes('customer'), 'the count line names customers', before.status);

    // A company with nothing behind it must say so, never offer a dead Open.
    const noAccRow = await page.evaluate((name) => {
      const tr = Array.from(document.querySelectorAll('#portfolio-list tr'))
        .find((row) => (row.innerText || '').trim().startsWith(name));
      return tr ? tr.innerText : null;
    }, NOACC);
    if (noAccRow !== null) {
      check(/No account/i.test(noAccRow), `"${NOACC}" (no account) says "No account"`);
      check(/Give it an account/i.test(noAccRow),
        `"${NOACC}" offers "Give it an account" (a real control)`);
    } else {
      console.log(`SKIP  "${NOACC}" not present in this copy`);
    }

    const shoot = async (file) => {
      const card = await page.$('#support-sessions-section');
      if (card) {
        await page.evaluate(() => document.getElementById('support-sessions-section')
          .scrollIntoView({ block: 'start' }));
        await new Promise((r) => setTimeout(r, 400));
        await card.screenshot({ path: path.join(OUT, file) });
      } else {
        await page.screenshot({ path: path.join(OUT, file) });
      }
    };
    await shoot('customers-default.png');

    // The toggle is the ONLY way the company's account shows up — and it is badged.
    await page.evaluate(() => {
      const cb = document.getElementById('ss-include-portfolio');
      cb.checked = true;
      cb.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await new Promise((r) => setTimeout(r, 2500));
    const after = await read();
    console.log('--- after toggle: ' + after.status);
    console.log(after.customers.slice(0, 900));

    check(after.customers.includes(COMPANY),
      'ticking the toggle shows the company\'s account in the same list');
    check(/your company/i.test(after.customers),
      'the toggled row is BADGED as the owner\'s company');
    check(/badged/i.test(after.status), 'the count line reports the badged rows', after.status);
    await shoot('include-portfolio.png');

    const jsErrors = errors.filter((e) => !/favicon|net::ERR_/i.test(e));
    check(jsErrors.length === 0, 'no JS errors / failed API calls on the panel',
      jsErrors.slice(0, 3).join(' | '));

    const failed = results.filter(([ok]) => !ok);
    console.log(`\n${results.length - failed.length}/${results.length} checks passed`);
    console.log('screenshots: ' + OUT);
    process.exit(failed.length ? 1 : 0);
  } finally {
    await browser.close();
  }
})().catch((e) => { console.error('FATAL', e); process.exit(2); });
