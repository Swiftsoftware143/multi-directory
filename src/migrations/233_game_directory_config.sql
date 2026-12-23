-- 233_game_directory_config.sql — per-directory control of which daily-puzzle games are on.
-- (David, 2026-12-23.)
--
-- The games launch const was hardcoded (causeway + bonus). David wants the ADMIN to decide how
-- many games are live per directory, from a panel in each directory's console — "it shows up in
-- each directory panel". This is a multi-directory-level feature, so the switch is per-directory:
-- each city can run its own set (e.g. causeway-only at launch, all three once the directory has
-- onboarded loyalty businesses).
--
-- The `bonus` game is NOT a toggle: it is always present in the games list but locked unless the
-- 7-day streak opens it (see games_rules::bonus_open). So the config holds only the DAILY games
-- (causeway / palms / blocks) the directory is running, in display order. The handler appends
-- `bonus` itself.
--
-- Launch seed: causeway only (David's launch decision). Idempotent: a re-run never overwrites a
-- later admin edit.

CREATE TABLE IF NOT EXISTS public.game_directory_config (
    directory_id uuid PRIMARY KEY REFERENCES public.directories(id) ON DELETE CASCADE,
    enabled_games text[] NOT NULL DEFAULT ARRAY['causeway'],
    updated_at    timestamptz NOT NULL DEFAULT now(),
    updated_by    uuid
);

COMMENT ON TABLE public.game_directory_config IS
  'Per-directory list of enabled daily-puzzle games (causeway / palms / blocks), in display order. The bonus game is always appended by the handler and is never stored here.';

-- Seed every existing directory that has no row yet to the launch default (causeway only).
INSERT INTO public.game_directory_config (directory_id, enabled_games)
SELECT d.id, ARRAY['causeway']
  FROM public.directories d
 WHERE NOT EXISTS (
    SELECT 1 FROM public.game_directory_config c WHERE c.directory_id = d.id
 );
