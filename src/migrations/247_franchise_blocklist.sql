-- 247 — editable franchise / big-chain blocklist (David 2026-12-27).
-- The franchise guardrail (`utils::franchise`) reads this table at runtime (seeded from the
-- compile-time KNOWN_CHAINS at boot), so an operator can add/remove a chain name from the
-- panel without a code release. GLOBAL (no tenant_id / no RLS) — a chain is a chain in every
-- city, and the exclusion is network-wide.

CREATE TABLE IF NOT EXISTS franchise_blocklist (
    term       text PRIMARY KEY,
    created_at timestamptz NOT NULL DEFAULT now(),
    created_by uuid
);

COMMENT ON TABLE franchise_blocklist IS
    'Operator-editable franchise / big-chain exclusion terms. Seeded from KNOWN_CHAINS at boot; the guardrail matches a business name against these terms and excludes flagged chains from public listings.';

-- The panel + guardrail read/write this as the app role. Guarded like migrations 225/218: the
-- role is provisioned out-of-band and does not exist in a bare CI database.
DO $rev$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'app_multi_directory') THEN
    GRANT SELECT, INSERT, DELETE ON public.franchise_blocklist TO app_multi_directory;
  END IF;
END $rev$;
