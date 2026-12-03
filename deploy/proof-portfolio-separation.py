#!/usr/bin/env python3
"""Prove portfolio/customer separation on multi-directory — the account side.

The card (kanban t_9479f495): the owner's own companies are `directories` rows. Giving one of them
an account of its own necessarily creates a `tenants` row, and a customer list that excludes only
the platform tenant (`WHERE t.id <> <platform>`) would hand that company straight back into the
Customers list. `tenants.is_portfolio` is the marker; the customer list filters on it server-side
and `?include_portfolio=1` is the explicit, badged ask for those rows.

WHAT THIS PROVES (all through the app's own HTTP API):
  1. a company is minted an account by the ONE idempotent door, and the account carries
     is_portfolio = true (never a plain tenant);
  2. pressing the door a second time mints nothing and reports the same account;
  3. the CUSTOMER list excludes that account by default, and the customer count does not move;
  4. `?include_portfolio=1` returns it, badged is_portfolio = true;
  5. Open (impersonation) on that company lands in the COMPANY's account (token tid = its own);
  6. the portfolio half of the list resolves the company to that account (has_account = true);
  7. the door refuses the cases it must: no token, unknown company, short password, taken email,
     and a company that already belongs to a customer.

RUN IT ON A COPY OF THE LIVE DB, NEVER ON LIVE. Every postgres client in this runbook is BOUNDED
(kanban t_eeb15239): an unbounded `createdb`/`dropdb` waits on a held lock FOREVER — measured
2026-12-03, one spun 4 days 11 h and pinned the box's load at 19.6.

    export PGOPTIONS="-c lock_timeout=15s -c statement_timeout=600s"
    timeout 1800 bash -c 'createdb md_probe_x && pg_dump "$LIVE" | psql md_probe_x'
    DATABASE_URL=...md_probe_x APP_PORT=8110 ./target/release/multidirectory &
    python3 deploy/proof-portfolio-separation.py --base-url http://127.0.0.1:8110 \
        --env-file /etc/swift/env/multi-directory.env --db-url "$PROBE_URL"

Exit 0 = every check passed. Exit 1 = a check failed (the failing line says which).
The probe account is named ZZPROBE so it is unmistakable test data and sweepable by name.
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import hmac
import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.request

RESULTS: list[tuple[bool, str]] = []


def check(ok: bool, label: str, detail: str = "") -> bool:
    RESULTS.append((ok, label))
    print(f"{'PASS' if ok else 'FAIL'}  {label}" + (f" — {detail}" if detail else ""))
    return ok


def b64(raw: bytes) -> bytes:
    return base64.urlsafe_b64encode(raw).rstrip(b"=")


def mint_token(jwt_secret: str, sub: str, tid: str, role: str = "super_admin") -> str:
    now = int(time.time())
    payload = {"sub": sub, "tid": tid, "role": role, "exp": now + 3600, "iat": now,
               "aud": None, "iss": None}
    h = b64(json.dumps({"alg": "HS256", "typ": "JWT"}, separators=(",", ":")).encode())
    p = b64(json.dumps(payload, separators=(",", ":")).encode())
    sig = b64(hmac.new(jwt_secret.encode(), h + b"." + p, hashlib.sha256).digest())
    return (h + b"." + p + b"." + sig).decode()


def jwt_claims(token: str) -> dict:
    part = token.split(".")[1]
    part += "=" * (-len(part) % 4)
    return json.loads(base64.urlsafe_b64decode(part))


def api(base: str, method: str, path: str, token: str | None, body=None) -> tuple[int, dict]:
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(base + path, data=data, method=method)
    if data is not None:
        req.add_header("Content-Type", "application/json")
    if token:
        req.add_header("Authorization", f"Bearer {token}")
    try:
        with urllib.request.urlopen(req, timeout=20) as r:
            raw = r.read()
            try:
                return r.status, json.loads(raw)
            except json.JSONDecodeError:
                return r.status, {"_raw": raw.decode("utf-8", "replace")}
    except urllib.error.HTTPError as e:
        raw = e.read()
        try:
            return e.code, json.loads(raw)
        except json.JSONDecodeError:
            return e.code, {"_raw": raw.decode("utf-8", "replace")}


def read_env(path: str) -> dict:
    out = {}
    with open(path) as fh:
        for line in fh:
            line = line.strip()
            if not line or line.startswith("#") or "=" not in line:
                continue
            k, v = line.split("=", 1)
            out[k.strip()] = v.strip()
    return out


PG_CEILING = "-c lock_timeout=15s -c statement_timeout=600s"


def pg_env() -> dict:
    """Environment for every psql this probe runs — the session is BOUNDED (kanban t_eeb15239).

    A probe that reads or writes the copy must finish or die: `lock_timeout` fails a lock wait fast
    (an unbounded client spun 4 days on 2026-12-03), `statement_timeout` caps the statement, and the
    subprocess `timeout` caps the client itself if the server ignores both. An operator-supplied
    PGOPTIONS is kept, with the ceiling appended last so it wins.
    """
    base = os.environ.get("PGOPTIONS", "").strip()
    return {**os.environ, "PGOPTIONS": f"{base} {PG_CEILING}".strip()}


def sql(db_url: str | None, statement: str) -> str | None:
    if not db_url:
        return None
    try:
        r = subprocess.run(["psql", db_url, "-tAc", statement], capture_output=True,
                           text=True, timeout=60, env=pg_env())
        if r.returncode != 0:
            return None
        return r.stdout.strip().splitlines()[0] if r.stdout.strip() else ""
    except Exception:  # noqa: BLE001
        return None


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--base-url", default="http://127.0.0.1:8110")
    ap.add_argument("--env-file", default="/etc/swift/env/multi-directory.env",
                    help="source of JWT_SECRET (the operator token is signed, never a password)")
    ap.add_argument("--db-url", default=None,
                    help="optional: the probe DB, for the row-level half (is_portfolio column)")
    ap.add_argument("--company-slug", default=None,
                    help="directory slug to give its account; default = first company with none")
    ap.add_argument("--email", default="zzprobe.t9479f495@example.com")
    ap.add_argument("--customer-email", default="zzprobe.customer.t9479f495@example.com")
    ap.add_argument("--buyer-email", default="zzprobe.buyer.t9479f495@example.com")
    ap.add_argument("--cust-email", default="zzprobe.cust.t9479f495@example.com")
    ap.add_argument("--prepare-copy", dest="prepare_copy", action="store_true", default=False,
                    help="DISPOSABLE COPY ONLY: manufacture the customer-owned company state so the "
                         "refusal arm can be exercised")
    ap.add_argument("--password", default="ZzProbe-Passw0rd-t9479f495")
    ap.add_argument("--seed-customer", dest="seed_customer", action="store_true", default=True,
                    help="register one real customer first so the exclusion is proved against a "
                         "non-empty list (probe DB only)")
    ap.add_argument("--no-seed-customer", dest="seed_customer", action="store_false")
    args = ap.parse_args()

    env = read_env(args.env_file)
    secret = env["JWT_SECRET"]
    system_tid = "00000000-0000-0000-0000-000000000001"
    operator_sub = (sql(args.db_url,
                        "SELECT id FROM users WHERE role='super_admin' AND tenant_id="
                        f"'{system_tid}' ORDER BY created_at LIMIT 1") or
                    "00000000-0000-0000-0000-000000000002")
    token = mint_token(secret, operator_sub, system_tid)

    base = args.base_url.rstrip("/")

    # ── baseline ───────────────────────────────────────────────────────────────
    st, before = api(base, "GET", "/api/v1/admin/tenants", token)
    if not check(st == 200 and isinstance(before, dict), "operator can read /admin/tenants", f"HTTP {st}"):
        return finish()
    customers_before = before.get("tenants") or []
    portfolio_before = before.get("portfolio") or []

    # ── make the list non-empty, so "excluded" is a MEANINGFUL claim ───────────
    # A customer list with nothing in it would let the exclusion pass by accident. Register one
    # real customer through the app's own door and prove THAT row is present.
    if args.seed_customer:
        st, reg = api(base, "POST", "/api/v1/auth/register", None,
                      {"name": "ZZPROBE Customer", "email": args.customer_email,
                       "password": args.password,
                       "tenant_name": "ZZPROBE Customer Co",
                       "tenant_slug": "zzprobe-customer-co"})
        seeded = st in (200, 201)
        if not seeded:
            print(f"SKIP  customer seeding refused (HTTP {st}: "
                  f"{str(reg.get('message') or reg)[:80]}) — already present?")
        st, before = api(base, "GET", "/api/v1/admin/tenants", token)
        customers_before = before.get("tenants") or []
        portfolio_before = before.get("portfolio") or []
    customer_ids = {t["id"] for t in customers_before}
    check(len(customers_before) > 0,
          "the customer list has at least one real customer to be excluded FROM",
          f"{len(customers_before)} customers")
    check(all(t.get("is_portfolio") is False for t in customers_before),
          "every customer row carries is_portfolio = false",
          f"{len(customers_before)} customers")

    empty = [p for p in portfolio_before
             if p.get("kind") == "directory" and not p.get("has_account")]
    company = None
    if args.company_slug:
        company = next((p for p in portfolio_before
                        if p.get("kind") == "directory" and p.get("slug") == args.company_slug), None)
    elif empty:
        company = empty[0]
    if not company:
        check(False, "found a company with no account to give one to")
        return finish()
    dir_id, dir_slug, dir_name = company["id"], company["slug"], company["name"]
    check(company.get("has_account") is False,
          f"company '{dir_name}' starts with no account of its own", dir_id)

    # ── the door: mint the company's OWN account ───────────────────────────────
    mint_body = {"owner_name": "ZZPROBE Owner", "owner_email": args.email,
                 "owner_password": args.password, "tenant_name": f"ZZPROBE {dir_name}"}
    st, mint = api(base, "POST", f"/api/v1/admin/portfolio/{dir_id}/account", token, mint_body)
    ok = check(st == 200 and mint.get("created") is True,
               "POST company account mints an account (created: true)", f"HTTP {st}")
    account_id = (mint.get("account") or {}).get("id")
    if not ok or not account_id:
        print(json.dumps(mint)[:400])
        return finish()
    check((mint.get("account") or {}).get("is_portfolio") is True,
          "the minted account carries is_portfolio = true (never a plain tenant)")
    check(mint.get("has_account") is True, "the door reports has_account = true")

    db_flag = sql(args.db_url, f"SELECT is_portfolio FROM tenants WHERE id='{account_id}'")
    if db_flag is not None:
        check(db_flag == "t", "row-level: tenants.is_portfolio is true for the minted account")
        linked = sql(args.db_url,
                     f"SELECT account_tenant_id FROM directories WHERE id='{dir_id}'")
        check(linked == account_id, "row-level: the company is linked to that account")

    # ── idempotency ────────────────────────────────────────────────────────────
    st, again = api(base, "POST", f"/api/v1/admin/portfolio/{dir_id}/account", token, mint_body)
    check(st == 200 and again.get("created") is False and
          (again.get("account") or {}).get("id") == account_id,
          "a second press mints nothing and reports the SAME account", f"HTTP {st}")

    # ── separation: the customer list ──────────────────────────────────────────
    st, after = api(base, "GET", "/api/v1/admin/tenants", token)
    customers_after = after.get("tenants") or []
    ids = {t["id"] for t in customers_after}
    check(account_id not in ids,
          "CUSTOMER list excludes the company's own account (the card's defect)",
          f"{len(customers_after)} customers")
    check(len(customers_after) == len(customers_before),
          "customer count did not move when the account was minted",
          f"{len(customers_before)} -> {len(customers_after)}")
    if customer_ids:
        still = customer_ids <= ids
        check(still, "the real customer(s) are STILL in the list — only the company account was "
                     "withheld", f"{len(ids & customer_ids)}/{len(customer_ids)} present")

    st, incl = api(base, "GET", "/api/v1/admin/tenants?include_portfolio=1", token)
    incl_rows = incl.get("tenants") or []
    row = next((t for t in incl_rows if t["id"] == account_id), None)
    check(row is not None, "?include_portfolio=1 returns the company's account")
    check(bool(row) and row.get("is_portfolio") is True,
          "the included row is BADGED is_portfolio = true (UI badges it)")

    # ── the portfolio half resolves the company to its own account ─────────────
    st, post = api(base, "GET", "/api/v1/admin/tenants", token)
    comp = next((p for p in (post.get("portfolio") or [])
                 if p.get("kind") == "directory" and p.get("id") == dir_id), None)
    check(bool(comp) and comp.get("account_id") == account_id and comp.get("has_account") is True,
          "the company now shows its OWN account (has_account true, account_id = minted)")

    # ── Open lands in the COMPANY's account, not the owner's ───────────────────
    st, imp = api(base, "POST", "/api/v1/admin/impersonate", token,
                  {"tenant_id": account_id})
    tok = imp.get("token") or (imp.get("data") or {}).get("token")
    check(st == 200 and bool(tok), "Open on the company returns a session", f"HTTP {st}")
    if tok:
        check(jwt_claims(tok).get("tid") == account_id,
              "the Open session is for the COMPANY's tenant (tid = its account)")

    # ── refusals ───────────────────────────────────────────────────────────────
    st, _ = api(base, "GET", "/api/v1/admin/tenants", None)
    check(st == 401, "no token is refused", f"HTTP {st}")

    st, _ = api(base, "POST", "/api/v1/admin/portfolio/11111111-1111-1111-1111-111111111111/account",
                token, mint_body)
    check(st == 404, "a company that does not exist is refused 404", f"HTTP {st}")

    other = next((p for p in (post.get("portfolio") or [])
                  if p.get("kind") == "directory" and not p.get("has_account")), None)
    if other:
        st, body = api(base, "POST", f"/api/v1/admin/portfolio/{other['id']}/account", token,
                       {"owner_name": "ZZPROBE Short", "owner_email": "zzprobe.short@example.com",
                        "owner_password": "short"})
        check(st == 422, "a too-short password is refused 422", f"HTTP {st}")

        st, body = api(base, "POST", f"/api/v1/admin/portfolio/{other['id']}/account", token,
                       {"owner_name": "ZZPROBE Dup", "owner_email": args.email,
                        "owner_password": args.password})
        check(st in (400, 409), "an email already used is refused (no second login)",
              f"HTTP {st}: {str(body.get('message') or body)[:80]}")

    # ── the CONTRAST: a real customer account IS listed, the company's is not ──
    # Without this, "excluded" could pass on an empty list or a broken query. The customer
    # registered at the top of this run is a `tenants` row with is_portfolio = false, and it
    # MUST appear — same table, same query, opposite outcome.
    if seeded_row := next((t for t in (after.get("tenants") or [])
                           if t.get("name") == "ZZPROBE Customer Co"), None):
        check(bool(customer_ids) and seeded_row["id"] in customer_ids,
              "a PLAIN tenant (the registered customer) IS in the Customers list",
              "is_portfolio=false")
    else:
        print("SKIP  contrast row — the seeded customer is not in this list")

    # ── a company that belongs to a CUSTOMER must be refused ───────────────────
    # Every live directory is owned by the platform admin, so this state cannot be produced by the
    # app's own doors on live data; `--prepare-copy` manufactures it on the DISPOSABLE COPY only.
    other = next((p for p in (post.get("portfolio") or [])
                  if p.get("kind") == "directory" and not p.get("has_account")
                  and p.get("id") != dir_id), None)
    if other and args.prepare_copy and args.db_url:
        owner = sql(args.db_url,
                    "SELECT u.id FROM users u JOIN tenants t ON t.id=u.tenant_id "
                    f"WHERE t.is_portfolio=false AND t.id <> '{system_tid}' LIMIT 1")
        if owner:
            sql(args.db_url,
                f"UPDATE directories SET owner_id='{owner}' WHERE id='{other['id']}'")
            st, body = api(base, "POST", f"/api/v1/admin/portfolio/{other['id']}/account", token,
                           {"owner_name": "ZZPROBE Cust", "owner_email": args.cust_email,
                            "owner_password": args.password})
            check(st == 400,
                  "a company owned by a CUSTOMER is refused (it has an account of its own)",
                  f"HTTP {st}: {str(body.get('message') or '')[:70]}")
            st, listed = api(base, "GET", "/api/v1/admin/tenants", token)
            check(all(t.get("is_portfolio") is False for t in (listed.get("tenants") or [])),
                  "and that customer's account stays a customer (not portfolio-flagged)")
        else:
            print("SKIP  customer-owned refusal — no plain customer user in this DB")
    else:
        print("SKIP  customer-owned refusal — pass --prepare-copy with --db-url on a disposable DB")

    return finish()


def finish() -> int:
    failed = [label for ok, label in RESULTS if not ok]
    print(f"\n{len(RESULTS) - len(failed)}/{len(RESULTS)} checks passed")
    if failed:
        print("FAILED: " + "; ".join(failed))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
