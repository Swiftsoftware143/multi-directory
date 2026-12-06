#!/usr/bin/env python3
"""Acceptance check for the ten ZaarHub publication RSS feeds (kanban t_f199b266).

For each slug: GET https://zaarhub.com/feeds/<slug>.xml and assert
  * HTTP 200 and Content-Type application/rss+xml
  * the document parses as XML
  * >= 10 <item> elements, newest <pubDate> within 24h
Prints one line per feed and a final RESULT.
"""
import sys
import urllib.request
import xml.etree.ElementTree as ET
from datetime import datetime, timezone, timedelta

SLUGS = [
    "baybreezebulletin",
    "bocaluxeledger",
    "palmbaypulse",
    "palmcoastinsider",
    "lakenonaunpacked",
    "rootedinwintergarden",
    "rootedinapopka",
    "pompanosheartbeat",
    "stcloudpulse",
    "broadwalkbeat",
]

BASE = sys.argv[1] if len(sys.argv) > 1 else "https://zaarhub.com/feeds"


def parse_pubdate(text):
    # RFC-822/2822 as rendered: 'Sun, 06 Dec 2026 16:36:59 +0000'
    from email.utils import parsedate_to_datetime

    dt = parsedate_to_datetime(text)
    if dt.tzinfo is None:
        dt = dt.replace(tzinfo=timezone.utc)
    return dt.astimezone(timezone.utc)


def check(slug):
    url = f"{BASE}/{slug}.xml"
    req = urllib.request.Request(url, headers={"User-Agent": "zaarhub-feed-acceptance/1.0"})
    with urllib.request.urlopen(req, timeout=120) as resp:
        status = resp.status
        ctype = resp.headers.get("Content-Type", "")
        body = resp.read()
    if status != 200:
        return f"FAIL {slug}: status {status}"
    if "application/rss+xml" not in ctype:
        return f"FAIL {slug}: content-type {ctype!r}"
    try:
        root = ET.fromstring(body)
    except ET.ParseError as e:
        return f"FAIL {slug}: XML does not parse: {e}"
    if root.tag != "rss":
        return f"FAIL {slug}: root element {root.tag!r}, expected rss"
    items = root.findall("./channel/item")
    if len(items) < 10:
        return f"FAIL {slug}: only {len(items)} items"
    dates = []
    for it in items:
        pd = it.findtext("pubDate")
        if pd:
            try:
                dates.append(parse_pubdate(pd))
            except Exception:
                pass
    if not dates:
        return f"FAIL {slug}: no parsable pubDate"
    newest = max(dates)
    age = datetime.now(timezone.utc) - newest
    if age > timedelta(hours=24):
        return f"FAIL {slug}: newest pubDate {newest.isoformat()} is {age} old"
    first = items[0]
    return (
        f"PASS {slug}: {len(items)} items, newest {newest.strftime('%Y-%m-%dT%H:%M:%SZ')} "
        f"({age.total_seconds()/3600:.1f}h old), top={first.findtext('title')!r}"
    )


def main():
    failures = 0
    for slug in SLUGS:
        try:
            line = check(slug)
        except Exception as e:  # noqa: BLE001 - report, never traceback-only
            line = f"FAIL {slug}: {type(e).__name__}: {e}"
        print(line, flush=True)
        if not line.startswith("PASS"):
            failures += 1
    print(f"RESULT: {'PASS' if failures == 0 else 'FAIL'} ({len(SLUGS)-failures}/{len(SLUGS)})")
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
