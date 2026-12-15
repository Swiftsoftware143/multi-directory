-- 224 — per-account Legal Library (David fleet standard 2026-12-15, bus seq 6104).
--
-- Store once / inherit / per-item override. Multi-Directory's "account" is a DIRECTORY
-- (a city): each directory stores its privacy policy, terms of service and listing rules
-- ONCE. A business listing inherits the directory default and may carry a per-item
-- override; editing the default updates every item still pointing at it. No copy of an
-- account default is ever written into an item row.
--
-- doc_key is a free text key (not an enum) so a new doc kind needs no schema migration.
-- The three MD kinds are `privacy_policy`, `terms_of_service`, `listing_rules`; they map to
-- the shared-page slugs `privacy`, `terms`, `listing-rules` respectively.
--
-- Directory-scoped table: isolated by account_id (directory) in the handlers, matching the
-- other directory-scoped tables (businesses, deals, …) which migration 221 leaves OUT of the
-- tenant_id RLS set on purpose. No tenant_id column, so no RLS here.

CREATE TABLE IF NOT EXISTS public.legal_documents (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    account_id uuid NOT NULL REFERENCES public.directories(id) ON DELETE CASCADE,
    doc_key    text NOT NULL,
    title      text NOT NULL,
    body       text NOT NULL DEFAULT '',
    ack_line   text,
    version    integer NOT NULL DEFAULT 1,
    updated_by uuid,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT legal_documents_account_doc_key UNIQUE (account_id, doc_key)
);

CREATE INDEX IF NOT EXISTS idx_legal_documents_account ON public.legal_documents(account_id);

COMMENT ON TABLE public.legal_documents IS
    'Per-directory legal library (fleet standard 2026-12-15). Keyed by (account_id, doc_key); '
    'business listings inherit a directory default and may carry a per-item override body.';

-- Item-level override: a business listing may override the directory listing_rules default.
-- NULL = inherit the directory default (and the brand default beneath it).
ALTER TABLE public.businesses
    ADD COLUMN IF NOT EXISTS listing_rules_override text;
