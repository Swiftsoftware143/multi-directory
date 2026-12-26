-- 245_sponsored_listing_expiry.sql — expire stale sponsored listings + fix the featured flag
--
-- Two defects measured 2026-12-23 (kanban t_38d6c83f, sourced from zaarhub-ceo t_70679ad2):
--   (1) A sponsored listing past its end_date was still is_active=true (nothing ever
--       deactivated it at expiry), so the public spotlights kept trusting the flag.
--   (2) business_listings.is_featured was bulk-set true by the city import (~85% of cards),
--       so nearly every listing rendered the "⭐ Featured" badge on the city page and the
--       business detail SSR. The ONE real source of "featured" is an ACTIVE, in-date
--       sponsorship carrying the Featured badge (sponsored_listings.featured = true).
--
-- Both statements are idempotent and are re-run hourly by the in-app expiry sweep
-- (handlers::monetization::start_sponsored_listing_expiry_sweep), so a rebuild and a
-- running box stay in lock-step.

-- (1) Deactivate any sponsorship whose end_date has already passed.
UPDATE sponsored_listings
   SET is_active = false,
       updated_at = NOW()
 WHERE is_active = true
   AND end_date < CURRENT_DATE;

-- (2) Re-derive the card's featured flag from the single source of truth. `IS DISTINCT FROM`
--     makes this a no-op except on rows that actually change, so it is safe to run repeatedly.
UPDATE business_listings bl
   SET is_featured = EXISTS (
         SELECT 1
           FROM sponsored_listings sl
          WHERE sl.business_id = bl.business_id
            AND sl.featured = true
            AND sl.is_active = true
            AND sl.start_date <= CURRENT_DATE
            AND sl.end_date >= CURRENT_DATE
       )
 WHERE bl.is_featured IS DISTINCT FROM (
         EXISTS (
           SELECT 1
             FROM sponsored_listings sl
            WHERE sl.business_id = bl.business_id
              AND sl.featured = true
              AND sl.is_active = true
              AND sl.start_date <= CURRENT_DATE
              AND sl.end_date >= CURRENT_DATE
         )
       );
