-- loy_bank_item_images — the official product visual for each Reward Bank inventory item.
--
-- David 2026-12-25 (kanban t_e46b735d): every shelf reward shows its REAL official visual, never
-- an emoji or placeholder. The bytes live IN the database (one row per bank item, PK item_id) and
-- are served by a public route — so the art survives rebuilds and is never a hotlink to a third
-- party (the 8 card JPEGs were copied from IncentiveSwift, the 3 vacation banners are the official
-- Marketing Boost destination art).
--
-- The row's PRESENCE is the flag: an item with no row simply has no image (the public rewards API
-- emits a NULL image_url and the mobile app falls back to its icon). Idempotent + additive.
CREATE TABLE IF NOT EXISTS public.loy_bank_item_images (
    item_id       uuid PRIMARY KEY REFERENCES public.loy_bank_items(id) ON DELETE CASCADE,
    content_type  varchar(100) NOT NULL,
    bytes         bytea NOT NULL,
    updated_at    timestamptz NOT NULL DEFAULT now()
);
