-- category_images — one official visual per category slug (the Home tiles).
--
-- David 2026-12-25: the mobile app's Home category tiles (Eat, Plumbers, Salons, Dentists, Pets,
-- Realtors, Coffee, All) should show a real photo, served from ONE source so the website and the
-- app stay identical. Bytes live IN the database (one row per category slug) and are served by a
-- public route — the same pattern as loy_bank_item_images — so the art survives rebuilds and is
-- never a third-party hotlink.
--
-- The row's PRESENCE is the flag: a slug with no row has no image (the API emits NULL image_url
-- and the app falls back to its solid ink tile). Idempotent + additive.
CREATE TABLE IF NOT EXISTS public.category_images (
    slug         text PRIMARY KEY,
    content_type varchar(100) NOT NULL,
    bytes        bytea NOT NULL,
    updated_at   timestamptz NOT NULL DEFAULT now()
);
