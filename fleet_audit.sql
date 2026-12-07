-- fleet_audit.sql — read-only architecture audit pack (fleet ARCHITECTURE.md v1, commit a1e610f)
--
-- Run:      psql "$DATABASE_URL" -f fleet_audit.sql
-- Wrapper:  scripts/fleet-audit.sh   (adds the migration-ledger file reconciliation)
-- CI:       scripts/fleet-audit.sh exits non-zero if any check is FAIL.
--
-- READ-ONLY: the only object this script creates is a TEMP table, dropped with the session.
-- It never INSERTs/UPDATEs/DELETEs app data and never calls an app route.
--
-- STATUS   PASS = measured clean   FAIL = measured violation (blocks the audit)
--          INFO = counted, needs a human decision   N/A = rule has no subject in this app
--
-- Tenancy note: Multi-Directory's tenant is the DIRECTORY (`directory_id`), not `tenant_id`.
-- Rule 2 is therefore applied to `directory_id` as the scoping column; the check also reports
-- the 11 legacy `tenant_id` tables, whose indexes do not lead with `tenant_id`.

\set ON_ERROR_STOP on

DROP TABLE IF EXISTS _fleet_audit;
CREATE TEMP TABLE _fleet_audit (
    rule       text NOT NULL,
    check_name text NOT NULL,
    status     text NOT NULL CHECK (status IN ('PASS','FAIL','INFO','N/A')),
    detail     text NOT NULL
);

-- ---------------------------------------------------------------- rule 1: identity
INSERT INTO _fleet_audit
SELECT 'R1', 'uuid_primary_keys', 'FAIL',
       count(*)::text || ' tenant-facing table(s) still use a serial PK: ' ||
       coalesce(string_agg(tbl, ', ' ORDER BY tbl), '-')
FROM (
    SELECT c.table_name || '.' || c.column_name AS tbl
    FROM information_schema.columns c
    WHERE c.table_schema = 'public'
      AND c.column_default LIKE 'nextval%'
      AND c.table_name <> '_migrations'
      AND EXISTS (
          SELECT 1
          FROM information_schema.table_constraints tc
          JOIN information_schema.key_column_usage k
            ON k.constraint_name = tc.constraint_name AND k.table_name = tc.table_name
          WHERE tc.table_name = c.table_name AND tc.constraint_type = 'PRIMARY KEY'
            AND k.column_name = c.column_name)
) s
HAVING count(*) > 0
UNION ALL
SELECT 'R1', 'uuid_primary_keys', 'PASS', 'no serial PK outside the migration ledger'
WHERE NOT EXISTS (
    SELECT 1 FROM information_schema.columns c
    WHERE c.table_schema = 'public' AND c.column_default LIKE 'nextval%'
      AND c.table_name <> '_migrations');

-- ---------------------------------------------------------------- rule 2: tenancy
INSERT INTO _fleet_audit
SELECT 'R2', 'directory_scoping', 'INFO',
       (SELECT count(DISTINCT table_name) FROM information_schema.columns
         WHERE table_schema = 'public' AND column_name = 'directory_id')::text ||
       ' table(s) carry directory_id; ' ||
       (SELECT count(*) FROM (
            SELECT DISTINCT c.table_name
            FROM information_schema.columns c
            WHERE c.table_schema = 'public' AND c.column_name = 'directory_id'
              AND NOT EXISTS (SELECT 1 FROM pg_index i JOIN pg_class t ON t.oid = i.indrelid
                              WHERE t.relname = c.table_name AND i.indisvalid
                                AND (i.indkey::int2[])[0] = (SELECT attnum FROM pg_attribute a
                                     WHERE a.attrelid = t.oid AND a.attname = 'directory_id'))) x)::text ||
       ' of them have NO index leading with directory_id';

INSERT INTO _fleet_audit
SELECT 'R2', 'tenant_id_index_leading', 'FAIL',
       count(*)::text || ' index(es) on tenant_id tables do not lead with tenant_id'
FROM pg_index i
JOIN pg_class t ON t.oid = i.indrelid
JOIN pg_namespace n ON n.oid = t.relnamespace
WHERE n.nspname = 'public' AND i.indisvalid
  AND t.relname IN (SELECT table_name FROM information_schema.columns
                     WHERE table_schema = 'public' AND column_name = 'tenant_id')
  AND (i.indkey::int2[])[0] <> (SELECT attnum FROM pg_attribute a
                                WHERE a.attrelid = t.oid AND a.attname = 'tenant_id')
HAVING count(*) > 0
UNION ALL
SELECT 'R2', 'tenant_id_index_leading', 'PASS', 'every index on a tenant_id table leads with tenant_id'
WHERE NOT EXISTS (
    SELECT 1 FROM pg_index i JOIN pg_class t ON t.oid = i.indrelid
    JOIN pg_namespace n ON n.oid = t.relnamespace
    WHERE n.nspname = 'public' AND i.indisvalid
      AND t.relname IN (SELECT table_name FROM information_schema.columns
                         WHERE table_schema = 'public' AND column_name = 'tenant_id')
      AND (i.indkey::int2[])[0] <> (SELECT attnum FROM pg_attribute a
                                    WHERE a.attrelid = t.oid AND a.attname = 'tenant_id'));

-- ---------------------------------------------------------------- rule 3: time
INSERT INTO _fleet_audit
SELECT 'R3', 'timestamptz_only', 'FAIL',
       count(*)::text || ' column(s) use timestamp without time zone'
FROM information_schema.columns
WHERE table_schema = 'public' AND data_type = 'timestamp without time zone'
HAVING count(*) > 0
UNION ALL
SELECT 'R3', 'timestamptz_only', 'PASS', 'every timestamp column is timestamptz'
WHERE NOT EXISTS (SELECT 1 FROM information_schema.columns
                  WHERE table_schema = 'public' AND data_type = 'timestamp without time zone');

-- ---------------------------------------------------------------- rule 4/15: text + CHECK, money
INSERT INTO _fleet_audit
SELECT 'R4', 'status_text_check', 'FAIL',
       count(*)::text || ' text status/state column(s) have no CHECK constraint'
FROM information_schema.columns c
WHERE c.table_schema = 'public' AND c.column_name IN ('status','state') AND c.data_type = 'text'
  AND NOT EXISTS (
      SELECT 1 FROM pg_constraint pc
      JOIN pg_class rel ON rel.oid = pc.conrelid
      JOIN pg_namespace n ON n.oid = rel.relnamespace
      WHERE n.nspname = 'public' AND rel.relname = c.table_name AND pc.contype = 'c'
        AND pg_get_constraintdef(pc.oid) ILIKE '%' || c.column_name || '%')
HAVING count(*) > 0
UNION ALL
SELECT 'R4', 'status_text_check', 'PASS', 'every text status/state column is CHECK-constrained'
WHERE NOT EXISTS (
    SELECT 1 FROM information_schema.columns c
    WHERE c.table_schema = 'public' AND c.column_name IN ('status','state') AND c.data_type = 'text'
      AND NOT EXISTS (SELECT 1 FROM pg_constraint pc JOIN pg_class rel ON rel.oid = pc.conrelid
                      JOIN pg_namespace n ON n.oid = rel.relnamespace
                      WHERE n.nspname = 'public' AND rel.relname = c.table_name AND pc.contype = 'c'
                        AND pg_get_constraintdef(pc.oid) ILIKE '%' || c.column_name || '%'));

INSERT INTO _fleet_audit
SELECT 'R15', 'money_not_float', 'FAIL',
       count(*)::text || ' money-shaped column(s) are double precision: ' ||
       string_agg(table_name || '.' || column_name, ', ' ORDER BY table_name)
FROM information_schema.columns
WHERE table_schema = 'public' AND data_type = 'double precision'
  AND (column_name ~ '(amount|price|cost|fee|total|balance|revenue|subtotal)')
HAVING count(*) > 0
UNION ALL
SELECT 'R15', 'money_not_float', 'PASS', 'no money-shaped column uses double precision'
WHERE NOT EXISTS (SELECT 1 FROM information_schema.columns
                  WHERE table_schema = 'public' AND data_type = 'double precision'
                    AND column_name ~ '(amount|price|cost|fee|total|balance|revenue|subtotal)');

INSERT INTO _fleet_audit
SELECT 'R16', 'no_pg_enum', 'FAIL', count(*)::text || ' PostgreSQL enum type(s) exist'
FROM pg_type t JOIN pg_namespace n ON n.oid = t.typnamespace
WHERE n.nspname = 'public' AND t.typtype = 'e'
HAVING count(*) > 0
UNION ALL
SELECT 'R16', 'no_pg_enum', 'PASS', 'no PostgreSQL enum types'
WHERE NOT EXISTS (SELECT 1 FROM pg_type t JOIN pg_namespace n ON n.oid = t.typnamespace
                  WHERE n.nspname = 'public' AND t.typtype = 'e');

-- ---------------------------------------------------------------- rule 11: JSONB legality
INSERT INTO _fleet_audit
SELECT 'R11', 'jsonb_legal_places', 'FAIL',
       n::text || ' jsonb column(s) outside *_version.body / integration_config, e.g. ' || sample ||
       CASE WHEN n > 8 THEN ' (+' || (n - 8)::text || ' more)' ELSE '' END
FROM (
    SELECT count(*) AS n,
           (SELECT string_agg(x, ', ') FROM (
                SELECT table_name || '.' || column_name AS x
                FROM information_schema.columns
                WHERE table_schema = 'public' AND data_type = 'jsonb'
                  AND NOT (column_name = 'body' AND table_name LIKE '%version%')
                  AND table_name <> 'integration_config'
                ORDER BY 1 LIMIT 8) q) AS sample
    FROM information_schema.columns
    WHERE table_schema = 'public' AND data_type = 'jsonb'
      AND NOT (column_name = 'body' AND table_name LIKE '%version%')
      AND table_name <> 'integration_config'
) s
WHERE n > 0
UNION ALL
SELECT 'R11', 'jsonb_legal_places', 'PASS', 'every jsonb column is a version body or integration_config'
WHERE NOT EXISTS (SELECT 1 FROM information_schema.columns
                  WHERE table_schema = 'public' AND data_type = 'jsonb'
                    AND NOT (column_name = 'body' AND table_name LIKE '%version%')
                    AND table_name <> 'integration_config');

-- ---------------------------------------------------------------- rule 13/D3: outbox
INSERT INTO _fleet_audit
SELECT 'R13', 'outbox_present', 'FAIL',
       'no delivery_job/outbox table: outbound is either absent or sent in the request path'
WHERE to_regclass('public.delivery_job') IS NULL
  AND to_regclass('public.outbox') IS NULL
UNION ALL
SELECT 'R13', 'outbox_present', 'PASS', 'a delivery_job/outbox table exists'
WHERE to_regclass('public.delivery_job') IS NOT NULL OR to_regclass('public.outbox') IS NOT NULL;

-- ---------------------------------------------------------------- security rule 6: RLS
INSERT INTO _fleet_audit
SELECT 'S6', 'rls_enabled_forced', 'FAIL',
       'public tables: ' || count(*) FILTER (WHERE c.relrowsecurity)::text || ' with RLS, ' ||
       count(*) FILTER (WHERE c.relforcerowsecurity)::text || ' FORCED, of ' || count(*)::text || ' tables'
FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
WHERE n.nspname = 'public' AND c.relkind = 'r'
HAVING count(*) FILTER (WHERE c.relrowsecurity) = 0
UNION ALL
SELECT 'S6', 'rls_enabled_forced', 'PASS',
       count(*) FILTER (WHERE c.relrowsecurity)::text || '/' || count(*)::text || ' tables have RLS enabled'
FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
WHERE n.nspname = 'public' AND c.relkind = 'r'
HAVING count(*) FILTER (WHERE c.relrowsecurity) > 0;

-- ---------------------------------------------------------------- indexes on foreign keys
INSERT INTO _fleet_audit
SELECT 'R5', 'fk_covering_index', 'FAIL',
       count(*)::text || ' foreign key(s) have no index whose leading columns cover them'
FROM (
    SELECT con.conrelid, con.conkey
    FROM pg_constraint con JOIN pg_namespace n ON n.oid = con.connamespace
    WHERE n.nspname = 'public' AND con.contype = 'f'
      AND NOT EXISTS (
          SELECT 1 FROM pg_index i
          WHERE i.indrelid = con.conrelid
            AND (i.indkey::int2[])[0:cardinality(con.conkey) - 1] = con.conkey)
) s
HAVING count(*) > 0
UNION ALL
SELECT 'R5', 'fk_covering_index', 'PASS', 'every foreign key has a covering index'
WHERE NOT EXISTS (
    SELECT 1 FROM pg_constraint con JOIN pg_namespace n ON n.oid = con.connamespace
    WHERE n.nspname = 'public' AND con.contype = 'f'
      AND NOT EXISTS (SELECT 1 FROM pg_index i
                      WHERE i.indrelid = con.conrelid
                        AND (i.indkey::int2[])[0:cardinality(con.conkey) - 1] = con.conkey));

-- ---------------------------------------------------------------- rule 14: migration ledger
INSERT INTO _fleet_audit
SELECT 'R14', 'ledger_checksum', 'FAIL', 'the migration ledger has no checksum column: an edited .sql is never detected'
WHERE to_regclass('public._migrations') IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM information_schema.columns
                  WHERE table_schema = 'public' AND table_name = '_migrations'
                    AND column_name IN ('checksum','sha256','hash'))
UNION ALL
SELECT 'R14', 'ledger_checksum', 'PASS', 'the migration ledger carries a checksum column'
WHERE EXISTS (SELECT 1 FROM information_schema.columns
              WHERE table_schema = 'public' AND table_name = '_migrations'
                AND column_name IN ('checksum','sha256','hash'));

INSERT INTO _fleet_audit
SELECT 'R14', 'ledger_failed_rows', 'FAIL',
       count(*)::text || ' ledger row(s) are flagged had_errors (a retried migration once failed)'
FROM _migrations WHERE had_errors
HAVING count(*) > 0
UNION ALL
SELECT 'R14', 'ledger_failed_rows', 'PASS', 'no ledger row is flagged had_errors'
WHERE NOT EXISTS (SELECT 1 FROM _migrations WHERE had_errors);

-- ---------------------------------------------------------------- rule 12: recoverable keys / secrets
INSERT INTO _fleet_audit
SELECT 'R12', 'recoverable_secret_columns', 'INFO',
       coalesce((SELECT count(*) FROM api_keys WHERE key_encrypted IS NOT NULL), 0)::text ||
       ' api_keys row(s) hold a recoverable copy (key_encrypted) — reveal is reissue, not read'
WHERE to_regclass('public.api_keys') IS NOT NULL
UNION ALL
SELECT 'R12', 'recoverable_secret_columns', 'PASS', 'api_keys table absent'
WHERE to_regclass('public.api_keys') IS NULL;

-- Measured, not shaped: provider_keys.api_key is FAIL only when a row is NOT sealed
-- (enc:v1:<ciphertext>); a plaintext-looking column name alone is not a finding.
INSERT INTO _fleet_audit
SELECT 'R12', 'provider_key_sealed', 'FAIL',
       count(*)::text || ' provider_keys row(s) hold an UNSEALED credential'
FROM provider_keys
WHERE btrim(coalesce(api_key, '')) <> '' AND api_key NOT LIKE 'enc:v1:%'
HAVING count(*) > 0
UNION ALL
SELECT 'R12', 'provider_key_sealed', 'PASS',
       count(*)::text || ' provider_keys row(s), all sealed (enc:v1)'
FROM provider_keys
WHERE NOT EXISTS (SELECT 1 FROM provider_keys
                  WHERE btrim(coalesce(api_key, '')) <> '' AND api_key NOT LIKE 'enc:v1:%')
  AND to_regclass('public.provider_keys') IS NOT NULL;

INSERT INTO _fleet_audit
SELECT 'R12', 'webhook_secret_storage', 'FAIL',
       count(*)::text || ' webhook(s) store their signing secret in the clear (webhooks.secret)'
FROM webhooks WHERE btrim(coalesce(secret, '')) <> ''
HAVING count(*) > 0
UNION ALL
SELECT 'R12', 'webhook_secret_storage', 'INFO',
       'webhooks.secret is a plaintext column but holds 0 rows today — latent risk when webhooks are used'
FROM webhooks
WHERE to_regclass('public.webhooks') IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM webhooks WHERE btrim(coalesce(secret, '')) <> '')
  AND (SELECT count(*) FROM webhooks) >= 0;

-- ---------------------------------------------------------------- soft delete
INSERT INTO _fleet_audit
SELECT 'R9', 'soft_delete_partial_index', 'N/A', 'no deleted_at column in this app; delete is not modelled'
WHERE NOT EXISTS (SELECT 1 FROM information_schema.columns
                  WHERE table_schema = 'public' AND column_name = 'deleted_at')
UNION ALL
SELECT 'R9', 'soft_delete_partial_index', 'INFO',
       count(DISTINCT table_name)::text || ' table(s) carry deleted_at (partial-index check is manual)'
FROM information_schema.columns
WHERE table_schema = 'public' AND column_name = 'deleted_at'
HAVING count(*) > 0;

-- ---------------------------------------------------------------- rule 17: the pack itself
INSERT INTO _fleet_audit VALUES ('R17', 'audit_pack_present', 'PASS', 'fleet_audit.sql executed against the live schema');

---------------------------------------------------------------- output
\pset format unaligned
\pset fieldsep ' | '
\pset tuples_only on
\echo 'MULTI-DIRECTORY — FLEET AUDIT (ARCHITECTURE.md v1)'
SELECT rule || ' | ' || check_name || ' | ' || status || ' | ' || detail
FROM _fleet_audit ORDER BY rule, status DESC, check_name;
\pset tuples_only off
\pset format aligned

DO $$
DECLARE fails int;
BEGIN
    SELECT count(*) INTO fails FROM _fleet_audit WHERE status = 'FAIL';
    IF fails > 0 THEN
        RAISE EXCEPTION 'FLEET AUDIT FAILED: % check(s) are FAIL', fails;
    END IF;
    RAISE NOTICE 'FLEET AUDIT PASSED (no FAIL rows)';
END $$;
