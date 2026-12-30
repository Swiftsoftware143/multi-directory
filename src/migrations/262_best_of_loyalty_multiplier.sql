-- 262_best_of_loyalty_multiplier.sql
--
-- 'Best of' loyalty multiplier for David's own umbrella service brands
-- (neighborValet, neighborWash, neighborHaul, neighborFlow, neighborBuild,
--  neighborShine, neighborTurf, neighborFix).
--
--   * businesses.best_of            — the FLAG. Marks a listing as a national
--                                     umbrella ("Best of") brand.
--   * loyalty_programs.best_of_multiplier — the DATA, not a magic number.
--     A Best of business earns this × the programme's earn_rate. Default 2
--     (double); 1 = no boost. An admin can tune it per programme.
--
-- A normal business is untouched: best_of is false, so the multiplier is never
-- applied and the ordinary earn_rate (10 = $1) path is unchanged.

ALTER TABLE public.businesses
    ADD COLUMN IF NOT EXISTS best_of boolean NOT NULL DEFAULT false;

COMMENT ON COLUMN public.businesses.best_of IS
    'True for a ''Best of'' national umbrella brand (e.g. neighborValet, neighborWash). Such a business earns loyalty_programs.best_of_multiplier × the directory earn_rate.';

ALTER TABLE public.loyalty_programs
    ADD COLUMN IF NOT EXISTS best_of_multiplier double precision NOT NULL DEFAULT 2;

COMMENT ON COLUMN public.loyalty_programs.best_of_multiplier IS
    'Multiplier applied to earn_rate for ''Best of'' businesses. Default 2 = double; 1 = no boost. Data/config, not a hardcoded number.';
