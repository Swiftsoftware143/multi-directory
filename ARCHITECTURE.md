# Multi-Directory — per-app architecture notes

**The authoritative source of truth is the fleet standard: `/opt/swift/docs/ARCHITECTURE.md`**
(version v1, 2026-12-07). That file governs how *every* app houses data, integrates, and secures
itself. Do not re-derive its rules here. This file records only what is **specific to
Multi-Directory** and where it currently stands against the fleet standard's rollout phases.

## Identity & deployment facts

| Fact | Value |
|------|-------|
| Repo | `/opt/swift/apps/multi-directory` |
| Binary | `multidirectory` (Rust / axum 0.7) |
| Runtime | Docker container `multidirectory`, `/app/multidirectory`, binds `127.0.0.1:8089` behind nginx |
| DB | `postgres://…@localhost:5432/multi_directory` |
| Deploy | `md-record-build.sh <sha> --deploy` (build + swap + parity + provenance). In-place `build+restart` is refused; `md-provenance-gate.sh` gates restart. |
| Build gate | `cargo fmt` → `cargo check` → `cargo clippy -- -D warnings` → `cargo test` → one release build |

## Two identity tables (read the fleet standard S1/S2, then this)

Multi-Directory mints **two** session shapes, and any principal check must answer for both or it
401s every visitor:

- `users` — staff / directory operators / business owners. `sub = users.id`.
- `visitor_accounts` — portal shoppers (business portal + public sign-in). `sub = visitor_accounts.id`,
  `tid = nil`, `role = "visitor"`.

One boundary: `routes::auth_guard` (route_layer on the whole app). `operator_guard` / `tenant_guard`
/ `cron_guard` sit behind it. Handlers read claims; `tenant_scope.rs` holds the directory/business
scope guards (`assert_directory_admin`, `can_admin_directory`, `caller_tenant`).

## Security modules (in `src/security/`)

- `provider_key_crypto.rs` — AES-256 at-rest encryption for BYOK credentials (`enc:v1:` prefix,
  master key in `PROVIDER_KEY_ENC_SECRET`, never in the DB; fail-closed).
- `route_policy.rs` — default-deny allowlist of routes a credential-less caller may hit.
- `email_addr.rs` — shared email syntax check at every login-identity write.
- `password_check.rs` — "invalid credentials", never a 500, on an unparseable stored hash.
- `rate_limit.rs` — in-memory sliding-window limiter (added 2026-12-07, fleet S8). TIGHT
  (10/5min/IP) on the auth routes; LOOSE (30/60s/IP) on the anonymous form submits.

## Host-based tenant resolution

`seo_canonical.rs` — one brand host per directory (from `networks.root_domain`), canonicalised
absolutely to it, fail-safe `noindex` on the factory host (`directory.mcontrol.fyi`).

## Where this app sits vs. the fleet rollout

Multi-Directory is **Phase 5 in the fleet standard = "audit pack only"**. Concretely, today:

- ✅ Rate limiting on public ingress (S8, partial) — added 2026-12-07.
- ✅ Credential encryption at rest (S5, partial — existing `enc:v1` pattern predates the
  standard's envelope/key_version; see `provider_key_crypto.rs`).
- ✅ App-level tenant predicates (`WHERE tenant_id = $1`) everywhere.
- ❌ RLS `FORCE` + non-owner role (S/D4) — not yet applied here; that is Phase 5 work.
- ❌ Outbox `delivery_job` for cross-app sends (D3) — CoreSwift pushes still fire-and-forget
  `tokio::spawn` from the request path. Same Phase 5 gap.
- ❌ Versioned immutable definitions (D2) — `directory_surveys.questions` is JSONB but publishes
  in place; `survey_responses` binds `survey_id`, not a version. **Deferred** — the fleet standard
  says "leave working rigid tables alone" and sequences directory as Phase 5; do not backfill a
  versioning refactor here ahead of that.

## Golden rules carried over (still true)

- One build at a time; `CARGO_BUILD_JOBS=1`.
- No `.unwrap()`/`.expect()` in production paths.
- Migrations are numbered, forward-only, additive, idempotent, applied once.
- Commit + push per item; deploy once at the end of a software's work; prove the deploy against
  the running binary, never mtime.
