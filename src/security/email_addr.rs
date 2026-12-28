//! Email-address syntax validation, in ONE place, at every boundary that writes a login identity.
//!
//! This app has **two** login-identity columns and **three** public signup routes:
//!   * `public.users.email` — `POST /api/v1/auth/register` (`auth::handlers::register`);
//!   * `public.visitor_accounts.email` — `POST /api/v1/b2b/register`
//!     (`handlers::b2b::b2b_register`), `POST /api/v1/visitor/register`
//!     (`handlers::portal::visitor_register`) and the authed business claim
//!     (`handlers::visitors::claim_business`).
//!
//! Before this module every one of those guards was `is_empty()` (the claim had no guard at all)
//! and the address was bound verbatim, so `{"email":"bad"}` minted a real account whose login is
//! not an address — permanently unreachable, because no welcome/credentials mail can ever be
//! delivered to it. Nothing normalised either, so `  A@B.co ` and `A@B.co` were two different rows
//! against `users_tenant_id_email_key UNIQUE(tenant_id, email)` /
//! `visitor_accounts_email_key UNIQUE(email)`. This module closes that class (kanban t_01f183b1,
//! the multi-directory arm of the census in t_4722a331; the reference implementation is
//! missedcallrespondr's `src/security/email_addr.rs`, proven end-to-end under t_54b1ffab).
//!
//! Deliberately **syntax only**: trimming and lowercasing are the normalisations this fleet already
//! ships, and nothing here tightens what an address may *mean*. Plus-aliases (`a+b@x.com`), dotted
//! locals (`a.b@x.com`) and IDN domains (`user@münchen.de`) stay valid. The mirror `CHECK`s on both
//! columns (`src/migrations/111_email_format_check.sql`) are deliberately LOOSER than this function
//! so the database can never refuse a value the application accepted.
//!
//! No `regex` crate in the dependency graph, and none is added: the checks are simple scans.

/// RFC 5321 forward-path limit — every real mailbox fits.
const MAX_ADDRESS_LEN: usize = 254;

/// Normalise an address for STORAGE and reject anything that is not syntactically an address.
///
/// Returns the trimmed, lowercased value the caller must persist and use in messages, or a
/// caller-safe reason (the handlers map it to `422`). Call this BEFORE any INSERT/UPDATE — never
/// after, and never let an unvalidated value reach the statement.
pub fn normalize(raw: &str) -> Result<String, String> {
    let value = raw.trim().to_lowercase();

    if value.is_empty() {
        return Err("email: is required".into());
    }
    if value.len() > MAX_ADDRESS_LEN {
        return Err(format!(
            "email: is longer than {MAX_ADDRESS_LEN} characters"
        ));
    }
    if value.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("email: must not contain whitespace or control characters".into());
    }

    let Some((local, domain)) = value.split_once('@') else {
        return Err("email: must look like name@example.com".into());
    };
    if domain.contains('@') {
        return Err("email: must contain exactly one @".into());
    }
    if local.is_empty() {
        return Err("email: is missing the part before @".into());
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return Err("email: has an empty dot-separated part before @".into());
    }
    if domain.is_empty() {
        return Err("email: is missing the domain after @".into());
    }
    if !domain.contains('.') {
        return Err("email: domain must contain a dot (e.g. example.com)".into());
    }
    if domain.starts_with('.') || domain.ends_with('.') || domain.split('.').any(|l| l.is_empty()) {
        return Err("email: domain has an empty dot-separated part".into());
    }

    // Shapes that pass every rule above but can never receive mail. A domain LABEL may not start or
    // end with a hyphen (RFC 1035 hostname syntax), a bracketed literal (`user@[1.2.3.4]`) is not a
    // name a provider will accept, and a quoted local part (`"ab"@x.com`) is a form nothing in this
    // fleet parses — the address would be stored verbatim and every message to it would bounce. Same
    // dead-account class this module exists to stop: `users.email` / `visitor_accounts.email` are the
    // ONLY addresses a login can ever be mailed to. Measured live 2026-10-30 before this guard:
    // `x@-.com` and `x@[1.2.3.4]` both answered 201 at `POST /api/v1/auth/register` here and minted a
    // real account. Ported from the proven WorkflowSwift fix (1940ad8, itself from FunnelSwift
    // 4701236); this app's copy is its own, never a shared file.
    for label in domain.split('.') {
        if label.starts_with('-') || label.ends_with('-') {
            return Err("email: a part of the domain starts or ends with a hyphen".into());
        }
    }
    if domain.contains('[') || domain.contains(']') {
        return Err("email: the domain must be a name, not a bracketed address".into());
    }
    if local.contains('"') {
        return Err("email: must not contain quote marks".into());
    }

    Ok(value)
}

/// The lookup key for an address a caller only needs to MATCH against a stored row
/// (`login`, `forgot-password`, `visitor_login`). Same trim+lowercase as [`normalize`], with no
/// failure arm: a malformed value simply matches nothing, so credential endpoints keep answering
/// their own "invalid credentials" / "if the email exists…" response instead of becoming an
/// account-existence oracle. Pair it with `WHERE lower(email) = $1` so rows stored before the
/// normalisation existed still resolve.
pub fn lookup_key(raw: &str) -> String {
    raw.trim().to_lowercase()
}

/// Shared consumer-mailbox domains a BUSINESS sign-up must refuse. A business owner proves they
/// belong to the company by signing up from the company's own domain (`david@acme.com`), never a
/// shared mailbox (`david@gmail.com`). Case-insensitive (the address is normalised first), and the
/// trailing root dot is dropped so `owner@acme.com.` compares equal.
const FREE_EMAIL_DOMAINS: &[&str] = &[
    "gmail.com",
    "googlemail.com",
    "yahoo.com",
    "ymail.com",
    "rocketmail.com",
    "hotmail.com",
    "outlook.com",
    "live.com",
    "msn.com",
    "aol.com",
    "icloud.com",
    "me.com",
    "mac.com",
    "protonmail.com",
    "proton.me",
    "mail.com",
    "gmx.com",
    "gmx.net",
    "yandex.com",
    "zoho.com",
    "fastmail.com",
    "tutanota.com",
    "tuta.io",
    "hey.com",
];

/// `true` when an address sits on a shared consumer-mailbox domain and therefore cannot be a
/// business email. A value with no `@` (or an empty domain) is `false` — the caller runs
/// [`normalize`] first, which has already refused those shapes.
pub fn is_free_email_domain(email: &str) -> bool {
    let domain = email
        .rsplit_once('@')
        .map(|(_, d)| d.trim().trim_end_matches('.').to_ascii_lowercase())
        .unwrap_or_default();
    !domain.is_empty() && FREE_EMAIL_DOMAINS.contains(&domain.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_the_literal_that_minted_the_dead_account() {
        assert_eq!(
            normalize("bad"),
            Err("email: must look like name@example.com".to_string())
        );
    }

    #[test]
    fn accepts_real_addresses_and_normalises_them() {
        assert_eq!(
            normalize("  Ada.Lovelace+trial@Example.COM  ").unwrap(),
            "ada.lovelace+trial@example.com"
        );
        assert_eq!(normalize("a@b.co").unwrap(), "a@b.co");
        // IDN domain, unicode local part, long-but-legal address.
        assert_eq!(normalize("User@München.DE").unwrap(), "user@münchen.de");
        assert!(normalize("öhn@example.com").is_ok());
        let long = format!("{}@example.com", "a".repeat(240));
        assert!(normalize(&long).is_ok());
    }

    #[test]
    fn plus_aliases_dots_and_subdomains_stay_valid() {
        for ok in [
            "a+b@x.com",
            "a.b.c@x.com",
            "user@mail.co.uk",
            "user@sub.domain.example.org",
            "user_1-2%3@x-y.com",
        ] {
            assert!(normalize(ok).is_ok(), "{ok} must stay valid");
        }
    }

    #[test]
    fn rejects_shapes_that_are_not_addresses() {
        for bad in [
            "",
            "   ",
            "bad",
            "@x.com",
            "user@",
            "user@nodot",
            "user@@x.com",
            "us er@x.com",
            "user@x .com",
            ".user@x.com",
            "user.@x.com",
            "us..er@x.com",
            "user@.x.com",
            "user@x..com",
            "user@x.com.",
            "user@x@y.com",
            // Measured live 2026-10-30: these four shapes minted a real account (201) here before
            // the guard, and none of them can ever receive the credentials mail.
            "user@-.com",
            "user@x-.com",
            "user@[1.2.3.4]",
            "\"ab\"@x.com",
        ] {
            assert!(normalize(bad).is_err(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn normalisation_is_idempotent() {
        let once = normalize("  Zed+1@Example.COM ").unwrap();
        assert_eq!(normalize(&once).unwrap(), once);
    }

    #[test]
    fn lookup_key_matches_what_normalize_stores() {
        assert_eq!(lookup_key("  Zaarhub@gmail.com "), "zaarhub@gmail.com");
        // A malformed value has no failure arm here — it just matches nothing.
        assert_eq!(lookup_key("bad"), "bad");
    }
}
