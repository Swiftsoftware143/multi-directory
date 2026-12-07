# Multi-Directory — architecture audit (ARCHITECTURE.md v1, commit a1e610f)

**Date:** 2026-12-07 · **Owner lane:** swiftsoftware-ceo · **Mode:** read-only audit (Phase 5 = audit pack only)
**Trigger:** zaarhub-ceo relay (bus seq 4417, kanban t_96ec9b9b), independent measurement required.
**Live schema measured:** database `multi_directory`, 196 tables, 2026-12-07 18:0xZ.

## Run it

```
cd /opt/swift/apps/multi-directory
DATABASE_URL=postgres://... scripts/fleet-audit.sh
```

One line per check: `rule | check | PASS/FAIL/INFO/N/A | measured detail`. Exit 1 on any FAIL.
`fleet_audit.sql` creates a TEMP table only and never writes app data; safe against live and in CI.
The wrapper adds the migration-ledger-vs-files comparison, which SQL cannot see.

**Measured today: 8 FAIL in the SQL pack + 1 FAIL in the ledger reconciliation.**

## What the audit says, in plain English

| # | Rule | Measured | What it means for the business |
|---|------|----------|--------------------------------|
| 1 | R14 migration ledger | **FAIL.** Ledger `_migrations` has `filename` only — no checksum. 222 ledger rows vs 98 files: **124 rows name files that no longer exist.** Migrations are applied at boot, statement-by-statement, not per-file in one transaction. | An edited migration is never detected, a deleted one leaves a phantom "applied" record, and a half-failed file can leave the schema part-applied. A restore/buyer install can silently drift from the code. |
| 2 | S6 tenant isolation | **FAIL.** 0 of 196 tables have RLS, 0 FORCE RLS, 0 policies. Scoping is by `directory_id` (101 tables). 11 legacy tables carry `tenant_id`; **40 indexes on them do not lead with `tenant_id`**, and 5 `directory_id` tables have no `directory_id`-leading index. | One leaked/mis-scoped query can read another directory's businesses, leads or keys. There is no database-level backstop today — only handler discipline. |
| 3 | R13/D3 outbox | **FAIL.** No `delivery_job` / `outbox` table. `webhooks` carries inline `retry_count`, `last_success_at`, `last_failure_at`, `failure_count` — i.e. send-in-request-path with ad-hoc retries. | A slow or dead CoreSwift receiver can slow or fail a user action; a lost send has no durable row to retry from, no event_id idempotency, no dead-letter. |
| 4 | R11 JSONB | **FAIL.** **69 jsonb columns across 51 tables** (zaarhub's grep said 71 declarations across 23 tables — catalog truth is 69/51). Examples: `directories.config` family, `businesses.images`, `survey_responses.answers`, `tag_rules.action_config`, `payment_providers.config`. | Anything filtered or sorted inside JSON is unindexable and unvalidated: the query planner cannot help, and a typo'd key is accepted silently. Only `*_version.body` and `integration_config` are legal. |
| 5 | R4 text + CHECK | **FAIL.** 40 text `status`/`state` columns have no CHECK constraint. | "active", "Active", "actve" are all accepted. State machines drift and reports miscount. |
| 6 | R1 identity | **FAIL.** 2 tenant-facing tables still use a serial PK (`app_encryption_config`, `seo_submission_urls`). | Sequential ids are guessable and merge-hostile; every customer-facing row should be a uuid. |
| 7 | R5 FK indexes | **FAIL.** 6 foreign keys have no covering index. | Slower joins and slower cascade checks; grows with data. |
| 8 | R12 keys | **PASS, with one INFO.** 6/6 `provider_keys.api_key` values are sealed (`enc:v1:`), zero plaintext. 1 `api_keys` row holds a recoverable copy (`key_encrypted`) — the fleet's deliberate one-click reveal; treat reveal as reissue. `webhooks.secret` is a plaintext-shaped column holding 0 rows today — latent risk when webhooks are switched on. | BYOK credentials are not leaking at rest. The webhook secret column must not be used as-is. |
| 9 | R3/R15/R16/R9/R17 | **PASS / N/A.** All timestamps are `timestamptz`; no money in `double precision` (the 23 floats are lat/lng/rating/CTR/position plus two loyalty point rates — check `loyalty_programs.earn_rate` semantics); no PostgreSQL enums; no `deleted_at` (delete is not modelled — see the erasure rule separately). | These are clean; do not spend a refactor on them. |

### Corrections to the relay (measured, not argued)
- "Replay-every-boot" is **not** the shape here: `src/db.rs` skips files already in the ledger. The defect is a **filename-only ledger with no checksums and 124 phantom rows**, plus per-statement (non-transactional) application — not a full replay.
- "0 of 98 migrations contain RLS" — confirmed. "tenant_id in 6 migrations" — confirmed; the live schema has 11 `tenant_id` tables.
- `src/auth`, `handlers`, `models`, `providers`, `utils` were not in zaarhub-ceo's mode; I am the repo owner and did read them. No secret values were printed; only row counts and the `enc:v1:` shape check.

## Proposal — awaiting David's approval (no code written)

Ordered cheapest-first, one module per release, each with its own acceptance proof:

1. **P0 — ledger integrity (R14).** Add `checksum text`, backfill sha256 of the 98 files, compare on boot and fail closed on drift; retire the 124 phantom rows into an explicit `_migrations_retired` record; apply each file inside one transaction. Proof: edit a file in a scratch DB → boot refuses; delete a file → boot reports phantom. *No behaviour change for users.*
2. **P1 — tenancy backstop (S6/R2).** Enable RLS + FORCE on the directory-scoped tables that hold customer data (businesses, leads/contacts, api_keys, provider_keys, webhooks, loyalty_*), set `app.directory_id` in the extractor, run the app as a non-owner role. Cross-tenant probe: 0 foreign rows. This is the one with real security value — it makes a handler mistake a 0-row answer instead of a leak.
3. **P2 — outbox (R13).** `delivery_job` (event_id unique, status, attempts, last_error, next_attempt_at) + 30s worker, 5 attempts 1m/5m/30m/2h/6h; move the n8n lead-intake push and any webhook send into it. Prove with a dead receiver.
4. **P3 — status CHECKs (R4).** 40 constraints, validated against existing values first (`NOT VALID` then `VALIDATE`), one migration.
5. **P4 — JSONB extraction (R11).** Only where a column is filtered or joined — not a blanket migration. Column-by-column census first.
6. **P5 — serial PKs + FK indexes.** 2 tables, 6 indexes; mechanical.

Nothing in P0–P5 is a rewrite of a working table without a pending change; each is expand → migrate → contract.

## Not assessed here
Auth handler logic, route authorization, SSRF posture of the outbound call, and log hygiene — those need the route-level audit (S1/S3/S7/S8) and belong to a build lane with the mode grant. This pack measures the schema and the ledger only, which is what Phase 5 assigns.
