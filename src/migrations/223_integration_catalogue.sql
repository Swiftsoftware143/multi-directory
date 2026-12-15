-- Integration Center catalogue (fleet rule 2026-12-15): category + signup_url.
-- The console renders a catalogue GRID from available_providers, filtered by category,
-- so only the integrations this app actually consumes are shown (no provider wall).
-- A NULL category hides a provider from the grid (internal / legacy rows stay out).

ALTER TABLE available_providers ADD COLUMN IF NOT EXISTS category text;
ALTER TABLE available_providers ADD COLUMN IF NOT EXISTS signup_url text;

-- ── AI & Content ────────────────────────────────────────────────────────────
UPDATE available_providers SET category = 'AI & Content', signup_url = 'https://platform.deepseek.com' WHERE key = 'deepseek';
UPDATE available_providers SET category = 'AI & Content', signup_url = 'https://platform.openai.com'   WHERE key = 'openai';
UPDATE available_providers SET category = 'AI & Content', signup_url = 'https://app.dataforseo.com'     WHERE key = 'dataforseo';
UPDATE available_providers SET category = 'AI & Content' WHERE key = 'winston';

-- ── Local & Maps ────────────────────────────────────────────────────────────
UPDATE available_providers SET category = 'Local & Maps', signup_url = 'https://console.cloud.google.com' WHERE key = 'google_places';
UPDATE available_providers SET category = 'Local & Maps', signup_url = 'https://console.cloud.google.com' WHERE key = 'google_maps';
UPDATE available_providers SET category = 'Local & Maps', signup_url = 'https://www.walkscore.com/professional/' WHERE key = 'walkscore';
UPDATE available_providers SET category = 'Local & Maps', signup_url = 'https://fusion.yelp.com' WHERE key = 'yelp';
UPDATE available_providers SET category = 'Local & Maps' WHERE key = 'uberall';
UPDATE available_providers SET category = 'Local & Maps' WHERE key = 'brightlocal';
UPDATE available_providers SET category = 'Local & Maps' WHERE key = 'yext';

-- ── Search & Scraping ───────────────────────────────────────────────────────
UPDATE available_providers SET category = 'Search & Scraping', signup_url = 'https://serpapi.com' WHERE key = 'serpapi';
UPDATE available_providers SET category = 'Search & Scraping', signup_url = 'https://apify.com'    WHERE key = 'apify';
UPDATE available_providers SET category = 'Search & Scraping' WHERE key = 'bing';
UPDATE available_providers SET category = 'Search & Scraping' WHERE key = 'google_cse';

-- ── Email & SMS ─────────────────────────────────────────────────────────────
UPDATE available_providers SET category = 'Email & SMS', signup_url = 'https://www.mailgun.com' WHERE key = 'mailgun';
UPDATE available_providers SET category = 'Email & SMS', signup_url = 'https://sendgrid.com'     WHERE key = 'sendgrid';
UPDATE available_providers SET category = 'Email & SMS', signup_url = 'https://sendiio.com'      WHERE key = 'sendiio';

-- ── CRM ─────────────────────────────────────────────────────────────────────
UPDATE available_providers SET category = 'CRM' WHERE key = 'coreswift';
