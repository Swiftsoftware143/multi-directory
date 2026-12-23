-- 226_loyalty_reward_bank.sql — the ZaarCash Reward Bank for Multi-Directory (David, 2026-12-22).
--
-- FOUR loyalty modes live on loy_programs.mode, chosen once and locked per directory:
--   reward_bank      — businesses ONLY track points; the directory pays rewards from the bank.
--                      This is ZaarHub's model.
--   punch_card       — earn & redeem at the same business (closed loop).
--   directory_funded — cross-business earn/redeem; the directory funds redemptions.
--   clearinghouse    — businesses pay in (reconciled by the existing settlement.rs).
--   offers_only      — no points; claimed businesses pledge a rotating perk.
--
-- Separation David confirmed: the REWARD BANK (loy_bank_items / loy_providers) is the GLOBAL
-- inventory — every certificate type that exists, with its fulfiller, stock and terms. LOYALTY
-- REWARDS (loy_rewards / loy_reward_tiers) are the per-directory SHELF — the admin picks which
-- bank items a directory offers and sets the point price on each. Point price lives on the
-- loyalty reward (not the bank item) because the SAME $25 dining voucher costs different points
-- in different directories. The bank item holds WHAT IT IS; the loyalty reward holds WHAT IT
-- COSTS HERE.
--
-- Id types: directories are scoped by directory_id UUID. business_id / user_id are UUIDs stored
-- WITHOUT a hard FK (a loyalty member is a visitor_account, not a users row — MD has two identity
-- tables — and a business may not yet hold a claimed listing). The provider ids are stable slugs
-- naming the CUSTOMER-FACING fulfillers only; the delivery pipe (Marketing Boost) is never named
-- anywhere a customer can see it.
--
-- Idempotent: every object is IF NOT EXISTS / guarded, safe on a fresh install and on re-run.

-- ── Program (one per directory, mode locked on selection) ───────────────────────────────────
CREATE TABLE IF NOT EXISTS public.loy_programs (
    directory_id         uuid PRIMARY KEY REFERENCES public.directories(id) ON DELETE CASCADE,
    currency_name        text NOT NULL DEFAULT 'ZaarCash',
    currency_icon        text NOT NULL DEFAULT '💎',
    mode                 text NOT NULL DEFAULT 'offers_only'
        CHECK (mode IN ('reward_bank','punch_card','directory_funded','clearinghouse','offers_only')),
    prev_mode            text,
    honor_until          timestamptz,
    points_per_dollar    integer NOT NULL DEFAULT 1  CHECK (points_per_dollar BETWEEN 0 AND 100),
    visit_points         integer NOT NULL DEFAULT 40 CHECK (visit_points >= 0),
    max_points_per_visit integer NOT NULL DEFAULT 1500 CHECK (max_points_per_visit > 0),
    first_visit_bonus    integer NOT NULL DEFAULT 50 CHECK (first_visit_bonus >= 0),
    receipt_over_cents   bigint  NOT NULL DEFAULT 25000,
    business_monthly_cap integer NOT NULL DEFAULT 20000 CHECK (business_monthly_cap >= 0),
    expire_days          integer NOT NULL DEFAULT 365 CHECK (expire_days >= 30),
    redeem_cap_pct       integer NOT NULL DEFAULT 10  CHECK (redeem_cap_pct BETWEEN 1 AND 100),
    updated_at           timestamptz NOT NULL DEFAULT now()
);

-- ── Velocity tiers (how FAST a member earns; a faster earner gets a better item) ──────────
CREATE TABLE IF NOT EXISTS public.loy_tiers (
    directory_id   uuid NOT NULL REFERENCES public.loy_programs ON DELETE CASCADE,
    level          integer NOT NULL CHECK (level >= 0),
    name           text NOT NULL,
    min_points     integer NOT NULL,
    min_businesses integer NOT NULL,
    PRIMARY KEY (directory_id, level)
);

-- ── Enrolled businesses ─────────────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS public.loy_businesses (
    directory_id uuid NOT NULL REFERENCES public.loy_programs ON DELETE CASCADE,
    business_id  uuid NOT NULL,
    name         text NOT NULL,
    category     text,
    active       boolean NOT NULL DEFAULT true,
    visit_points integer,
    monthly_cap  integer,
    punch_target integer NOT NULL DEFAULT 10 CHECK (punch_target BETWEEN 2 AND 50),
    pays         boolean NOT NULL DEFAULT false,
    PRIMARY KEY (directory_id, business_id)
);

-- ── Wallets (one per member per pool; pool = 'network' or 'punch:<business_id>') ──────────
CREATE TABLE IF NOT EXISTS public.loy_wallets (
    directory_id  uuid NOT NULL REFERENCES public.loy_programs ON DELETE CASCADE,
    user_id       uuid NOT NULL,
    pool          text NOT NULL,
    balance       integer NOT NULL DEFAULT 0 CHECK (balance >= 0),
    frozen        boolean NOT NULL DEFAULT false,
    last_activity timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (directory_id, user_id, pool)
);

-- ── Append-only ledger (balance == sum of rows) ────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS public.loy_ledger (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    directory_id uuid NOT NULL,
    user_id     uuid NOT NULL,
    pool        text NOT NULL,
    business_id uuid,
    kind        text NOT NULL CHECK (kind IN ('earn','bonus','redeem','refund','expire','adjust')),
    points      integer NOT NULL CHECK (points <> 0),
    spend_cents bigint,
    ref         text,
    note        text,
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS loy_ledger_user ON public.loy_ledger (directory_id, user_id, pool, created_at DESC);
CREATE INDEX IF NOT EXISTS loy_ledger_biz  ON public.loy_ledger (directory_id, business_id, created_at DESC);

DO $loydo$ BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_trigger WHERE tgname = 'loy_ledger_no_change') THEN
    CREATE FUNCTION loy_ledger_readonly() RETURNS trigger LANGUAGE plpgsql AS
    $loyfn$ BEGIN RAISE EXCEPTION 'loy_ledger is append-only; write a reversing row instead'; END $loyfn$;
    CREATE TRIGGER loy_ledger_no_change BEFORE UPDATE OR DELETE ON public.loy_ledger
      FOR EACH ROW EXECUTE FUNCTION loy_ledger_readonly();
  END IF;
END $loydo$;

-- ── Earn / spend codes (business makes an earn code; customer makes a spend code) ──────────
CREATE TABLE IF NOT EXISTS public.loy_earn_codes (
    code        text PRIMARY KEY,
    directory_id uuid NOT NULL,
    business_id uuid NOT NULL,
    spend_cents bigint NOT NULL CHECK (spend_cents >= 0),
    receipt_ref text,
    created_by  text NOT NULL,
    expires_at  timestamptz NOT NULL,
    claimed_by  uuid,
    claimed_at  timestamptz,
    created_at  timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (directory_id, business_id) REFERENCES public.loy_businesses
);
CREATE UNIQUE INDEX IF NOT EXISTS loy_receipt_once ON public.loy_earn_codes (directory_id, business_id, receipt_ref) WHERE receipt_ref IS NOT NULL;

CREATE TABLE IF NOT EXISTS public.loy_spend_codes (
    code        text PRIMARY KEY,
    directory_id uuid NOT NULL,
    user_id     uuid NOT NULL,
    pool        text NOT NULL,
    points      integer NOT NULL CHECK (points > 0),
    expires_at  timestamptz NOT NULL,
    used_at     timestamptz,
    used_by_business uuid,
    created_at  timestamptz NOT NULL DEFAULT now()
);

-- ── Clearinghouse settlement lines (mills = 1/10 cent; + owed TO business, - owed BY) ──────
CREATE TABLE IF NOT EXISTS public.loy_settlements (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    directory_id uuid NOT NULL,
    business_id uuid NOT NULL,
    kind        text NOT NULL CHECK (kind IN ('issue','redeem')),
    points      integer NOT NULL,
    mills       bigint NOT NULL,
    covered_by  text NOT NULL CHECK (covered_by IN ('directory','business')),
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS loy_settle_idx ON public.loy_settlements (directory_id, business_id, created_at);

-- ── REWARD BANK: providers (customer-facing fulfillers, never the delivery pipe) ───────────
CREATE TABLE IF NOT EXISTS public.loy_providers (
    id     text PRIMARY KEY,
    name   text NOT NULL,
    active boolean NOT NULL DEFAULT true,
    note   text
);

-- ── REWARD BANK: inventory items (one row per certificate type held in the vault) ─────────
CREATE TABLE IF NOT EXISTS public.loy_bank_items (
    id                uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    provider_id       text NOT NULL REFERENCES public.loy_providers,
    name              text NOT NULL,
    kind              text NOT NULL CHECK (kind IN ('dining','hotel_savings','hotel_stay','resort','other')),
    value_label       text NOT NULL,
    delivery          text NOT NULL DEFAULT 'api' CHECK (delivery IN ('api','code','link')),
    link              text,
    external_ref      text,
    cost_cents        bigint NOT NULL DEFAULT 0 CHECK (cost_cents >= 0),
    fees_note         text,
    terms_url         text,
    min_age           integer NOT NULL DEFAULT 0,
    household_days    integer NOT NULL DEFAULT 0,
    activate_days     integer NOT NULL DEFAULT 30,
    destination_note  text,
    verified_at       timestamptz,
    verified_by       text,
    active            boolean NOT NULL DEFAULT false
);
CREATE INDEX IF NOT EXISTS loy_bank_items_provider ON public.loy_bank_items (provider_id, kind);

-- ── REWARD BANK: pre-loaded single-use certificate codes ──────────────────────────────────
CREATE TABLE IF NOT EXISTS public.loy_bank_codes (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    item_id       uuid NOT NULL REFERENCES public.loy_bank_items ON DELETE CASCADE,
    code          text NOT NULL,
    redemption_id uuid,
    created_at    timestamptz NOT NULL DEFAULT now(),
    UNIQUE (item_id, code)
);
CREATE INDEX IF NOT EXISTS loy_codes_free ON public.loy_bank_codes (item_id) WHERE redemption_id IS NULL;

-- ── LOYALTY REWARDS: the per-directory shelf (point price lives HERE) ─────────────────────
CREATE TABLE IF NOT EXISTS public.loy_rewards (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    directory_id   uuid NOT NULL REFERENCES public.loy_programs ON DELETE CASCADE,
    shelf          integer NOT NULL,
    name           text NOT NULL,
    description    text NOT NULL DEFAULT '',
    points         integer NOT NULL CHECK (points > 0),
    min_businesses integer NOT NULL DEFAULT 1,
    max_per_month  integer NOT NULL DEFAULT 1,
    needs_approval boolean NOT NULL DEFAULT false,
    active         boolean NOT NULL DEFAULT false
);

-- ── Which bank item(s) a loyalty reward maps to, per velocity level ────────────────────────
CREATE TABLE IF NOT EXISTS public.loy_reward_tiers (
    reward_id uuid NOT NULL REFERENCES public.loy_rewards ON DELETE CASCADE,
    level     integer NOT NULL,
    item_id   uuid NOT NULL REFERENCES public.loy_bank_items,
    PRIMARY KEY (reward_id, level)
);

-- ── Redemptions (the customer's claim; one voucher per claim) ─────────────────────────────
CREATE TABLE IF NOT EXISTS public.loy_redemptions (
    id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    voucher_no      text NOT NULL UNIQUE,
    idempotency_key text NOT NULL,
    directory_id    uuid NOT NULL,
    user_id         uuid NOT NULL,
    reward_id       uuid NOT NULL REFERENCES public.loy_rewards,
    item_id         uuid NOT NULL REFERENCES public.loy_bank_items,
    tier_level      integer NOT NULL,
    points          integer NOT NULL,
    cost_cents      bigint NOT NULL,
    status          text NOT NULL CHECK (status IN ('pending','sending','issued','activated','expired','rejected')),
    household_key   text,
    full_name       text NOT NULL,
    email           text NOT NULL,
    phone           text,
    checks          jsonb NOT NULL,
    created_at      timestamptz NOT NULL DEFAULT now(),
    issued_at       timestamptz,
    certificate_code text,
    certificate_url  text,
    activate_by     timestamptz,
    activated_at    timestamptz,
    decided_by      text,
    decision_note   text,
    UNIQUE (user_id, idempotency_key)
);
CREATE INDEX IF NOT EXISTS loy_red_status ON public.loy_redemptions (directory_id, status, created_at);
CREATE INDEX IF NOT EXISTS loy_red_house  ON public.loy_redemptions (household_key, created_at) WHERE household_key IS NOT NULL;

-- ── Outbox (certificate sends, retried until confirmed) ───────────────────────────────────
CREATE TABLE IF NOT EXISTS public.loy_outbox (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    redemption_id uuid NOT NULL UNIQUE REFERENCES public.loy_redemptions,
    payload       jsonb NOT NULL,
    attempts      integer NOT NULL DEFAULT 0,
    next_try      timestamptz NOT NULL DEFAULT now(),
    done_at       timestamptz,
    last_error    text
);

-- ── Audit ──────────────────────────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS public.loy_audit (
    id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    directory_id uuid,
    actor      text NOT NULL,
    action     text NOT NULL,
    detail     jsonb NOT NULL DEFAULT '{}',
    created_at timestamptz NOT NULL DEFAULT now()
);

-- ── Seed the three customer-facing fulfillers (never the delivery pipe) ───────────────────
INSERT INTO public.loy_providers (id, name, note) VALUES
  ('bookvipplus',      'BookVipPlus.com',    'Hotel Savings Cards: a percentage off the retail room price, BookVipPlus only.'),
  ('dining_advantage', 'Dining Advantage',   'Dining vouchers across the USA & Canada; an activation fee applies.'),
  ('redeem_vacations', 'Redeem Vacations',   'Complimentary stays (4 days / 3 nights); the customer pays taxes & fees.')
ON CONFLICT (id) DO NOTHING;

-- ── Seed the Reward Bank inventory: the two fixed value ladders + the three destinations ──
-- All start inactive (active=false): nothing goes live until stock/value is verified in the
-- member account. external_ref (the certificate id the delivery API expects) is filled at
-- verification time, not here.
INSERT INTO public.loy_bank_items (provider_id, name, kind, value_label, delivery, fees_note, terms_url, min_age, household_days, activate_days)
VALUES
  -- Dining Advantage ladder (fixed by the provider)
  ('dining_advantage', 'Dining Voucher — $25',  'dining', '$25 dining voucher',  'api', 'An activation fee applies, paid by you.', 'https://www.diningadvantage.com/pages/terms-of-use', 0, 0, 30),
  ('dining_advantage', 'Dining Voucher — $50',  'dining', '$50 dining voucher',  'api', 'An activation fee applies, paid by you.', 'https://www.diningadvantage.com/pages/terms-of-use', 0, 0, 30),
  ('dining_advantage', 'Dining Voucher — $100', 'dining', '$100 dining voucher', 'api', 'An activation fee applies, paid by you.', 'https://www.diningadvantage.com/pages/terms-of-use', 0, 0, 30),
  ('dining_advantage', 'Dining Voucher — $200', 'dining', '$200 dining voucher', 'api', 'An activation fee applies, paid by you.', 'https://www.diningadvantage.com/pages/terms-of-use', 0, 0, 30),
  -- BookVipPlus ladder (fixed by the provider; percentage-off, not a free room)
  ('bookvipplus', 'Hotel Savings Card — $100', 'hotel_savings', '$100 hotel savings card', 'api', 'A percentage off the retail room price at BookVipPlus.com — not a free room.', 'https://savings.bookvipplus.com/TermsOfUse', 0, 0, 30),
  ('bookvipplus', 'Hotel Savings Card — $200', 'hotel_savings', '$200 hotel savings card', 'api', 'A percentage off the retail room price at BookVipPlus.com — not a free room.', 'https://savings.bookvipplus.com/TermsOfUse', 0, 0, 30),
  ('bookvipplus', 'Hotel Savings Card — $300', 'hotel_savings', '$300 hotel savings card', 'api', 'A percentage off the retail room price at BookVipPlus.com — not a free room.', 'https://savings.bookvipplus.com/TermsOfUse', 0, 0, 30),
  ('bookvipplus', 'Hotel Savings Card — $500', 'hotel_savings', '$500 hotel savings card', 'api', 'A percentage off the retail room price at BookVipPlus.com — not a free room.', 'https://savings.bookvipplus.com/TermsOfUse', 0, 0, 30),
  -- Redeem Vacations: the three rotating destinations (admin-editable later)
  ('redeem_vacations', 'Complimentary Stay — Las Vegas', 'resort', '4 days / 3 nights complimentary stay', 'api', 'Complimentary room rate; you pay taxes and fees. 21+, one per household per year, 100+ mile radius.', 'https://www.redeemvacations.com/terms-and-conditions', 21, 365, 7),
  ('redeem_vacations', 'Complimentary Stay — Nashville',  'resort', '4 days / 3 nights complimentary stay', 'api', 'Complimentary room rate; you pay taxes and fees. 21+, one per household per year, 100+ mile radius.', 'https://www.redeemvacations.com/terms-and-conditions', 21, 365, 7),
  ('redeem_vacations', 'Complimentary Stay — Spain',     'resort', '4 days / 3 nights complimentary stay', 'api', 'Complimentary room rate; you pay taxes and fees. 21+, one per household per year, 100+ mile radius.', 'https://www.redeemvacations.com/terms-and-conditions', 21, 365, 7)
ON CONFLICT DO NOTHING;
