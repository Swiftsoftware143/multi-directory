-- 234_photo_resync_tracking.sql — track when a listing's stored Google photo references were
-- last re-resolved, so a monthly pass can keep them current without a business claiming.
-- (David, 2026-12-24.)
--
-- WHY: a stored Places photo name EXPIRES (measured 2026-11-12 — a stored name answers
-- 400 "invalid photo resource" while a fresh name for the SAME place answers 200). The public
-- `/api/v1/place-photo/*` proxy already re-resolves on demand, but only when a visitor asks for a
-- photo that is no longer on disk. This column lets a background job re-resolve every listing
-- PROACTIVELY, once a month, so the STORED reference stays fresh and the daily warm-up never pays
-- the extra "expired name → re-resolve" round-trip.
--
-- NULL = never re-synced. No default: an untouched listing is due immediately, and the re-sync
-- pass backfills it over the first few hourly batches. The column is nullable so an existing row
-- is not rewritten and the migration is cheap.

ALTER TABLE public.businesses
    ADD COLUMN IF NOT EXISTS photos_synced_at timestamptz;

COMMENT ON COLUMN public.businesses.photos_synced_at IS
  'When this listing''s stored Google photo references (images) were last re-resolved against the stable place id. NULL = never. Drives the monthly photo re-sync pass; the public photo proxy still re-resolves on demand for any row.';
