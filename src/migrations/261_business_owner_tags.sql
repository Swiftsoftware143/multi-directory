-- 261_business_owner_tags.sql — owner-added search tags (David: "businesses add their own tags").
-- Kept SEPARATE from `tags` (the auto category keywords) so the owner's own phrases never get
-- clobbered by the auto-tag trigger, and the search reads both. Still invisible on the public UI.
ALTER TABLE businesses ADD COLUMN IF NOT EXISTS owner_tags text[] NOT NULL DEFAULT '{}';
