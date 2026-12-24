-- 236_person_level_wallets.sql
-- David 2026-12-24 (ZaarHub-Mobile 1.0.8): ONE ZaarCash balance per PERSON across the whole
-- network, not one wallet per directory. loy_wallets is re-keyed to (user_id, pool) and its
-- directory_id column is dropped; the directory context lives on loy_ledger (unchanged) so
-- per-city reporting still works. Per-city config (loy_programs: earn rates, enrolled
-- businesses, the reward shelf, deals) is untouched.
--
-- Merge rule for existing per-directory balances: SUM them into one wallet per (user_id, pool).
-- frozen = OR across the merged rows (a hold in any city holds the one account); last_activity
-- = the most recent. The whole block is atomic, so a mid-migration failure rolls back cleanly.

DO $mig$
BEGIN
  -- Snapshot the merged, person-level wallets BEFORE the column restructure.
  EXECUTE 'CREATE TEMP TABLE _lw_merge AS
           SELECT user_id,
                  pool,
                  SUM(balance)       AS balance,
                  bool_or(frozen)    AS frozen,
                  MAX(last_activity) AS last_activity
           FROM loy_wallets
           GROUP BY user_id, pool';

  DELETE FROM loy_wallets;

  ALTER TABLE loy_wallets DROP CONSTRAINT IF EXISTS loy_wallets_directory_id_fkey;
  ALTER TABLE loy_wallets DROP CONSTRAINT IF EXISTS loy_wallets_pkey;
  ALTER TABLE loy_wallets DROP COLUMN IF EXISTS directory_id;
  ALTER TABLE loy_wallets ADD CONSTRAINT loy_wallets_pkey PRIMARY KEY (user_id, pool);

  INSERT INTO loy_wallets (user_id, pool, balance, frozen, last_activity)
    SELECT user_id, pool, balance, frozen, last_activity FROM _lw_merge;

  DROP TABLE _lw_merge;
END $mig$;
