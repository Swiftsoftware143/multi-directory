#!/usr/bin/env python3
"""Seed the Reward Bank official product visuals into loy_bank_item_images (kanban t_e46b735d).

Copies the official art INTO the database (one row per bank item, PK item_id) — no hotlink to a
third party. The 8 card JPEGs are the official Dining Advantage / Hotel Savings Card art (same
bytes the IncentiveSwift reward_images table holds); the 3 vacation banners are the official
Marketing Boost destination banners (redeemvacations.s3.amazonaws.com).

Idempotent: each INSERT matches the bank item BY NAME and upserts, so re-running replaces the
bytes in place and never duplicates a row. Matches by the exact seeded name (em dash).

Usage:  scripts/seed-reward-bank-images.py
Reads images from scripts/reward-bank-images/. Connects as the app role over localhost:5432.
"""
import base64
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
IMG = os.path.join(HERE, "reward-bank-images")

# item name (exact seeded name, em dash) -> (file, content type)
ITEMS = [
    ("Dining Voucher \u2014 $25", "dining_voucher_25.jpg", "image/jpeg"),
    ("Dining Voucher \u2014 $50", "dining_voucher_50.jpg", "image/jpeg"),
    ("Dining Voucher \u2014 $100", "dining_voucher_100.jpg", "image/jpeg"),
    ("Dining Voucher \u2014 $200", "dining_voucher_200.jpg", "image/jpeg"),
    ("Hotel Savings Card \u2014 $100", "hotel_savings_card_100.jpg", "image/jpeg"),
    ("Hotel Savings Card \u2014 $200", "hotel_savings_card_200.jpg", "image/jpeg"),
    ("Hotel Savings Card \u2014 $300", "hotel_savings_card_300.jpg", "image/jpeg"),
    ("Hotel Savings Card \u2014 $500", "hotel_savings_card_500.jpg", "image/jpeg"),
    ("Complimentary Stay \u2014 Las Vegas", "las_vegas.png", "image/png"),
    ("Complimentary Stay \u2014 Nashville", "nashville.png", "image/png"),
    ("Complimentary Stay \u2014 Barcelona, Spain", "barcelona.png", "image/png"),
]


def db_url() -> str:
    out = subprocess.check_output(
        ["docker", "exec", "multidirectory", "sh", "-c", "echo $DATABASE_URL"]
    ).decode().strip()
    return out


def main() -> int:
    url = db_url()
    # Rewrite the container's "localhost" to the host's published port (127.0.0.1:5432).
    # postgres://user:pass@localhost:5432/db -> -h 127.0.0.1 -p 5432 -U user -d db
    user = url.split("://")[1].split(":")[0]
    password = url.split(":", 2)[2].split("@")[0]
    hostport = url.split("@")[1].split("/")[0]  # localhost:5432
    port = hostport.split(":")[1] if ":" in hostport else "5432"
    db = url.rsplit("/", 1)[1]

    stmts = []
    for name, fname, ctype in ITEMS:
        path = os.path.join(IMG, fname)
        if not os.path.isfile(path):
            print(f"MISSING image file: {path}", file=sys.stderr)
            return 1
        with open(path, "rb") as f:
            b64 = base64.b64encode(f.read()).decode("ascii")
        stmts.append(
            "INSERT INTO loy_bank_item_images (item_id, content_type, bytes)\n"
            "SELECT id, '%s', decode('%s', 'base64')\n"
            "  FROM loy_bank_items WHERE name = '%s'\n"
            "ON CONFLICT (item_id) DO UPDATE SET content_type = EXCLUDED.content_type,\n"
            "  bytes = EXCLUDED.bytes, updated_at = now();\n"
            % (ctype, b64, name.replace("'", "''"))
        )

    sql = "\n".join(stmts)
    env = dict(os.environ)
    env["PGPASSWORD"] = password
    proc = subprocess.run(
        ["psql", "-h", "127.0.0.1", "-p", port, "-U", user, "-d", db, "-v", "ON_ERROR_STOP=1"],
        input=sql.encode("utf-8"),
        env=env,
        capture_output=True,
    )
    if proc.returncode != 0:
        print(proc.stderr.decode(), file=sys.stderr)
        return proc.returncode
    print(f"seeded {len(ITEMS)} reward-bank item images")
    return 0


if __name__ == "__main__":
    sys.exit(main())
