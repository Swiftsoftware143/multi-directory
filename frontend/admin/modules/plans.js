/* Module: plans — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("plans", "      <!-- \ud83d\udcb3 Payment gateways (kanban t_3f82bba8). Before this the payment_providers API had NO\n           UI at all, so a gateway could only be armed with curl \u2014 and the API allowed arming it\n           with no webhook verification value, which made the receiver accept forged events. -->\n      <div class=\"feature-card\" id=\"payment-gateways-section\">\n        <h3>\ud83d\udcb3 Payment Gateways\n          <a class=\"pk-guide\" style=\"float:right;font-size:.78rem\" href=\"/guides/api-keys-setup.html#payment-gateways\" target=\"_blank\" rel=\"noopener\">\ud83d\udcd8 Setup guide \u2192</a>\n        </h3>\n        <p class=\"feature-subtitle\">Where customers actually pay. Choose your gateway here \u2014 <b>Stripe</b>, <b>PayPal</b>, <b>NMI</b> or <b>EPD</b>.\n          Saved credentials are encrypted at rest and never sent back to the browser, so these fields are write-only.\n          Only gateways with a live receiver (<b>Stripe</b> and <b>PayPal</b> today) can be switched on: a receiver <b>cannot be armed without its webhook verification value</b>, and it refuses any event it cannot verify \u2014 otherwise a forged \"payment complete\" would hand out paid features for free. The other gateways are listed so you can record your choice; they show <b>\"no receiver yet\"</b> and cannot be activated until the receiver is built.</p>\n        <div id=\"pg-loading\" class=\"loading-state\"><span class=\"spinner\"></span> Loading payment gateways...</div>\n        <div id=\"pg-list\"></div>\n        <div style=\"margin-top:14px;border-top:1px solid var(--border,#1e2a3a);padding-top:12px\">\n          <div class=\"em-grid\">\n            <div class=\"em-field\"><label>Gateway</label><select id=\"pg-type\" onchange=\"window.__pgTypeChanged()\">\n              <option value=\"stripe\">Stripe</option>\n              <option value=\"paypal\">PayPal</option>\n              <option value=\"nmi\">NMI (no receiver yet)</option>\n              <option value=\"epd\">EPD (no receiver yet)</option>\n              <option value=\"square\">Square (no receiver yet)</option>\n              <option value=\"paddle\">Paddle (no receiver yet)</option>\n            </select></div>\n            <div class=\"em-field\"><label>Label</label><input id=\"pg-label\" placeholder=\"e.g. ZaarHub live Stripe\"></div>\n            <div class=\"em-field\"><label>API key / client credentials</label><input id=\"pg-api-key\" type=\"password\" placeholder=\"leave blank to keep the stored value\"><span class=\"pg-field-help\" id=\"pg-api-key-help\"></span></div>\n            <div class=\"em-field\"><label id=\"pg-webhook-label\">Webhook verification value</label><input id=\"pg-webhook-secret\" type=\"password\" placeholder=\"leave blank to keep the stored value\"><span class=\"pg-field-help\" id=\"pg-webhook-help\"></span></div>\n            <div class=\"em-field\"><label>Publishable key (optional)</label><input id=\"pg-publishable-key\" placeholder=\"pk_\u2026\"></div>\n            <div class=\"em-field\"><label>Environment</label><select id=\"pg-test-mode\"><option value=\"true\">Test / sandbox</option><option value=\"false\">Live</option></select></div>\n            <div class=\"em-field\"><label>Status</label><select id=\"pg-active\"><option value=\"false\">Disabled</option><option value=\"true\">Active (receiver live)</option></select></div>\n          </div>\n          <p class=\"pg-field-help\" id=\"pg-webhook-url\" style=\"margin-top:8px\"></p>\n          <div class=\"em-field\" id=\"pg-webhook-url-wrap\" style=\"margin-top:6px;display:none\">\n            <label>Endpoint URL \u2014 paste this into your gateway's dashboard</label>\n            <div style=\"display:flex;gap:8px;align-items:center\">\n              <input id=\"pg-webhook-url-value\" readonly onclick=\"this.select()\">\n              <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__pgCopyUrl()\">Copy</button>\n            </div>\n          </div>\n          <div class=\"pk-controls\" style=\"margin-top:10px\">\n            <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__pgSave()\">Save gateway</button>\n            <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__pgDelete()\">Delete gateway</button>\n            <span class=\"feature-status\" id=\"pg-status\"></span>\n          </div>\n        </div>\n      </div>\n\n      <!-- \ud83c\udfe6 Clearinghouse (Round 11 / T3) \u2014 the monthly settlement that closes the\n           money loop: invoices to issuing businesses, payouts to redeeming ones, the\n           spread as platform revenue. Rates/caps/cycle/provider are all editable here\n           and stored in point_treasury. With no payment provider configured a run is\n           recorded as pending_provider \u2014 the ledger stays correct and nothing is\n           ever reported as paid that was not paid. -->\n      <div class=\"feature-card\" id=\"clearinghouse-section\">\n        <h3>\ud83c\udfe6 Clearinghouse Settlement\n          <span class=\"pk-badge pk-missing\" id=\"ch-badge\" style=\"float:right\">loading\u2026</span>\n        </h3>\n        <p class=\"feature-subtitle\">Turns the loyalty ledger into money: each issuing business is <b>invoiced</b>, each redeeming business is <b>reimbursed</b>, and the spread stays with the platform. Runs are idempotent per period \u2014 re-running a period returns the existing run instead of billing twice.</p>\n\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n          <select class=\"pk-input\" id=\"ch-directory\" onchange=\"window.__chLoad()\"></select>\n          <span class=\"pk-badge pk-missing\" id=\"ch-provider-badge\">provider: checking\u2026</span>\n        </div>\n\n        <div class=\"em-grid\" style=\"margin-top:10px\">\n          <div class=\"em-field\"><label>Issue rate \u2014 dollars per point issued</label><input id=\"ch-issue-rate\" placeholder=\"0.01\"></div>\n          <div class=\"em-field\"><label>Redeem rate \u2014 dollars per point redeemed</label><input id=\"ch-redeem-rate\" placeholder=\"0.008\"></div>\n          <div class=\"em-field\"><label>Cycle day (1\u201328)</label><input id=\"ch-cycle-day\" type=\"number\" min=\"1\" max=\"28\" placeholder=\"1\"></div>\n          <div class=\"em-field\"><label>Currency</label><input id=\"ch-currency\" placeholder=\"USD\"></div>\n          <div class=\"em-field\"><label>Minimum payout (cents)</label><input id=\"ch-min-payout\" type=\"number\" min=\"0\" placeholder=\"0\"></div>\n          <div class=\"em-field\"><label>ZaarCash expiry (days)</label><input id=\"ch-expiry-days\" type=\"number\" min=\"1\" placeholder=\"365\"></div>\n          <div class=\"em-field\"><label>Float floor \u2014 smallest reserve the programme will run on ($)</label><input id=\"ch-min-float\" type=\"number\" min=\"0\" step=\"0.01\" placeholder=\"100\"></div>\n          <div class=\"em-field\"><label>Float coverage \u2014 % of the ZaarCash members hold (0 = off)</label><input id=\"ch-float-coverage\" type=\"number\" min=\"0\" max=\"100\" step=\"1\" placeholder=\"100\"></div>\n          <div class=\"em-field\"><label>Float burn \u2014 months of redemptions to hold (0 = off)</label><input id=\"ch-float-burn\" type=\"number\" min=\"0\" max=\"12\" step=\"0.5\" placeholder=\"1\"></div>\n          <div class=\"em-field\"><label>Overage rate \u2014 $/point beyond a plan's allowance</label><input id=\"ch-overage-rate\" placeholder=\"0.01\"></div>\n          <div class=\"em-field\"><label>Overage policy \u2014 beyond the allowance</label><select id=\"ch-overage-mode\">\n            <option value=\"bill\">Bill the overage (consented, capped)</option>\n            <option value=\"pause\">Pause earning at the allowance</option>\n          </select></div>\n          <div class=\"em-field\"><label>Overage cap (ZaarCash; 0 = uncapped)</label><input id=\"ch-overage-cap\" type=\"number\" min=\"0\" placeholder=\"0\"></div>\n          <!-- Options are built at load time from the API's own `known_providers` (only providers\n               with a real payout adapter) \u2014 never hardcoded here, so the operator can never pick\n               one the clearinghouse cannot actually pay through. -->\n          <div class=\"em-field\"><label>Payment provider</label><select id=\"ch-provider\">\n            <option value=\"\">Auto (first configured provider)</option>\n          </select></div>\n          <div class=\"em-field\"><label>Payout destination (Stripe connected account ID)</label><input id=\"ch-payout-destination\" placeholder=\"acct_\u2026 \u2014 where reimbursements are sent\"><span class=\"feature-status\" style=\"font-size:.72rem\">Required for live Stripe payouts. Leave blank to inherit the destination stored on the Stripe provider key.</span></div>\n          <div class=\"em-field\"><label>Settlement enabled</label><select id=\"ch-enabled\"><option value=\"true\">Enabled</option><option value=\"false\">Disabled</option></select></div>\n        </div>\n        <div class=\"feature-status\" style=\"margin-top:6px\">Float rule \u2014 three conditions, redemptions hold if any fails: <b>coverage</b> (% of the ZaarCash members still hold), <b>burn</b> (months of last-30-day redemptions) and the dollar <b>floor</b>. 0 turns a condition off. The Treasury card below shows the live verdict. A business is never charged for this \u2014 only redemptions pause, and ZaarCash stays valid.</div>\n        <div class=\"pk-controls\" style=\"margin-top:8px\">\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__chSaveSettings()\">Save settlement settings</button>\n          <span class=\"feature-status\" id=\"ch-settings-status\"></span>\n        </div>\n\n        <div class=\"pk-controls\" style=\"margin-top:12px;flex-wrap:wrap;gap:8px\">\n          <input class=\"pk-input\" id=\"ch-period-start\" type=\"date\" style=\"flex:0 1 160px\" title=\"period start (inclusive) \u2014 leave both blank for the previous month\">\n          <input class=\"pk-input\" id=\"ch-period-end\" type=\"date\" style=\"flex:0 1 160px\" title=\"period end (inclusive)\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__chPreview()\">Preview (dry run)</button>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__chRun()\">Run settlement</button>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__chExpire()\">Expire ZaarCash (policy)</button>\n          <button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__chSendStatements()\">\u2709\ufe0f Send statements now</button>\n        </div>\n        <!-- The scheduler's own panel: last run, next scheduled run, armed/off, the\n             cycle day and the expiry policy \u2014 all read from the API, none of it\n             compiled into this page. -->\n        <div id=\"ch-schedule\" style=\"margin-top:12px\"></div>\n        <!-- Treasury position \u2014 read straight from point_treasury (rates included),\n             nothing hardcoded: the admin sees the money the clearinghouse holds. -->\n        <div class=\"pk-controls\" style=\"margin-top:12px\">\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__chTreasury()\">\ud83c\udfe6 Treasury position</button>\n          <span class=\"feature-status\" id=\"ch-treasury-status\"></span>\n        </div>\n        <div id=\"ch-treasury\" style=\"margin-top:8px\"></div>\n        <div class=\"feature-status\" id=\"ch-status\">settlement not loaded yet</div>\n        <div id=\"ch-preview\"></div>\n        <div id=\"ch-runs\" style=\"margin-top:14px\"></div>\n      </div>\n\n      <!-- \ud83d\udca0 Plan Tiers (card B113) \u2014 plan_tiers carried a full API and NO admin control at all,\n           so changing a plan's price, limits or feature gates was curl-only. That is a defect by\n           David's own rule (\"everything configurable in the admin panel, no SQL, no script\").\n           This card is the control. The \"Monthly point allowance\" field is the loyalty points the\n           subscription prepays per month \u2014 size it against the $0.008/point payout cost, not the\n           $0.01 face value (Premium = 12,000, NOT 15,000). -->\n      <div class=\"feature-card\" id=\"plan-tiers-section\">\n        <h3>\ud83d\udca0 Plan Tiers\n          <span class=\"pk-badge pk-missing\" id=\"pt-badge\" style=\"float:right\">loading\u2026</span>\n        </h3>\n        <p class=\"feature-subtitle\">The plans a business can choose from, and what each one unlocks. Edit a tier's price, its limits and its feature gates here \u2014 then Save. Changes take effect immediately for every directory using the tier.</p>\n        <div id=\"pt-list\"></div>\n        <div class=\"feature-status\" id=\"pt-status\"></div>\n      </div>\n\n      <!-- \ud83e\uddfe Plan Subscriptions (card B91 / B117 #100) \u2014 business_subscriptions carried a full\n           /monetization/subscriptions CRUD API and ZERO admin control, so linking a business to a\n           plan tier (and recording what it paid, its cycle, and its Stripe or external-checkout\n           reference) could only be done by curl. That is a defect by David's own rule (\"everything\n           configurable in the admin panel, no SQL, no script\"). This card is the control: it lists\n           every subscription, lets the operator link a business to a plan tier, set the dates, the\n           amount and the payment references, and edit or remove one. -->\n      <div class=\"feature-card\" id=\"subscriptions-section\">\n        <h3>\ud83e\uddfe Plan Subscriptions\n          <span class=\"pk-badge pk-missing\" id=\"psub-badge\" style=\"float:right\">loading\u2026</span>\n        </h3>\n        <p class=\"feature-subtitle\">Who is on a paid plan, and what they are being charged. Link a business to one of your plan tiers, record the amount, the billing cycle and the dates, and paste in the payment provider's subscription or external-checkout reference if the customer pays somewhere else. Operator-only; changes take effect immediately.</p>\n\n        <div style=\"font-weight:600;font-size:.9rem;margin:4px 0 8px\">Add a subscription</div>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:6px\">\n          <label style=\"font-size:.75rem;flex:1;min-width:260px;display:flex;flex-direction:column;gap:3px\">Business (type 2+ letters to search)\n            <input class=\"pk-input\" id=\"psub-biz\" autocomplete=\"off\" placeholder=\"Search businesses by name\u2026\" oninput=\"window.__planSubSearchBiz()\"></label>\n          <label style=\"font-size:.75rem;min-width:220px;display:flex;flex-direction:column;gap:3px\">Plan\n            <select class=\"pk-input\" id=\"psub-tier\"></select></label>\n        </div>\n        <div id=\"psub-biz-results\" style=\"font-size:.8rem;margin-bottom:8px\"></div>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:8px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Status\n            <select class=\"pk-input\" id=\"psub-status-sel\"></select></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Billing cycle\n            <select class=\"pk-input\" id=\"psub-cycle\"></select></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Amount paid\n            <input class=\"pk-input\" id=\"psub-price\" type=\"number\" step=\"0.01\" min=\"0\" placeholder=\"0.00\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Currency\n            <input class=\"pk-input\" id=\"psub-currency\" placeholder=\"USD\" value=\"USD\" style=\"width:90px\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Start date\n            <input class=\"pk-input\" id=\"psub-start\" type=\"date\"></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">End date (optional)\n            <input class=\"pk-input\" id=\"psub-end\" type=\"date\"></label>\n          <label style=\"font-size:.78rem;display:flex;align-items:center;gap:6px;margin-top:14px\"><input type=\"checkbox\" id=\"psub-auto-renew\" checked> renews automatically</label>\n        </div>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:10px\">\n          <label style=\"font-size:.75rem;flex:1;min-width:240px;display:flex;flex-direction:column;gap:3px\">Stripe subscription reference (optional)\n            <input class=\"pk-input\" id=\"psub-stripe\" placeholder=\"e.g. sub_1Abc\u2026 \u2014 leave blank if payment is handled elsewhere\"></label>\n          <label style=\"font-size:.75rem;flex:1;min-width:240px;display:flex;flex-direction:column;gap:3px\">External checkout reference (optional)\n            <input class=\"pk-input\" id=\"psub-external\" placeholder=\"e.g. invoice or order number from another checkout\"></label>\n          <button class=\"btn btn-accent btn-sm\" style=\"align-self:flex-end\" onclick=\"window.__planSubCreate()\">+ Add subscription</button>\n        </div>\n        <div id=\"psub-list\"></div>\n        <div class=\"feature-status\" id=\"psub-status\"></div>\n      </div>", 'main');
MDAdmin.inject("plans", "<style>\n.sib-plans{\n    --bg-page: #12121a;\n    --bg-card: #1F1F1F;\n    --bg-input: #16161d;\n    --border: rgba(255,255,255,0.08);\n    --border-hover: rgba(255,255,255,0.20);\n    --text-primary: #eef4f8;\n    --text-secondary: #9fb0bd;\n    --text-tertiary: #6b7d8a;\n    --accent: #8bd3ff;\n    --accent-hover: #66c2ff;\n    --danger: #f87171;\n    --success: #4ade80;\n    --warning: #fbbf24;\n    --radius: 8px;\n    --radius-sm: 6px;\n  }.sib-plans *{ margin: 0; padding: 0; box-sizing: border-box; }.sib-plans{\n    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;\n    background: var(--bg-page);\n    color: var(--text-primary);\n    font-size: 0.875rem;\n    line-height: 1.5;\n  }.sib-plans a{ color: var(--accent); }.sib-plans .header{\n    background: #0d0d14;\n    border-bottom: 1px solid var(--border);\n    position: sticky; top: 0; z-index: 100;\n  }.sib-plans .header-inner{\n    max-width: 1280px; margin: 0 auto; padding: 0 24px; min-height: 56px;\n    display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap;\n  }.sib-plans .header-brand{ display: flex; align-items: center; gap: 10px; color: var(--text-primary); font-weight: 700; text-decoration: none; font-size: 1rem; }.sib-plans .header-brand .dot{ color: var(--accent); font-size: 1.1rem; }.sib-plans .header-actions{ display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }.sib-plans .wrap{ max-width: 1280px; margin: 0 auto; padding: 24px; }.sib-plans .card{\n    background: var(--bg-card); border: 1px solid var(--border);\n    border-radius: var(--radius); padding: 20px; margin-bottom: 20px;\n  }.sib-plans .card h2{ font-size: 1.05rem; margin-bottom: 4px; }.sib-plans .card h2 .tag{ font-size: 0.7rem; font-weight: 600; color: var(--text-tertiary); text-transform: uppercase; letter-spacing: .08em; margin-left: 8px; }.sib-plans .card p.sub{ color: var(--text-secondary); font-size: 0.8125rem; margin-bottom: 16px; }.sib-plans .btn{\n    display: inline-flex; align-items: center; gap: 6px;\n    padding: 6px 14px; border-radius: var(--radius-sm); border: 1px solid transparent;\n    background: var(--bg-input); color: var(--text-primary);\n    font-size: 0.8125rem; font-weight: 600; cursor: pointer; text-decoration: none;\n    font-family: inherit; height: 32px;\n  }.sib-plans .btn:hover{ border-color: var(--border-hover); }.sib-plans .btn:disabled{ opacity: .5; cursor: not-allowed; }.sib-plans .btn-accent{ background: rgba(139,211,255,0.14); border-color: rgba(139,211,255,0.35); color: var(--accent); }.sib-plans .btn-accent:hover{ background: rgba(139,211,255,0.22); }.sib-plans .btn-ghost{ background: transparent; border-color: var(--border); color: var(--text-secondary); }.sib-plans .btn-danger{ background: rgba(248,113,113,0.12); border-color: rgba(248,113,113,0.35); color: var(--danger); }.sib-plans .btn-sm{ height: 26px; padding: 2px 10px; font-size: 0.75rem; }.sib-plans input,.sib-plans select,.sib-plans textarea{\n    background: var(--bg-input); border: 1px solid var(--border); color: var(--text-primary);\n    border-radius: var(--radius-sm); padding: 7px 9px; font-size: 0.8125rem;\n    font-family: inherit; width: 100%;\n  }.sib-plans input:focus,.sib-plans select:focus,.sib-plans textarea:focus{ outline: none; border-color: var(--accent); }.sib-plans label{ display: block; font-size: 0.72rem; color: var(--text-secondary); margin-bottom: 4px; font-weight: 600; }.sib-plans .grid{ display: grid; gap: 12px; }.sib-plans .grid-2{ grid-template-columns: repeat(2, minmax(0,1fr)); }.sib-plans .grid-3{ grid-template-columns: repeat(3, minmax(0,1fr)); }.sib-plans .grid-4{ grid-template-columns: repeat(4, minmax(0,1fr)); }@media (max-width: 900px){.sib-plans .grid-3,.sib-plans .grid-4,.sib-plans .grid-2{ grid-template-columns: 1fr; } }.sib-plans table{ width: 100%; border-collapse: collapse; font-size: 0.8125rem; }.sib-plans th{\n    text-align: left; font-size: 0.7rem; text-transform: uppercase; letter-spacing: .06em;\n    color: var(--text-tertiary); padding: 8px 10px; border-bottom: 1px solid var(--border); white-space: nowrap;\n  }.sib-plans td{ padding: 9px 10px; border-bottom: 1px solid var(--border); vertical-align: middle; }.sib-plans tr:last-child td{ border-bottom: none; }.sib-plans td.num{ font-variant-numeric: tabular-nums; }.sib-plans .mono{ font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 0.78rem; }.sib-plans .badge{ display: inline-block; font-size: 0.68rem; font-weight: 700; padding: 2px 8px; border-radius: 100px; text-transform: uppercase; letter-spacing: .04em; }.sib-plans .badge-active{ background: rgba(74,222,136,0.12); color: var(--success); }.sib-plans .badge-inactive{ background: rgba(248,113,113,0.12); color: var(--danger); }.sib-plans .badge-featured{ background: rgba(251,191,36,0.12); color: var(--warning); }.sib-plans .badge-muted{ background: rgba(255,255,255,0.06); color: var(--text-tertiary); }.sib-plans .chip{ display: inline-block; background: var(--bg-input); border: 1px solid var(--border); border-radius: 100px; padding: 1px 8px; margin: 1px 3px 1px 0; font-size: 0.7rem; color: var(--text-secondary); }.sib-plans .msg{ display: none; margin-top: 12px; padding: 9px 12px; border-radius: var(--radius-sm); font-size: 0.8125rem; border: 1px solid transparent; white-space: pre-wrap; word-break: break-word; }.sib-plans .msg.show{ display: block; }.sib-plans .msg.ok{ background: rgba(74,222,136,0.10); border-color: rgba(74,222,136,0.30); color: var(--success); }.sib-plans .msg.err{ background: rgba(248,113,113,0.10); border-color: rgba(248,113,113,0.30); color: var(--danger); }.sib-plans .msg.warn{ background: rgba(251,191,36,0.10); border-color: rgba(251,191,36,0.30); color: var(--warning); }.sib-plans .msg.info{ background: rgba(139,211,255,0.08); border-color: rgba(139,211,255,0.25); color: var(--accent); }.sib-plans .row-actions{ display: flex; gap: 6px; flex-wrap: wrap; }.sib-plans .toolbar{ display: flex; gap: 8px; align-items: center; flex-wrap: wrap; margin-bottom: 14px; }.sib-plans .scope-box{ background: var(--bg-input); border: 1px solid var(--border); border-radius: var(--radius-sm); padding: 12px; margin-bottom: 16px; }.sib-plans .auth-banner{ display: none; }.sib-plans .auth-banner.show{ display: block; }.sib-plans .empty{ color: var(--text-tertiary); padding: 14px 0; font-size: 0.8125rem; }.sib-plans .muted{ color: var(--text-tertiary); font-size: 0.75rem; }.sib-plans .kv{ color: var(--text-secondary); font-size: 0.78rem; }.sib-plans hr.sep{ border: none; border-top: 1px solid var(--border); margin: 18px 0; }.sib-plans .toast{\n    position: fixed; bottom: 20px; right: 20px; max-width: 420px; z-index: 999;\n    background: #1c1c24; border: 1px solid var(--border-hover); border-radius: var(--radius);\n    padding: 12px 16px; font-size: 0.8125rem; box-shadow: 0 12px 32px rgba(0,0,0,.5);\n    transform: translateY(140%); transition: transform .25s ease; color: var(--text-primary);\n  }.sib-plans .toast.show{ transform: translateY(0); }.sib-plans .toast.ok{ border-color: rgba(74,222,136,0.4); }.sib-plans .toast.err{ border-color: rgba(248,113,113,0.4); }\n\n</style>\n<div class=\"sib-screen sib-plans\" style=\"max-width:1200px;margin:24px auto;padding:0 24px\">\n\n\n<div class=\"header\">\n  <div class=\"header-inner\">\n    <a class=\"header-brand\" href=\"/admin-panel\"><span class=\"dot\">&#9679;</span> ZaarHub Pricing Admin</a>\n    <div class=\"header-actions\">\n      <span class=\"muted\" id=\"auth-state\">checking auth&hellip;</span>\n      <button class=\"btn btn-ghost btn-sm\" id=\"btn-refresh\">Refresh all</button>\n      <a class=\"btn btn-ghost btn-sm\" href=\"/admin-panel\">Admin Panel</a>\n      <a class=\"btn btn-ghost btn-sm\" href=\"/admin-panel\">Sign in</a>\n      <button class=\"btn btn-ghost btn-sm\" id=\"btn-signout\" style=\"display:none\">Sign out</button>\n    </div>\n  </div>\n</div>\n\n<div class=\"wrap\">\n\n  <!-- ===== AUTH BANNER ===== -->\n  <div class=\"card auth-banner\" id=\"auth-banner\" style=\"border-color:rgba(251,191,36,0.35)\">\n    <h2>Admin sign-in required</h2>\n    <p class=\"sub\" id=\"auth-banner-text\">\n      No admin token was found in this browser, so the pricing endpoints return\n      <span class=\"mono\">401 Authentication required</span>. Sign in, then reload this page.\n    </p>\n    <div class=\"toolbar\">\n      <a class=\"btn btn-accent\" href=\"/admin-panel\">Go to the Admin Panel</a>\n      <button class=\"btn btn-ghost\" id=\"btn-retry-auth\">Retry with current token</button>\n    </div>\n    <div class=\"grid grid-2\">\n      <div>\n        <label for=\"manual-token\">Or paste an admin bearer token (stored as <span class=\"mono\">md_admin_token</span>)</label>\n        <input type=\"text\" id=\"manual-token\" placeholder=\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9&hellip;\">\n      </div>\n      <div style=\"display:flex;align-items:flex-end\">\n        <button class=\"btn btn-accent\" id=\"btn-save-token\">Save token &amp; reload data</button>\n      </div>\n    </div>\n    <div class=\"msg err\" id=\"auth-msg\"></div>\n  </div>\n\n  <!-- ===== SCOPE ===== -->\n  <div class=\"card\">\n    <h2>Scope filter <span class=\"tag\">optional</span></h2>\n    <p class=\"sub\">Leave both blank to read the global pricing rows (service_prices with no directory/network). Scope values are passed as <span class=\"mono\">?directory_id=</span> / <span class=\"mono\">?network_id=</span> to GET /pricing/services and GET /pricing/bundles.</p>\n    <div class=\"grid grid-3\">\n      <div><label for=\"scope-directory\">directory_id (uuid)</label><input type=\"text\" id=\"scope-directory\" placeholder=\"blank = global\"></div>\n      <div><label for=\"scope-network\">network_id (uuid)</label><input type=\"text\" id=\"scope-network\" placeholder=\"blank = global\"></div>\n      <div style=\"display:flex;align-items:flex-end\"><button class=\"btn btn-accent\" id=\"btn-apply-scope\">Apply scope &amp; reload</button></div>\n    </div>\n  </div>\n\n  <!-- ===== SERVICE PRICES ===== -->\n  <div class=\"card\">\n    <h2>Service prices <span class=\"tag\">GET /api/v1/pricing/services</span></h2>\n    <p class=\"sub\">Inline edit uses <span class=\"mono\">PUT /api/v1/pricing/services/:service_key</span> (upsert on directory_id + network_id + service_key).</p>\n    <div class=\"toolbar\">\n      <button class=\"btn btn-ghost btn-sm\" id=\"btn-load-services\">Reload service prices</button>\n      <span class=\"muted\" id=\"services-count\">&nbsp;</span>\n    </div>\n    <div style=\"overflow-x:auto\">\n      <table>\n        <thead>\n          <tr>\n            <th>Service key</th><th>Monthly</th><th>Yearly</th><th>One-time</th>\n            <th>Currency</th><th>Active</th><th>Scope</th><th>Checkout embeds</th><th>Updated (UTC)</th><th>Actions</th>\n          </tr>\n        </thead>\n        <tbody id=\"services-body\">\n          <tr><td colspan=\"10\" class=\"empty\">Not loaded yet.</td></tr>\n        </tbody>\n      </table>\n    </div>\n    <div class=\"msg\" id=\"services-msg\"></div>\n  </div>\n\n  <!-- ===== BUNDLES ===== -->\n  <div class=\"card\">\n    <h2>Price bundles <span class=\"tag\">GET/POST /api/v1/pricing/bundles</span></h2>\n    <p class=\"sub\">Create uses <span class=\"mono\">POST /pricing/bundles</span>; edit uses <span class=\"mono\">PUT /pricing/bundles/:id</span>; delete uses <span class=\"mono\">DELETE /pricing/bundles/:id</span>. Service keys are comma-separated; each one is inserted into <span class=\"mono\">bundle_services</span>.</p>\n\n    <form id=\"bundle-form\" autocomplete=\"off\">\n      <div class=\"grid grid-4\">\n        <div><label for=\"b-name\">Name *</label><input type=\"text\" id=\"b-name\" placeholder=\"Growth Bundle\" required></div>\n        <div><label for=\"b-slug\">Slug *</label><input type=\"text\" id=\"b-slug\" placeholder=\"growth-bundle\" required></div>\n        <div><label for=\"b-monthly\">price_monthly</label><input type=\"text\" id=\"b-monthly\" placeholder=\"199.00\"></div>\n        <div><label for=\"b-yearly\">price_yearly</label><input type=\"text\" id=\"b-yearly\" placeholder=\"1990.00\"></div>\n      </div>\n      <div class=\"grid grid-4\" style=\"margin-top:12px\">\n        <div><label for=\"b-sort\">sort_order</label><input type=\"text\" id=\"b-sort\" placeholder=\"0\"></div>\n        <div><label for=\"b-active\">is_active</label>\n          <select id=\"b-active\"><option value=\"true\">true</option><option value=\"false\">false</option></select></div>\n        <div><label for=\"b-featured\">is_featured</label>\n          <select id=\"b-featured\"><option value=\"false\">false</option><option value=\"true\">true</option></select></div>\n        <div><label for=\"b-services\">services (comma-separated keys)</label><input type=\"text\" id=\"b-services\" placeholder=\"premium_listing, deals, blogging\"></div>\n      </div>\n      <div style=\"margin-top:12px\">\n        <label for=\"b-description\">description</label>\n        <textarea id=\"b-description\" rows=\"2\" placeholder=\"Everything a growing local business needs\"></textarea>\n      </div>\n      <div class=\"toolbar\" style=\"margin:14px 0 0\">\n        <button class=\"btn btn-accent\" type=\"submit\" id=\"btn-bundle-submit\">Create bundle</button>\n        <button class=\"btn btn-ghost\" type=\"button\" id=\"btn-bundle-cancel\" style=\"display:none\">Cancel edit</button>\n        <span class=\"muted\" id=\"bundle-mode\">mode: create</span>\n      </div>\n    </form>\n\n    <div class=\"msg\" id=\"bundles-form-msg\"></div>\n    <hr class=\"sep\">\n    <div class=\"toolbar\">\n      <button class=\"btn btn-ghost btn-sm\" id=\"btn-load-bundles\">Reload bundles</button>\n      <span class=\"muted\" id=\"bundles-count\">&nbsp;</span>\n    </div>\n    <div style=\"overflow-x:auto\">\n      <table>\n        <thead>\n          <tr>\n            <th>Name</th><th>Slug</th><th>Monthly</th><th>Yearly</th>\n            <th>Services</th><th>Sort</th><th>Featured</th><th>Active</th><th>Actions</th>\n          </tr>\n        </thead>\n        <tbody id=\"bundles-body\">\n          <tr><td colspan=\"9\" class=\"empty\">Not loaded yet.</td></tr>\n        </tbody>\n      </table>\n    </div>\n    <div class=\"msg\" id=\"bundles-msg\"></div>\n  </div>\n\n  <!-- ===== GRANDFATHERED ===== -->\n  <div class=\"card\">\n    <h2>Grandfathered pricing <span class=\"tag\">POST /api/v1/pricing/grandfather</span></h2>\n    <p class=\"sub\">Locks a legacy price for one business + service key. Upsert on (business_id, service_key).</p>\n    <form id=\"gf-form\" autocomplete=\"off\">\n      <div class=\"grid grid-3\">\n        <div><label for=\"gf-business\">business_id (uuid) *</label><input type=\"text\" id=\"gf-business\" placeholder=\"00000000-0000-0000-0000-000000000000\" required></div>\n        <div><label for=\"gf-service\">service_key *</label>\n          <input type=\"text\" id=\"gf-service\" list=\"service-keys\" placeholder=\"premium_listing\" required>\n          <datalist id=\"service-keys\"></datalist>\n        </div>\n        <div><label for=\"gf-expires\">expires_at (local &rarr; sent as UTC ISO)</label><input type=\"datetime-local\" id=\"gf-expires\"></div>\n      </div>\n      <div class=\"grid grid-3\" style=\"margin-top:12px\">\n        <div><label for=\"gf-monthly\">price_monthly</label><input type=\"text\" id=\"gf-monthly\" placeholder=\"9.00\"></div>\n        <div><label for=\"gf-yearly\">price_yearly</label><input type=\"text\" id=\"gf-yearly\" placeholder=\"90.00\"></div>\n        <div><label for=\"gf-onetime\">price_one_time</label><input type=\"text\" id=\"gf-onetime\" placeholder=\"blank = none\"></div>\n      </div>\n      <div class=\"toolbar\" style=\"margin:14px 0 0\">\n        <button class=\"btn btn-accent\" type=\"submit\" id=\"btn-gf-submit\">Set grandfathered pricing</button>\n        <span class=\"muted\">Blank numeric fields are sent as null (COALESCE keeps any existing value).</span>\n      </div>\n    </form>\n    <div class=\"msg\" id=\"gf-form-msg\"></div>\n\n    <hr class=\"sep\">\n    <div class=\"grid grid-3\">\n      <div><label for=\"gf-lookup\">Lookup business_id (uuid)</label><input type=\"text\" id=\"gf-lookup\" placeholder=\"00000000-0000-0000-0000-000000000000\"></div>\n      <div style=\"display:flex;align-items:flex-end\"><button class=\"btn btn-ghost\" id=\"btn-gf-lookup\">Lookup rows (GET /pricing/grandfather/:business_id)</button></div>\n      <div style=\"display:flex;align-items:flex-end\"><span class=\"muted\" id=\"gf-lookup-count\">&nbsp;</span></div>\n    </div>\n    <div style=\"overflow-x:auto;margin-top:14px\">\n      <table>\n        <thead>\n          <tr><th>Service key</th><th>Monthly</th><th>Yearly</th><th>One-time</th><th>Expires (UTC)</th><th>Created (UTC)</th></tr>\n        </thead>\n        <tbody id=\"gf-body\">\n          <tr><td colspan=\"6\" class=\"empty\">No lookup performed yet.</td></tr>\n        </tbody>\n      </table>\n    </div>\n    <div class=\"msg\" id=\"gf-msg\"></div>\n  </div>\n\n  <!-- ===== PUBLIC PREVIEW ===== -->\n  <div class=\"card\">\n    <h2>Public pricing preview <span class=\"tag\">GET /api/v1/pricing/public (no auth)</span></h2>\n    <p class=\"sub\">Exactly what the public read-only endpoint returns: active global services plus active global bundles with their service keys.</p>\n    <div class=\"toolbar\"><button class=\"btn btn-ghost btn-sm\" id=\"btn-load-public\">Load /pricing/public</button></div>\n    <div style=\"overflow-x:auto\">\n      <table>\n        <thead><tr><th>Public services (active)</th><th>Monthly</th><th>Yearly</th><th>One-time</th></tr></thead>\n        <tbody id=\"public-services-body\"><tr><td colspan=\"4\" class=\"empty\">Not loaded yet.</td></tr></tbody>\n      </table>\n    </div>\n    <div style=\"overflow-x:auto;margin-top:14px\">\n      <table>\n        <thead><tr><th>Public bundles (active)</th><th>Slug</th><th>Monthly</th><th>Yearly</th><th>Services</th></tr></thead>\n        <tbody id=\"public-bundles-body\"><tr><td colspan=\"5\" class=\"empty\">Not loaded yet.</td></tr></tbody>\n      </table>\n    </div>\n    <div class=\"msg\" id=\"public-msg\"></div>\n  </div>\n\n  <p class=\"muted\">Read-only diagnostics only \u2014 this page writes only when you explicitly submit an edit, a bundle form, or a grandfathered-pricing form.</p>\n</div>\n\n<div class=\"toast\" id=\"plans-toast\"><span id=\"toast-text\"></span></div>\n\n\n\n\n\n</div>", 'tail');

MDAdmin.queue(function () {
loadPaymentGateways();
});

var PLAN_NUM_FIELDS = [
      ['price_monthly', 'Monthly price ($)'],
      ['price_yearly', 'Yearly price ($)'],
      ['max_listings', 'Max listings'],
      ['max_deals', 'Max deals'],
      ['max_photos', 'Max photos'],
      ['monthly_point_allowance', 'Monthly point allowance']
    ];

var PLAN_BOOL_FIELDS = [
      ['has_reviews', 'Reviews'],
      ['has_analytics', 'Analytics'],
      ['has_crm', 'CRM'],
      ['has_email', 'Email'],
      ['has_call_tracking', 'Call tracking'],
      ['has_import_export', 'Import / export'],
      ['has_api_access', 'API access'],
      ['featured_listing', 'Featured listing']
    ];

function ptEsc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
      });
    }

function loadPlanTiers() {
      var host = document.getElementById('pt-list');
      if (!host) return;
      host.innerHTML = '<div class="loading-state"><span class="spinner"></span> Loading plan tiers…</div>';
      apiGet('/tiers')
        .then(function (tiers) {
          var list = Array.isArray(tiers) ? tiers : ((tiers && tiers.data) || []);
          var badge = document.getElementById('pt-badge');
          if (badge) {
            badge.textContent = list.length + ' tier' + (list.length === 1 ? '' : 's');
            badge.className = 'pk-badge pk-ok';
          }
          renderPlanTiers(list);
        })
        .catch(function (e) {
          host.innerHTML = '<p style="color:var(--text-secondary)">Could not load plan tiers: ' + ptEsc(e.message) + '</p>';
          var badge = document.getElementById('pt-badge');
          if (badge) { badge.textContent = 'error'; badge.className = 'pk-badge pk-missing'; }
        });
    }

function renderPlanTiers(tiers) {
      var host = document.getElementById('pt-list');
      if (!tiers.length) {
        host.innerHTML = '<p style="color:var(--text-secondary)">No plan tiers are configured yet.</p>';
        return;
      }
      var html = '';
      tiers.forEach(function (t) {
        html += '<div class="plan-tier-row" data-id="' + ptEsc(t.id) + '" style="border:1px solid var(--border);border-radius:10px;padding:12px;margin-bottom:12px">';
        html += '<div style="display:flex;justify-content:space-between;align-items:center;gap:8px;margin-bottom:10px">'
              + '<strong>' + ptEsc(t.name) + '</strong>'
              + '<code style="font-size:.75rem">' + ptEsc(t.slug) + '</code></div>';
        html += '<div class="pk-controls" style="flex-wrap:wrap;gap:8px">';
        PLAN_NUM_FIELDS.forEach(function (f) {
          var v = t[f[0]];
          html += '<label style="font-size:.75rem;display:flex;flex-direction:column;gap:3px">' + ptEsc(f[1])
                + '<input class="pk-input pt-field" data-field="' + f[0] + '" type="number" step="0.01" value="'
                + ptEsc(v == null ? '' : v) + '"></label>';
        });
        html += '</div><div class="pk-controls" style="flex-wrap:wrap;gap:10px;margin-top:10px">';
        PLAN_BOOL_FIELDS.forEach(function (f) {
          html += '<label style="font-size:.78rem;display:flex;align-items:center;gap:5px">'
                + '<input type="checkbox" class="pt-field" data-field="' + f[0] + '"' + (t[f[0]] ? ' checked' : '')
                + '> ' + ptEsc(f[1]) + '</label>';
        });
        html += '</div><div style="margin-top:10px">'
              + '<button class="btn btn-accent btn-sm" onclick="window.__ptSave(\'' + ptEsc(t.id) + '\')">Save tier</button>'
              + '</div></div>';
      });
      host.innerHTML = html;
    }

function ptSave(id) {
      var row = document.querySelector('.plan-tier-row[data-id="' + id + '"]');
      if (!row) return;
      var body = {};
      Array.prototype.forEach.call(row.querySelectorAll('.pt-field'), function (el) {
        var f = el.getAttribute('data-field');
        if (el.type === 'checkbox') body[f] = el.checked;
        else body[f] = (el.value === '' ? null : Number(el.value));
      });
      var st = document.getElementById('pt-status');
      if (st) st.textContent = 'Saving…';
      apiPut('/tiers/' + id, body)
        .then(function (t) {
          if (st) st.textContent = 'Saved ' + ((t && t.name) || 'tier') + ' at ' + new Date().toLocaleTimeString();
          loadPlanTiers();
        })
        .catch(function (e) { if (st) st.textContent = 'Save failed: ' + e.message; });
    }

MDAdmin.queue(function () {
window.__ptLoad = loadPlanTiers;
});

MDAdmin.queue(function () {
window.__ptSave = ptSave;
});

MDAdmin.queue(function () {
loadPlanTiers();
});

var PSUB_STATUSES = [
      ['active', 'Active'],
      ['trialing', 'Trialing'],
      ['past_due', 'Past due'],
      ['cancelled', 'Cancelled'],
      ['expired', 'Expired']
    ];

var PSUB_CYCLES = [
      ['monthly', 'Monthly'],
      ['yearly', 'Yearly'],
      ['one_time', 'One-time']
    ];

var psubState = { bizId: null, bizName: '', tiers: [] };

function psubEsc(s) {
      return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
        return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
      });
    }

function psubStatus(msg, ok) {
      var el = document.getElementById('psub-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : '#f87171';
    }

function psubOptions(pairs) {
      return pairs.map(function (p) {
        return '<option value="' + psubEsc(p[0]) + '">' + psubEsc(p[1]) + '</option>';
      }).join('');
    }

function psubFillSelects() {
      var st = document.getElementById('psub-status-sel');
      if (st && !st.options.length) st.innerHTML = psubOptions(PSUB_STATUSES);
      var cy = document.getElementById('psub-cycle');
      if (cy && !cy.options.length) cy.innerHTML = psubOptions(PSUB_CYCLES);
      if (st) st.value = 'active';
      if (cy) cy.value = 'monthly';
      var sd = document.getElementById('psub-start');
      if (sd && !sd.value) sd.value = new Date().toISOString().slice(0, 10);
    }

function psubTierOptions(selected) {
      var html = '<option value="">— no plan —</option>';
      psubState.tiers.forEach(function (t) {
        html += '<option value="' + psubEsc(t.id) + '"' + (t.id === selected ? ' selected' : '') + '>'
              + psubEsc(t.name) + (t.slug ? ' (' + psubEsc(t.slug) + ')' : '') + '</option>';
      });
      return html;
    }

function psubLoadTiers() {
      return apiGet('/tiers').then(function (t) {
        psubState.tiers = Array.isArray(t) ? t : ((t && t.data) || []);
        var sel = document.getElementById('psub-tier');
        if (sel) sel.innerHTML = psubTierOptions(sel.value);
      }).catch(function () { /* the list still loads without the plan picker */ });
    }

function psubLoad() {
      var host = document.getElementById('psub-list');
      if (!host) return;
      host.innerHTML = '<div class="loading-state"><span class="spinner"></span> Loading subscriptions…</div>';
      apiGet('/monetization/subscriptions').then(function (subs) {
        var list = Array.isArray(subs) ? subs : ((subs && subs.data) || []);
        var badge = document.getElementById('psub-badge');
        if (badge) {
          badge.textContent = list.length + ' subscription' + (list.length === 1 ? '' : 's');
          badge.className = 'pk-badge pk-ok';
        }
        psubRender(list);
      }).catch(function (e) {
        host.innerHTML = '<p style="color:var(--text-secondary)">Could not load subscriptions: ' + psubEsc(e.message) + '</p>';
        var badge = document.getElementById('psub-badge');
        if (badge) { badge.textContent = 'error'; badge.className = 'pk-badge pk-missing'; }
      });
    }

function psubRender(subs) {
      var host = document.getElementById('psub-list');
      if (!subs.length) {
        host.innerHTML = '<p style="color:var(--text-secondary)">No subscriptions yet. Use the form above to put a business on a plan.</p>';
        return;
      }
      var html = '';
      subs.forEach(function (s) {
        var biz = s.business_name || s.business_id;
        html += '<div class="subscription-row" data-id="' + psubEsc(s.id) + '" style="border:1px solid var(--border);border-radius:10px;padding:12px;margin-bottom:12px">';
        html += '<div style="display:flex;justify-content:space-between;align-items:center;gap:8px;margin-bottom:10px;flex-wrap:wrap">'
              + '<strong>' + psubEsc(biz) + '</strong>'
              + '<span style="font-size:.75rem;color:var(--text-secondary)">Plan: ' + psubEsc(s.plan_name || 'none') + '</span></div>';
        html += '<div class="pk-controls" style="flex-wrap:wrap;gap:8px">';
        html += '<label style="font-size:.75rem;display:flex;flex-direction:column;gap:3px">Plan<select class="pk-input psub-field" data-field="tier_id">' + psubTierOptions(s.tier_id || '') + '</select></label>';
        html += '<label style="font-size:.75rem;display:flex;flex-direction:column;gap:3px">Status<select class="pk-input psub-field" data-field="status">' + psubOptions(PSUB_STATUSES) + '</select></label>';
        html += '<label style="font-size:.75rem;display:flex;flex-direction:column;gap:3px">Billing cycle<select class="pk-input psub-field" data-field="billing_cycle">' + psubOptions(PSUB_CYCLES) + '</select></label>';
        html += '<label style="font-size:.75rem;display:flex;flex-direction:column;gap:3px">Amount paid<input class="pk-input psub-field" data-field="price_paid" type="number" step="0.01" min="0" value="' + psubEsc(s.price_paid == null ? '' : s.price_paid) + '"></label>';
        html += '<label style="font-size:.75rem;display:flex;flex-direction:column;gap:3px">Currency<input class="pk-input psub-field" data-field="currency" value="' + psubEsc(s.currency || 'USD') + '" style="width:90px"></label>';
        html += '<label style="font-size:.75rem;display:flex;flex-direction:column;gap:3px">Start date<input class="pk-input psub-field" data-field="start_date" type="date" value="' + psubEsc(s.start_date || '') + '"></label>';
        html += '<label style="font-size:.75rem;display:flex;flex-direction:column;gap:3px">End date<input class="pk-input psub-field" data-field="end_date" type="date" value="' + psubEsc(s.end_date || '') + '"></label>';
        html += '<label style="font-size:.78rem;display:flex;align-items:center;gap:6px;margin-top:14px"><input type="checkbox" class="psub-field" data-field="auto_renew"' + (s.auto_renew === false ? '' : ' checked') + '> renews automatically</label>';
        html += '</div>';
        html += '<div class="pk-controls" style="flex-wrap:wrap;gap:8px;margin-top:10px">';
        html += '<label style="font-size:.75rem;flex:1;min-width:220px;display:flex;flex-direction:column;gap:3px">Stripe subscription reference<input class="pk-input psub-field" data-field="stripe_subscription_id" value="' + psubEsc(s.stripe_subscription_id || '') + '"></label>';
        html += '<label style="font-size:.75rem;flex:1;min-width:220px;display:flex;flex-direction:column;gap:3px">External checkout reference<input class="pk-input psub-field" data-field="external_payment_ref" value="' + psubEsc(s.external_payment_ref || '') + '"></label>';
        html += '</div>';
        html += '<div style="margin-top:10px;display:flex;gap:8px">'
              + '<button class="btn btn-accent btn-sm" onclick="window.__planSubSave(\'' + psubEsc(s.id) + '\')">Save</button>'
              + '<button class="btn btn-ghost btn-sm" onclick="window.__planSubDelete(\'' + psubEsc(s.id) + '\')">Remove</button>'
              + '</div></div>';
      });
      host.innerHTML = html;
      // A <select> only shows its intended value once the matching <option> exists; set it here.
      subs.forEach(function (s) {
        var row = host.querySelector('.subscription-row[data-id="' + s.id + '"]');
        if (!row) return;
        var st = row.querySelector('.psub-field[data-field="status"]'); if (st && s.status) st.value = s.status;
        var cy = row.querySelector('.psub-field[data-field="billing_cycle"]'); if (cy && s.billing_cycle) cy.value = s.billing_cycle;
      });
    }

function psubSearchBiz() {
      var box = document.getElementById('psub-biz-results');
      if (!box) return;
      var q = (document.getElementById('psub-biz').value || '').trim();
      if (q.length < 2) { box.innerHTML = ''; return; }
      apiGet('/admin/businesses?q=' + encodeURIComponent(q) + '&per_page=8').then(function (d) {
        var rows = (d && d.rows) || [];
        if (!rows.length) { box.innerHTML = '<span style="color:var(--text-secondary)">No matching businesses.</span>'; return; }
        box.innerHTML = rows.map(function (b) {
          return '<button class="btn btn-ghost btn-sm" data-bid="' + psubEsc(b.id) + '" data-bname="' + psubEsc(b.name) + '" onclick="window.__planSubPickBiz(this)" style="margin:2px 4px 2px 0">' + psubEsc(b.name) + (b.city ? ' · ' + psubEsc(b.city) : '') + '</button>';
        }).join('');
      }).catch(function (e) { box.innerHTML = '<span style="color:#ef4444">Search failed: ' + psubEsc(e.message) + '</span>'; });
    }

function psubPickBiz(el) {
      psubState.bizId = el.getAttribute('data-bid');
      psubState.bizName = el.getAttribute('data-bname');
      document.getElementById('psub-biz').value = psubState.bizName;
      document.getElementById('psub-biz-results').innerHTML = '<span style="color:#22c55e">Selected ' + psubEsc(psubState.bizName) + '.</span>';
    }

function psubCreate() {
      if (!psubState.bizId) { psubStatus('Pick a business first (type its name and choose it from the list).', false); return; }
      var start = document.getElementById('psub-start').value;
      if (!start) { psubStatus('A start date is required.', false); return; }
      var priceEl = document.getElementById('psub-price');
      var price = priceEl && priceEl.value !== '' ? Number(priceEl.value) : null;
      var body = {
        business_id: psubState.bizId,
        tier_id: (document.getElementById('psub-tier').value || null),
        status: document.getElementById('psub-status-sel').value,
        billing_cycle: document.getElementById('psub-cycle').value,
        price_paid: price,
        currency: (document.getElementById('psub-currency').value || 'USD'),
        start_date: start,
        end_date: (document.getElementById('psub-end').value || null),
        auto_renew: document.getElementById('psub-auto-renew').checked,
        stripe_subscription_id: (document.getElementById('psub-stripe').value || null),
        external_payment_ref: (document.getElementById('psub-external').value || null)
      };
      psubStatus('Adding…', true);
      apiPost('/subscriptions', body).then(function () {
        psubStatus('Subscription added for ' + psubState.bizName + '.', true);
        showToast('Subscription added');
        document.getElementById('psub-biz').value = '';
        document.getElementById('psub-biz-results').innerHTML = '';
        document.getElementById('psub-price').value = '';
        document.getElementById('psub-stripe').value = '';
        document.getElementById('psub-external').value = '';
        psubState.bizId = null; psubState.bizName = '';
        psubLoad();
      }).catch(function (e) { psubStatus('Could not add subscription: ' + e.message, false); });
    }

function psubSave(id) {
      var row = document.querySelector('.subscription-row[data-id="' + id + '"]');
      if (!row) return;
      var priceVal = row.querySelector('.psub-field[data-field="price_paid"]').value;
      var body = {
        tier_id: (row.querySelector('.psub-field[data-field="tier_id"]').value || null),
        status: row.querySelector('.psub-field[data-field="status"]').value,
        billing_cycle: row.querySelector('.psub-field[data-field="billing_cycle"]').value,
        price_paid: priceVal === '' ? null : Number(priceVal),
        currency: row.querySelector('.psub-field[data-field="currency"]').value || 'USD',
        start_date: row.querySelector('.psub-field[data-field="start_date"]').value || null,
        end_date: row.querySelector('.psub-field[data-field="end_date"]').value || null,
        auto_renew: row.querySelector('.psub-field[data-field="auto_renew"]').checked,
        stripe_subscription_id: row.querySelector('.psub-field[data-field="stripe_subscription_id"]').value || null,
        external_payment_ref: row.querySelector('.psub-field[data-field="external_payment_ref"]').value || null
      };
      psubStatus('Saving…', true);
      apiPut('/monetization/subscriptions/' + id, body).then(function () {
        psubStatus('Saved at ' + new Date().toLocaleTimeString(), true);
        showToast('Subscription saved');
        psubLoad();
      }).catch(function (e) { psubStatus('Save failed: ' + e.message, false); });
    }

function psubDelete(id) {
      if (!confirm('Remove this subscription? The business stays; only the plan record is deleted.')) return;
      apiFetch('DELETE', '/monetization/subscriptions/' + id).then(function () {
        psubStatus('Subscription removed.', true);
        psubLoad();
      }).catch(function (e) { psubStatus('Could not remove subscription: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__planSubSearchBiz = psubSearchBiz;
});

MDAdmin.queue(function () {
window.__planSubPickBiz = psubPickBiz;
});

MDAdmin.queue(function () {
window.__planSubCreate = psubCreate;
});

var pgProviders = [];

function pgStatus(msg, ok) {
      var el = document.getElementById('pg-status');
      if (!el) return;
      el.textContent = msg || '';
      el.classList.add('show');
      el.style.color = ok ? '#22c55e' : '#f87171';
    }

function pgType() { return document.getElementById('pg-type').value; }

function pgIsReceiver(type) { return type === 'stripe' || type === 'paypal'; }

function pgStoredFor(type) {
      return pgProviders.filter(function (p) { return p.provider_type === type; })[0] || null;
    }

function pgTypeChanged() {
      var type = pgType();
      var stored = pgStoredFor(type);
      var isStripe = type === 'stripe';
      var isPaypal = type === 'paypal';

      // A gateway with no receiver cannot be armed: there is nothing to verify an event, so the
      // "Active" choice is disabled and forced off rather than quietly pretending payments work.
      var hasReceiver = pgIsReceiver(type);
      var activeSel = document.getElementById('pg-active');
      if (activeSel) {
        for (var oi = 0; oi < activeSel.options.length; oi++) {
          activeSel.options[oi].disabled = (activeSel.options[oi].value === 'true' && !hasReceiver);
        }
        if (!hasReceiver) activeSel.value = 'false';
      }

      document.getElementById('pg-webhook-label').textContent = isStripe
        ? 'Webhook signing secret (whsec_…)'
        : (isPaypal ? 'PayPal Webhook ID' : 'Webhook verification value');
      document.getElementById('pg-api-key-help').textContent = isStripe
        ? 'Stripe: the secret key (sk_… or rk_…).'
        : (isPaypal
            ? 'PayPal: client_id:secret — both halves, separated by a colon.'
            : 'Not used by this gateway.');
      document.getElementById('pg-webhook-help').textContent = isStripe
        ? 'Stripe signs every event with this secret; the receiver refuses anything unsigned or wrongly signed.'
        : (isPaypal
            ? 'PayPal verifies each event server-side against this ID (PayPal issues no signing secret).'
            : 'No receiver exists for this gateway yet, so events cannot be verified — leave it disabled.');

      var url = isStripe ? '/api/v1/webhooks/stripe' : (isPaypal ? '/api/v1/webhooks/paypal' : '');
      var urlWrap = document.getElementById('pg-webhook-url-wrap');
      var urlValue = document.getElementById('pg-webhook-url-value');
      if (url) {
        urlWrap.style.display = '';
        urlValue.value = window.location.origin + url;
        document.getElementById('pg-webhook-url').textContent =
          'Register this endpoint in your payment gateway dashboard, then store the verification value below'
          + (stored && stored.webhook_secret_status === 'configured'
              ? ' · verification value stored ✓'
              : ' · no verification value stored yet');
      } else {
        urlWrap.style.display = 'none';
        urlValue.value = '';
        document.getElementById('pg-webhook-url').textContent = 'No receiver endpoint exists for this gateway.';
      }

      var labelEl = document.getElementById('pg-label');
      var pubEl = document.getElementById('pg-publishable-key');
      if (stored) {
        labelEl.value = stored.label || '';
        pubEl.value = stored.publishable_key || '';
        document.getElementById('pg-test-mode').value = stored.is_test_mode ? 'true' : 'false';
        document.getElementById('pg-active').value = stored.is_active ? 'true' : 'false';
      } else {
        labelEl.value = '';
        pubEl.value = '';
        document.getElementById('pg-test-mode').value = 'true';
        document.getElementById('pg-active').value = 'false';
      }
      document.getElementById('pg-api-key').value = '';
      document.getElementById('pg-webhook-secret').value = '';
    }

function pgCopyUrl() {
      var el = document.getElementById('pg-webhook-url-value');
      if (!el || !el.value) return;
      el.removeAttribute('readonly');
      el.select();
      try { document.execCommand('copy'); } catch (e) {}
      el.setAttribute('readonly', 'readonly');
      var s = document.getElementById('pg-status');
      if (s) { s.textContent = 'Endpoint URL copied'; setTimeout(function () { s.textContent = ''; }, 2500); }
    }

MDAdmin.queue(function () {
window.__pgCopyUrl = pgCopyUrl;
});

function pgRender() {
      var wrap = document.getElementById('pg-list');
      if (!wrap) return;
      if (!pgProviders.length) {
        wrap.innerHTML = '<div class="pk-badge pk-missing">no gateway configured — customers cannot pay yet</div>';
        return;
      }
      wrap.innerHTML = pgProviders.map(function (p) {
        var receiver = (typeof p.has_receiver === 'boolean') ? p.has_receiver : pgIsReceiver(p.provider_type);
        var verified = p.webhook_secret_status === 'configured';
        var risky = receiver && p.is_active && !verified;
        var badge = risky
          ? '<span class="pk-badge pk-missing">ACTIVE WITHOUT VERIFICATION — its events are refused</span>'
          : (!receiver
              ? '<span class="pk-badge pk-missing">no receiver yet</span>'
              : (p.is_active ? '<span class="pk-badge pk-ok">active</span>' : '<span class="pk-badge pk-missing">disabled</span>'));
        return '<div style="display:flex;flex-wrap:wrap;gap:8px;align-items:center;padding:8px 0;border-bottom:1px solid var(--border,#1e2a3a)">'
          + '<b style="min-width:80px;text-transform:capitalize">' + pkEsc(p.provider_type) + '</b>'
          + '<span style="flex:1 1 140px">' + pkEsc(p.label || '(no label)') + '</span>'
          + badge
          + '<span class="pk-badge ' + (p.key_status === 'configured' ? 'pk-ok' : 'pk-missing') + '">credentials ' + (p.key_status === 'configured' ? 'saved' : 'missing') + '</span>'
          + '<span class="pk-badge ' + (verified ? 'pk-ok' : 'pk-missing') + '">webhook ' + (verified ? 'verifiable' : 'not verifiable') + '</span>'
          + '<span class="pk-badge pk-missing">' + (p.is_test_mode ? 'test / sandbox' : 'live') + '</span>'
          + '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__pgEdit(\'' + p.provider_type + '\')">Edit</button>'
          + '</div>';
      }).join('');
    }

function pgEdit(type) {
      document.getElementById('pg-type').value = type;
      pgTypeChanged();
      document.getElementById('payment-gateways-section').scrollIntoView({ behavior: 'smooth', block: 'start' });
    }

MDAdmin.queue(function () {
window.__pgEdit = pgEdit;
});

function loadPaymentGateways() {
      var loading = document.getElementById('pg-loading');
      apiGet('/payment-providers')
        .then(function (r) {
          pgProviders = (r && r.providers) || [];
          pgRender();
          pgTypeChanged();
          if (loading) loading.classList.add('hidden');
          var armed = pgProviders.filter(function (p) {
            return pgIsReceiver(p.provider_type) && p.is_active && p.webhook_secret_status !== 'configured';
          });
          if (armed.length) {
            pgStatus('⚠ ' + armed.length + ' gateway(s) are switched on without a webhook verification value — '
              + 'their events are refused until you add it', false);
          } else {
            pgStatus(pgProviders.length ? pgProviders.length + ' gateway(s) configured' : 'No gateway configured yet', true);
          }
        })
        .catch(function (e) {
          if (loading) loading.classList.add('hidden');
          pgStatus('Could not load payment gateways: ' + e.message, false);
        });
    }

function pgSave() {
      var type = pgType();
      var stored = pgStoredFor(type);
      var apiKey = document.getElementById('pg-api-key').value;
      var webhook = document.getElementById('pg-webhook-secret').value;
      var active = document.getElementById('pg-active').value === 'true';
      var storedWebhook = !!(stored && stored.webhook_secret_status === 'configured');

      // The same rule the API enforces, stated before the round trip.
      if (active && pgIsReceiver(type) && !webhook && !storedWebhook) {
        pgStatus('Refused: ' + type + ' cannot be switched on without its '
          + (type === 'stripe' ? 'webhook signing secret (whsec_…)' : 'PayPal Webhook ID')
          + '. Add it, or leave the gateway disabled.', false);
        return;
      }

      var body = {
        provider_type: type,
        label: document.getElementById('pg-label').value.trim(),
        publishable_key: document.getElementById('pg-publishable-key').value.trim(),
        is_test_mode: document.getElementById('pg-test-mode').value === 'true',
        is_active: active
      };
      if (apiKey) body.api_key = apiKey;
      if (webhook) body.webhook_secret = webhook;

      pgStatus('Saving…', true);
      apiPost('/payment-providers', body)
        .then(function () {
          document.getElementById('pg-api-key').value = '';
          document.getElementById('pg-webhook-secret').value = '';
          pgStatus('✓ ' + type + ' saved (' + (active ? 'active — receiver live' : 'disabled') + ')', true);
          showToast('Payment gateway saved');
          loadPaymentGateways();
        })
        .catch(function (e) { pgStatus('Save failed: ' + e.message, false); });
    }

function pgDelete() {
      var type = pgType();
      if (!pgStoredFor(type)) { pgStatus('Nothing stored for ' + type, false); return; }
      pgStatus('Deleting…', true);
      apiFetch('DELETE', '/payment-providers/' + encodeURIComponent(type))
        .then(function () { pgStatus('✓ ' + type + ' deleted', true); showToast('Payment gateway removed'); loadPaymentGateways(); })
        .catch(function (e) { pgStatus('Delete failed: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__daReload = loadDemandAnalytics;
});

MDAdmin.queue(function () {
window.__daExport = daExport;
});

MDAdmin.queue(function () {
window.__daSaveSettings = daSaveSettings;
});

MDAdmin.queue(function () {
window.__loadDemandAnalytics = loadDemandAnalytics;
});

/* folded from pricing-admin.html */
(function(){

(function () {
  'use strict';

  var API = '/api/v1';
  var services = [];   // last GET /pricing/services payload
  var bundles = [];    // last GET /pricing/bundles payload ({bundle, services})
  var editingService = null;   // service_key currently in inline edit
  var editingBundleId = null;  // bundle id being edited

  function el(id) { return document.getElementById(id); }
  function esc(v) {
    if (v === null || v === undefined) return '';
    return String(v).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  }
  function num(v) {
    if (v === null || v === undefined || v === '') return '&mdash;';
    var n = Number(v);
    return isFinite(n) ? n.toFixed(2) : esc(String(v));
  }
  function attr(v) { return v === null || v === undefined ? '' : esc(v); }
  function isBlank(v) { return v === null || v === undefined || String(v).trim() === ''; }
  function dec(v) { return isBlank(v) ? null : String(v).trim(); }
  function intOrNull(v) { if (isBlank(v)) return null; var n = parseInt(String(v).trim(), 10); return isNaN(n) ? null : n; }

  function setMsg(id, kind, text) {
    var m = el(id);
    if (!m) return;
    m.className = 'msg show ' + kind;
    m.innerHTML = text;
  }
  function clearMsg(id) { var m = el(id); if (m) { m.className = 'msg'; m.innerHTML = ''; } }
  function toast(kind, text) {
    var t = el('toast');
    el('toast-text').innerHTML = text;
    t.className = 'toast show ' + kind;
    setTimeout(function () { t.className = 'toast ' + kind; }, 4200);
  }

  // ── Token handling: md_admin_token, then token, then ws_dir_token ──────────
  function getToken() {
    try {
      return localStorage.getItem('md_admin_token') ||
             localStorage.getItem('token') ||
             localStorage.getItem('ws_dir_token') || '';
    } catch (e) { return ''; }
  }
  function tokenSource() {
    try {
      if (localStorage.getItem('md_admin_token')) return 'md_admin_token';
      if (localStorage.getItem('token')) return 'token';
      if (localStorage.getItem('ws_dir_token')) return 'ws_dir_token';
    } catch (e) {}
    return '';
  }

  function renderAuthState() {
    var src = tokenSource();
    el('auth-state').innerHTML = src
      ? 'token: <span class="mono">' + esc(src) + '</span>'
      : 'no admin token';
    el('btn-signout').style.display = src ? 'inline-flex' : 'none';
    if (!src) showAuthBanner('No admin token found in localStorage (looked for <span class="mono">md_admin_token</span>, <span class="mono">token</span>, <span class="mono">ws_dir_token</span>). <a href="/admin-panel">Sign in at the Admin Panel</a>, or paste a token below.');
    else hideAuthBanner();
  }
  function showAuthBanner(text) {
    if (text) el('auth-banner-text').innerHTML = text;
    el('auth-banner').classList.add('show');
  }
  function hideAuthBanner() { el('auth-banner').classList.remove('show'); }

  // ── API helper ────────────────────────────────────────────────────────────
  function api(method, path, body) {
    var headers = { 'Content-Type': 'application/json' };
    var t = getToken();
    if (t) headers['Authorization'] = 'Bearer ' + t;
    var opts = { method: method, headers: headers };
    if (body !== undefined && body !== null) opts.body = JSON.stringify(body);
    return fetch(API + path, opts).then(function (res) {
      return res.text().then(function (txt) {
        var data = null;
        try { data = txt ? JSON.parse(txt) : null; } catch (e) { data = null; }
        if (res.status === 401) {
          showAuthBanner('The API rejected the request with <b>401 Authentication required</b> &mdash; the stored token is missing, expired or invalid. <a href="/admin-panel">Sign in at the Admin Panel</a>, then use &ldquo;Retry with current token&rdquo;.');
        } else if (res.status === 403) {
          showAuthBanner('The API rejected the request with <b>403</b> &mdash; this admin token does not have the admin role required by the pricing routes.');
        }
        if (!res.ok) {
          var msg = (data && (data.message || data.error)) || (txt ? txt.slice(0, 300) : '');
          var err = new Error(msg || ('HTTP ' + res.status + ' ' + res.statusText));
          err.status = res.status;
          err.body = data || txt;
          throw err;
        }
        return data;
      });
    });
  }

  function scopeQuery() {
    var parts = [];
    var d = el('scope-directory').value.trim();
    var n = el('scope-network').value.trim();
    if (d) parts.push('directory_id=' + encodeURIComponent(d));
    if (n) parts.push('network_id=' + encodeURIComponent(n));
    return parts.length ? '?' + parts.join('&') : '';
  }
  function scopeLabel() {
    var d = el('scope-directory').value.trim();
    var n = el('scope-network').value.trim();
    if (d) return 'directory ' + d.slice(0, 8);
    if (n) return 'network ' + n.slice(0, 8);
    return 'global';
  }

  // ── SERVICE PRICES ────────────────────────────────────────────────────────
  function loadServices() {
    setMsg('services-msg', 'info', 'Loading GET /api/v1/pricing/services' + scopeQuery() + ' &hellip;');
    return api('GET', '/pricing/services' + scopeQuery()).then(function (data) {
      services = (data && data.services) || [];
      renderServices();
      var keys = services.map(function (s) { return s.service_key; });
      el('service-keys').innerHTML = keys.map(function (k) { return '<option value="' + attr(k) + '"></option>'; }).join('');
      el('services-count').textContent = services.length + ' row(s), scope: ' + scopeLabel();
      if (!services.length) {
        setMsg('services-msg', 'warn', 'GET /pricing/services returned <b>0</b> rows for scope <b>' + esc(scopeLabel()) + '</b>. Clear the scope filter to see the global service_prices rows.');
      } else {
        setMsg('services-msg', 'ok', 'Loaded <b>' + services.length + '</b> service price row(s) for scope <b>' + esc(scopeLabel()) + '</b>.');
      }
      return data;
    }).catch(function (e) {
      services = [];
      renderServices();
      el('services-count').textContent = 'load failed';
      setMsg('services-msg', 'err', 'Failed to load service prices: ' + esc(e.message) + ' (status ' + (e.status || '?') + ')');
      throw e;
    });
  }

  function renderServices() {
    var tb = el('services-body');
    if (!services.length) {
      tb.innerHTML = '<tr><td colspan="10" class="empty">No service price rows returned for the current scope.</td></tr>';
      return;
    }
    tb.innerHTML = services.map(function (s, i) {
      if (editingService === s.service_key) {
        return '<tr>' +
          '<td class="mono">' + esc(s.service_key) + '</td>' +
          '<td><input type="text" id="edit-monthly" value="' + attr(s.price_monthly) + '" placeholder="null"></td>' +
          '<td><input type="text" id="edit-yearly" value="' + attr(s.price_yearly) + '" placeholder="null"></td>' +
          '<td><input type="text" id="edit-onetime" value="' + attr(s.price_one_time) + '" placeholder="null"></td>' +
          '<td class="muted">' + esc(s.currency) + '</td>' +
          '<td><select id="edit-active"><option value="true"' + (s.is_active ? ' selected' : '') + '>true</option><option value="false"' + (s.is_active ? '' : ' selected') + '>false</option></select></td>' +
          '<td><input type="text" id="edit-directory" value="' + attr(s.directory_id) + '" placeholder="directory_id (blank = global)">' +
          '<input type="text" id="edit-network" value="' + attr(s.network_id) + '" placeholder="network_id" style="margin-top:4px"></td>' +
          '<td><input type="text" id="edit-embed-monthly" value="' + attr(s.checkout_embed_monthly) + '" placeholder="monthly embed (blank = none)">' +
          '<input type="text" id="edit-embed-yearly" value="' + attr(s.checkout_embed_yearly) + '" placeholder="yearly embed (blank = none)" style="margin-top:4px"></td>' +
          '<td class="muted">' + esc(s.updated_at) + '</td>' +
          '<td><div class="row-actions">' +
            '<button class="btn btn-accent btn-sm" type="button" onclick="window.__pricing.saveService(' + i + ')">Save</button>' +
            '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__pricing.cancelEdit()">Cancel</button>' +
          '</div></td>' +
        '</tr>';
      }
      return '<tr>' +
        '<td class="mono">' + esc(s.service_key) + '</td>' +
        '<td class="num">' + num(s.price_monthly) + '</td>' +
        '<td class="num">' + num(s.price_yearly) + '</td>' +
        '<td class="num">' + num(s.price_one_time) + '</td>' +
        '<td class="muted">' + esc(s.currency) + '</td>' +
        '<td><span class="badge ' + (s.is_active ? 'badge-active">active' : 'badge-inactive">inactive') + '</span></td>' +
        '<td class="muted">' + (s.directory_id ? 'dir ' + esc(String(s.directory_id).slice(0, 8)) : (s.network_id ? 'net ' + esc(String(s.network_id).slice(0, 8)) : 'global')) + '</td>' +
        '<td class="muted">' + (s.checkout_embed_monthly ? 'm:' + esc(String(s.checkout_embed_monthly).slice(0, 18)) : '—') + (s.checkout_embed_yearly ? '<br>y:' + esc(String(s.checkout_embed_yearly).slice(0, 18)) : '') + '</td>' +
        '<td class="muted mono">' + esc(s.updated_at) + '</td>' +
        '<td><button class="btn btn-ghost btn-sm" type="button" onclick="window.__pricing.startEdit(\'' + esc(String(s.service_key).replace(/'/g, "")) + '\')">Edit</button></td>' +
      '</tr>';
    }).join('');
  }

  function startEdit(serviceKey) {
    editingService = serviceKey;
    renderServices();
    clearMsg('services-msg');
    setMsg('services-msg', 'info', 'Editing <span class="mono">' + esc(serviceKey) + '</span> &mdash; change the prices then press Save (PUT /api/v1/pricing/services/' + esc(serviceKey) + ').');
  }
  function cancelEdit() {
    editingService = null;
    renderServices();
    clearMsg('services-msg');
  }

  function saveService(i) {
    var s = services[i];
    if (!s) { setMsg('services-msg', 'err', 'Internal error: row no longer in list. Reload service prices.'); return; }
    var body = {
      price_monthly: dec(el('edit-monthly').value),
      price_yearly: dec(el('edit-yearly').value),
      price_one_time: dec(el('edit-onetime').value),
      is_active: el('edit-active').value === 'true',
      directory_id: dec(el('edit-directory').value),
      network_id: dec(el('edit-network').value),
      checkout_embed_monthly: (el('edit-embed-monthly').value || '').trim() || null,
      checkout_embed_yearly: (el('edit-embed-yearly').value || '').trim() || null
    };
    var path = '/pricing/services/' + encodeURIComponent(s.service_key);
    setMsg('services-msg', 'info', 'Saving <span class="mono">' + esc(s.service_key) + '</span> via PUT ' + path + ' &hellip;');
    api('PUT', path, body).then(function (data) {
      var row = data && data.service;
      var sameId = row && String(row.id) === String(s.id);
      editingService = null;
      setMsg('services-msg', 'ok', 'Saved <span class="mono">' + esc(s.service_key) + '</span> (HTTP 200). Returned: monthly=' + num(row && row.price_monthly) + ', yearly=' + num(row && row.price_yearly) + ', one-time=' + num(row && row.price_one_time) + ', active=' + esc(row && row.is_active) + '.');
      if (row && !sameId) {
        setMsg('services-msg', 'warn',
          'Saved under a <b>new row id</b> (' + esc(String(row.id).slice(0, 8)) + ' &ne; ' + esc(String(s.id).slice(0, 8)) + '): the backend upsert is <span class="mono">ON CONFLICT (directory_id, network_id, service_key)</span> and Postgres treats NULL scope columns as distinct, so a global-scope PUT inserts rather than updates. The Rust handler would need a change for true in-place updates.');
      }
      toast('ok', 'Service price saved.');
      loadServices();
    }).catch(function (e) {
      setMsg('services-msg', 'err', 'PUT ' + path + ' failed: ' + esc(e.message) + ' (status ' + (e.status || '?') + ')');
      toast('err', 'Service price save failed.');
    });
  }

  // ── BUNDLES ───────────────────────────────────────────────────────────────
  function loadBundles() {
    setMsg('bundles-msg', 'info', 'Loading GET /api/v1/pricing/bundles' + scopeQuery() + ' &hellip;');
    return api('GET', '/pricing/bundles' + scopeQuery()).then(function (data) {
      bundles = (data && data.bundles) || [];
      renderBundles();
      el('bundles-count').textContent = bundles.length + ' bundle(s), scope: ' + scopeLabel();
      if (!bundles.length) setMsg('bundles-msg', 'ok', 'GET /pricing/bundles returned <b>0</b> bundles &mdash; none configured for scope <b>' + esc(scopeLabel()) + '</b> yet. Use the form above to create one.');
      else setMsg('bundles-msg', 'ok', 'Loaded <b>' + bundles.length + '</b> bundle(s) for scope <b>' + esc(scopeLabel()) + '</b>.');
      return data;
    }).catch(function (e) {
      bundles = [];
      renderBundles();
      el('bundles-count').textContent = 'load failed';
      setMsg('bundles-msg', 'err', 'Failed to load bundles: ' + esc(e.message) + ' (status ' + (e.status || '?') + ')');
      throw e;
    });
  }

  function renderBundles() {
    var tb = el('bundles-body');
    if (!bundles.length) {
      tb.innerHTML = '<tr><td colspan="9" class="empty">No bundles returned for the current scope.</td></tr>';
      return;
    }
    tb.innerHTML = bundles.map(function (item, i) {
      var b = item.bundle || {};
      var svcs = item.services || [];
      return '<tr>' +
        '<td>' + esc(b.name) + (b.description ? '<div class="muted">' + esc(String(b.description).slice(0, 70)) + '</div>' : '') + '</td>' +
        '<td class="mono">' + esc(b.slug) + '</td>' +
        '<td class="num">' + num(b.price_monthly) + '</td>' +
        '<td class="num">' + num(b.price_yearly) + '</td>' +
        '<td class="kv">' + (svcs.length ? svcs.map(function (k) { return '<span class="chip">' + esc(k) + '</span>'; }).join('') : '<span class="muted">none</span>') + '</td>' +
        '<td class="num">' + esc(b.sort_order) + '</td>' +
        '<td>' + (b.is_featured ? '<span class="badge badge-featured">featured</span>' : '<span class="muted">&mdash;</span>') + '</td>' +
        '<td><span class="badge ' + (b.is_active ? 'badge-active">active' : 'badge-inactive">inactive') + '</span></td>' +
        '<td><div class="row-actions">' +
          '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__pricing.editBundle(' + i + ')">Edit</button>' +
          '<button class="btn btn-danger btn-sm" type="button" onclick="window.__pricing.deleteBundle(' + i + ')">Delete</button>' +
        '</div></td>' +
      '</tr>';
    }).join('');
  }

  function editBundle(i) {
    var item = bundles[i];
    if (!item) { setMsg('bundles-form-msg', 'err', 'Internal error: bundle no longer in list. Reload bundles.'); return; }
    var b = item.bundle || {};
    editingBundleId = b.id;
    el('b-name').value = b.name || '';
    el('b-slug').value = b.slug || '';
    el('b-description').value = b.description || '';
    el('b-monthly').value = isBlank(b.price_monthly) ? '' : b.price_monthly;
    el('b-yearly').value = isBlank(b.price_yearly) ? '' : b.price_yearly;
    el('b-sort').value = isBlank(b.sort_order) ? '' : b.sort_order;
    el('b-active').value = b.is_active ? 'true' : 'false';
    el('b-featured').value = b.is_featured ? 'true' : 'false';
    el('b-services').value = (item.services || []).join(', ');
    el('btn-bundle-submit').textContent = 'Save bundle (PUT)';
    el('btn-bundle-cancel').style.display = 'inline-flex';
    el('bundle-mode').innerHTML = 'mode: edit <span class="mono">' + esc(b.slug) + '</span>';
    setMsg('bundles-form-msg', 'info', 'Editing bundle <span class="mono">' + esc(b.name) + '</span> &mdash; PUT /api/v1/pricing/bundles/' + esc(b.id) + '.');
    el('bundle-form').scrollIntoView({ behavior: 'smooth', block: 'center' });
  }

  function resetBundleForm() {
    editingBundleId = null;
    el('bundle-form').reset();
    el('btn-bundle-submit').textContent = 'Create bundle';
    el('btn-bundle-cancel').style.display = 'none';
    el('bundle-mode').textContent = 'mode: create';
  }

  function submitBundle(ev) {
    ev.preventDefault();
    var name = el('b-name').value.trim();
    var slug = el('b-slug').value.trim();
    if (!name || !slug) { setMsg('bundles-form-msg', 'err', 'name and slug are required by the backend (POST/PUT /pricing/bundles).'); return; }
    var svcList = el('b-services').value.split(',').map(function (s) { return s.trim(); }).filter(function (s) { return s.length > 0; });
    var payload = {
      name: name,
      slug: slug,
      description: el('b-description').value.trim() || null,
      price_monthly: dec(el('b-monthly').value),
      price_yearly: dec(el('b-yearly').value),
      is_active: el('b-active').value === 'true',
      sort_order: intOrNull(el('b-sort').value),
      is_featured: el('b-featured').value === 'true',
      services: svcList
    };
    var isEdit = !!editingBundleId;
    var path = isEdit ? '/pricing/bundles/' + encodeURIComponent(editingBundleId) : '/pricing/bundles';
    var method = isEdit ? 'PUT' : 'POST';
    setMsg('bundles-form-msg', 'info', method + ' ' + path + ' &hellip;');
    el('btn-bundle-submit').disabled = true;
    api(method, path, payload).then(function (data) {
      el('btn-bundle-submit').disabled = false;
      var b = (data && data.bundle) || {};
      var svcs = (data && data.services) || [];
      setMsg('bundles-form-msg', 'ok', (isEdit ? 'Bundle updated' : 'Bundle created') + ' (HTTP 200): <span class="mono">' + esc(b.slug) + '</span>, monthly ' + num(b.price_monthly) + ', yearly ' + num(b.price_yearly) + ', services [' + esc(svcs.join(', ')) + '].');
      toast('ok', isEdit ? 'Bundle updated.' : 'Bundle created.');
      resetBundleForm();
      loadBundles();
    }).catch(function (e) {
      el('btn-bundle-submit').disabled = false;
      setMsg('bundles-form-msg', 'err', method + ' ' + path + ' failed: ' + esc(e.message) + ' (status ' + (e.status || '?') + ')');
      toast('err', 'Bundle save failed.');
    });
  }

  function deleteBundle(i) {
    var item = bundles[i];
    if (!item || !item.bundle) { setMsg('bundles-msg', 'err', 'Internal error: bundle no longer in list. Reload bundles.'); return; }
    var b = item.bundle;
    if (!window.confirm('Delete bundle "' + b.name + '" (' + b.slug + ')? This permanently removes the bundle and its bundle_services rows.')) return;
    var path = '/pricing/bundles/' + encodeURIComponent(b.id);
    setMsg('bundles-msg', 'info', 'DELETE ' + path + ' &hellip;');
    api('DELETE', path).then(function (data) {
      setMsg('bundles-msg', 'ok', 'Deleted bundle <span class="mono">' + esc(b.slug) + '</span>. Response: ' + esc(JSON.stringify(data)) + '.');
      toast('ok', 'Bundle deleted.');
      loadBundles();
    }).catch(function (e) {
      setMsg('bundles-msg', 'err', 'DELETE ' + path + ' failed: ' + esc(e.message) + ' (status ' + (e.status || '?') + ')');
      toast('err', 'Bundle delete failed.');
    });
  }

  // ── GRANDFATHERED ─────────────────────────────────────────────────────────
  function submitGrandfather(ev) {
    ev.preventDefault();
    var business_id = el('gf-business').value.trim();
    var service_key = el('gf-service').value.trim();
    if (!business_id || !service_key) { setMsg('gf-form-msg', 'err', 'business_id and service_key are required (SetGrandfatheredRequest).'); return; }
    var expires = el('gf-expires').value;
    var body = {
      business_id: business_id,
      service_key: service_key,
      price_monthly: dec(el('gf-monthly').value),
      price_yearly: dec(el('gf-yearly').value),
      price_one_time: dec(el('gf-onetime').value),
      expires_at: expires ? new Date(expires).toISOString() : null
    };
    setMsg('gf-form-msg', 'info', 'POST /api/v1/pricing/grandfather &hellip;');
    el('btn-gf-submit').disabled = true;
    api('POST', '/pricing/grandfather', body).then(function (data) {
      el('btn-gf-submit').disabled = false;
      var g = (data && data.grandfathered) || {};
      setMsg('gf-form-msg', 'ok', 'Grandfathered pricing set (HTTP 200): service <span class="mono">' + esc(g.service_key) + '</span> for business <span class="mono">' + esc(g.business_id) + '</span> &mdash; monthly ' + num(g.price_monthly) + ', yearly ' + num(g.price_yearly) + ', one-time ' + num(g.price_one_time) + ', expires ' + (g.expires_at ? esc(g.expires_at) : 'never') + '.');
      toast('ok', 'Grandfathered pricing saved.');
      el('gf-lookup').value = business_id;
      lookupGrandfather();
    }).catch(function (e) {
      el('btn-gf-submit').disabled = false;
      setMsg('gf-form-msg', 'err', 'POST /pricing/grandfather failed: ' + esc(e.message) + ' (status ' + (e.status || '?') + ')');
      toast('err', 'Grandfathered save failed.');
    });
  }

  function lookupGrandfather() {
    var id = el('gf-lookup').value.trim();
    if (!id) { setMsg('gf-msg', 'err', 'Enter a business_id (uuid) to look up GET /api/v1/pricing/grandfather/:business_id.'); return; }
    setMsg('gf-msg', 'info', 'GET /api/v1/pricing/grandfather/' + esc(id) + ' &hellip;');
    api('GET', '/pricing/grandfather/' + encodeURIComponent(id)).then(function (data) {
      var rows = (data && data.grandfathered) || [];
      var tb = el('gf-body');
      if (!rows.length) {
        tb.innerHTML = '<tr><td colspan="6" class="empty">No grandfathered pricing rows for this business.</td></tr>';
        setMsg('gf-msg', 'ok', 'GET /pricing/grandfather/' + esc(id) + ' returned <b>0</b> rows (valid request, no overrides configured).');
      } else {
        tb.innerHTML = rows.map(function (g) {
          return '<tr>' +
            '<td class="mono">' + esc(g.service_key) + '</td>' +
            '<td class="num">' + num(g.price_monthly) + '</td>' +
            '<td class="num">' + num(g.price_yearly) + '</td>' +
            '<td class="num">' + num(g.price_one_time) + '</td>' +
            '<td class="mono">' + (g.expires_at ? esc(g.expires_at) : '<span class="muted">never</span>') + '</td>' +
            '<td class="mono muted">' + esc(g.created_at) + '</td>' +
          '</tr>';
        }).join('');
        setMsg('gf-msg', 'ok', 'Loaded <b>' + rows.length + '</b> grandfathered row(s) for business <span class="mono">' + esc(id) + '</span>.');
      }
      el('gf-lookup-count').textContent = rows.length + ' row(s)';
    }).catch(function (e) {
      el('gf-body').innerHTML = '<tr><td colspan="6" class="empty">Lookup failed.</td></tr>';
      el('gf-lookup-count').textContent = 'lookup failed';
      setMsg('gf-msg', 'err', 'GET /pricing/grandfather/' + esc(id) + ' failed: ' + esc(e.message) + ' (status ' + (e.status || '?') + '). A non-uuid business_id returns a 400 from the path extractor.');
    });
  }

  // ── PUBLIC PREVIEW ────────────────────────────────────────────────────────
  function loadPublic() {
    setMsg('public-msg', 'info', 'Loading GET /api/v1/pricing/public &hellip;');
    return api('GET', '/pricing/public').then(function (data) {
      var svcs = (data && data.services) || [];
      var bs = (data && data.bundles) || [];
      el('public-services-body').innerHTML = svcs.length ? svcs.map(function (s) {
        return '<tr><td class="mono">' + esc(s.service_key) + '</td><td class="num">' + num(s.price_monthly) + '</td><td class="num">' + num(s.price_yearly) + '</td><td class="num">' + num(s.price_one_time) + '</td></tr>';
      }).join('') : '<tr><td colspan="4" class="empty">No active public services.</td></tr>';
      el('public-bundles-body').innerHTML = bs.length ? bs.map(function (b) {
        return '<tr><td>' + esc(b.name) + '</td><td class="mono">' + esc(b.slug) + '</td><td class="num">' + num(b.price_monthly) + '</td><td class="num">' + num(b.price_yearly) + '</td><td class="kv">' + ((b.services || []).map(function (k) { return '<span class="chip">' + esc(k) + '</span>'; }).join('') || '<span class="muted">none</span>') + '</td></tr>';
      }).join('') : '<tr><td colspan="5" class="empty">No active public bundles.</td></tr>';
      setMsg('public-msg', 'ok', 'Public endpoint returned <b>' + svcs.length + '</b> active service(s) and <b>' + bs.length + '</b> active bundle(s).');
      return data;
    }).catch(function (e) {
      el('public-services-body').innerHTML = '<tr><td colspan="4" class="empty">Load failed.</td></tr>';
      el('public-bundles-body').innerHTML = '<tr><td colspan="5" class="empty">Load failed.</td></tr>';
      setMsg('public-msg', 'err', 'GET /pricing/public failed: ' + esc(e.message) + ' (status ' + (e.status || '?') + ')');
    });
  }

  // ── WIRING ────────────────────────────────────────────────────────────────
  window.__pricing = {
    startEdit: startEdit,
    cancelEdit: cancelEdit,
    saveService: saveService,
    editBundle: editBundle,
    deleteBundle: deleteBundle,
    loadServices: loadServices,
    loadBundles: loadBundles,
    loadPublic: loadPublic,
    lookupGrandfather: lookupGrandfather
  };

  el('btn-refresh').addEventListener('click', function () { refreshAll(); });
  el('btn-apply-scope').addEventListener('click', function () { refreshAll(); });
  el('btn-load-services').addEventListener('click', function () { loadServices().catch(function () {}); });
  el('btn-load-bundles').addEventListener('click', function () { loadBundles().catch(function () {}); });
  el('btn-load-public').addEventListener('click', function () { loadPublic(); });
  el('btn-gf-lookup').addEventListener('click', function () { lookupGrandfather(); });
  el('bundle-form').addEventListener('submit', submitBundle);
  el('btn-bundle-cancel').addEventListener('click', function () { resetBundleForm(); clearMsg('bundles-form-msg'); });
  el('gf-form').addEventListener('submit', submitGrandfather);

  el('btn-save-token').addEventListener('click', function () {
    var t = el('manual-token').value.trim();
    if (!t) { setMsg('auth-msg', 'err', 'Paste a token first.'); return; }
    try { localStorage.setItem('md_admin_token', t); } catch (e) { setMsg('auth-msg', 'err', 'Could not write localStorage: ' + esc(e.message)); return; }
    setMsg('auth-msg', 'ok', 'Token stored as md_admin_token. Reloading data &hellip;');
    renderAuthState();
    refreshAll();
  });
  el('btn-retry-auth').addEventListener('click', function () { renderAuthState(); refreshAll(); });
  el('btn-signout').addEventListener('click', function () {
    try {
      localStorage.removeItem('md_admin_token');
      localStorage.removeItem('token');
      localStorage.removeItem('ws_dir_token');
    } catch (e) {}
    services = []; bundles = [];
    renderServices(); renderBundles();
    el('gf-body').innerHTML = '<tr><td colspan="6" class="empty">Signed out.</td></tr>';
    setMsg('services-msg', 'warn', 'Signed out locally: admin token cleared from localStorage. Reload to sign in again.');
    setMsg('bundles-msg', 'warn', 'Signed out locally.');
    renderAuthState();
    toast('ok', 'Local admin token cleared.');
  });

  function refreshAll() {
    if (!getToken()) {
      renderAuthState();
      setMsg('services-msg', 'warn', 'Admin sign-in required: no token in localStorage, so GET /pricing/services would return 401. Sign in at /admin-panel or paste a token in the banner above.');
      setMsg('bundles-msg', 'warn', 'Admin sign-in required (see the banner at the top of this page).');
      setMsg('gf-msg', 'warn', 'Admin sign-in required (see the banner at the top of this page).');
      services = []; bundles = []; renderServices(); renderBundles();
      el('services-count').textContent = 'not signed in';
      el('bundles-count').textContent = 'not signed in';
      loadPublic();
      return;
    }
    renderAuthState();
    loadServices().catch(function () {});
    loadBundles().catch(function () {});
    loadPublic();
  }

  renderAuthState();
  refreshAll();
})();

window.MDMod = window.MDMod || {}; window.MDMod["plans"] = {};

})();
