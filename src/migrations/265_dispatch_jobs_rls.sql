-- 265 — dispatch_jobs (migration 264) shipped WITHOUT row-level security, which
-- trips the boot-time tenant-isolation posture gate ("RLS posture broken on 1
-- table(s): dispatch_jobs") and the app refuses to serve. Apply the same
-- ENABLE + FORCE + tenant_isolation policy as migration 221.
--
-- Idempotent (re-applied on every boot per src/db.rs): DROP POLICY IF EXISTS.

ALTER TABLE public.dispatch_jobs ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.dispatch_jobs FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON public.dispatch_jobs;
CREATE POLICY tenant_isolation ON public.dispatch_jobs
    FOR ALL
    USING (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid
           OR current_setting('app.service', true) = 'on')
    WITH CHECK (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid
           OR current_setting('app.service', true) = 'on');
