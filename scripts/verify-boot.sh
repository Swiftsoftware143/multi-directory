#!/usr/bin/env bash
# Boot the app for `hermes verify` (detect -> build -> test -> boot -> readiness).
#
# `hermes verify` starts a SECOND copy of this app, and on this box that must never mean:
#   1. binding the live container's port, or
#   2. pointing at the live database.
# So the verifier boots on the recipe's port (8000) against a scratch database, which the app's own
# install path (src/migrations/000_baseline_live_schema.sql) builds from nothing — proven by
# scripts/verify-baseline-fromzero.sh (`RESULT: PASS`).
set -uo pipefail

SCRATCH_DB="${VERIFY_SCRATCH_DB:-md_verify_scratch}"
# kanban t_dd1da2d2: the app role (DATABASE_URL) cannot `createdb` and the `-U swift` owner
# clients below need the OWNER's password, so read the owner URL (MIGRATION_DATABASE_URL). The
# verifier boots the app as the owner against a scratch database — it proves boot+serve, not the
# live RLS posture (that is proven by scripts/arch/cross-tenant-rls-test.sh).
LIVE_URL="$(docker exec multidirectory printenv MIGRATION_DATABASE_URL 2>/dev/null || docker exec multidirectory printenv DATABASE_URL 2>/dev/null || true)"
if [ -z "$LIVE_URL" ]; then
  echo "verify-boot: could not read MIGRATION_DATABASE_URL (or DATABASE_URL) from the multidirectory container" >&2
  exit 1
fi

# Every postgres client below is BOUNDED (kanban t_eeb15239, follow-up to t_6c93f4c9): an unbounded
# `createdb`/`dropdb` waits on a held lock FOREVER — measured 2026-12-03, one spun 4 days 11 h and
# pinned the box's load at 19.6. lock_timeout fails a lock wait fast, statement_timeout caps the
# statement, and `timeout` kills the client itself even if the server ignores both.
PG_CEILING='-c lock_timeout=15s -c statement_timeout=600s'
PG_CLIENT_TIMEOUT="${VERIFY_PG_CLIENT_TIMEOUT:-900}"

# the password out of the live URL (percent-decoded). The old sed was syntactically invalid, so $PW
# was empty and every client ran without a password.
PW="$(printf '%s' "$LIVE_URL" | python3 -c 'import sys, urllib.parse as u; print(u.unquote(u.urlsplit(sys.argv[1]).password or ""))' "$LIVE_URL")"
[ -n "$PW" ] || { echo "verify-boot: the live DATABASE_URL carries no password" >&2; exit 1; }

# Two ceilings: the `timeout` INSIDE the container kills the actual client (killing `docker exec`
# alone leaves the container-side psql running — verified), and the outer one kills the CLI.
pg_client() { timeout "$PG_CLIENT_TIMEOUT" docker exec -i -e "PGOPTIONS=$PG_CEILING" -e PGPASSWORD="$PW" swift-postgres timeout "$PG_CLIENT_TIMEOUT" "$@"; }
psql_() { pg_client psql -U swift -d "$1" -At -c "$2"; }

# same host/user/password as the live app, a different database
psql_ postgres "SELECT 1 FROM pg_database WHERE datname='${SCRATCH_DB}'" | grep -q 1 \
  || pg_client createdb -U swift "${SCRATCH_DB}" \
  || { rc=$?; echo "verify-boot: could not create ${SCRATCH_DB} (rc=$rc) — not booting on a missing database" >&2; exit 1; }

export APP_HOST=127.0.0.1
export APP_PORT="${VERIFY_APP_PORT:-8000}"
export DATABASE_URL="${LIVE_URL%/*}/${SCRATCH_DB}"
# provider-key writes fail closed without it; the verifier writes no key, but the app warns loudly
export PROVIDER_KEY_ENC_SECRET="${PROVIDER_KEY_ENC_SECRET:-$(head -c 48 /dev/urandom | base64 | tr -d '\n')}"

exec cargo run
