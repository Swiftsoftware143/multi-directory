-- 237_loyalty_balance_scope.sql
-- David 2026-12-24: ZaarCash can run as ONE balance per person across the whole network
-- (default, since 236) OR as a separate balance per directory. The choice is a network-level
-- switch: networks.balance_scope = 'network' | 'directory'. When 'directory', the wallet rows
-- carry their directory_id again; when 'network', directory_id stays NULL (one wallet per person).
-- loy_ledger keeps directory_id in BOTH modes for per-city reporting; per-city config
-- (loy_programs: earn rates, enrolled businesses, rewards, deals) is untouched.

ALTER TABLE networks
  ADD COLUMN IF NOT EXISTS balance_scope text NOT NULL DEFAULT 'network'
  CHECK (balance_scope IN ('network', 'directory'));

-- Re-add the nullable directory dimension to the person-level wallet.
ALTER TABLE loy_wallets
  ADD COLUMN IF NOT EXISTS directory_id uuid;

-- One wallet per person network-wide (directory_id NULL), one per person per directory otherwise.
-- Postgres cannot express "unique when NULL" in a PK, so partial unique indexes replace the old
-- PK (user_id, pool). Existing rows keep directory_id NULL = network-wide, which is the default.
ALTER TABLE loy_wallets DROP CONSTRAINT IF EXISTS loy_wallets_pkey;
CREATE UNIQUE INDEX IF NOT EXISTS loy_wallets_network_uq
  ON loy_wallets (user_id, pool) WHERE directory_id IS NULL;
CREATE UNIQUE INDEX IF NOT EXISTS loy_wallets_directory_uq
  ON loy_wallets (user_id, pool, directory_id) WHERE directory_id IS NOT NULL;

-- The directory context still refers to a real directory (ON DELETE CASCADE: a directory cannot
-- be deleted today, but if it ever is, its scoped wallets go with it rather than orphaning).
ALTER TABLE loy_wallets
  DROP CONSTRAINT IF EXISTS loy_wallets_directory_id_fkey;
ALTER TABLE loy_wallets
  ADD CONSTRAINT loy_wallets_directory_id_fkey
  FOREIGN KEY (directory_id) REFERENCES directories(id) ON DELETE CASCADE;
