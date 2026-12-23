-- 230_seed_zaarhub_loyalty_shelf.sql — switch ZaarHub ON and populate the rewards shelf
-- (David, 2026-12-23).
--
-- The Reward Bank (226) seeded the 11 inventory items but left them inactive, and the
-- per-directory SHELF (loy_rewards) was left empty for the admin to fill. David's launch model
-- is that ZaarHub ships with the full ladder already live: 4 dining vouchers, 4 hotel savings
-- cards and 3 vacation incentives (2 domestic + 1 international), point-priced on the shelf.
-- This migration:
--   1. Locks ZaarHub's directory (palm-bay) to `reward_bank` mode (from the default offers_only).
--   2. Activates + verifies the 11 seeded bank items (they are the real fulfillers David confirmed).
--   3. Seeds the shelf: one loyalty reward per bank item, point-priced, active.
--
-- Point prices are STARTING VALUES, all admin-editable from the panel (David 2026-12-22:
-- "as the admin I can customize it in the reward Bank"). The ladder prices the higher values
-- better per point so "the longer they save the less points they use". Domestic stays 9,000
-- (David: "let the points be 9000"); the international stay (Spain) is more, per
-- "the international one will require more points".
--
-- Idempotent: guarded so a re-run never overwrites a later admin edit. Every mutation is a
-- no-op once the shelf already has rows / the mode is already set / the item is already active.

-- ── 1. Lock ZaarHub (palm-bay) to reward_bank ────────────────────────────────────────────────
DO $$
DECLARE
  d uuid;
BEGIN
  SELECT id INTO d FROM directories WHERE slug = 'palm-bay' LIMIT 1;
  IF d IS NULL THEN
    RAISE NOTICE '230: palm-bay directory not found; skipping';
    RETURN;
  END IF;

  INSERT INTO loy_programs (directory_id, currency_name, currency_icon, mode)
  VALUES (d, 'ZaarCash', '💎', 'reward_bank')
  ON CONFLICT (directory_id) DO UPDATE
     SET prev_mode = CASE WHEN loy_programs.mode = 'offers_only' THEN loy_programs.mode ELSE loy_programs.prev_mode END,
         mode = CASE WHEN loy_programs.mode = 'offers_only' THEN 'reward_bank' ELSE loy_programs.mode END,
         updated_at = now();

  -- ── 2. Activate + verify the 11 bank items ────────────────────────────────────────────────
  UPDATE loy_bank_items
     SET active = true,
         verified_at = COALESCE(verified_at, now()),
         verified_by = COALESCE(verified_by, 'seed')
   WHERE provider_id IN ('dining_advantage', 'bookvipplus', 'redeem_vacations')
     AND active = false;

  -- ── 3. Seed the shelf: one reward per bank item, point-priced ─────────────────────────────
  -- Guard: only insert when the directory's shelf is empty, so a later admin edit is never
  -- clobbered by a re-run.
  IF NOT EXISTS (SELECT 1 FROM loy_rewards WHERE directory_id = d) THEN
    WITH priced(name, points, shelf) AS (
      VALUES
        ('Dining Voucher — $25',  500,  1),
        ('Dining Voucher — $50',  900,  2),
        ('Dining Voucher — $100', 1600, 3),
        ('Dining Voucher — $200', 2800, 4),
        ('Hotel Savings Card — $100', 1500, 5),
        ('Hotel Savings Card — $200', 2700, 6),
        ('Hotel Savings Card — $300', 3800, 7),
        ('Hotel Savings Card — $500', 5800, 8),
        ('Complimentary Stay — Las Vegas', 9000,  9),
        ('Complimentary Stay — Nashville', 9000, 10),
        ('Complimentary Stay — Spain',    12000, 11)
    )
    INSERT INTO loy_rewards (directory_id, shelf, name, description, points, min_businesses, max_per_month, needs_approval, active)
    SELECT d, priced.shelf, priced.name, '', priced.points, 1, 1, false, true
      FROM priced;

    -- Map each shelf reward to its bank item at velocity level 0 (flat ladder; deeper velocity
    -- levels are added later by the admin).
    INSERT INTO loy_reward_tiers (reward_id, level, item_id)
    SELECT r.id, 0, i.id
      FROM loy_rewards r
      JOIN loy_bank_items i ON i.name = r.name
     WHERE r.directory_id = d;
  END IF;
END $$;
