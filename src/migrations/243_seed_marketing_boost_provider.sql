-- 243_seed_marketing_boost_provider.sql — register the Marketing Boost reward-bank provider
-- in the Integration Center catalogue (kanban t_b5a7fecf; CEO 2026-12-26).
--
-- The loyalty reward-delivery key for ZaarHub was wired live on 2026-12-26 and lives ONLY here as
-- an encrypted row in `provider_keys` (enc:v1, network scope, provider 'marketing_boost'). This
-- migration is catalogue metadata only: it registers the provider NAME so the Integration Center
-- (which renders its list from `available_providers`) shows an entry under which that key can be
-- stored. NO credential appears here — never put a key value in a migration.
--
-- The live database already has this row (inserted by hand), so this is idempotent:
-- ON CONFLICT (key) DO NOTHING never overwrites a later admin edit.

INSERT INTO available_providers
    (key, name, description, requires_base_url, requires_metadata, icon, field_label, field_help, browser_only, category, signup_url)
VALUES
    ('marketing_boost', 'Marketing Boost',
     'Reward-bank fulfilment — sends Dining Advantage / Redeem Vacations / BookVipPlus cards when a loyalty reward is redeemed. Sender 3822-4706; business number in key metadata (default 6111).',
     false, '[]'::jsonb, '🎁', NULL, NULL, false, 'Rewards', 'https://members.marketingboost.com')
ON CONFLICT (key) DO NOTHING;
