-- 225 — password-change audit + guard: every `users.password_hash` write is logged with WHO and
-- WHY, and a super_admin's password may only be (re)set by the sanctioned `create-admin` CLI
-- (application_name = 'md-create-admin'). Any other writer is REFUSED at the database.
--
-- WHY (measured 2026-12-11/13/14, kanban t_c0c0e3d7): the platform super_admin credential was
-- re-pointed from OUTSIDE the app at least twice — once with a foreign argon2 hasher (Node
-- `argon2` / Python `argon2-cffi`, m=65536,t=3,p=4) writing `public.users.password_hash` directly,
-- bypassing `create-admin`. The in-tree guards (create-admin --operator --force; self-service
-- refusal; the boot-time foreign-params gate) cover the app's OWN doors, but a direct UPDATE as the
-- owner role answered nothing: no WHO, no WHY, and no refusal. This trigger is the DB-level backstop.

CREATE TABLE IF NOT EXISTS password_change_audit (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id uuid,
    email text,
    role text,
    old_hash_params text,
    new_hash_params text,
    reason text,
    db_user text,
    app_name text,
    client_addr inet,
    changed_at timestamptz NOT NULL DEFAULT now()
);

COMMENT ON TABLE password_change_audit IS
    'Every `users.password_hash` write, logged with WHO (session_user + application_name + client_addr) and WHY (reason). A super_admin write refused by the guard is also recorded here with a reason starting REFUSED.';

-- Safe fingerprint of a PHC argon2 hash: algorithm + version + m/t/p only, never the salt or digest.
CREATE OR REPLACE FUNCTION public.password_params_of(h text) RETURNS text
LANGUAGE plpgsql IMMUTABLE AS $$
BEGIN
    IF h IS NULL THEN
        RETURN 'null';
    ELSIF h = '!' THEN
        RETURN 'pending';
    ELSIF h NOT LIKE '$argon2%' THEN
        RETURN 'unparseable';
    END IF;
    RETURN split_part(h, '$', 2) || ' ' || split_part(h, '$', 3) || ' ' || split_part(h, '$', 4);
END
$$;

CREATE OR REPLACE FUNCTION public.trg_users_password_guard() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER AS $$
DECLARE
    app text := current_setting('application_name', true);
    is_super boolean := (TG_OP = 'UPDATE' AND OLD.role = 'super_admin')
                      OR (NEW.role = 'super_admin');
    reason text;
BEGIN
    -- A super_admin credential is fleet-managed. The ONLY door is `multidirectory create-admin`,
    -- which connects with application_name = 'md-create-admin'. Refuse everything else.
    IF is_super AND coalesce(app, '') <> 'md-create-admin' THEN
        -- The server log is the durable trace for a REFUSED write: RAISE EXCEPTION rolls the
        -- transaction back (so an audit INSERT here would be lost), but WARNING is emitted before
        -- the abort and PostgreSQL's default log_min_messages=WARNING keeps it in the postgres log.
        RAISE WARNING 'super_admin password write REFUSED: email=%, session_user=%, application_name=%, client_addr=%',
            NEW.email, session_user, coalesce(app, '(none)'), inet_client_addr();
        RAISE EXCEPTION 'super_admin password is fleet-managed; use `multidirectory create-admin --operator --force` (refused application_name=%)',
            coalesce(app, '(none)');
    END IF;

    -- Log every accepted change too, so the ops alert can name WHO and WHY.
    reason := CASE WHEN coalesce(app, '') = 'md-create-admin'
                   THEN 'create-admin (fleet-managed re-point)'
                   ELSE 'app self-service' END;
    INSERT INTO password_change_audit
        (user_id, email, role, old_hash_params, new_hash_params, reason, db_user, app_name, client_addr)
    VALUES
        (NEW.id, NEW.email, NEW.role,
         public.password_params_of(CASE WHEN TG_OP = 'UPDATE' THEN OLD.password_hash END),
         public.password_params_of(NEW.password_hash),
         reason, session_user, app, inet_client_addr());

    RETURN NEW;
END
$$;

DROP TRIGGER IF EXISTS trg_users_password_guard ON public.users;
CREATE TRIGGER trg_users_password_guard
    BEFORE INSERT OR UPDATE OF password_hash ON public.users
    FOR EACH ROW EXECUTE FUNCTION public.trg_users_password_guard();

-- The runtime guard reads the audit tail to name WHO/WHY in its alert, so the app role needs SELECT.
-- Idempotent and CI-safe: `app_multi_directory` is provisioned OUT-OF-BAND by
-- scripts/arch/provision-app-role.sh (see also migration 221) and does NOT exist in a bare CI test
-- database, so a bare GRANT fails the CI migration step. Guard the grant the same way migration 218
-- guards `mcp_reader` — no-op when the role has not been provisioned yet.
DO $rev$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'app_multi_directory') THEN
    GRANT SELECT ON public.password_change_audit TO app_multi_directory;
  END IF;
END $rev$;
