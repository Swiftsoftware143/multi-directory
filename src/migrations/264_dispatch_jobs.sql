-- 264_dispatch_jobs.sql — the directory side of the CoreSwift dispatch doors.
--
-- CoreSwift owns the jobs: it is the source of truth for the job object, the
-- status machine (booked -> assigned -> accepted -> en_route -> in_progress -> done
-- -> paid) and the payouts. The directory is a SPOKE: it creates a job from a
-- booking (POST /api/v1/jobs, idempotent per booking id) and learns status changes
-- through CoreSwift's outbound `job.status_changed` webhook.
--
-- CoreSwift's dispatch contract exposes NO list-jobs endpoint (only POST /api/v1/jobs,
-- GET /api/v1/jobs/:id and GET /api/v1/contractors), so the "Best of" admin tab's
-- dispatch queue cannot be a live list call. This table is the directory's LOCAL
-- ledger of the jobs it created and the status events it received — the one thing
-- that lets the queue render honestly (including the OFF state) without inventing a
-- CoreSwift endpoint. It also makes create_job idempotent on OUR side (booking_id
-- is unique), not only on CoreSwift's.
--
-- Idempotent (re-applied on every boot per src/db.rs): CREATE ... IF NOT EXISTS only.

CREATE TABLE IF NOT EXISTS public.dispatch_jobs (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    -- Scope. directory_id is the directory whose booking became this job; tenant_id
    -- is the resolved CoreSwift dispatch tenant the job was pushed through. Both may
    -- be null for a status event CoreSwift pushed about a job this app never created.
    directory_id uuid,
    tenant_id uuid,
    -- Idempotency key: the directory's own booking id. UNIQUE (nullable — a webhook
    -- job with no known booking simply leaves it null).
    booking_id text,
    -- CoreSwift's job id (from the POST /api/v1/jobs response, or the webhook body).
    coreswift_job_id text,
    -- The 15-niche name the job was booked under (trash valet, pressure washing, ...).
    niche text NOT NULL DEFAULT '',
    status text NOT NULL DEFAULT 'booked',
    customer jsonb NOT NULL DEFAULT '{}'::jsonb,
    scheduled_at timestamptz,
    location jsonb,
    -- Last-known full CoreSwift job object (GET /api/v1/jobs/:id, or the webhook body).
    payload jsonb NOT NULL DEFAULT '{}'::jsonb,
    -- job.status_changed history: [{from_status, to_status, at}, ...].
    events jsonb NOT NULL DEFAULT '[]'::jsonb,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT dispatch_jobs_booking_id_key UNIQUE (booking_id),
    CONSTRAINT dispatch_jobs_coreswift_job_id_key UNIQUE (coreswift_job_id)
);

CREATE INDEX IF NOT EXISTS idx_dispatch_jobs_directory ON public.dispatch_jobs (directory_id);
CREATE INDEX IF NOT EXISTS idx_dispatch_jobs_tenant ON public.dispatch_jobs (tenant_id);
