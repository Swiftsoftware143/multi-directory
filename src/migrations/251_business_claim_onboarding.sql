-- 251_business_claim_onboarding.sql — business sign-up becomes a claim flow.
--
-- The business portal register form now collects the owner's name, the business name, a
-- business-only email, the website, and the directory slug — and takes NO password (the owner
-- gets a one-time "set your password" link by email instead). The website is the ownership key:
-- when it matches a listing the claim is auto-accepted, otherwise the sign-up waits for a human
-- to approve it in the admin panel.
--
-- These two columns carry the business identity on the user row so the pending-approval queue
-- can render "who is claiming what" without a join back to a listing that may not exist yet.
ALTER TABLE public.users
    ADD COLUMN IF NOT EXISTS business_name character varying(255),
    ADD COLUMN IF NOT EXISTS website character varying(500);
