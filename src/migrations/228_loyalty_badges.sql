-- 228_loyalty_badges.sql — per-directory, admin-uploaded loyalty badges (David, 2026-12-22).
--
-- Each directory uploads its OWN badges (three pill badges — base / featured / premium — with the
-- directory's own colours and "Loyalty Program" wording). Nothing about ZaarHub's badges is baked
-- into the code: a future directory brings its own images. The badge is keyed by the subscription
-- tier slug, so "which badge does this business show" == "the badge uploaded for THIS directory +
-- the business's OWN tier slug" — the link between subscriptions and loyalty that the admin turns
-- on per directory.
--
-- The bytes are written to the runtime uploads dir (never under frontend/ — a rebuild must never
-- wipe an uploaded badge); only the public URL is stored here. An empty slot (no row) renders no
-- badge, never a broken image.
--
-- Idempotent.

CREATE TABLE IF NOT EXISTS public.loyalty_badges (
    directory_id uuid NOT NULL REFERENCES public.directories(id) ON DELETE CASCADE,
    tier_slug    text NOT NULL,
    badge_url    text NOT NULL,
    updated_at   timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (directory_id, tier_slug)
);
