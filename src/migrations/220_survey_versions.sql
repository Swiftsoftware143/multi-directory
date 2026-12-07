-- 220: versioned questionnaire snapshots (fleet D2).
--
-- Today `directory_surveys.questions` is edited in place, so a marketer who rewrites a published
-- questionnaire silently detaches every historical `survey_responses` row from the questions the
-- respondent actually saw — the analytics lie, and the CoreSwift field mapping (once wired) would
-- translate old answers against new questions. This migration adds the versioned-snapshot shape the
-- fleet standard prescribes:
--
--   * `directory_survey_versions` — one immutable row per publish. The admin edits the mutable
--     `directory_surveys.questions` draft; publishing cuts a snapshot. Responses never read the
--     mutable row for their schema — they record which version they answered.
--   * `survey_responses.survey_version` — which snapshot the respondent saw. NULL = answered before
--     versioning existed (the synthetic version-0 snapshot below is the best available stand-in).
--
-- Historical rows get ONE synthetic version 0 snapshot (read-only), per the fleet standard:
-- "historical rows without a version (give them one synthetic version 0 snapshot, read-only)".
--
-- Idempotent, forward-only, additive.

CREATE TABLE IF NOT EXISTS directory_survey_versions (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    survey_id    uuid NOT NULL REFERENCES directory_surveys(id) ON DELETE CASCADE,
    version      integer NOT NULL,
    questions    jsonb NOT NULL,
    published_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (survey_id, version)
);

CREATE INDEX IF NOT EXISTS idx_survey_versions_survey
    ON directory_survey_versions (survey_id);

ALTER TABLE survey_responses
    ADD COLUMN IF NOT EXISTS survey_version integer;

COMMENT ON TABLE directory_survey_versions IS
    'Immutable published snapshots of a questionnaire (fleet D2). version increments per publish; the mutable draft stays in directory_surveys.questions.';
COMMENT ON COLUMN survey_responses.survey_version IS
    'Which directory_survey_versions.version the respondent answered. NULL = pre-versioning (see the synthetic version-0 snapshot).';

-- One synthetic version-0 snapshot per already-published questionnaire, so the historical
-- responses (survey_version NULL) have a questions shape to resolve against. Read-only.
INSERT INTO directory_survey_versions (survey_id, version, questions, published_at)
SELECT id, 0, questions, COALESCE(published_at, now())
FROM directory_surveys
WHERE status = 'published'
ON CONFLICT (survey_id, version) DO NOTHING;
