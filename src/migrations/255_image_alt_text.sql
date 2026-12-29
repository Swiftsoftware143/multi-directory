-- 255_image_alt_text.sql — editable alt text for the directory's own images.
--
-- The directory's personal images (homepage/city hero, category tiles) get a nullable `alt_text`.
-- NULL -> the frontend falls back to an auto-generated descriptive alt ("{city}, {state}" /
-- "{category} in {city}"); a set value overrides it, so the owner can hand-tune copy in the panel.
-- Business photos are NOT here: their alt is auto-generated from the listing and never hand-edited.
ALTER TABLE homepage_config ADD COLUMN IF NOT EXISTS alt_text text;
ALTER TABLE city_pages      ADD COLUMN IF NOT EXISTS alt_text text;
ALTER TABLE category_images ADD COLUMN IF NOT EXISTS alt_text text;
