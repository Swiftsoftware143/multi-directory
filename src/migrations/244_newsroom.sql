-- 244_newsroom.sql — ZaarHub PR newsroom catalogue (phase 1, build only).
-- Port of the SwiftImpact spec packet (/opt/swift/docs/xride-newsroom-clicksites-handoff-20261225/reference/schema.sql)
-- to PostgreSQL, seeded with the ZaarHub newsroom row + release #1 draft (kanban t_a5522c5a).
--
-- State: DRAFT ONLY. No approval row, no distribution row, no sends, no spend.
-- Gates (approval-before-publish) are enforced IN THE DATABASE by the triggers below.
-- The release renders ONLY in the UNAPPROVED draft state (red banner, robots noindex,
-- creativeWorkStatus Draft, no datePublished).

-- ---------------------------------------------------------------------------
-- 1. newsroom — one row per business.
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS newsroom (
  id                    BIGSERIAL PRIMARY KEY,
  slug                  TEXT NOT NULL UNIQUE,
  business_name         TEXT NOT NULL,
  domain                TEXT NOT NULL UNIQUE,
  base_url              TEXT NOT NULL,
  newsroom_path         TEXT NOT NULL DEFAULT '/newsroom/',
  press_contact_name    TEXT NOT NULL,
  press_contact_email   TEXT NOT NULL,
  press_contact_url     TEXT,
  press_contact_note    TEXT,
  about_text            TEXT,
  boilerplate           TEXT,
  owner_profile         TEXT NOT NULL,
  is_active             BOOLEAN NOT NULL DEFAULT TRUE,
  created_at            TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"'),
  UNIQUE (domain, newsroom_path)
);

-- ---------------------------------------------------------------------------
-- 2. release — one row per VERSION. Immutable once approved.
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS "release" (
  id                    BIGSERIAL PRIMARY KEY,
  newsroom_id           BIGINT NOT NULL REFERENCES newsroom(id) ON DELETE RESTRICT,
  slug                  TEXT NOT NULL,
  version               INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
  status                TEXT NOT NULL DEFAULT 'draft'
                        CHECK (status IN ('draft','pending_approval','approved','published','rejected','archived')),
  brief_json            TEXT NOT NULL,
  headline              TEXT NOT NULL,
  subheadline           TEXT NOT NULL DEFAULT '',
  dateline              TEXT NOT NULL DEFAULT '',
  body_md               TEXT NOT NULL,
  quote_text            TEXT NOT NULL DEFAULT '',
  quote_attribution     TEXT NOT NULL DEFAULT '',
  boilerplate           TEXT NOT NULL,
  about_text            TEXT NOT NULL DEFAULT '',
  contact_block         TEXT NOT NULL DEFAULT '',
  final_text            TEXT NOT NULL,
  final_text_sha256     TEXT NOT NULL CHECK (length(final_text_sha256) = 64),
  drafted_by            TEXT NOT NULL DEFAULT 'claude',
  approved_at           TEXT,
  published_at          TEXT,
  created_at            TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"'),
  updated_at            TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"'),
  UNIQUE (newsroom_id, slug, version)
);

CREATE INDEX IF NOT EXISTS idx_release_newsroom_status ON "release" (newsroom_id, status);
CREATE INDEX IF NOT EXISTS idx_release_slug ON "release" (newsroom_id, slug);

-- ---------------------------------------------------------------------------
-- 3. release_approval — the approval gate. One row = David approved THAT text.
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS release_approval (
  id                    BIGSERIAL PRIMARY KEY,
  release_id            BIGINT NOT NULL REFERENCES "release"(id) ON DELETE RESTRICT,
  release_version       INTEGER NOT NULL CHECK (release_version >= 1),
  final_text_sha256     TEXT NOT NULL CHECK (length(final_text_sha256) = 64),
  approved_by           TEXT NOT NULL DEFAULT 'David Giraudy',
  approved_at           TEXT NOT NULL,
  approval_channel      TEXT NOT NULL,
  approval_evidence     TEXT NOT NULL,
  recorded_by           TEXT NOT NULL DEFAULT 'swiftimpact-ceo',
  approved_publish      BOOLEAN NOT NULL DEFAULT TRUE,
  approved_free         BOOLEAN NOT NULL DEFAULT TRUE,
  approved_local        BOOLEAN NOT NULL DEFAULT FALSE,
  approved_multicast    BOOLEAN NOT NULL DEFAULT FALSE,
  approved_paid_wire    BOOLEAN NOT NULL DEFAULT FALSE,
  notes                 TEXT,
  UNIQUE (release_id, release_version, final_text_sha256)
);

-- ---------------------------------------------------------------------------
-- 4. distribution_log — tier 1 free -> tier 2 local -> tier 3 multicast -> tier 4 paid wire.
--    Phase 1: ZERO rows.
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS distribution_log (
  id                    BIGSERIAL PRIMARY KEY,
  release_id            BIGINT NOT NULL REFERENCES "release"(id) ON DELETE RESTRICT,
  approval_id           BIGINT NOT NULL REFERENCES release_approval(id) ON DELETE RESTRICT,
  channel               TEXT NOT NULL CHECK (channel IN ('own_newsroom','owned_channel','local_outlet','multicast','paid_wire')),
  tier                  INTEGER NOT NULL CHECK (tier IN (1,2,3,4)),
  target                TEXT NOT NULL,
  result                TEXT NOT NULL DEFAULT 'planned'
                        CHECK (result IN ('planned','sent','failed','skipped')),
  cost_cents            BIGINT NOT NULL DEFAULT 0 CHECK (cost_cents >= 0),
  evidence              TEXT,
  created_at            TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"'),
  CHECK ( (channel IN ('own_newsroom','owned_channel') AND tier = 1)
       OR (channel = 'local_outlet' AND tier = 2)
       OR (channel = 'multicast'  AND tier = 3)
       OR (channel = 'paid_wire'  AND tier = 4) )
);

CREATE INDEX IF NOT EXISTS idx_dist_release_tier ON distribution_log (release_id, tier);

-- ---------------------------------------------------------------------------
-- View: release_gate
-- ---------------------------------------------------------------------------
CREATE OR REPLACE VIEW release_gate AS
SELECT r.id            AS release_id,
       r.newsroom_id,
       r.slug,
       r.version,
       r.status,
       r.final_text_sha256,
       a.id            AS approval_id,
       a.approved_at,
       a.approved_publish,
       a.approved_free,
       a.approved_local,
       a.approved_multicast,
       a.approved_paid_wire,
       CASE WHEN a.id IS NOT NULL THEN 1 ELSE 0 END AS has_matching_approval
FROM "release" r
LEFT JOIN release_approval a
       ON a.release_id = r.id
      AND a.release_version = r.version
      AND a.final_text_sha256 = r.final_text_sha256;

-- ---------------------------------------------------------------------------
-- Triggers — the enforcement, in the database.
-- ---------------------------------------------------------------------------

-- (a) INSERT: a release may not be born approved/published.
CREATE OR REPLACE FUNCTION fn_release_insert_gate() RETURNS trigger AS $fn$
BEGIN
  IF NEW.status IN ('approved','published') THEN
    RAISE EXCEPTION 'APPROVAL GATE: releases start as draft/pending_approval; approval is a separate row';
  END IF;
  RETURN NEW;
END;
$fn$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_release_insert_gate ON "release";
CREATE TRIGGER trg_release_insert_gate BEFORE INSERT ON "release" FOR EACH ROW EXECUTE FUNCTION fn_release_insert_gate();

-- (b) UPDATE: status -> approved/published requires a matching approval row.
CREATE OR REPLACE FUNCTION fn_release_status_gate() RETURNS trigger AS $fn$
BEGIN
  IF NEW.status IN ('approved','published') THEN
    IF NOT EXISTS (
      SELECT 1 FROM release_approval a
       WHERE a.release_id        = NEW.id
         AND a.release_version   = NEW.version
         AND a.final_text_sha256 = NEW.final_text_sha256
    ) THEN
      RAISE EXCEPTION 'APPROVAL GATE: no release_approval row matches this release id + version + final_text_sha256';
    END IF;
  END IF;
  RETURN NEW;
END;
$fn$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_release_status_gate ON "release";
CREATE TRIGGER trg_release_status_gate BEFORE UPDATE OF status ON "release" FOR EACH ROW EXECUTE FUNCTION fn_release_status_gate();

-- (c) LOCK: text of an approved/published release is immutable.
CREATE OR REPLACE FUNCTION fn_release_text_locked() RETURNS trigger AS $fn$
BEGIN
  IF OLD.status IN ('approved','published') THEN
    RAISE EXCEPTION 'TEXT LOCKED: approved text is immutable — insert a NEW version row (version + 1) instead';
  END IF;
  RETURN NEW;
END;
$fn$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_release_text_locked ON "release";
CREATE TRIGGER trg_release_text_locked
BEFORE UPDATE OF headline, subheadline, dateline, body_md, quote_text, quote_attribution,
                 boilerplate, about_text, contact_block, final_text, final_text_sha256, version
ON "release" FOR EACH ROW EXECUTE FUNCTION fn_release_text_locked();

-- (d) DISTRIBUTION: live approval row + channel scope + tier order.
CREATE OR REPLACE FUNCTION fn_distribution_gate() RETURNS trigger AS $fn$
BEGIN
  IF NOT EXISTS (
    SELECT 1
      FROM release_approval a
      JOIN "release" r ON r.id = a.release_id
     WHERE a.id              = NEW.approval_id
       AND a.release_id      = NEW.release_id
       AND a.release_version = r.version
       AND a.final_text_sha256 = r.final_text_sha256
       AND r.status IN ('approved','published')
  ) THEN
    RAISE EXCEPTION 'APPROVAL GATE: distribution requires an approval row matching the release current version + final_text_sha256';
  END IF;

  IF NEW.channel <> 'paid_wire' AND NOT EXISTS (
    SELECT 1 FROM release_approval a
     WHERE a.id = NEW.approval_id
       AND ( (NEW.channel IN ('own_newsroom','owned_channel') AND a.approved_free)
          OR (NEW.channel = 'local_outlet' AND a.approved_local)
          OR (NEW.channel = 'multicast'  AND a.approved_multicast) )
  ) THEN
    RAISE EXCEPTION 'SCOPE GATE: approval row does not grant this channel';
  END IF;

  IF NEW.channel = 'local_outlet' AND NOT EXISTS (
    SELECT 1 FROM distribution_log d
     WHERE d.release_id = NEW.release_id AND d.tier = 1 AND d.result = 'sent'
  ) THEN
    RAISE EXCEPTION 'TIER ORDER: local_outlet (tier 2) needs a sent tier-1 free row for this release first';
  END IF;

  IF NEW.channel = 'multicast' AND NOT EXISTS (
    SELECT 1 FROM distribution_log d
     WHERE d.release_id = NEW.release_id AND d.tier = 2 AND d.result = 'sent'
  ) THEN
    RAISE EXCEPTION 'TIER ORDER: multicast (tier 3) needs a sent tier-2 local_outlet row for this release first';
  END IF;

  IF NEW.channel = 'paid_wire' AND NOT EXISTS (
    SELECT 1 FROM release_approval a WHERE a.id = NEW.approval_id AND a.approved_paid_wire
  ) THEN
    RAISE EXCEPTION 'PAID WIRE: explicit per-release approved_paid_wire = 1 is required, and no spend in phase 1';
  END IF;

  RETURN NEW;
END;
$fn$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_distribution_gate ON distribution_log;
CREATE TRIGGER trg_distribution_gate BEFORE INSERT ON distribution_log FOR EACH ROW EXECUTE FUNCTION fn_distribution_gate();

-- (e) BOILERPLATE RULE: the full business name must appear in the boilerplate copy.
CREATE OR REPLACE FUNCTION fn_release_boilerplate_rule() RETURNS trigger AS $fn$
BEGIN
  IF NOT EXISTS (
    SELECT 1 FROM newsroom n
     WHERE n.id = NEW.newsroom_id
       AND position(n.business_name in NEW.boilerplate) > 0
  ) THEN
    RAISE EXCEPTION 'BOILERPLATE RULE: boilerplate must contain the newsroom business_name in full';
  END IF;
  RETURN NEW;
END;
$fn$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_release_boilerplate_rule ON "release";
CREATE TRIGGER trg_release_boilerplate_rule BEFORE INSERT ON "release" FOR EACH ROW EXECUTE FUNCTION fn_release_boilerplate_rule();

-- ---------------------------------------------------------------------------
-- Seed: ZaarHub newsroom row + release #1 draft (UNAPPROVED).
-- ---------------------------------------------------------------------------
INSERT INTO newsroom (slug, business_name, domain, base_url, newsroom_path,
                      press_contact_name, press_contact_email, press_contact_url,
                      press_contact_note, about_text, boilerplate, owner_profile)
VALUES ('zaarhub','ZaarHub','zaarhub.com','https://zaarhub.com','/newsroom/',
        'ZaarHub media desk','support@zaarhub.com','https://zaarhub.com/',
        'Contact ZaarHub',
        'ZaarHub runs one business directory per city and a city newsletter for each market. Businesses list in the local directory; readers find local businesses, city news and local deals.',
        'About ZaarHub

ZaarHub is a local media and business directory company. It operates city business directories and city newsletters across Florida, including Apopka, Boca Raton, Hollywood, Lake Nona, Palm Bay, Palm Coast, Pompano Beach, St. Cloud, St. Petersburg and Winter Garden. ZaarHub is at https://zaarhub.com.',
        'zaarhub-ceo')
ON CONFLICT (slug) DO NOTHING;

INSERT INTO "release" (newsroom_id, slug, version, status, brief_json, headline,
                       subheadline, dateline, body_md, quote_text, quote_attribution,
                       boilerplate, about_text, contact_block, final_text,
                       final_text_sha256, drafted_by, created_at, updated_at)
SELECT id, 'zaarhub-city-directories-florida', 1, 'draft', $brief${"business": "ZaarHub", "brief": {"who": "ZaarHub", "what": "ZaarHub operates local business directories in ten Florida cities", "when": "2026-12-26", "where": "[NEED: city of record for the dateline]", "why": "Readers find local businesses, city news and local deals in each market.", "details": ["Apopka, Boca Raton, Hollywood, Lake Nona, Palm Bay, Palm Coast, Pompano Beach, St. Cloud, St. Petersburg and Winter Garden"], "quote": {"text": "", "attribution": ""}, "boilerplate": "About ZaarHub\n\nZaarHub is a local media and business directory company. It operates city business directories and city newsletters across Florida, including Apopka, Boca Raton, Hollywood, Lake Nona, Palm Bay, Palm Coast, Pompano Beach, St. Cloud, St. Petersburg and Winter Garden. ZaarHub is at https://zaarhub.com.", "about": "ZaarHub runs one business directory per city and a city newsletter for each market. Businesses list in the local directory; readers find local businesses, city news and local deals.", "contact": "ZaarHub media desk, support@zaarhub.com", "urls": ["https://zaarhub.com/"]}}$brief$,
       $hl$ZaarHub operates local business directories in ten Florida cities$hl$,
       $sub$The directory company runs one city directory per market, paired with a city newsletter.$sub$,
       $dl$[NEED: city of record for the dateline — ZaarHub's registered city/state]$dl$,
       $body$ZaarHub operates local business directories in ten Florida cities: Apopka, Boca Raton, Hollywood, Lake Nona, Palm Bay, Palm Coast, Pompano Beach, St. Cloud, St. Petersburg and Winter Garden.

Each city has its own directory at https://zaarhub.com/<city> and its own city newsletter. Businesses are listed in the city directory and readers can search the directory for local businesses.

[NEED: founding date, company history, subscriber/business counts confirmed by David]$body$,
       '', '',
       $boil$About ZaarHub

ZaarHub is a local media and business directory company. It operates city business directories and city newsletters across Florida, including Apopka, Boca Raton, Hollywood, Lake Nona, Palm Bay, Palm Coast, Pompano Beach, St. Cloud, St. Petersburg and Winter Garden. ZaarHub is at https://zaarhub.com.$boil$,
       'ZaarHub runs one business directory per city and a city newsletter for each market. Businesses list in the local directory; readers find local businesses, city news and local deals.',
       'ZaarHub media desk, support@zaarhub.com',
       $final$HEADLINE: ZaarHub operates local business directories in ten Florida cities
SUBHEADLINE: The directory company runs one city directory per market, paired with a city newsletter.
DATELINE: [NEED: city of record for the dateline — ZaarHub's registered city/state]
BODY:
ZaarHub operates local business directories in ten Florida cities: Apopka, Boca Raton, Hollywood, Lake Nona, Palm Bay, Palm Coast, Pompano Beach, St. Cloud, St. Petersburg and Winter Garden.

Each city has its own directory at https://zaarhub.com/<city> and its own city newsletter. Businesses are listed in the city directory and readers can search the directory for local businesses.

[NEED: founding date, company history, subscriber/business counts confirmed by David]
QUOTE: 
QUOTE ATTRIBUTION: 
BOILERPLATE:
About ZaarHub

ZaarHub is a local media and business directory company. It operates city business directories and city newsletters across Florida, including Apopka, Boca Raton, Hollywood, Lake Nona, Palm Bay, Palm Coast, Pompano Beach, St. Cloud, St. Petersburg and Winter Garden. ZaarHub is at https://zaarhub.com.
ABOUT:
ZaarHub runs one business directory per city and a city newsletter for each market. Businesses list in the local directory; readers find local businesses, city news and local deals.
CONTACT:
ZaarHub media desk, support@zaarhub.com$final$,
       'cbc72ebbb825e076b72756366637e50a84c8daf2c0f4ccffa815568f9f08dfce', 'claude', '2026-12-26T04:15:00Z', '2026-12-26T04:15:00Z'
FROM newsroom WHERE slug = 'zaarhub'
ON CONFLICT (newsroom_id, slug, version) DO NOTHING;
