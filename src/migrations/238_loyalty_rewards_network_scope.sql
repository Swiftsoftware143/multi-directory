-- 238_loyalty_rewards_network_scope.sql
-- t_c0e4e5f8 (CEO, 2026-12-24): the loyalty reward SHELF is a SINGLE network-wide source, not
-- per-directory copies. One reward catalogue shared by every city — like the earn rate and the
-- reward bank itself. directory_id becomes NULLable: NULL = network-level (the shared shelf). A
-- future per-directory override could still carry a real directory_id, but the launch model has
-- exactly ONE shelf.
--
-- The 11 seeded groups currently live ONLY on palm-bay (directory_id 5c0fde84-...). Move them to
-- network scope so every city's public shelf resolves to the SAME rows.

-- 1. NULL = network-level shelf.
ALTER TABLE loy_rewards ALTER COLUMN directory_id DROP NOT NULL;

-- 2. Move the existing shelf to network scope (one source, no copies).
UPDATE loy_rewards SET directory_id = NULL WHERE directory_id IS NOT NULL;

-- 3. Re-point the FK: a network-level reward has no loy_programs parent, and a future per-directory
--    override should reference a real directory — matching loy_wallets (237).
ALTER TABLE loy_rewards DROP CONSTRAINT IF EXISTS loy_rewards_directory_id_fkey;
ALTER TABLE loy_rewards
  ADD CONSTRAINT loy_rewards_directory_id_fkey
  FOREIGN KEY (directory_id) REFERENCES directories(id) ON DELETE CASCADE;
