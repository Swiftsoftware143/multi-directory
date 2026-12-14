-- 222_signup_set_password.sql — single-use "set your password" link for signups/joins.
--
-- David's sign-up rule (2026-12-14): every public join — customer, business (listings),
-- supplier, and operator-sent invites — collects name + email (+ business/company where
-- relevant) and NO password. The server creates the account without a usable credential and
-- emails a SINGLE-USE "set your password" link. A password is never emailed, and an address
-- is never a usable login until its owner proves receipt of mail by using the link.
--
-- This table is the token store for that link. A token points at EITHER a `users` row (the
-- operator-style account) or a `visitor_accounts` row (every public join), so the one shared
-- door (`POST /api/v1/auth/set-password`) serves both kinds of account. `email` is denormalised
-- for audit: the token always records the address it was minted for.

CREATE TABLE IF NOT EXISTS public.set_password_tokens (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    email text NOT NULL,
    user_id uuid,
    visitor_account_id uuid,
    token text NOT NULL,
    expires_at timestamp with time zone NOT NULL,
    used boolean DEFAULT false NOT NULL,
    used_at timestamp with time zone,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT set_password_tokens_pkey PRIMARY KEY (id),
    -- Exactly ONE account reference: a token sets the password on one row, never both.
    CONSTRAINT set_password_tokens_account_check
        CHECK ((user_id IS NOT NULL) <> (visitor_account_id IS NOT NULL))
);

CREATE UNIQUE INDEX IF NOT EXISTS set_password_tokens_token_key
    ON public.set_password_tokens (token);
CREATE INDEX IF NOT EXISTS idx_set_password_tokens_visitor
    ON public.set_password_tokens (visitor_account_id);
CREATE INDEX IF NOT EXISTS idx_set_password_tokens_user
    ON public.set_password_tokens (user_id);
