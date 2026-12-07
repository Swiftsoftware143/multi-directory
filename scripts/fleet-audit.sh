#!/usr/bin/env bash
# fleet-audit.sh — run the read-only architecture audit pack (fleet ARCHITECTURE.md v1).
#
#   DATABASE_URL=postgres://... scripts/fleet-audit.sh        # or pass as $1
#
# Exit 0 = every check PASS/INFO/N-A.  Exit 1 = at least one FAIL.
# Read-only: fleet_audit.sql creates only a TEMP table; this wrapper writes nothing.
# Wire into CI and the nightly watchdog; it is safe to run against the live DB.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DB_URL="${1:-${DATABASE_URL:-}}"
MIG_DIR="$ROOT/src/migrations"

if [ -z "$DB_URL" ]; then
    echo "fleet-audit: DATABASE_URL is not set" >&2
    exit 2
fi
if ! command -v psql >/dev/null 2>&1; then
    echo "fleet-audit: psql not installed" >&2
    exit 2
fi

fails=0

# --- 1. schema/security pack -------------------------------------------------
psql "$DB_URL" -q -f "$ROOT/fleet_audit.sql" || fails=$((fails + 1))

# --- 2. migration ledger vs files on disk ------------------------------------
# A filename-only ledger cannot detect an edited file; it CAN detect a phantom
# row (a filename recorded as applied whose file no longer exists) and an
# unapplied file. Both are FAIL: the ledger must describe the tree it ships with.
if [ -d "$MIG_DIR" ] && psql "$DB_URL" -tAc "select to_regclass('public._migrations')" | grep -q _migrations; then
    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' EXIT
    ( cd "$MIG_DIR" && ls -1 *.sql 2>/dev/null | sort ) > "$tmp/files"
    psql "$DB_URL" -tAc "select filename from _migrations order by 1" | sed '/^$/d' > "$tmp/ledger"

    phantom=$(comm -13 "$tmp/files" "$tmp/ledger" | wc -l)
    unapplied=$(comm -23 "$tmp/files" "$tmp/ledger" | wc -l)
    files_n=$(wc -l < "$tmp/files")
    ledger_n=$(wc -l < "$tmp/ledger")

    if [ "$unapplied" -gt 0 ]; then
        echo "R14 | ledger_vs_files | FAIL | $unapplied migration file(s) on disk are not in the ledger: $(comm -23 "$tmp/files" "$tmp/ledger" | head -5 | tr '\n' ' ')"
        fails=$((fails + 1))
    else
        echo "R14 | ledger_vs_files | PASS | every one of $files_n file(s) on disk is recorded as applied"
    fi
    if [ "$phantom" -gt 0 ]; then
        echo "R14 | ledger_phantom_rows | FAIL | $phantom ledger row(s) name a file that does not exist ($ledger_n ledger vs $files_n files): $(comm -13 "$tmp/files" "$tmp/ledger" | head -5 | tr '\n' ' ')"
        fails=$((fails + 1))
    else
        echo "R14 | ledger_phantom_rows | PASS | no ledger row names a missing file"
    fi
else
    echo "R14 | ledger_vs_files | N/A | no _migrations table or no src/migrations in this tree"
fi

if [ "$fails" -gt 0 ]; then
    echo "FLEET AUDIT: $fails FAILING check group(s)" >&2
    exit 1
fi
echo "FLEET AUDIT: PASS"
