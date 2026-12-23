-- 229_community_feed.sql — the hyperlocal community layer (David, 2026-12-23).
--
-- Multi-directory is already a deep BUSINESS directory; what it lacks is the COMMUNITY layer
-- Nextdoor leads with: residents asking the neighborhood, recommending local businesses, and
-- a geographic feed mixing it all together. This adds the core of that layer.
--
-- `community_posts` — one table, several kinds of post:
--   question        — "best local plumber?" asked of the neighborhood (not one business)
--   recommendation  — a verified-neighbor endorsement of a business (the "Fave" seed)
--   update          — a resident's local news (lost pet, road closure, event)
--   announcement    — a business's own post into the feed (their update/offer)
--
-- Moderation-first: every resident post lands `pending` and a directory lead/operator publishes
-- it; a business announcement is publishable by the business itself. Nothing goes public
-- unmoderated — this is the trust layer, so it must never be a firehose.
--
-- Idempotent.

CREATE TABLE IF NOT EXISTS public.community_posts (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    directory_id uuid NOT NULL REFERENCES public.directories(id) ON DELETE CASCADE,
    author_kind  text NOT NULL CHECK (author_kind IN ('visitor','business','operator')),
    author_id    uuid NOT NULL,            -- visitor_accounts.id OR businesses.id OR users.id per author_kind
    author_name  text NOT NULL DEFAULT '',
    business_id  uuid,                     -- set for 'recommendation' (the business being endorsed) and 'announcement' (the posting business)
    kind         text NOT NULL CHECK (kind IN ('question','recommendation','update','announcement')),
    topic        text,                     -- free-form neighbourhood topic tag (plumbing, parks, safety…)
    title        text NOT NULL DEFAULT '',
    body         text NOT NULL,
    status       text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','published','rejected')),
    reviewed_by  text,
    reviewed_at  timestamptz,
    created_at   timestamptz NOT NULL DEFAULT now(),
    published_at timestamptz
);
CREATE INDEX IF NOT EXISTS community_posts_dir ON public.community_posts (directory_id, status, created_at DESC);
CREATE INDEX IF NOT EXISTS community_posts_biz ON public.community_posts (business_id) WHERE business_id IS NOT NULL;
