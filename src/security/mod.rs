//! At-rest protection for secrets the app must be able to REPLAY (BYOK credentials).
pub mod provider_key_crypto;

// Default-deny routing (kanban t_8bfbbf7f): the committed allowlist of routes that may answer a
// caller with no credential. Everything else is private.
pub mod route_policy;

// Email-address syntax check shared by every boundary that writes a login identity
// (`users.email`, `visitor_accounts.email`).
pub mod email_addr;

// Credential verification that answers "invalid credentials" — never a 500 — when the STORED hash
// cannot be parsed (measured live 2026-10-30: a damaged row answered 500 at the login endpoint).
pub mod password_check;

// Guard: a super_admin password_hash must carry THIS app's argon2 parameters (m=19456,t=2,p=1);
// a foreign set proves an out-of-tree script/psql re-pointed the fleet credential (measured live
// 2026-12-11 23:01:45Z). Boot gate + 30 s background alert.
pub mod password_guard;

// In-memory sliding-window rate limiting for the public auth + write surfaces (login brute-force
// and form spam). Applied as route_layer on the specific public routes, not globally.
pub mod rate_limit;
