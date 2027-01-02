/* Module: branding — split out of frontend/admin-panel.html (kanban t_c3fc54f9).
   Screens and their behaviour moved verbatim; the shell only routes and hosts. */
MDAdmin.inject("branding", "      <!-- \ud83c\udfe0 Homepage (card B86) \u2014 the homepage belongs to the NETWORK (or a standalone directory),\n           never to a city: \"a city is not the home\". This is where the admin sets what the root URL\n           serves \u2014 which surface, the hero, an announcement banner, which sections appear and in\n           what order, and which cities are highlighted. Every field is optional with a sensible\n           default, so an unconfigured network still renders a sane homepage, and nothing is\n           hardcoded (a buyer sets their own from the panel, no SQL). -->\n      <div class=\"feature-card\" id=\"homepage-section\">\n        <h3>\ud83c\udfe0 Homepage</h3>\n        <p class=\"feature-subtitle\">What the root URL serves. The homepage belongs to the network (or a standalone directory) \u2014 a city is not a home. Set the hero, an announcement banner, which sections appear and their order, and which cities are highlighted. Leave any field blank to keep the built-in default.</p>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-bottom:10px\">\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Scope\n            <select class=\"pk-input\" id=\"hp-scope\" onchange=\"window.__hpScopeChange()\">\n              <option value=\"network\">Network (all cities)</option>\n              <option value=\"directory\">One directory</option>\n            </select></label>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px\">Applies to\n            <select class=\"pk-input\" id=\"hp-target\" onchange=\"window.__hpLoad()\"></select></label>\n          <button class=\"btn btn-ghost btn-sm\" type=\"button\" onclick=\"window.__hpLoad()\">\u21bb Reload</button>\n        </div>\n        <label style=\"font-size:.8rem;display:flex;align-items:center;gap:6px;margin-bottom:8px\">\n          <input type=\"checkbox\" id=\"hp-enabled\"> Use this homepage configuration</label>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n          <label style=\"font-size:.75rem;flex:1;min-width:220px;display:flex;flex-direction:column;gap:3px\">Home surface\n            <select class=\"pk-input\" id=\"hp-surface\" onchange=\"window.__hpSurface()\">\n              <option value=\"network\">The network's own home</option>\n              <option value=\"city\">Feature one city as the front page</option>\n            </select></label>\n          <label style=\"font-size:.75rem;flex:1;min-width:220px;display:flex;flex-direction:column;gap:3px\" id=\"hp-city-wrap\">Featured city\n            <select class=\"pk-input\" id=\"hp-city\"></select></label>\n        </div>\n        <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px;margin-top:8px\">\n          <label style=\"font-size:.75rem;flex:1;min-width:240px;display:flex;flex-direction:column;gap:3px\">Hero headline\n            <input class=\"pk-input\" id=\"hp-hero-headline\" placeholder=\"Discover & Support Your Local Community\"></label>\n          <label style=\"font-size:.75rem;flex:1;min-width:160px;display:flex;flex-direction:column;gap:3px\">Hero button label\n            <input class=\"pk-input\" id=\"hp-hero-cta-text\" placeholder=\"Browse businesses\"></label>\n          <label style=\"font-size:.75rem;flex:1;min-width:160px;display:flex;flex-direction:column;gap:3px\">Hero button link\n            <input class=\"pk-input\" id=\"hp-hero-cta-url\" placeholder=\"/visitor\"></label>\n        </div>\n        <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;margin-top:8px\">Hero sub-headline\n          <textarea class=\"pk-input\" id=\"hp-hero-subheadline\" rows=\"2\" placeholder=\"Find the best local businesses, deals, and events in your neighborhood.\"></textarea></label>\n        <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;margin-top:8px\">Hero background image URL\n          <input class=\"pk-input\" id=\"hp-hero-image\" placeholder=\"https://\u2026\"></label>\n        <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;margin-top:8px\">Hero image alt text (SEO)\n          <input class=\"pk-input\" id=\"hp-hero-alt\" placeholder=\"e.g. Orlando, FL local businesses\"></label>\n        <div style=\"border-top:1px solid var(--border);margin-top:12px;padding-top:10px\">\n          <div style=\"font-size:.8rem;font-weight:600;margin-bottom:6px\">Announcement banner (optional \u2014 hidden when the text is blank)</div>\n          <label style=\"font-size:.75rem;display:flex;flex-direction:column;gap:3px;margin-bottom:8px\">Banner text\n            <input class=\"pk-input\" id=\"hp-ann-text\" placeholder=\"e.g. Community market this Saturday in Palm Bay\"></label>\n          <div class=\"pk-controls\" style=\"flex-wrap:wrap;gap:8px\">\n            <label style=\"font-size:.75rem;flex:1;min-width:180px;display:flex;flex-direction:column;gap:3px\">Banner link label\n              <input class=\"pk-input\" id=\"hp-ann-cta-text\" placeholder=\"Learn more\"></label>\n            <label style=\"font-size:.75rem;flex:1;min-width:180px;display:flex;flex-direction:column;gap:3px\">Banner link\n              <input class=\"pk-input\" id=\"hp-ann-cta-url\" placeholder=\"/#/events\"></label>\n          </div>\n        </div>\n        <div style=\"border-top:1px solid var(--border);margin-top:12px;padding-top:10px\">\n          <div style=\"font-size:.8rem;font-weight:600;margin-bottom:6px\">Sections \u2014 tick to show, \u2191/\u2193 to reorder</div>\n          <div id=\"hp-sections\"></div>\n        </div>\n        <div style=\"border-top:1px solid var(--border);margin-top:12px;padding-top:10px\">\n          <div style=\"font-size:.8rem;font-weight:600;margin-bottom:6px\">Highlighted cities \u2014 click to feature, click a featured city to remove; featured cities lead the grid in this order</div>\n          <div id=\"hp-featured\" style=\"display:flex;flex-wrap:wrap;gap:6px\"></div>\n        </div>\n        <div style=\"margin-top:10px\"><button class=\"btn btn-accent btn-sm\" type=\"button\" onclick=\"window.__hpSave()\">Save</button></div>\n        <div class=\"feature-status\" id=\"hp-status\"></div>\n      </div>", 'main');
MDAdmin.inject("branding", "<style>\n.sib-branding{--brand:#157D97;--brand-dark:#0F172A;--bg:#f8f9fc;--card:white;--text:#1a1a2e;--text-muted:#6b7280;--border:#e5e7eb;--green:#16a34a;--radius:10px}.sib-branding *{margin:0;padding:0;box-sizing:border-box}.sib-branding{font-family:Inter,system-ui,sans-serif;background:var(--bg);color:var(--text);line-height:1.5}.sib-branding header{background:var(--brand-dark);color:white;padding:16px 24px;display:flex;justify-content:space-between;align-items:center}.sib-branding header h1{font-size:18px;font-weight:800}.sib-branding header h1 span{color:var(--brand)}.sib-branding header nav a{color:rgba(255,255,255,.75);text-decoration:none;font-size:13px;font-weight:500;margin-left:16px}.sib-branding .page{max-width:1100px;margin:0 auto;padding:24px 20px}.sib-branding .tabs{display:flex;gap:2px;margin-bottom:20px;border-bottom:2px solid var(--border)}.sib-branding .tab{padding:10px 20px;font-size:13px;font-weight:600;color:var(--text-muted);cursor:pointer;border:none;background:none;border-bottom:2px solid transparent;margin-bottom:-2px;transition:all .15s}.sib-branding .tab:hover{color:var(--brand)}.sib-branding .tab.active{color:var(--brand);border-bottom-color:var(--brand)}.sib-branding .panel{background:var(--card);border-radius:var(--radius);padding:24px;box-shadow:0 1px 3px rgba(0,0,0,.06);margin-bottom:20px}.sib-branding .panel h2{font-size:16px;font-weight:700;margin-bottom:16px}.sib-branding .form-group{margin-bottom:16px}.sib-branding .form-group label{display:block;font-size:12px;font-weight:700;text-transform:uppercase;letter-spacing:.5px;color:var(--text-muted);margin-bottom:4px}.sib-branding .form-group input,.sib-branding .form-group textarea,.sib-branding .form-group select{width:100%;padding:10px 14px;border:1px solid var(--border);border-radius:8px;font-size:14px;font-family:inherit;outline:none;transition:border-color .15s}.sib-branding .form-group input:focus,.sib-branding .form-group textarea:focus{border-color:var(--brand)}.sib-branding .form-group textarea{min-height:300px;font-size:13px;line-height:1.6;resize:vertical}.sib-branding .form-row{display:grid;grid-template-columns:1fr 1fr;gap:16px}@media(max-width:600px){.sib-branding .form-row{grid-template-columns:1fr}}.sib-branding .btn{padding:10px 24px;border-radius:8px;border:none;font-size:14px;font-weight:700;cursor:pointer;transition:all .15s}.sib-branding .btn.primary{background:var(--brand);color:white}.sib-branding .btn.primary:hover{background:#157D97}.sib-branding .btn.secondary{background:var(--bg);color:var(--text);border:1px solid var(--border)}.sib-branding .btn.secondary:hover{border-color:var(--brand);color:var(--brand)}.sib-branding .btn.danger{background:#fef2f2;color:#dc2626;border:1px solid #fecaca}.sib-branding .btn.danger:hover{background:#fef2f2;border-color:#dc2626}.sib-branding .btn.small{padding:6px 14px;font-size:12px}.sib-branding .actions{display:flex;gap:8px;margin-top:16px}.sib-branding .toast{position:fixed;bottom:24px;right:24px;background:var(--green);color:white;padding:14px 24px;border-radius:10px;font-weight:600;font-size:14px;box-shadow:0 4px 20px rgba(0,0,0,.15);opacity:0;transform:translateY(10px);transition:all .3s;z-index:999}.sib-branding .toast.show{opacity:1;transform:translateY(0)}.sib-branding .toast.error{background:#dc2626}.sib-branding .page-list-item{display:flex;justify-content:space-between;align-items:center;padding:12px 16px;border:1px solid var(--border);border-radius:8px;margin-bottom:8px;transition:all .15s}.sib-branding .page-list-item:hover{border-color:var(--brand)}.sib-branding .page-list-item .info{flex:1}.sib-branding .page-list-item .info strong{font-size:14px}.sib-branding .page-list-item .info small{display:block;color:var(--text-muted);font-size:12px;margin-top:2px}.sib-branding .page-list-item .status{display:flex;gap:8px;align-items:center}.sib-branding .badge{display:inline-block;padding:2px 8px;border-radius:4px;font-size:10px;font-weight:700;text-transform:uppercase}.sib-branding .badge.published{background:#dcfce7;color:#166534}.sib-branding .badge.draft{background:#f3f4f6;color:#6b7280}.sib-branding .badge.footer{background:#dbeafe;color:#1d4ed8}.sib-branding .modal-overlay{display:none;position:fixed;inset:0;background:rgba(0,0,0,.4);z-index:200;align-items:center;justify-content:center;padding:20px}.sib-branding .modal-overlay.active{display:flex}.sib-branding .modal{background:var(--card);border-radius:var(--radius);max-width:700px;width:100%;max-height:90vh;overflow-y:auto;padding:28px;box-shadow:0 10px 40px rgba(0,0,0,.15)}.sib-branding .loading{text-align:center;padding:32px;color:var(--text-muted)}\n\n</style>\n<div class=\"sib-screen sib-branding\" style=\"max-width:1200px;margin:24px auto;padding:0 24px\">\n\n\n<header>\n  <h1>Zaar<span>Hub</span> Admin</h1>\n  <!-- One admin nav (Round 6 / U5): this page is reachable from admin-panel.html and\n       links back to every other admin surface. -->\n  <nav>\n    <a href=\"/admin-panel.html\">\ud83d\udd11 Provider Keys / Email / Ad Zones</a>\n    <a href=\"/blog-features-admin.html\">Blog Features</a>\n    <a href=\"/zaarhub-analytics.html\">Analytics</a>\n    <a href=\"/guides/api-keys-setup.html\">API Keys Guide</a>\n    <a href=\"https://zaarhub.com\">View Site</a>\n  </nav>\n</header>\n\n<div class=\"page\">\n  <div class=\"tabs\">\n    <button class=\"tab active\" onclick=\"MDMod.branding.switchTab(this,'legal')\">Legal Pages</button>\n    <button class=\"tab\" onclick=\"MDMod.branding.switchTab(this,'picks')\">Editor's Picks</button>\n    <button class=\"tab\" onclick=\"MDMod.branding.switchTab(this,'branding')\">Branding</button>\n    <button class=\"tab\" onclick=\"MDMod.branding.switchTab(this,'populate')\">Populate Businesses</button>\n    <button class=\"tab\" onclick=\"MDMod.branding.switchTab(this,'queue')\">Content Schedule</button>\n    <button class=\"tab\" onclick=\"MDMod.branding.switchTab(this,'reports')\">\u2691 Reported Listings</button>\n    <button class=\"tab\" onclick=\"MDMod.branding.switchTab(this,'questions')\">\u2753 Questions</button>\n  </div>\n\n  <div id=\"tab-legal\">\n    <div class=\"panel\">\n      <div style=\"display:flex;justify-content:space-between;align-items:center;margin-bottom:16px\">\n        <h2 style=\"margin-bottom:0\">\ud83d\udcc4 Legal Pages</h2>\n        <button class=\"btn primary small\" onclick=\"MDMod.branding.openEditor()\">+ New Page</button>\n      </div>\n      <div id=\"legal-list\"><div class=\"loading\">Loading...</div></div>\n    </div>\n\n    <div class=\"panel\">\n      <h2>\ud83d\udd17 Footer Links</h2>\n      <p style=\"font-size:13px;color:var(--text-muted);margin-bottom:12px\">Legal pages marked \"Show in footer\" appear in the site-wide footer. Drag to reorder coming soon \u2014 for now, use display_order.</p>\n      <div id=\"footer-links-list\"><div class=\"loading\">Loading...</div></div>\n    </div>\n  </div>\n\n  <div id=\"tab-picks\" style=\"display:none\">\n    <div class=\"panel\">\n      <div style=\"display:flex;justify-content:space-between;align-items:center;margin-bottom:16px;flex-wrap:wrap;gap:8px\">\n        <h2 style=\"margin-bottom:0\">\\u{1f525} Editor's Picks</h2>\n        <select id=\"picks-city-filter\" style=\"padding:8px 12px;border:1px solid var(--border);border-radius:8px;font-size:13px\" onchange=\"MDMod.branding.loadEditorsPicks()\">\n          <option value=\"\">All Cities</option>\n        </select>\n      </div>\n      <div id=\"picks-list\"><div class=\"loading\">Loading...</div></div>\n    </div>\n  </div>\n\n  <div id=\"tab-populate\" style=\"display:none\">\n    <div class=\"panel\">\n      <h2>\ud83d\udd11 Google Places API Key\n        <a href=\"/guides/api-keys-setup.html#provider-google_places\" target=\"_blank\" rel=\"noopener\" style=\"float:right;font-size:12px;font-weight:600;color:var(--brand)\">How do I get this key? \u2192</a>\n      </h2>\n      <p style=\"font-size:13px;color:var(--text-muted);margin-bottom:16px\">Save your Google Places API key here \u2014 it's stored encrypted. The Populate search below uses it to find businesses that match a category + city + radius.</p>\n      <p style=\"font-size:12px;color:var(--text-muted);margin:-8px 0 14px;line-height:1.55\">Use a <b>Places API (New)</b> key, restricted in Google Cloud by <b>server IP address</b> (never by website referrer) \u2014 this is the <b>server</b> key. A <b>Maps JavaScript</b> key is a different, browser-side key and does not go here. Keys are encrypted and shown masked. <a href=\"/guides/admin-guide.html#google-api-keys\" target=\"_blank\" rel=\"noopener\" style=\"font-weight:600;color:var(--brand)\">Which Google key for which job? \u2192</a></p>\n      <div class=\"form-row\">\n        <div class=\"form-group\"><label>Google Places API Key</label>\n          <input id=\"gplaces-key\" placeholder=\"AIza...\" style=\"font-family:monospace\">\n        </div>\n        <div class=\"form-group\" style=\"display:flex;align-items:flex-end;gap:8px\">\n          <button class=\"btn primary\" onclick=\"MDMod.branding.saveGPlacesKey()\">Save Key</button>\n          <button class=\"btn secondary\" onclick=\"MDMod.branding.testGPlacesKey()\">Test Key</button>\n        </div>\n      </div>\n      <div id=\"gplaces-key-status\" style=\"font-size:13px;color:var(--text-muted)\"></div>\n    </div>\n\n    <div class=\"panel\">\n      <h2>\ud83d\udd0d 1 &middot; Search by category</h2>\n      <p style=\"font-size:13px;color:var(--text-muted);margin-bottom:16px\">Pick the directory and a category \u2014 the query is built for you and the results land in the <b>queue</b> below, where you review them before they enter the directory.</p>\n      <div class=\"form-row\">\n        <div class=\"form-group\"><label>Directory</label>\n          <select id=\"pop-directory\" onchange=\"MDMod.branding.onPopDirectoryChange()\"><option value=\"\">Loading directories...</option></select>\n        </div>\n        <div class=\"form-group\"><label>City</label>\n          <select id=\"pop-city\" onchange=\"MDMod.branding.onPopCityChange()\"><option value=\"\">Loading cities...</option></select>\n        </div>\n      </div>\n      <div class=\"form-row\">\n        <div class=\"form-group\"><label>Search by category</label>\n          <select id=\"pop-category\" onchange=\"MDMod.branding.onPopCategoryChange()\"><option value=\"\">Loading categories...</option></select>\n        </div>\n        <div class=\"form-group\"><label>Search query (auto-filled from the category \u2014 edit to override)</label>\n          <input id=\"pop-query\" placeholder=\"e.g. Italian restaurant\" onkeydown=\"if(event.key==='Enter')runPopSearch()\">\n        </div>\n      </div>\n      <div class=\"form-row\">\n        <div class=\"form-group\"><label>Radius</label>\n          <div style=\"display:flex;gap:8px\">\n            <input id=\"pop-radius\" type=\"number\" value=\"10\" style=\"flex:1\">\n            <select id=\"pop-radius-unit\" style=\"width:100px\"><option value=\"mi\">miles</option><option value=\"km\">km</option></select>\n          </div>\n        </div>\n        <div class=\"form-group\"><label>Fallback category (rows Google can't map)</label>\n          <span id=\"pop-fallback-note\" style=\"font-size:13px;color:var(--text-muted)\">Same as the category you pick above.</span>\n        </div>\n      </div>\n      <div class=\"form-row\">\n        <div class=\"form-group\"><label>City centre (the point the Radius above is measured from)</label>\n          <div style=\"display:flex;gap:8px\">\n            <input id=\"pop-centre-lat\" type=\"number\" step=\"any\" placeholder=\"latitude\" style=\"flex:1\">\n            <input id=\"pop-centre-lng\" type=\"number\" step=\"any\" placeholder=\"longitude\" style=\"flex:1\">\n            <button class=\"btn secondary small\" onclick=\"MDMod.branding.saveCityCentre()\">Save centre</button>\n            <button class=\"btn secondary small\" onclick=\"MDMod.branding.clearCityCentre()\">Clear</button>\n          </div>\n        </div>\n        <div class=\"form-group\"><label>&nbsp;</label>\n          <span id=\"pop-centre-note\" style=\"font-size:13px;color:var(--text-muted)\">Pick a city to set its centre.</span>\n        </div>\n      </div>\n      <div class=\"actions\" style=\"align-items:center;flex-wrap:wrap\">\n        <button class=\"btn primary\" onclick=\"MDMod.branding.runPopSearch()\">Search &amp; add to queue</button>\n        <label style=\"display:flex;align-items:center;gap:6px;font-size:13px;font-weight:600;color:var(--text-muted);cursor:pointer\">\n          <input type=\"checkbox\" id=\"pop-mock\"> use test fixture (no live Google key needed)\n        </label>\n      </div>\n      <div id=\"pop-status\" style=\"font-size:13px;color:var(--text-muted);margin-top:12px\"></div>\n    </div>\n\n    <div class=\"panel\">\n      <div style=\"display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;margin-bottom:12px\">\n        <h2 style=\"margin-bottom:0\">2 &middot; Queue \u2014 review, then add</h2>\n        <span id=\"pop-counts\" style=\"font-size:13px;color:var(--text-muted)\"></span>\n      </div>\n      <div class=\"actions\" style=\"margin-top:0;flex-wrap:wrap;align-items:center\">\n        <button class=\"btn secondary small\" onclick=\"MDMod.branding.queueSelectAll(true)\">Select all eligible</button>\n        <button class=\"btn secondary small\" onclick=\"MDMod.branding.queueSelectAll(false)\">Unselect all</button>\n        <button class=\"btn secondary small\" onclick=\"MDMod.branding.reloadQueue()\">Reload queue</button>\n        <button class=\"btn primary small\" onclick=\"MDMod.branding.addSelectedToDirectory()\">\uff0b Add selected to directory</button>\n        <button class=\"btn danger small\" onclick=\"MDMod.branding.clearQueue()\">Clear queue</button>\n        <span id=\"pop-selected\" style=\"font-size:13px;font-weight:700;color:var(--green)\"></span>\n      </div>\n      <p style=\"font-size:12px;color:var(--text-muted);margin:8px 0 12px\">Franchise rows and rows already in the directory are <b>unticked by default</b> \u2014 tick one yourself to override. The category is auto-mapped from Google's types and can be changed per row before adding.</p>\n      <div id=\"pop-queue\"><div style=\"color:var(--text-muted);font-size:13px;padding:16px\">Queue is empty \u2014 run a search above.</div></div>\n    </div>\n\n    <div class=\"panel\">\n      <h2>3 \u00b7 Refresh from Google \u2014 keep the listings current</h2>\n      <p style=\"font-size:13px;color:var(--text-muted);margin-bottom:16px\">\n        One press does two jobs for the city picked above: it <b>updates the unclaimed listings in\n        place</b> from Google (address, phone, website, rating, map location \u2014 never a claimed\n        listing, never a duplicate, never a delete), and it <b>adds businesses Google knows in this\n        city that are not listed yet</b>. A second press cannot create a second copy of the same\n        business.\n      </p>\n      <div id=\"grf-status\" style=\"font-size:13px;color:var(--text-muted);line-height:1.7\">Pick a directory above to see this city's refresh state.</div>\n      <div class=\"form-row\" style=\"margin-top:14px\">\n        <div class=\"form-group\"><label>How often should this run on its own?</label>\n          <select id=\"grf-schedule\" onchange=\"MDMod.branding.saveRefreshSchedule()\">\n            <option value=\"manual\">Only when I press the button</option>\n            <option value=\"daily\">Every day</option>\n            <option value=\"weekly\">Every week</option>\n            <option value=\"monthly\">Every month</option>\n          </select>\n        </div>\n        <div class=\"form-group\">\n          <label>Discovery radius \u2014 metres from the city centre</label>\n          <input type=\"number\" id=\"grf-radius\" min=\"1000\" max=\"50000\" step=\"500\" value=\"12000\" onchange=\"MDMod.branding.saveRefreshRadius()\">\n        </div>\n        <div class=\"form-group\">\n          <label>Industry \u2014 the category to discover (blank = auto top categories)</label>\n          <select id=\"grf-industry\" onchange=\"MDMod.branding.saveRefreshIndustry()\"><option value=\"\">Auto (top categories)</option></select>\n        </div>\n        <div class=\"form-group\" style=\"display:flex;align-items:flex-end;gap:8px\">\n          <button class=\"btn primary\" id=\"grf-run\" onclick=\"MDMod.branding.runGoogleRefresh()\">Refresh this city now</button>\n          <button class=\"btn secondary\" onclick=\"MDMod.branding.loadRefreshStatus()\">Reload</button>\n        </div>\n      </div>\n      <div id=\"grf-result\" style=\"font-size:13px;margin-top:10px\"></div>\n    </div>\n  </div>\n\n  <div id=\"tab-queue\" style=\"display:none\">\n    <div class=\"panel\">\n      <h2>\ud83d\uddd3\ufe0f Content Schedule</h2>\n      <p style=\"font-size:13px;color:var(--text-muted);margin-bottom:16px\">\n        Write content for later. Pick a directory, say what it is about, choose a day, and the\n        directory writes and publishes it for you on that day \u2014 no SQL and no scripts.\n      </p>\n      <form id=\"queue-form\">\n        <div class=\"form-row\">\n          <div class=\"form-group\">\n            <label for=\"cq-kind\">What kind of content is it?</label>\n            <select id=\"cq-kind\">\n              <option value=\"blog\">A blog post about the topic</option>\n              <option value=\"trap_door\">A local services page for the topic</option>\n            </select>\n          </div>\n          <div class=\"form-group\">\n            <label for=\"cq-directory\">Which directory is it for?</label>\n            <select id=\"cq-directory\"><option value=\"\">Loading\u2026</option></select>\n          </div>\n        </div>\n        <div class=\"form-row\">\n          <div class=\"form-group\">\n            <label for=\"cq-topic\">Topic (what should it be about?)</label>\n            <input id=\"cq-topic\" placeholder=\"e.g. water heater repair\" maxlength=\"120\">\n          </div>\n          <div class=\"form-group\">\n            <label for=\"cq-when\">Publish on this day</label>\n            <input id=\"cq-when\" type=\"datetime-local\">\n          </div>\n        </div>\n        <div class=\"actions\"><button type=\"submit\" class=\"btn primary\">Add to schedule</button></div>\n        <div id=\"cq-status\" style=\"font-size:13px;color:var(--text-muted);margin-top:10px\"></div>\n      </form>\n    </div>\n\n    <div class=\"panel\">\n      <div style=\"display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;margin-bottom:12px\">\n        <h2 style=\"margin-bottom:0\">\ud83d\udccb What is scheduled</h2>\n        <button class=\"btn secondary small\" onclick=\"MDMod.branding.loadContentQueue()\">Refresh</button>\n      </div>\n      <div id=\"cq-list\"><div class=\"loading\">Loading\u2026</div></div>\n      <p style=\"font-size:12px;color:var(--text-muted);margin-top:12px\">\n        Only items still waiting to run can be changed or cancelled. Anything already published\n        is shown for reference.\n      </p>\n    </div>\n  </div>\n\n  <div id=\"tab-branding\" style=\"display:none\">\n    <div class=\"panel\">\n      <h2>\ud83c\udfa8 Site Branding</h2>\n      <form id=\"branding-form\">\n        <div class=\"form-row\">\n          <div class=\"form-group\"><label>Site Name</label><input name=\"site_name\" id=\"cfg-site_name\"></div>\n          <div class=\"form-group\"><label>Tagline</label><input name=\"site_tagline\" id=\"cfg-site_tagline\"></div>\n        </div>\n        <div class=\"form-row\">\n          <div class=\"form-group\"><label>Primary Color</label><input name=\"primary_color\" id=\"cfg-primary_color\" type=\"color\" style=\"padding:4px;height:42px\"></div>\n          <div class=\"form-group\"><label>Secondary Color</label><input name=\"secondary_color\" id=\"cfg-secondary_color\" type=\"color\" style=\"padding:4px;height:42px\"></div>\n        </div>\n        <div class=\"form-row\">\n          <div class=\"form-group\"><label>Logo URL</label><input name=\"logo_url\" id=\"cfg-logo_url\" placeholder=\"https://...\"></div>\n          <div class=\"form-group\"><label>Favicon URL</label><input name=\"favicon_url\" id=\"cfg-favicon_url\" placeholder=\"https://...\"></div>\n        </div>\n        <div class=\"form-row\">\n          <div class=\"form-group\"><label>Contact Email</label><input name=\"contact_email\" id=\"cfg-contact_email\"></div>\n          <div class=\"form-group\"><label>Contact Phone</label><input name=\"contact_phone\" id=\"cfg-contact_phone\"></div>\n        </div>\n        <div class=\"form-group\"><label>Headquarters <span style=\"font-weight:400;color:var(--text-muted)\">(one value for the whole company \u2014 shown on every city page; a city needs no address of its own)</span></label><input name=\"headquarters\" id=\"cfg-headquarters\" placeholder=\"Orlando, Florida\"></div>\n        <div class=\"form-group\"><label>Copyright Years</label><input name=\"copyright_year\" id=\"cfg-copyright_year\" placeholder=\"2024\u20132026 or 2026\"></div>\n        <div class=\"form-row\">\n          <div class=\"form-group\"><label>Google Analytics ID</label><input name=\"google_analytics_id\" id=\"cfg-google_analytics_id\" placeholder=\"G-XXXXXXXXXX\"></div>\n          <div class=\"form-group\"><label>Facebook App ID</label><input name=\"facebook_app_id\" id=\"cfg-facebook_app_id\"></div>\n        </div>\n        <div class=\"form-group\"><label>Twitter Handle</label><input name=\"twitter_handle\" id=\"cfg-twitter_handle\" placeholder=\"@zaarhub\"></div>\n        <div class=\"actions\"><button type=\"submit\" class=\"btn primary\">Save Branding</button></div>\n      </form>\n    </div>\n  </div>\n  <div id=\"tab-reports\" style=\"display:none\">\n    <div class=\"panel\">\n      <div style=\"display:flex;justify-content:space-between;align-items:center;margin-bottom:16px;flex-wrap:wrap;gap:8px\">\n        <h2 style=\"margin-bottom:0\">\u2691 Reported Listings</h2>\n        <select id=\"reports-status-filter\" style=\"padding:8px 12px;border:1px solid var(--border);border-radius:8px;font-size:13px\" onchange=\"MDMod.branding.loadReports()\">\n          <option value=\"pending\">Pending</option>\n          <option value=\"\">All</option>\n          <option value=\"reviewed\">Reviewed</option>\n          <option value=\"resolved\">Resolved</option>\n          <option value=\"dismissed\">Dismissed</option>\n        </select>\n      </div>\n      <p style=\"font-size:13px;color:var(--text-muted);margin-bottom:16px\">Customers flag a listing as closed, wrong or abusive from the business page. Review each report here \u2014 no account, SQL or shell needed.</p>\n      <div id=\"reports-list\"><div class=\"loading\">Loading...</div></div>\n    </div>\n  </div>\n  <div id=\"tab-questions\" style=\"display:none\">\n    <div class=\"panel\">\n      <div style=\"display:flex;justify-content:space-between;align-items:center;margin-bottom:16px;flex-wrap:wrap;gap:8px\">\n        <h2 style=\"margin-bottom:0\">\u2753 Questions &amp; Answers</h2>\n        <select id=\"questions-status-filter\" style=\"padding:8px 12px;border:1px solid var(--border);border-radius:8px;font-size:13px\" onchange=\"MDMod.branding.loadQuestionsAdmin()\">\n          <option value=\"\">All</option>\n          <option value=\"published\">Published</option>\n          <option value=\"hidden\">Hidden</option>\n        </select>\n      </div>\n      <p style=\"font-size:13px;color:var(--text-muted);margin-bottom:16px\">Customers ask a business a question from its listing. Answer it here (the answer appears publicly) or hide/delete a bad question \u2014 no account, SQL or shell needed.</p>\n      <div id=\"questions-list\"><div class=\"loading\">Loading...</div></div>\n    </div>\n  </div>\n</div>\n\n<!-- Editor modal -->\n<div class=\"modal-overlay\" id=\"editor-overlay\" onclick=\"if(event.target===this)closeEditor()\">\n  <div class=\"modal\" id=\"editor-modal\">\n    <h2 id=\"editor-title\">Edit Legal Page</h2>\n    <form id=\"editor-form\">\n      <div class=\"form-row\">\n        <div class=\"form-group\"><label>Slug (URL)</label><input name=\"slug\" id=\"ed-slug\" placeholder=\"terms\" required></div>\n        <div class=\"form-group\"><label>Title</label><input name=\"title\" id=\"ed-title\" placeholder=\"Terms of Service\" required></div>\n      </div>\n      <div class=\"form-row\">\n        <div class=\"form-group\"><label>Display Order</label><input name=\"display_order\" id=\"ed-order\" type=\"number\" value=\"0\"></div>\n      </div>\n      <div style=\"display:flex;gap:16px;margin-bottom:16px\">\n        <label style=\"display:flex;align-items:center;gap:6px;font-size:13px;font-weight:600;cursor:pointer\">\n          <input type=\"checkbox\" id=\"ed-published\"> Published\n        </label>\n        <label style=\"display:flex;align-items:center;gap:6px;font-size:13px;font-weight:600;cursor:pointer\">\n          <input type=\"checkbox\" id=\"ed-footer\"> Show in Footer\n        </label>\n      </div>\n      <div class=\"form-group\">\n        <label>Content (HTML)</label>\n        <div id=\"mf-toolbar\" style=\"display:flex;gap:8px;align-items:center;flex-wrap:wrap;margin-bottom:8px;padding:8px 10px;background:#f1f5f9;border:1px solid var(--border);border-radius:8px\">\n          <span style=\"font-size:12px;font-weight:700;color:var(--text-muted)\">Merge fields</span>\n          <select id=\"mf-select\" style=\"font-size:13px;padding:4px 8px;border:1px solid var(--border);border-radius:6px;max-width:240px\">\n            <option value=\"\">Loading\u2026</option>\n          </select>\n          <button type=\"button\" class=\"btn secondary small\" onclick=\"MDMod.branding.insertMergeField()\">Insert</button>\n          <button type=\"button\" class=\"btn secondary small\" onclick=\"MDMod.branding.previewMergeContent()\">Preview</button>\n          <span style=\"font-size:11px;color:var(--text-muted)\">\u2248 resolves to this city\u2019s own name and colours \u2014 one template, many cities</span>\n        </div>\n        <textarea name=\"content\" id=\"ed-content\" required></textarea>\n        <div id=\"mf-preview\" style=\"display:none;margin-top:8px;padding:12px;border:1px dashed var(--border);border-radius:8px;background:#fff;font-size:14px;max-height:220px;overflow:auto\"></div>\n      </div>\n      <div class=\"actions\" style=\"justify-content:space-between\">\n        <button type=\"button\" class=\"btn danger small\" id=\"btn-delete\" style=\"display:none\" onclick=\"MDMod.branding.deletePage()\">Delete Page</button>\n        <div style=\"display:flex;gap:8px\">\n          <button type=\"button\" class=\"btn secondary\" onclick=\"MDMod.branding.closeEditor()\">Cancel</button>\n          <button type=\"submit\" class=\"btn primary\">Save</button>\n        </div>\n      </div>\n    </form>\n  </div>\n</div>\n\n<div class=\"toast\" id=\"branding-toast\"></div>\n\n\n\n\n\n</div>", 'tail');

var hpState = { sections: [], featured: [], cities: [] };

function hpStatus(msg, ok) {
      var el = document.getElementById('hp-status');
      if (!el) return;
      el.textContent = msg || '';
      el.style.color = ok ? '#22c55e' : '#f87171';
    }

function hpFillTargets() {
      var scopeEl = document.getElementById('hp-scope');
      var sel = document.getElementById('hp-target');
      if (!scopeEl || !sel) return;
      var scope = scopeEl.value;
      var keep = sel.value;
      sel.innerHTML = '';
      var rows = scope === 'network' ? lmNetworks : directories;
      (rows || []).forEach(function (r) {
        var o = document.createElement('option');
        o.value = r.id;
        o.textContent = (r.name || r.slug || r.id) + (scope === 'network' ? '' : ' (' + (r.slug || '') + ')');
        sel.appendChild(o);
      });
      if (keep) sel.value = keep;
    }

function hpScopeChange() { hpFillTargets(); hpLoad(); }

function hpSurface() {
      var cityWrap = document.getElementById('hp-city-wrap');
      var s = document.getElementById('hp-surface');
      if (cityWrap && s) cityWrap.style.display = (s.value === 'city') ? '' : 'none';
    }

function hpSectionLabel(k) {
      return ({ spotlights: 'Featured Spotlights', loyalty: 'ZaarCash loyalty section',
        cities: 'Explore Communities (city grid)', top_rated: 'Top Rated businesses',
        deals: 'Hot Local Deals',
        buzz: 'Community Buzz', events: 'Upcoming Events',
        cta_join: 'Join Your Local Community CTA', cta_owner: 'Grow Your Local Presence CTA' })[k] || k;
    }

function hpRenderSections() {
      var host = document.getElementById('hp-sections');
      if (!host) return;
      host.innerHTML = hpState.sections.map(function (s, i) {
        return '<div style="display:flex;align-items:center;gap:8px;margin-bottom:5px">'
          + '<input type="checkbox" data-hp-sec="' + i + '"' + (s.enabled ? ' checked' : '')
          + ' onchange="window.__hpToggle(' + i + ',this.checked)">'
          + '<span style="font-size:.82rem;flex:1">' + hpSectionLabel(s.key) + '</span>'
          + '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__hpMove(' + i + ',-1)">↑</button>'
          + '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__hpMove(' + i + ',1)">↓</button>'
          + '</div>';
      }).join('');
    }

function hpToggle(i, on) { if (hpState.sections[i]) hpState.sections[i].enabled = !!on; }

function hpMove(i, d) {
      var j = i + d;
      if (j < 0 || j >= hpState.sections.length) return;
      var t = hpState.sections[i];
      hpState.sections[i] = hpState.sections[j];
      hpState.sections[j] = t;
      hpRenderSections();
    }

function hpRenderFeatured() {
      var host = document.getElementById('hp-featured');
      if (!host) return;
      var feat = hpState.featured;
      var byslug = {};
      hpState.cities.forEach(function (c) { byslug[c.slug] = c; });
      var html = '';
      feat.forEach(function (slug) {
        var c = byslug[slug] || { slug: slug, name: slug };
        html += '<button class="btn btn-accent btn-sm" type="button" onclick="window.__hpUnfeature(\'' + slug + '\')">★ ' + (c.name || slug) + '</button>';
      });
      hpState.cities.forEach(function (c) {
        if (feat.indexOf(c.slug) !== -1) return;
        html += '<button class="btn btn-ghost btn-sm" type="button" onclick="window.__hpFeature(\'' + c.slug + '\')">' + (c.name || c.slug) + '</button>';
      });
      host.innerHTML = html || '<span style="font-size:.8rem;color:var(--text-secondary)">No cities to highlight</span>';
    }

function hpFeature(slug) { if (hpState.featured.indexOf(slug) === -1) hpState.featured.push(slug); hpRenderFeatured(); }

function hpUnfeature(slug) { hpState.featured = hpState.featured.filter(function (s) { return s !== slug; }); hpRenderFeatured(); }

function hpFillCities() {
      var sel = document.getElementById('hp-city');
      if (!sel) return;
      var keep = sel.value;
      sel.innerHTML = '';
      hpState.cities.forEach(function (c) {
        var o = document.createElement('option');
        o.value = c.slug;
        o.textContent = (c.name || c.slug) + (c.city ? ' · ' + c.city : '');
        sel.appendChild(o);
      });
      if (keep) sel.value = keep;
    }

function hpLoad() {
      var scopeEl = document.getElementById('hp-scope');
      var sel = document.getElementById('hp-target');
      if (!scopeEl || !sel || !sel.value) return;
      hpStatus('Loading…', true);
      apiGet('/homepage-config/settings?scope=' + encodeURIComponent(scopeEl.value) + '&id=' + encodeURIComponent(sel.value))
        .then(function (d) {
          var row = (d.exists ? d.row : (d.inherited || {})) || {};
          document.getElementById('hp-enabled').checked = d.exists ? !!row.enabled : true;
          document.getElementById('hp-surface').value = row.home_surface || 'network';
          hpState.cities = d.cities || [];
          hpState.featured = (row.featured_city_slugs || []).slice();
          var secs = (row.sections && row.sections.length ? row.sections : ((d.defaults && d.defaults.sections) || []));
          hpState.sections = secs.map(function (s) { return { key: s.key, enabled: s.enabled !== false }; });
          // Keep the editor in step with the renderer: a standard block the saved config does not
          // mention is appended (enabled), mirroring normalise_sections() server-side. Without this
          // a newly added section was forced-on for an existing directory and the admin could not
          // toggle or reorder it — a sellable-standard (B84) gap.
          (d.section_keys || []).forEach(function (k) {
            if (!hpState.sections.some(function (s) { return s.key === k; })) hpState.sections.push({ key: k, enabled: true });
          });
          document.getElementById('hp-hero-headline').value = row.hero_headline || '';
          document.getElementById('hp-hero-subheadline').value = row.hero_subheadline || '';
          document.getElementById('hp-hero-image').value = row.hero_image_url || '';
          document.getElementById('hp-hero-alt').value = row.alt_text || '';
          document.getElementById('hp-hero-cta-text').value = row.hero_cta_text || '';
          document.getElementById('hp-hero-cta-url').value = row.hero_cta_url || '';
          document.getElementById('hp-ann-text').value = row.announcement_text || '';
          document.getElementById('hp-ann-cta-text').value = row.announcement_cta_text || '';
          document.getElementById('hp-ann-cta-url').value = row.announcement_cta_url || '';
          hpFillCities();
          document.getElementById('hp-city').value = row.home_city_slug || '';
          hpSurface();
          hpRenderSections();
          hpRenderFeatured();
          var note = d.exists ? 'Saved for ' : (d.inherited ? 'No own settings — inherits the network. Save to override. ' : 'No settings yet — defaults shown for ');
          hpStatus(note + (d.scope || ''), true);
        })
        .catch(function (e) { hpStatus('Load failed: ' + e.message, false); });
    }

function hpSave() {
      var scopeEl = document.getElementById('hp-scope');
      var sel = document.getElementById('hp-target');
      if (!scopeEl || !sel || !sel.value) { hpStatus('Pick a scope and a target first', false); return; }
      var body = {
        scope: scopeEl.value,
        id: sel.value,
        enabled: document.getElementById('hp-enabled').checked,
        home_surface: document.getElementById('hp-surface').value,
        home_city_slug: document.getElementById('hp-city').value || null,
        hero_headline: document.getElementById('hp-hero-headline').value,
        hero_subheadline: document.getElementById('hp-hero-subheadline').value,
        hero_image_url: document.getElementById('hp-hero-image').value,
        alt_text: document.getElementById('hp-hero-alt').value,
        hero_cta_text: document.getElementById('hp-hero-cta-text').value,
        hero_cta_url: document.getElementById('hp-hero-cta-url').value,
        announcement_text: document.getElementById('hp-ann-text').value,
        announcement_cta_text: document.getElementById('hp-ann-cta-text').value,
        announcement_cta_url: document.getElementById('hp-ann-cta-url').value,
        featured_city_slugs: hpState.featured,
        sections: hpState.sections
      };
      hpStatus('Saving…', true);
      apiPut('/homepage-config/settings', body)
        .then(function () {
          hpStatus('Saved — the homepage now serves this configuration.', true);
          showToast('Homepage saved');
          hpLoad();
        })
        .catch(function (e) { hpStatus('Save failed: ' + e.message, false); });
    }

MDAdmin.queue(function () {
window.__hpScopeChange = hpScopeChange;
});

MDAdmin.queue(function () {
window.__hpLoad = hpLoad;
});

MDAdmin.queue(function () {
window.__hpSave = hpSave;
});

MDAdmin.queue(function () {
window.__hpSurface = hpSurface;
});

MDAdmin.queue(function () {
window.__hpToggle = hpToggle;
});

MDAdmin.queue(function () {
window.__hpMove = hpMove;
});

MDAdmin.queue(function () {
window.__hpFeature = hpFeature;
});

MDAdmin.queue(function () {
window.__hpUnfeature = hpUnfeature;
});

MDAdmin.queue(function () {
Promise.all([
      apiGet('/networks').catch(function () { return []; }),
      apiGet('/directories').catch(function () { return []; })
    ]).then(function (res) {
      lmNetworks = Array.isArray(res[0]) ? res[0] : ((res[0] && res[0].data) || []);
      var list = Array.isArray(res[1]) ? res[1] : ((res[1] && res[1].data) || []);
      if (list.length) directories = list;
      lmFillTargets();
      lmLoad();
      rfFillDirs();
      hpFillTargets();
      hpLoad();
    });
});

MDAdmin.queue(function () {
window.__emLoad = loadEmailSettings;
});

MDAdmin.queue(function () {
window.__emLoadService = loadEmailServiceStatus;
});

MDAdmin.queue(function () {
window.__emSave = emSave;
});

MDAdmin.queue(function () {
window.__emVerify = emVerify;
});

MDAdmin.queue(function () {
window.__emTestSend = emTestSend;
});

MDAdmin.queue(function () {
document.addEventListener('change', function (ev) {
      if (ev.target && ev.target.id === 'em-transport') {
        var wrapped = document.getElementById('em-smtp-fields');
        if (wrapped) wrapped.style.opacity = ev.target.value === 'smtp' ? '1' : '.45';
      }
    });
});

/* folded from zaarhub-admin.html */
(function(){

// ── Auth shim (Round 6) ──────────────────────────────────────────────────────
// /api/v1/zaarhub/admin/* is no longer anonymously reachable (Round 5 T6), so every
// call from this page needs the admin JWT the panel stores in localStorage.
(function () {
  const origFetch = window.fetch.bind(window);
  window.fetch = function (input, init) {
    init = init || {};
    try {
      const url = typeof input === 'string' ? input : (input && input.url) || '';
      if (url.indexOf('/api/v1/') === 0) {
        const t = localStorage.getItem('md_admin_token');
        if (t) {
          init.headers = Object.assign({ 'Content-Type': 'application/json' }, init.headers || {});
          init.headers['Authorization'] = 'Bearer ' + t;
        }
      }
    } catch (e) { /* never break the request path over a header */ }
    return origFetch(input, init);
  };
})();

const API = '/api/v1/zaarhub/admin';
let currentTab = 'legal';
let editingSlug = null;
let popAllCategories = [];
let popCityLatLng = {};
let queueSnap = { items: [], counts: {} };
let popDirectoryId = '';
let refreshIndustryId = '';

async function init(){await loadLegalPages();await loadSiteConfig();setupBrandingForm();loadPopCities();loadPopCategories();loadGPlacesKey();loadPopDirectories();loadMergeFields();
  const cqWhen=document.getElementById('cq-when');
  if(cqWhen&&!cqWhen.value)cqWhen.value=cqDefaultWhen();
  const cqForm=document.getElementById('queue-form');
  if(cqForm)cqForm.addEventListener('submit',addQueueItem);
}

// ── Google Places API Key ──
async function loadGPlacesKey(){
  const statusEl=document.getElementById('gplaces-key-status');
  try{
    const r=await fetch('/api/v1/zaarhub/admin/provider-keys/google-places');
    const d=await r.json();
    if(d.configured){statusEl.innerHTML='<span style="color:var(--green)">✓ Key configured ('+esc(d.masked)+') — Populate search ready.</span>';}
    else{statusEl.innerHTML='<span style="color:var(--text-muted)">No key saved yet. Paste your Google Places API key and click Save.</span>';}
  }catch(e){statusEl.innerHTML='<span style="color:#dc2626">Could not load key status.</span>';}
}
async function saveGPlacesKey(){
  const key=document.getElementById('gplaces-key').value.trim();
  const statusEl=document.getElementById('gplaces-key-status');
  if(!key){showToast('Paste your API key first',true);return;}
  statusEl.textContent='Saving...';
  try{
    const r=await fetch('/api/v1/zaarhub/admin/provider-keys/google-places',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({api_key:key})});
    const d=await r.json();
    if(!r.ok){showToast(d.error||'Failed to save',true);statusEl.innerHTML='<span style="color:#dc2626">'+(d.error||'Failed to save')+'</span>';return;}
    document.getElementById('gplaces-key').value='';
    showToast('Google Places API key saved');
    await loadGPlacesKey();
  }catch(e){showToast('Save failed',true);statusEl.textContent='Save failed';}
}
async function testGPlacesKey(){
  const statusEl=document.getElementById('gplaces-key-status');
  statusEl.textContent='Testing key with Google...';
  try{
    const r=await fetch('/api/v1/zaarhub/admin/provider-keys/google-places/test',{method:'POST'});
    const d=await r.json();
    if(d.ok){statusEl.innerHTML='<span style="color:var(--green)">✓ '+esc(d.message)+'</span>';showToast('Key valid');}
    else{statusEl.innerHTML='<span style="color:#dc2626">'+esc(d.status||'error')+': '+esc(d.message||'Key rejected')+'</span>';showToast('Key rejected by Google',true);}
  }catch(e){statusEl.textContent='Test failed';}
}

async function loadLegalPages(){
  const el=document.getElementById('legal-list');
  const fl=document.getElementById('footer-links-list');
  try{
    const r=await fetch(`${API}/legal`);const d=await r.json();
    if(!d.pages?.length){el.innerHTML='<div class="empty" style="text-align:center;padding:32px;color:var(--text-muted)">No pages yet. Click "New Page" to create one.</div>';fl.innerHTML='';return}
    el.innerHTML=d.pages.map(p=>`<div class="page-list-item" onclick="openEditor('${esc(p.slug)}')">
      <div class="info"><strong>${esc(p.title)}</strong><small>/${esc(p.slug)} · Order: ${p.display_order} · Updated: ${p.updated_at?.slice(0,10)||'—'}</small></div>
      <div class="status"><span class="badge ${p.is_published?'published':'draft'}">${p.is_published?'Published':'Draft'}</span>${p.show_in_footer?'<span class="badge footer">Footer</span>':''}<button class="btn secondary small" onclick="event.stopPropagation();openEditor('${esc(p.slug)}')">Edit</button></div>
    </div>`).join('');
    fl.innerHTML=d.pages.filter(p=>p.show_in_footer).map(p=>`<div class="page-list-item">
      <div class="info"><strong>${esc(p.title)}</strong><small>/${esc(p.slug)}</small></div>
      <div><span class="badge footer">In Footer</span></div>
    </div>`).join('')||'<div style="color:var(--text-muted);font-size:13px">No pages shown in footer. Mark legal pages as "Show in Footer" to add them.</div>';
  }catch(e){el.innerHTML='<div class="error">Failed to load. Check console.</div>';console.error(e)}
}
async function loadSiteConfig(){
  try{const r=await fetch(`${API}/config`);const d=await r.json();
    Object.keys(d).forEach(k=>{const el=document.getElementById('cfg-'+k);if(el){el.value=d[k]||''}})}
  catch(e){console.error(e)}
}
function setupBrandingForm(){
  document.getElementById('branding-form').addEventListener('submit',async e=>{
    e.preventDefault();const fd=new FormData(e.target);const body={};
    fd.forEach((v,k)=>{if(v)body[k]=v});
    try{const r=await fetch(`${API}/config`,{method:'PATCH',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
      if(r.ok)showToast('Branding saved ✓')}
    catch(e){showToast('Save failed',true)}
  })
}
async function openEditor(slug){
  editingSlug=slug||null;
  document.getElementById('btn-delete').style.display=slug?'inline-block':'none';
  document.getElementById('editor-title').textContent=slug?'Edit Legal Page':'New Legal Page';
  if(slug){
    try{const r=await fetch(`${API}/legal/${slug}`);const d=await r.json();
      document.getElementById('ed-slug').value=d.slug||'';document.getElementById('ed-slug').readOnly=true;
      document.getElementById('ed-title').value=d.title||'';document.getElementById('ed-content').value=d.content||'';
      document.getElementById('ed-order').value=d.display_order||0;
      document.getElementById('ed-published').checked=d.is_published||false;
      document.getElementById('ed-footer').checked=d.show_in_footer||false}
    catch(e){showToast('Failed to load page',true)}
  }else{
    document.getElementById('ed-slug').value='';document.getElementById('ed-slug').readOnly=false;
    document.getElementById('ed-title').value='';document.getElementById('ed-content').value='<h2>Page Title</h2><p>Content here.</p>';
    document.getElementById('ed-order').value='0';document.getElementById('ed-published').checked=false;
    document.getElementById('ed-footer').checked=false
  }
  document.getElementById('editor-overlay').classList.add('active')
}
// ── Merge fields (B119): one vocabulary, inserted into any editor, previewed with real values.
let MF_FIELDS = [];
async function loadMergeFields() {
  const sel = document.getElementById('mf-select');
  if (!sel) return;
  try {
    const r = await fetch(`${API}/merge-fields`);
    const d = await r.json();
    MF_FIELDS = d.fields || [];
    sel.innerHTML = MF_FIELDS.map(f => `<option value="${esc(f.name)}">${esc(f.name)} — ${esc(f.description)}</option>`).join('')
      || '<option value="">No fields</option>';
  } catch (e) {
    sel.innerHTML = '<option value="">Unavailable</option>';
  }
}
function insertMergeField() {
  const sel = document.getElementById('mf-select');
  const ta = document.getElementById('ed-content');
  const name = sel && sel.value;
  if (!name || !ta) return;
  const token = '{' + name + '}';
  const s = ta.selectionStart ?? ta.value.length, e = ta.selectionEnd ?? ta.value.length;
  ta.value = ta.value.slice(0, s) + token + ta.value.slice(e);
  ta.focus();
  ta.selectionStart = ta.selectionEnd = s + token.length;
}
async function previewMergeContent() {
  const ta = document.getElementById('ed-content');
  const box = document.getElementById('mf-preview');
  if (!ta || !box) return;
  box.style.display = 'block';
  box.innerHTML = '<span style="color:var(--text-muted)">Rendering…</span>';
  try {
    const r = await fetch(`${API}/merge-fields/preview`, {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ content: ta.value })
    });
    const d = await r.json();
    const warn = (d.missing && d.missing.length)
      ? `<div style="margin-bottom:8px;padding:6px 10px;background:#fef3c7;border:1px solid #f59e0b;border-radius:6px;font-size:12px">Blank for this directory: ${d.missing.map(esc).join(', ')} — set it, or remove it.</div>` : '';
    box.innerHTML = warn + (d.html || '');
  } catch (e) {
    box.innerHTML = '<span style="color:#dc2626">Preview failed.</span>';
  }
}
function closeEditor(){document.getElementById('editor-overlay').classList.remove('active')}
document.getElementById('editor-form').addEventListener('submit',async e=>{
  e.preventDefault();
  const body={slug:document.getElementById('ed-slug').value,title:document.getElementById('ed-title').value,
    content:document.getElementById('ed-content').value,display_order:parseInt(document.getElementById('ed-order').value)||0,
    is_published:document.getElementById('ed-published').checked,show_in_footer:document.getElementById('ed-footer').checked};
  try{const r=await fetch(`${API}/legal`,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
    if(r.ok){showToast('Page saved ✓');closeEditor();loadLegalPages()}
    else {let m='Save failed';try{const er=await r.json();if(er&&er.message)m=er.message}catch(_){}showToast(m,true)}}
  catch(e){showToast('Save failed',true)}
})
async function deletePage(){
  if(!editingSlug||!confirm(`Delete "${editingSlug}" permanently?`))return;
  try{const r=await fetch(`${API}/legal/${editingSlug}`,{method:'DELETE'});
    if(r.ok){showToast('Deleted ✓');closeEditor();loadLegalPages()}
    else showToast('Delete failed',true)}
  catch(e){showToast('Delete failed',true)}
}
function switchTab(btn,tab){
  document.querySelectorAll('.tab').forEach(t=>t.classList.remove('active'));btn.classList.add('active');
  document.getElementById('tab-legal').style.display=tab==='legal'?'block':'none';
  document.getElementById('tab-picks').style.display=tab==='picks'?'block':'none';
  document.getElementById('tab-branding').style.display=tab==='branding'?'block':'none';
  document.getElementById('tab-populate').style.display=tab==='populate'?'block':'none';
  document.getElementById('tab-queue').style.display=tab==='queue'?'block':'none';
  document.getElementById('tab-reports').style.display=tab==='reports'?'block':'none';
  document.getElementById('tab-questions').style.display=tab==='questions'?'block':'none';
  if(tab==='legal')loadLegalPages();
  else if(tab==='picks'){loadCitiesDropdown();loadEditorsPicks();}
  else if(tab==='branding')loadSiteConfig();
  else if(tab==='populate'){loadPopCities();loadPopCategories();loadPopDirectories();reloadQueue();}
  else if(tab==='queue')openContentQueue();
  else if(tab==='reports')loadReports();
  else if(tab==='questions')loadQuestionsAdmin();
}

async function loadCitiesDropdown(){
  try{const r=await fetch('/api/v1/zaarhub/cities');const d=await r.json();
    const sel=document.getElementById('picks-city-filter');
    sel.innerHTML='<option value="">All Cities</option>'+(d.cities||[]).map(c=>`<option value="${esc(c.city_slug)}">${esc(c.city_name)}</option>`).join('');
  }catch(e){console.error(e)}
}

async function loadEditorsPicks(){
  const el=document.getElementById('picks-list');
  const city=document.getElementById('picks-city-filter')?.value||'';
  const url=city?`/api/v1/zaarhub/editors-picks?city_slug=${encodeURIComponent(city)}`:'/api/v1/zaarhub/editors-picks';
  try{
    const r=await fetch(url);const d=await r.json();
    if(!d.editor_picks?.length){el.innerHTML='<div class="empty" style="text-align:center;padding:32px;color:var(--text-muted)">No editor picks yet. Toggle businesses below to feature them.</div>';return}
    el.innerHTML=d.editor_picks.map(p=>`<div class="page-list-item">
      <div class="info"><strong>${esc(p.business_name)}</strong><small>${esc(p.category||'')} · ${esc(p.city_name||'')}</small></div>
      <div class="status">
        <input type="text" class="pick-note-input" value="${esc(p.editors_pick_note||'')}" placeholder="Note..." style="padding:4px 8px;border:1px solid var(--border);border-radius:4px;font-size:12px;width:150px;margin-right:8px" id="note-${esc(p.id)}">
        <button class="btn danger small" onclick="togglePick('${esc(p.id)}',false)">Remove</button>
      </div>
    </div>`).join('');
  }catch(e){el.innerHTML='<div class="error">Failed to load. Check console.</div>';console.error(e)}
}

async function togglePick(id,on){
  const note=document.getElementById('note-'+id)?.value||null;
  try{
    const r=await fetch(`/api/v1/zaarhub/admin/listings/${id}/editors-pick`,{
      method:'PATCH',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({is_editors_pick:on,editors_pick_note:note})
    });
    if(r.ok){showToast(on?'Added to Editor\'s Picks \u2714':'Removed from Editor\'s Picks');loadEditorsPicks();}
    else showToast('Failed',true)
  }catch(e){showToast('Failed',true)}
}
async function loadPopCities(){
  try{
    const r=await fetch('/api/v1/zaarhub/cities');const d=await r.json();
    const cities=d.cities||d.data||[];
    popCityLatLng={};
    const sel=document.getElementById('pop-city');
    sel.innerHTML=cities.map(c=>{
      const lat=c.latitude||c.lat||null;const lng=c.longitude||c.lng||null;
      popCityLatLng[c.city_slug||c.slug]=lat&&lng?{lat,lng}:null;
      const label=c.city_name||c.name||c.slug||'';
      return `<option value="${esc(c.city_slug||c.slug)}" data-lat="${lat||''}" data-lng="${lng||''}">${esc(label)}</option>`;
    }).join('')||'<option value="">No cities</option>';
    refreshCityCentre();
  }catch(e){console.error(e);document.getElementById('pop-city').innerHTML='<option value="">Failed to load cities</option>';}
}
async function loadPopCategories(){
  try{
    const r=await fetch('/api/v1/categories');const d=await r.json();
    const cats=Array.isArray(d)?d:(d.categories||[]);
    popAllCategories=cats;
    // Only show leaf subcategories (exclude parent category rows) for assignment
    const leaves=cats.filter(c=>c.directory_id===null);
    let html='<option value="">— Select category —</option>';
    leaves.forEach(c=>{html+=`<option value="${esc(c.id)}">${esc(c.name)}</option>`;});
    document.getElementById('pop-category').innerHTML=html;
    renderIndustryOptions();
  }catch(e){console.error(e);document.getElementById('pop-category').innerHTML='<option value="">Failed to load categories</option>';}
}
// Populate the refresh panel's Industry dropdown from the same leaf categories, then re-apply the
// directory's saved selection. Idempotent — safe to call whenever `popAllCategories` is ready.
function renderIndustryOptions(){
  const ind=document.getElementById('grf-industry');
  if(!ind)return;
  const leaves=popAllCategories.filter(c=>c.directory_id===null);
  let h='<option value="">Auto (top categories)</option>';
  leaves.forEach(c=>{h+=`<option value="${esc(c.id)}">${esc(c.name)}</option>`;});
  ind.innerHTML=h;
  ind.value=refreshIndustryId||'';
}
function onPopDirectoryChange(){
  popDirectoryId=document.getElementById('pop-directory').value||'';
  try{localStorage.setItem('md_adm_pop_directory',popDirectoryId);}catch(e){}
  reloadQueue();
  loadRefreshStatus();
}
function onPopCityChange(){refreshCityCentre();}
function onPopCategoryChange(){
  // Category-driven search: the query is derived from category + city, still editable.
  const sel=document.getElementById('pop-category');
  const name=sel&&sel.selectedOptions[0]?sel.selectedOptions[0].text:'';
  if(name&&name!=='— Select category —'){
    const cityEl=document.getElementById('pop-city');
    const city=cityEl&&cityEl.selectedOptions[0]?cityEl.selectedOptions[0].text:'';
    document.getElementById('pop-query').value=(name+(city?(' '+city):'')).trim();
    document.getElementById('pop-fallback-note').textContent=name+' (rows Google can\'t map land here)';
  }
}
function radiusMeters(){
  const v=parseFloat(document.getElementById('pop-radius').value)||10;
  const unit=document.getElementById('pop-radius-unit').value;
  return unit==='mi'?Math.round(v*1609.34):Math.round(v*1000);
}

// ── City centre (the point the Radius above is measured from) ────────────────
// Migration 170 seeded a centre for the ten live cities, but a city created later had none and
// there was no control anywhere to give it one — the Radius box was silently inert for it. This
// control pairs with PUT /api/v1/zaarhub/admin/cities/:slug/coordinates.
function selectedCitySlug(){const el=document.getElementById('pop-city');return el&&el.value?el.value:'';}
function refreshCityCentre(){
  const slug=selectedCitySlug();
  const note=document.getElementById('pop-centre-note');
  const latEl=document.getElementById('pop-centre-lat'),lngEl=document.getElementById('pop-centre-lng');
  if(!note||!latEl||!lngEl)return;
  const c=slug?popCityLatLng[slug]:null;
  if(!slug){latEl.value='';lngEl.value='';note.textContent='Pick a city to set its centre.';return;}
  if(c&&c.lat!=null&&c.lng!=null){
    latEl.value=c.lat;lngEl.value=c.lng;
    note.innerHTML='<span style="color:var(--green)">✓ Centre saved: '+c.lat+', '+c.lng+' — the Radius above searches around this point.</span>';
  }else{
    latEl.value='';lngEl.value='';
    note.innerHTML='<span style="color:#b45309">⚠ No centre saved for this city — the Radius above has no effect until you save one here.</span>';
  }
}
async function saveCityCentre(){
  const slug=selectedCitySlug();
  if(!slug){showToast('Pick a city first',true);return;}
  const lat=parseFloat(document.getElementById('pop-centre-lat').value);
  const lng=parseFloat(document.getElementById('pop-centre-lng').value);
  if(Number.isNaN(lat)||Number.isNaN(lng)){showToast('Enter both a latitude and a longitude',true);return;}
  try{
    const r=await fetch(`/api/v1/zaarhub/admin/cities/${encodeURIComponent(slug)}/coordinates`,{
      method:'PUT',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({latitude:lat,longitude:lng})});
    const d=await r.json().catch(()=>({}));
    if(!r.ok){showToast(d.message||('Could not save the centre (HTTP '+r.status+')'),true);return;}
    popCityLatLng[slug]={lat,lng};
    refreshCityCentre();showToast('City centre saved ✔');
  }catch(e){showToast('Could not save the centre',true);}
}
async function clearCityCentre(){
  const slug=selectedCitySlug();
  if(!slug){showToast('Pick a city first',true);return;}
  try{
    const r=await fetch(`/api/v1/zaarhub/admin/cities/${encodeURIComponent(slug)}/coordinates`,{
      method:'PUT',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({latitude:null,longitude:null})});
    const d=await r.json().catch(()=>({}));
    if(!r.ok){showToast(d.message||('Could not clear the centre (HTTP '+r.status+')'),true);return;}
    popCityLatLng[slug]=null;
    refreshCityCentre();showToast('City centre cleared — the Radius above is off until you save one');
  }catch(e){showToast('Could not clear the centre',true);}
}

// ── Discovery queue ─────────────────────────────────────────────────────────
async function loadPopDirectories(){
  const sel=document.getElementById('pop-directory');
  try{
    const r=await fetch('/api/v1/directories?per_page=100');const d=await r.json();
    const dirs=d.data||[];
    sel.innerHTML=dirs.map(x=>`<option value="${esc(x.id)}" data-slug="${esc(x.slug)}">${esc(x.name)} (${esc(x.slug)})</option>`).join('')||'<option value="">No directories</option>';
    if(dirs.length){
      // Remember the last directory so a reload keeps the queue you were reviewing.
      const saved=localStorage.getItem('md_adm_pop_directory');
      const pick=dirs.find(x=>x.id===saved)||dirs[0];
      sel.value=pick.id;
      popDirectoryId=pick.id;
      reloadQueue();
    }
  }catch(e){console.error(e);sel.innerHTML='<option value="">Could not load directories</option>';}
}
async function reloadQueue(){
  const el=document.getElementById('pop-queue');
  if(!popDirectoryId){el.innerHTML='<div style="color:var(--text-muted);font-size:13px;padding:16px">Pick a directory first.</div>';return;}
  try{
    const r=await fetch(`${API}/discovery/queue?directory_id=${encodeURIComponent(popDirectoryId)}`);
    const d=await r.json();
    queueSnap=d.data||{items:[],counts:{}};
    renderQueue();
  }catch(e){el.innerHTML='<div class="error">Could not load the queue. Check console.</div>';console.error(e);}
}
function catOptions(selectedId){
  let html='<option value="">— unmapped —</option>';
  popAllCategories.forEach(c=>{
    html+=`<option value="${esc(c.id)}"${selectedId&&String(c.id)===String(selectedId)?' selected':''}>${esc(c.name)}</option>`;
  });
  return html;
}
function renderQueue(){
  const el=document.getElementById('pop-queue');
  const items=queueSnap.items||[];
  const c=queueSnap.counts||{};
  document.getElementById('pop-counts').textContent=
    `${c.total||0} in queue · ${c.franchise||0} franchise · ${c.duplicate||0} already listed`;
  document.getElementById('pop-selected').textContent=`${c.selected||0} selected`;
  if(!items.length){
    el.innerHTML='<div style="color:var(--text-muted);font-size:13px;padding:16px">Queue is empty — run a search above.</div>';
    return;
  }
  el.innerHTML=items.map((it)=>`<div class="q-row" style="display:flex;gap:10px;align-items:flex-start;padding:10px 12px;border:1px solid var(--border);border-radius:8px;margin-bottom:8px;${it.is_franchise||it.is_duplicate?'background:#e6f7f4;':''}">
    <input type="checkbox" data-q-toggle="${esc(it.id)}" ${it.selected?'checked':''} style="margin-top:4px;width:16px;height:16px;cursor:pointer">
    <div style="flex:1;min-width:0">
      <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">
        <strong style="font-size:14px">${esc(it.name)}</strong>
        ${it.is_franchise?'<span class="badge" style="background:#fef3c7;color:#92400e">Franchise</span>':''}
        ${it.is_duplicate?'<span class="badge" style="background:#e0e7ff;color:#3730a3">Already listed</span>':''}
        ${it.rating?`<span style="font-size:12px;color:var(--text-muted)">★ ${it.rating}${it.review_count?` (${it.review_count})`:''}</span>`:''}
      </div>
      <small style="display:block;color:var(--text-muted);font-size:12px;margin-top:2px">${esc(it.address||'')} ${it.types&&it.types.length?('· '+esc(it.types.slice(0,3).join(', '))):''}</small>
    </div>
    <div style="display:flex;flex-direction:column;gap:4px;align-items:flex-end">
      <label style="font-size:11px;color:var(--text-muted);text-transform:uppercase;letter-spacing:.04em">Category</label>
      <select data-q-cat="${esc(it.id)}" style="padding:6px 8px;border:1px solid var(--border);border-radius:6px;font-size:12px;max-width:220px">${catOptions(it.category_id)}</select>
      ${it.category?`<span style="font-size:11px;color:var(--text-muted)">mapped: ${esc(it.category)}</span>`:'<span style="font-size:11px;color:#b45309">not mapped</span>'}
    </div>
  </div>`).join('');
  el.querySelectorAll('[data-q-toggle]').forEach(cb=>cb.addEventListener('change',()=>queueToggle(cb.getAttribute('data-q-toggle'),cb.checked)));
  el.querySelectorAll('[data-q-cat]').forEach(s=>s.addEventListener('change',()=>queueSetCategory(s.getAttribute('data-q-cat'),s.value)));
}
async function queueToggle(id,on){
  try{
    const r=await fetch(`${API}/discovery/queue/select`,{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({directory_id:popDirectoryId,ids:[id],selected:on})});
    const d=await r.json();
    if(d.stored){queueSnap=d.stored;renderQueue();}
  }catch(e){showToast('Could not update selection',true);}
}
async function queueSelectAll(on){
  const items=queueSnap.items||[];
  // "Select all" only takes the eligible rows; franchise/already-listed stay unticked
  // unless the admin ticks them one by one (the override).
  const ids=on?items.filter(i=>!i.is_franchise&&!i.is_duplicate).map(i=>i.id):items.map(i=>i.id);
  if(!ids.length){showToast('Nothing to select',true);return;}
  try{
    const r=await fetch(`${API}/discovery/queue/select`,{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({directory_id:popDirectoryId,ids,selected:on})});
    const d=await r.json();
    if(d.stored){queueSnap=d.stored;renderQueue();showToast(on?'Selected '+ids.length+' eligible rows':'Selection cleared');}
  }catch(e){showToast('Could not update selection',true);}
}
async function queueSetCategory(id,categoryId){
  if(!categoryId){showToast('Pick a category to map this row',true);return;}
  try{
    const r=await fetch(`${API}/discovery/queue/category`,{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({directory_id:popDirectoryId,id,category_id:categoryId})});
    const d=await r.json();
    if(!r.ok){showToast(d.error||'Could not map category',true);return;}
    if(d.stored){queueSnap=d.stored;renderQueue();showToast('Category updated');}
  }catch(e){showToast('Could not map category',true);}
}
async function clearQueue(){
  if(!popDirectoryId)return;
  if(!confirm('Clear every row still waiting in the queue for this directory?'))return;
  try{
    const r=await fetch(`${API}/discovery/queue?directory_id=${encodeURIComponent(popDirectoryId)}`,{method:'DELETE'});
    const d=await r.json();
    showToast('Queue cleared ('+(d.cleared||0)+' rows)');
    reloadQueue();
  }catch(e){showToast('Could not clear the queue',true);}
}
async function runPopSearch(){
  const q=document.getElementById('pop-query').value.trim();
  const catId=document.getElementById('pop-category').value;
  const catName=document.getElementById('pop-category').selectedOptions[0]?.text||'';
  const statusEl=document.getElementById('pop-status');
  if(!popDirectoryId){statusEl.textContent='Pick a directory first.';return;}
  if(!q){statusEl.textContent='Pick a category (or type a search query) first.';return;}
  const radiusLabel=()=>{const v=parseFloat(document.getElementById('pop-radius').value)||10;const u=document.getElementById('pop-radius-unit').value;return v+(u==='mi'?' mi':' km');};
  statusEl.innerHTML='Searching Google Places…';
  const params=new URLSearchParams();
  params.set('query',q);
  const city=document.getElementById('pop-city').value;
  if(city)params.set('city',city);
  const ll=popCityLatLng[city];
  if(ll){params.set('lat',ll.lat);params.set('lng',ll.lng);params.set('radius',radiusMeters());}
  if(document.getElementById('pop-mock').checked)params.set('mock','true');
  if(ll)statusEl.innerHTML='Searching Google Places within '+esc(radiusLabel())+' of '+esc(city)+'…';
  // A city with no saved centre (migration 170) cannot be radius-searched — say so rather than
  // silently widening the search, which is how the Radius box used to behave for every city.
  const noGeo=(city&&!ll)?' <span style="color:#b45309">(no centre saved for this city — searching by name only; save one in City centre above)</span>':'';
  try{
    const r=await fetch('/api/v1/zaarhub/admin/places/search?'+params.toString());
    if(!r.ok){let msg='Search failed (HTTP '+r.status+')';try{const e=await r.json();if(e&&e.error)msg=e.error;}catch(_){}statusEl.innerHTML=`<span style="color:#dc2626">${esc(msg)}</span>`;return;}
    const d=await r.json();
    const results=d.results||[];
    const stub=d.stub?' <b style="color:#b45309">(TEST FIXTURE — not live Google data)</b>':'';
    const applied=d.applied?' <span style="color:var(--text-muted)">(radius applied: '+d.applied.radius+' m)</span>':'';
    if(!results.length){statusEl.innerHTML='No results for "'+esc(q)+'".'+applied+noGeo+stub;return;}
    statusEl.innerHTML=`Found ${results.length} · pushing into the queue…${applied}${noGeo}${stub}`;
    const items=results.map(b=>({
      place_id:b.place_id,name:b.name,address:b.formatted_address,
      city:document.getElementById('pop-city').selectedOptions[0]?.text||'',
      phone:b.formatted_phone_number||null,website:b.website||null,
      rating:b.rating||null,review_count:b.user_ratings_total||null,
      types:b.types||[],lat:b.geometry?.location?.lat||null,lng:b.geometry?.location?.lng||null
    }));
    const pr=await fetch(`${API}/discovery/queue`,{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({directory_id:popDirectoryId,items,category_id:catId||null,category:catId?catName:null})});
    const pd=await pr.json();
    if(!pr.ok){statusEl.innerHTML=`<span style="color:#dc2626">${esc(pd.error||'Could not queue the results')}</span>`;return;}
    statusEl.innerHTML=`Queued ${pd.queued} row(s) · ${pd.franchises} franchise flagged · ${pd.already_listed} already in the directory. Review below.${stub}`;
    queueSnap=pd.stored||queueSnap;
    renderQueue();
  }catch(e){statusEl.innerHTML='<span style="color:#dc2626">Search failed. Check console.</span>';console.error(e);}
}
async function addSelectedToDirectory(){
  const items=queueSnap.items||[];
  const chosen=items.filter(i=>i.selected);
  if(!chosen.length){showToast('Tick at least one row first',true);return;}
  const label=chosen.map(i=>i.name).join(', ').slice(0,120);
  if(!confirm(`Add ${chosen.length} business(es) to this directory?\n\n${label}`))return;
  const statusEl=document.getElementById('pop-status');
  statusEl.textContent=`Adding ${chosen.length} business(es)…`;
  try{
    const r=await fetch(`${API}/discovery/queue/add-selected`,{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({directory_id:popDirectoryId,ids:chosen.map(i=>i.id)})});
    const d=await r.json();
    if(!r.ok){statusEl.innerHTML=`<span style="color:#dc2626">${esc(d.error||'Add failed')}</span>`;return;}
    // Prove it: search the directory for each name we just added.
    const slug=(document.getElementById('pop-directory').selectedOptions[0]?.dataset.slug)||'';
    let proof='';
    try{
      let found=0;const missing=[];
      for(const row of chosen.slice(0,12)){
        const br=await fetch(`/api/v1/directories/${encodeURIComponent(slug)}/businesses?q=${encodeURIComponent(row.name)}&per_page=5`);
        const bd=await br.json();
        const list=bd.data||bd.businesses||[];
        if(list.some(b=>(b.name||'').toLowerCase()===row.name.toLowerCase())) found++;
        else missing.push(row.name);
      }
      proof=` Re-read from the directory: ${found}/${Math.min(chosen.length,12)} of the added businesses are present${missing.length?(' (not found: '+missing.join(', ')+')'):''}.`;
    }catch(e){proof=' (Could not re-read the directory for the proof list.)';}
    statusEl.innerHTML=`Added ${d.added} · skipped ${d.skipped}${d.errors&&d.errors.length?(' · errors: '+esc(d.errors.join('; '))):''}.${proof}`;
    showToast(`Added ${d.added} business(es)`);
    await reloadQueue();
  }catch(e){statusEl.innerHTML='<span style="color:#dc2626">Add failed. Check console.</span>';console.error(e);}
}
// ── Refresh from Google (W25) ───────────────────────────────────────────────
// One button that keeps a city's listings current. Nothing here is a mock: the status card reads
// the last recorded run and the button calls the same endpoint the scheduler uses.
async function loadRefreshStatus(){
  const el=document.getElementById('grf-status'); if(!el)return;
  if(!popDirectoryId){el.textContent='Pick a directory above first.';return;}
  try{
    const r=await fetch(`${API}/google-refresh/status?directory_id=${encodeURIComponent(popDirectoryId)}`);
    const d=await r.json();
    if(!r.ok){el.innerHTML=`<span style="color:#dc2626">${esc(d.error||'Could not read the refresh status')}</span>`;return;}
    const sel=document.getElementById('grf-schedule'); if(sel)sel.value=d.schedule||'weekly';
    const rad=document.getElementById('grf-radius'); if(rad)rad.value=(d.radius_m!=null?d.radius_m:12000);
    refreshIndustryId=d.industry_id||''; renderIndustryOptions();
    let html=`<div style="display:flex;gap:18px;flex-wrap:wrap">
      <span><b>${d.unclaimed||0}</b> listings this can refresh (unclaimed)</span>
      <span><b>${d.with_place_id||0}</b> already matched to a Google place</span>
      <span><b>${d.claimed||0}</b> claimed — never touched</span></div>`;
    if(d.running)html+='<div style="margin-top:8px;color:#b45309">A refresh is running right now.</div>';
    if(d.last_run){
      const t=d.last_run.started_at?new Date(d.last_run.started_at).toLocaleString():'';
      html+=`<div style="margin-top:8px">Last refresh ${esc(t)}: <b>${d.last_run.added}</b> added · <b>${d.last_run.updated}</b> updated · <b>${d.last_run.identified||0}</b> newly matched to Google · <b>${d.last_run.unchanged}</b> unchanged · <b>${d.last_run.unreachable}</b> could not reach Google.</div>`;
    }else{
      html+='<div style="margin-top:8px">No refresh has run for this city yet.</div>';
    }
    el.innerHTML=html;
  }catch(e){el.innerHTML='<span style="color:#dc2626">Could not read the refresh status. Check console.</span>';console.error(e);}
}
async function runGoogleRefresh(){
  if(!popDirectoryId){showToast('Pick a directory first',true);return;}
  const btn=document.getElementById('grf-run');
  const out=document.getElementById('grf-result');
  const label=btn.textContent; btn.disabled=true; btn.textContent='Refreshing…';
  out.innerHTML='Talking to Google — refreshing this city\'s listings and looking for businesses that are not listed yet. This can take a minute.';
  try{
    const r=await fetch(`${API}/google-refresh/run`,{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({directory_id:popDirectoryId})});
    const d=await r.json();
    if(!r.ok){out.innerHTML=`<span style="color:#dc2626">${esc(d.error||'Refresh failed')}</span>`;return;}
    const names=(d.samples||[]).filter(x=>x&&x.name).slice(0,8);
    out.innerHTML=`<div style="font-weight:700;color:var(--green)">Refresh finished: ${d.added} added · ${d.updated} updated · ${d.identified||0} newly matched to Google · ${d.unchanged} already correct · ${d.unreachable} could not reach Google.</div>`+
      (names.length?`<ul style="margin:8px 0 0 18px;font-size:12px">${names.map(x=>`<li>${esc(x.name)} — ${esc(x.result)}${x.why?(': '+esc(x.why)):''}</li>`).join('')}</ul>`:'')+
      ((d.notes&&d.notes.length)?`<div style="margin-top:6px;color:#b45309">${esc(d.notes.join(' · '))}</div>`:'');
    showToast(`Refreshed: ${d.updated} updated, ${d.added} added`);
    await loadRefreshStatus();
  }catch(e){out.innerHTML='<span style="color:#dc2626">Refresh failed. Check console.</span>';console.error(e);}
  finally{btn.disabled=false;btn.textContent=label;}
}
async function saveRefreshSchedule(){
  if(!popDirectoryId)return;
  const v=document.getElementById('grf-schedule').value;
  try{
    const r=await fetch(`${API}/google-refresh/schedule`,{method:'PUT',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({directory_id:popDirectoryId,schedule:v})});
    const d=await r.json();
    showToast(r.ok?('Saved: this city refreshes '+d.schedule):(d.error||'Could not save the schedule'),!r.ok);
  }catch(e){console.error(e);showToast('Could not save the schedule',true);}
}
async function saveRefreshRadius(){
  if(!popDirectoryId)return;
  const el=document.getElementById('grf-radius');
  const v=parseInt(el.value,10);
  if(!Number.isFinite(v)||v<1000||v>50000){showToast('Radius must be between 1,000 and 50,000 metres',true);return;}
  try{
    const r=await fetch(`${API}/google-refresh/radius`,{method:'PUT',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({directory_id:popDirectoryId,radius_m:v})});
    const d=await r.json();
    showToast(r.ok?('Saved: discovery radius '+d.radius_m+' m'):(d.error||'Could not save the radius'),!r.ok);
  }catch(e){console.error(e);showToast('Could not save the radius',true);}
}
async function saveRefreshIndustry(){
  if(!popDirectoryId)return;
  const el=document.getElementById('grf-industry');
  const v=(el&&el.value)?el.value:'';
  try{
    const r=await fetch(`${API}/google-refresh/industry`,{method:'PUT',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({directory_id:popDirectoryId,industry_id:v||null})});
    const d=await r.json();
    showToast(r.ok?(v?('Saved: discovery focuses on '+d.industry):('Saved: discovery is back to auto (top categories)')):(d.error||'Could not save the industry'),!r.ok);
  }catch(e){console.error(e);showToast('Could not save the industry',true);}
}
// ── Content Schedule ────────────────────────────────────────────────────────
// The backend has had a full content queue since Phase 5 (POST/GET/PUT/DELETE
// /api/v1/admin/content-queue) but the only control was the operator console, which
// speaks in field names. This is the plain-English control: a non-technical admin
// picks a directory, says what the content is about and which day it should go live.
// Nothing here is a mock — the buttons call the same endpoints the console does.
let cqDirs = [];
let cqItems = [];
let cqEditing = null; // id of the row currently being changed

function cqDefaultWhen(){
  const d = new Date(Date.now() + 60*60*1000);
  const p = n => String(n).padStart(2,'0');
  return d.getFullYear()+'-'+p(d.getMonth()+1)+'-'+p(d.getDate())+'T'+p(d.getHours())+':'+p(d.getMinutes());
}
function cqLocalInput(iso){
  const d = new Date(iso);
  if (isNaN(d)) return '';
  const p = n => String(n).padStart(2,'0');
  return d.getFullYear()+'-'+p(d.getMonth()+1)+'-'+p(d.getDate())+'T'+p(d.getHours())+':'+p(d.getMinutes());
}
function cqWhenHuman(iso){
  const d = new Date(iso);
  if (isNaN(d)) return '—';
  return d.toLocaleString(undefined,{weekday:'short',day:'numeric',month:'short',year:'numeric',hour:'2-digit',minute:'2-digit'});
}
function cqTypeLabel(t){return t==='blog'?'Blog post':'Local services page';}
function cqStatusLabel(s){
  return {pending:'Waiting to run',generating:'Being written now',completed:'Published',
          failed:'Failed',cancelled:'Cancelled'}[s]||s;
}
function cqDirName(id){
  const d = cqDirs.find(x=>String(x.id)===String(id));
  return d ? d.name : '—';
}

async function loadQueueDirectories(){
  const sel = document.getElementById('cq-directory');
  if (sel.options.length > 1 && cqDirs.length) return;
  try{
    const r = await fetch('/api/v1/directories?per_page=100');
    const d = await r.json();
    cqDirs = d.data||[];
    sel.innerHTML = cqDirs.map(x=>`<option value="${esc(x.id)}">${esc(x.name)}</option>`).join('')
      || '<option value="">No directories found</option>';
  }catch(e){sel.innerHTML='<option value="">Could not load directories</option>';console.error(e);}
}

async function loadContentQueue(){
  const el = document.getElementById('cq-list');
  try{
    const r = await fetch('/api/v1/admin/content-queue?per_page=100');
    const d = await r.json();
    if(!r.ok){el.innerHTML='<div class="loading">Could not load the schedule ('+(d.error||r.status)+').</div>';return;}
    cqItems = d.items||[];
    renderContentQueue();
  }catch(e){el.innerHTML='<div class="loading">Could not load the schedule.</div>';console.error(e);}
}

function renderContentQueue(){
  const el = document.getElementById('cq-list');
  if(!cqItems.length){
    el.innerHTML='<div style="color:var(--text-muted);font-size:13px;padding:16px">Nothing is scheduled yet. Add one above and it will appear here.</div>';
    return;
  }
  el.innerHTML = cqItems.map(it=>{
    const pending = it.status==='pending';
    const badge = it.status==='completed'?'published':(it.status==='failed'?'footer':'draft');
    if(cqEditing===it.id){
      return `<div class="page-list-item" style="display:block">
        <div class="form-row" style="gap:12px">
          <div class="form-group" style="margin-bottom:8px"><label>Topic</label>
            <input id="cqe-topic-${esc(it.id)}" value="${esc(it.keyword)}" maxlength="120"></div>
          <div class="form-group" style="margin-bottom:8px"><label>Publish on this day</label>
            <input id="cqe-when-${esc(it.id)}" type="datetime-local" value="${esc(cqLocalInput(it.scheduled_for))}"></div>
        </div>
        <div class="actions" style="margin-top:0">
          <button class="btn primary small" onclick="saveQueueEdit('${esc(it.id)}')">Save changes</button>
          <button class="btn secondary small" onclick="cqEditing=null;renderContentQueue()">Discard</button>
        </div>
      </div>`;
    }
    const err = (it.status==='failed' && it.error_message)
      ? `<small style="color:#dc2626">What went wrong: ${esc(it.error_message)}</small>` : '';
    const buttons = pending
      ? `<button class="btn secondary small" onclick="cqEditing='${esc(it.id)}';renderContentQueue()">Change</button>
         <button class="btn danger small" onclick="cancelQueueItem('${esc(it.id)}')">Cancel</button>`
      : '';
    return `<div class="page-list-item">
      <div class="info">
        <strong>${esc(it.keyword)}</strong>
        <small>${esc(cqTypeLabel(it.queue_type))} · ${esc(cqDirName(it.directory_id))} · goes live ${esc(cqWhenHuman(it.scheduled_for))}</small>
        ${err}
      </div>
      <div class="status">
        <span class="badge ${badge}">${esc(cqStatusLabel(it.status))}</span>
        ${buttons}
      </div>
    </div>`;
  }).join('');
}

async function addQueueItem(ev){
  ev.preventDefault();
  const statusEl = document.getElementById('cq-status');
  const kind = document.getElementById('cq-kind').value;
  const dir = document.getElementById('cq-directory').value;
  const topic = document.getElementById('cq-topic').value.trim();
  const when = document.getElementById('cq-when').value;
  if(!dir){showToast('Pick a directory first',true);return;}
  if(!topic){statusEl.textContent='Type what the content should be about.';return;}
  if(!when){statusEl.textContent='Choose the day it should go live.';return;}
  statusEl.textContent='Adding…';
  try{
    const r = await fetch('/api/v1/admin/content-queue',{method:'POST',
      headers:{'Content-Type':'application/json'},
      body:JSON.stringify({queue_type:kind,directory_id:dir,keyword:topic,scheduled_for:new Date(when).toISOString()})});
    const d = await r.json();
    if(!r.ok){statusEl.innerHTML='<span style="color:#dc2626">Could not schedule it: '+esc(d.error||r.status)+'</span>';showToast('Could not schedule it',true);return;}
    statusEl.innerHTML='<span style="color:var(--green)">Scheduled — it will go live on '+esc(cqWhenHuman(d.scheduled_for))+'</span>';
    showToast('Added to the content schedule');
    document.getElementById('cq-topic').value='';
    cqEditing=null;
    await loadContentQueue();
  }catch(e){statusEl.innerHTML='<span style="color:#dc2626">Could not schedule it. Check the connection.</span>';console.error(e);}
}

async function saveQueueEdit(id){
  const topic = document.getElementById('cqe-topic-'+id).value.trim();
  const when = document.getElementById('cqe-when-'+id).value;
  if(!topic||!when){showToast('Topic and day are both needed',true);return;}
  try{
    const r = await fetch('/api/v1/admin/content-queue/'+encodeURIComponent(id),{method:'PUT',
      headers:{'Content-Type':'application/json'},
      body:JSON.stringify({keyword:topic,scheduled_for:new Date(when).toISOString()})});
    const d = await r.json();
    if(!r.ok){showToast((d.error||'Could not save the change'),true);return;}
    cqEditing=null;
    showToast('Schedule updated');
    document.getElementById('cq-status').innerHTML='<span style="color:var(--green)">Saved — "'+esc(d.keyword)+'" now goes live '+esc(cqWhenHuman(d.scheduled_for))+'.</span>';
    await loadContentQueue();
  }catch(e){showToast('Could not save the change',true);console.error(e);}
}

async function cancelQueueItem(id){
  try{
    const r = await fetch('/api/v1/admin/content-queue/'+encodeURIComponent(id),{method:'DELETE'});
    const d = await r.json();
    if(!r.ok){showToast((d.error||'Could not cancel it'),true);return;}
    showToast('Cancelled');
    document.getElementById('cq-status').innerHTML='<span style="color:var(--text-muted)">Cancelled “'+esc(d.keyword)+'”.</span>';
    await loadContentQueue();
  }catch(e){showToast('Could not cancel it',true);console.error(e);}
}

// ⚑ Reported Listings (card B90 cross-cutting) — /api/v1/admin/reports moderation queue.
function reportReasonLabel(r){
  return {closed:'Closed business',wrong_info:'Incorrect information',spam:'Spam or fake listing',offensive:'Offensive content',duplicate:'Duplicate listing',other:'Other'}[r]||r;
}
const REPORT_STATUS_BADGE={pending:'draft',reviewed:'footer',resolved:'published',dismissed:'draft'};
async function loadReports(){
  const el=document.getElementById('reports-list');
  const status=document.getElementById('reports-status-filter').value;
  const url='/api/v1/admin/reports?per_page=100'+(status?('&status='+encodeURIComponent(status)):'');
  try{
    const r=await fetch(url);const d=await r.json();
    if(!r.ok){el.innerHTML='<div class="error">Could not load reports. '+esc((d&&d.error)||'Check the connection.')+'</div>';return;}
    const rows=d.data||[];
    if(!rows.length){el.innerHTML='<div style="text-align:center;padding:32px;color:var(--text-muted)">Nothing here. Reported listings will appear in this queue.</div>';return;}
    el.innerHTML=rows.map(x=>{
      const when=x.created_at?new Date(x.created_at).toLocaleString():'';
      const who=[x.reporter_name,x.reporter_email].filter(Boolean).join(' \u00b7 ')||'Anonymous';
      return `<div class="page-list-item" style="align-items:flex-start;flex-direction:column;gap:8px">
        <div class="info" style="width:100%">
          <strong>${esc(reportReasonLabel(x.reason))}</strong>
          <span class="badge ${REPORT_STATUS_BADGE[x.status]||'draft'}" style="margin-left:8px">${esc(x.status)}</span>
          <small>Listing ${esc(String(x.business_id).slice(0,8))} \u00b7 reported ${esc(when)} \u00b7 ${esc(who)}</small>
          ${x.details?`<div style="font-size:13px;margin-top:6px">${esc(x.details)}</div>`:''}
          ${x.resolution_note?`<div style="font-size:12px;margin-top:6px;color:var(--text-muted)">Note: ${esc(x.resolution_note)}</div>`:''}
        </div>
        <div class="status" style="width:100%;display:flex;gap:8px;align-items:center;flex-wrap:wrap">
          <input id="rep-note-${esc(x.id)}" type="text" placeholder="Resolution note (optional)" value="${esc(x.resolution_note||'')}" style="flex:1;min-width:180px;padding:6px 10px;border:1px solid var(--border);border-radius:6px;font-size:12px">
          <a class="btn secondary small" href="/biz/${esc(x.business_id)}" target="_blank" rel="noopener">View listing</a>
          <button class="btn primary small" onclick="resolveReport('${esc(x.id)}','resolved')">Resolve</button>
          <button class="btn secondary small" onclick="resolveReport('${esc(x.id)}','reviewed')">Mark reviewed</button>
          <button class="btn danger small" onclick="resolveReport('${esc(x.id)}','dismissed')">Dismiss</button>
        </div>
      </div>`;
    }).join('');
  }catch(e){el.innerHTML='<div class="error">Could not load reports.</div>';console.error(e);}
}
async function resolveReport(id,status){
  const noteEl=document.getElementById('rep-note-'+id);
  const note=noteEl?noteEl.value:null;
  try{
    const r=await fetch('/api/v1/admin/reports/'+encodeURIComponent(id),{method:'PATCH',headers:{'Content-Type':'application/json'},body:JSON.stringify({status:status,resolution_note:note})});
    const d=await r.json().catch(function(){return{};});
    if(!r.ok){showToast((d&&(d.message||(typeof d.error==='string'?d.error:'')))||'Could not update the report',true);return;}
    showToast('Report marked '+status);
    loadReports();
  }catch(e){showToast('Could not update the report',true);console.error(e);}
}

// ❓ Questions & Answers (card B90) — /api/v1/admin/questions answer/moderation queue.
async function loadQuestionsAdmin(){
  const el=document.getElementById('questions-list');
  const status=document.getElementById('questions-status-filter').value;
  const url='/api/v1/admin/questions?per_page=100'+(status?('&status='+encodeURIComponent(status)):'');
  try{
    const r=await fetch(url);const d=await r.json();
    if(!r.ok){el.innerHTML='<div class="error">Could not load questions. '+esc((d&&d.error)||'Check the connection.')+'</div>';return;}
    const rows=d.data||[];
    if(!rows.length){el.innerHTML='<div style="text-align:center;padding:32px;color:var(--text-muted)">Nothing here. Questions asked on a listing appear in this queue.</div>';return;}
    el.innerHTML=rows.map(x=>{
      const when=x.created_at?new Date(x.created_at).toLocaleString():'';
      const who=[x.asker_name,x.asker_email].filter(Boolean).join(' · ')||'Anonymous';
      const biz=x.business_name||('Listing '+String(x.business_id).slice(0,8));
      return `<div class="page-list-item" style="align-items:flex-start;flex-direction:column;gap:8px">
        <div class="info" style="width:100%">
          <strong>${esc(x.question)}</strong>
          <span class="badge ${x.status==='published'?'published':'draft'}" style="margin-left:8px">${esc(x.status)}</span>
          <small>${esc(biz)} · asked ${esc(when)} · ${esc(who)}</small>
          ${x.answer?`<div style="font-size:13px;margin-top:6px"><b>Answer:</b> ${esc(x.answer)}</div>`:''}
        </div>
        <div class="status" style="width:100%;display:flex;gap:8px;align-items:center;flex-wrap:wrap">
          <input id="q-ans-${esc(x.id)}" type="text" placeholder="Type an answer..." value="${esc(x.answer||'')}" style="flex:1;min-width:200px;padding:6px 10px;border:1px solid var(--border);border-radius:6px;font-size:12px">
          <a class="btn secondary small" href="/biz/${esc(x.business_id)}" target="_blank" rel="noopener">View listing</a>
          <button class="btn primary small" onclick="answerQuestionAdmin('${esc(x.id)}','answer')">Save answer</button>
          ${x.status==='published'
            ? `<button class="btn secondary small" onclick="answerQuestionAdmin('${esc(x.id)}','hidden')">Hide</button>`
            : `<button class="btn secondary small" onclick="answerQuestionAdmin('${esc(x.id)}','published')">Publish</button>`}
          <button class="btn danger small" onclick="deleteQuestionAdmin('${esc(x.id)}')">Delete</button>
        </div>
      </div>`;
    }).join('');
  }catch(e){el.innerHTML='<div class="error">Could not load questions.</div>';console.error(e);}
}
async function answerQuestionAdmin(id,action){
  const ansEl=document.getElementById('q-ans-'+id);
  const body={};
  if(action==='answer'){body.answer=ansEl?ansEl.value:'';}
  else{body.status=action;}
  try{
    const r=await fetch('/api/v1/admin/questions/'+encodeURIComponent(id),{method:'PATCH',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
    const d=await r.json().catch(function(){return{};});
    if(!r.ok){showToast((d&&(d.message||(typeof d.error==='string'?d.error:'')))||'Could not update the question',true);return;}
    showToast(action==='answer'?'Answer saved':('Question '+action));
    loadQuestionsAdmin();
  }catch(e){showToast('Could not update the question',true);console.error(e);}
}
async function deleteQuestionAdmin(id){
  if(!confirm('Delete this question permanently?'))return;
  try{
    const r=await fetch('/api/v1/admin/questions/'+encodeURIComponent(id),{method:'DELETE'});
    const d=await r.json().catch(function(){return{};});
    if(!r.ok){showToast((d&&(d.message||(typeof d.error==='string'?d.error:'')))||'Could not delete the question',true);return;}
    showToast('Question deleted');
    loadQuestionsAdmin();
  }catch(e){showToast('Could not delete the question',true);console.error(e);}
}

// 🎨 Brand color extraction (previously-unwired /branding/:directory_id/extract route).
function initBrandExtract() {
  var host = document.getElementById('tab-branding');
  if (!host || document.getElementById('bext-panel')) return;
  var panel = document.createElement('div');
  panel.className = 'panel';
  panel.id = 'bext-panel';
  panel.innerHTML = '<h2>🎨 Extract brand colors</h2>' +
    '<p style="font-size:13px;color:var(--text-muted);margin-bottom:16px">Enter a website URL to auto-detect a directory&rsquo;s brand colors from its live site.</p>' +
    '<div class="form-row">' +
    '<div class="form-group"><label>Directory</label><select id="bext-directory" style="width:100%"><option value="">Loading directories&hellip;</option></select></div>' +
    '<div class="form-group"><label>Website URL</label><input id="bext-url" placeholder="https://example.com" style="width:100%"></div>' +
    '</div>' +
    '<div class="actions"><button type="button" class="btn primary" onclick="MDMod.branding.extractBrandColors()">Extract colors</button></div>' +
    '<div id="bext-status" style="font-size:13px;color:var(--text-muted);margin-top:10px"></div>' +
    '<div id="bext-result" style="display:flex;gap:8px;margin-top:10px;flex-wrap:wrap"></div>';
  host.appendChild(panel);
  fetch('/api/v1/directories').then(function (r) { return r.json(); }).then(function (d) {
    var list = Array.isArray(d) ? d : (d.directories || d.items || d.data || []);
    var sel = document.getElementById('bext-directory');
    sel.innerHTML = list.map(function (x) { return '<option value="' + x.id + '">' + esc(x.name || x.slug) + '</option>'; }).join('');
  }).catch(function () {});
}

function extractBrandColors() {
  var dir = document.getElementById('bext-directory').value;
  var url = document.getElementById('bext-url').value.trim();
  var status = document.getElementById('bext-status');
  var result = document.getElementById('bext-result');
  if (!dir || !url) { showToast('Pick a directory and enter a URL', true); return; }
  status.textContent = 'extracting…';
  result.innerHTML = '';
  fetch('/api/v1/branding/' + encodeURIComponent(dir) + '/extract', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ url: url })
  }).then(function (r) { return r.json().then(function (d) { return { ok: r.ok, d: d }; }); })
    .then(function (o) {
      if (!o.ok) { status.textContent = 'failed: ' + ((o.d && o.d.message) || 'check the URL'); return; }
      status.textContent = 'colors extracted from ' + url;
      var colors = ['primary_color', 'secondary_color', 'accent_color', 'background_color', 'text_color', 'heading_color'];
      result.innerHTML = colors.map(function (c) {
        var v = o.d[c] || '#000000';
        return '<div style="text-align:center"><div style="width:64px;height:64px;border-radius:8px;background:' + v + ';border:1px solid var(--border)"></div><small style="font-size:11px;color:var(--text-muted)">' + c.replace('_', ' ') + '<br>' + v + '</small></div>';
      }).join('');
    })
    .catch(function (e) { status.textContent = 'failed: ' + e.message; });
}

function showToast(msg,err){const t=document.getElementById('branding-toast');t.textContent=msg;t.className='toast'+(err?' error':'')+' show';setTimeout(()=>t.classList.remove('show'),2500)}
function esc(s){if(!s)return'';const d=document.createElement('div');d.textContent=s;return d.innerHTML}
init();
initBrandExtract();

window.MDMod = window.MDMod || {}; window.MDMod["branding"] = {init:init,loadGPlacesKey:loadGPlacesKey,saveGPlacesKey:saveGPlacesKey,testGPlacesKey:testGPlacesKey,loadLegalPages:loadLegalPages,loadSiteConfig:loadSiteConfig,setupBrandingForm:setupBrandingForm,openEditor:openEditor,loadMergeFields:loadMergeFields,insertMergeField:insertMergeField,previewMergeContent:previewMergeContent,closeEditor:closeEditor,deletePage:deletePage,switchTab:switchTab,loadCitiesDropdown:loadCitiesDropdown,loadEditorsPicks:loadEditorsPicks,togglePick:togglePick,loadPopCities:loadPopCities,loadPopCategories:loadPopCategories,renderIndustryOptions:renderIndustryOptions,onPopDirectoryChange:onPopDirectoryChange,onPopCityChange:onPopCityChange,onPopCategoryChange:onPopCategoryChange,radiusMeters:radiusMeters,selectedCitySlug:selectedCitySlug,refreshCityCentre:refreshCityCentre,saveCityCentre:saveCityCentre,clearCityCentre:clearCityCentre,loadPopDirectories:loadPopDirectories,reloadQueue:reloadQueue,catOptions:catOptions,renderQueue:renderQueue,queueToggle:queueToggle,queueSelectAll:queueSelectAll,queueSetCategory:queueSetCategory,clearQueue:clearQueue,runPopSearch:runPopSearch,addSelectedToDirectory:addSelectedToDirectory,loadRefreshStatus:loadRefreshStatus,runGoogleRefresh:runGoogleRefresh,saveRefreshSchedule:saveRefreshSchedule,saveRefreshRadius:saveRefreshRadius,saveRefreshIndustry:saveRefreshIndustry,cqDefaultWhen:cqDefaultWhen,cqLocalInput:cqLocalInput,cqWhenHuman:cqWhenHuman,cqTypeLabel:cqTypeLabel,cqStatusLabel:cqStatusLabel,cqDirName:cqDirName,loadQueueDirectories:loadQueueDirectories,loadContentQueue:loadContentQueue,renderContentQueue:renderContentQueue,addQueueItem:addQueueItem,saveQueueEdit:saveQueueEdit,cancelQueueItem:cancelQueueItem,reportReasonLabel:reportReasonLabel,loadReports:loadReports,resolveReport:resolveReport,loadQuestionsAdmin:loadQuestionsAdmin,answerQuestionAdmin:answerQuestionAdmin,deleteQuestionAdmin:deleteQuestionAdmin,showToast:showToast,esc:esc,initBrandExtract:initBrandExtract,extractBrandColors:extractBrandColors};

})();
