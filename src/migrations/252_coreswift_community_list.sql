-- 252_coreswift_community_list.sql — a dedicated CoreSwift list for community members.
--
-- Community members (visitor accounts) sign up for the DIRECTORY, not the newsletter. They were
-- sharing the newsletter subscribers list, which conflates "member of the community" with "wants
-- the digest". This adds a fourth CoreSwift list — "Community Members" — so a directory sign-up
-- lands there, and the newsletter list stays newsletter-only (David, 2026-12-28).
ALTER TABLE directories
    ADD COLUMN IF NOT EXISTS coreswift_list_id_community uuid;

ALTER TABLE networks
    ADD COLUMN IF NOT EXISTS coreswift_list_id_community uuid;
