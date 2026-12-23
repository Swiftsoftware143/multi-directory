-- 227_loyalty_multiplier_and_templates.sql — subscriber multiplier + signup templates
-- (David, 2026-12-22).
--
-- 1. SUBSCRIPTION MULTIPLIER — the bridge between subscriptions and the loyalty program.
--    It is OPTIONAL per directory (the loy_programs table already records the mode; nothing here
--    forces the link). When a directory's admin chooses to link subscriptions to loyalty, each
--    plan tier carries a loyalty_multiplier: the earn math multiplies a customer's base points
--    by the tier of the business they visited. ZaarHub's starting values: Listed 1.0,
--    Featured 1.5, Premium 2.0. The admin can bump any individual business up a tier (the
--    override is "assign a higher tier", not a free-floating multiplier field), so the tier is
--    the single source of truth.
--
-- 2. SIGNUP TEMPLATES — each loyalty program has TWO pre-built templates, one shown to a
--    business when it joins the program, one shown to a customer when they join. ZaarHub's
--    reward-bank wording is seeded as the default; a future directory brings its own copy.
--    Both are admin-editable; nothing is hardcoded.
--
-- Idempotent: ADD COLUMN IF NOT EXISTS / CREATE TABLE IF NOT EXISTS / ON CONFLICT DO NOTHING.

-- ── 1. Subscriber multiplier on the subscription tier ──────────────────────────────────────
ALTER TABLE public.plan_tiers ADD COLUMN IF NOT EXISTS loyalty_multiplier numeric(4,2) NOT NULL DEFAULT 1.00;

COMMENT ON COLUMN public.plan_tiers.loyalty_multiplier IS
  'Multiplier applied to a customer''s loyalty points when they earn at a business on this tier (1.0 = base). Used only when the directory links subscriptions to loyalty; admin-editable.';

-- Seed ZaarHub's starting multipliers once, only where still at the default, so a later admin
-- edit is never overwritten by a re-run.
UPDATE public.plan_tiers
   SET loyalty_multiplier = CASE slug
           WHEN 'zaarhub-listed'   THEN 1.00
           WHEN 'zaarhub-featured' THEN 1.50
           WHEN 'zaarhub-premium'  THEN 2.00
           ELSE loyalty_multiplier
       END
 WHERE loyalty_multiplier = 1.00;

-- ── 2. Loyalty signup templates (business + customer) ──────────────────────────────────────
CREATE TABLE IF NOT EXISTS public.loyalty_signup_templates (
    directory_id  uuid NOT NULL REFERENCES public.loy_programs ON DELETE CASCADE,
    audience      text NOT NULL CHECK (audience IN ('business','customer')),
    title         text NOT NULL DEFAULT '',
    body          text NOT NULL DEFAULT '',
    updated_at    timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (directory_id, audience)
);
