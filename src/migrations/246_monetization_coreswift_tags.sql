-- 246_monetization_coreswift_tags.sql — sponsored-monetization → CoreSwift tagging (kanban t_11e521b5).
--
-- David approved the SKU→tag map (bus seq 10217, 2026-12-26) with these rulings: duration folded
-- into one family tag; retire the Product:/Service: tags; `ZaarHub - Ad Zone` is distinct from
-- `ZaarHub - Ad: Website Top Banner`; canonical sponsor tag = `<XX> - Sponsor`.
--
-- This migration does two things:
--   1. Replaces the placeholder `plan_tiers.coreswift_tag` values ({city}-featured / -premium /
--      -listed) with the approved family tag names.
--   2. Adds `directories.city_code` — the two-letter city code that names the canonical
--      `<XX> - Sponsor` (and `<XX> - Client`) tag. The code is DATA, not slug-derived: palm-bay
--      and pompano-beach both slug-derive to "pb", but their codes are PB and PP. Backfilled for
--      the 11 live cities.
--
-- Idempotent: the UPDATEs are guarded on the placeholder value, the column add is IF NOT EXISTS.

-- 1. plan_tiers.coreswift_tag → approved family tags.
UPDATE public.plan_tiers SET coreswift_tag = 'ZaarHub - Featured Listing'
    WHERE slug = 'zaarhub-featured'
      AND (coreswift_tag IS NULL OR coreswift_tag = '{city}-featured');
UPDATE public.plan_tiers SET coreswift_tag = 'ZaarHub - Premium Listing'
    WHERE slug = 'zaarhub-premium'
      AND (coreswift_tag IS NULL OR coreswift_tag = '{city}-premium');
UPDATE public.plan_tiers SET coreswift_tag = 'Directory Listing - Claimed (Free)'
    WHERE slug = 'zaarhub-listed'
      AND (coreswift_tag IS NULL OR coreswift_tag = '{city}-listed');

-- 2. City code.
ALTER TABLE public.directories ADD COLUMN IF NOT EXISTS city_code text;

COMMENT ON COLUMN public.directories.city_code IS
  'Two-letter city code naming the canonical CoreSwift city tag family (<XX> - Sponsor, <XX> - Client). Data, not slug-derived: palm-bay and pompano-beach both slug-derive to "pb", but the codes are PB and PP.';

UPDATE public.directories SET city_code = 'AP' WHERE slug = 'apopka';
UPDATE public.directories SET city_code = 'BR' WHERE slug = 'boca-raton';
UPDATE public.directories SET city_code = 'HW' WHERE slug = 'hollywood';
UPDATE public.directories SET city_code = 'LN' WHERE slug = 'lake-nona';
UPDATE public.directories SET city_code = 'OR' WHERE slug = 'orlando';
UPDATE public.directories SET city_code = 'PB' WHERE slug = 'palm-bay';
UPDATE public.directories SET city_code = 'PC' WHERE slug = 'palm-coast';
UPDATE public.directories SET city_code = 'PP' WHERE slug = 'pompano-beach';
UPDATE public.directories SET city_code = 'SC' WHERE slug = 'st-cloud';
UPDATE public.directories SET city_code = 'SP' WHERE slug = 'st-petersburg';
UPDATE public.directories SET city_code = 'WG' WHERE slug = 'winter-garden';
