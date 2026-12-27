-- 250 — every DBA is its own business (fleet rule, bus 10597, 2026-12-27).
--
-- WHY
--   David's fleet rule: EVERY DBA IS ITS OWN INDIVIDUAL BUSINESS in ALL the software — the same
--   setup as XRide Drivers in Mission Control. Each DBA gets its own business row/tenant (its own
--   admin, its own data), never folded into a parent business; the same owner/CEO memberships where
--   appropriate (ref /opt/swift/docs/fleet-rule-dba-own-business-20261227.md).
--
--   In multi-directory the account-level table is `tenants` (the `businesses` table is directory
--   LISTINGS — 4,539 local businesses inside the city directories — not the account level). Only the
--   platform tenant (SwiftSoftware, seeded by migration 001/140) existed; the five other DBAs were
--   missing from the tenants table.
--
-- WHAT
--   Seed the five missing DBA tenants. Each is the owner's OWN company, so each is marked
--   `is_portfolio` (migration 199): the marker is what keeps a portfolio account out of the
--   Customers list (`GET /api/v1/admin/tenants`). Each tenant's own `admin` login is minted by the
--   app's `create-admin` door (same mechanism as the platform super_admin), NOT here — so the
--   password_hash carries the app's own argon2 parameters and the password-change guard logs it.
--
--   Idempotent: ON CONFLICT (slug) DO NOTHING, so re-applying to a database that already carries
--   any of these tenants is a no-op. Slugs are the fleet's canonical kebab-case DBA slugs.
--
--   `industry_slug` is left at the column default ('site-flipping'): it is a directory-industry
--   categorisation, not a DBA identity, and none of the existing values describes a holding company.

INSERT INTO tenants (id, name, slug, is_active, is_portfolio)
VALUES
    (gen_random_uuid(), 'SwiftImpact Solutions', 'swiftimpact-solutions', true, true),
    (gen_random_uuid(), 'ZaarHub',              'zaarhub',               true, true),
    (gen_random_uuid(), 'Giraudy Capital',      'giraudy-capital',       true, true),
    (gen_random_uuid(), 'XRide Drivers',        'xride-drivers',         true, true),
    (gen_random_uuid(), 'BV Premiere Products', 'bv-premiere-products',  true, true)
ON CONFLICT (slug) DO NOTHING;
