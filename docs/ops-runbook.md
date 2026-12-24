# Multi-Directory ops runbook

Operational toggles and run procedures for the Multi-Directory factory. Each entry names the
file/route it controls, the current state, and the exact command to flip it.

## Photo upstream cost gate (`place-photo`)

**What it does.** A cold listing photo — a Google Places photo name stored in `businesses.images`
(`places/<place>/photos/<ref>`) — is served by the proxy at
`GET /api/v1/place-photo/:business_id/:index`. The handler fetches the bytes from Google (2–3
**BILLED** Places requests per cold photo) and caches them on disk for 7 days at
`/opt/swift/www/zaarhub.com/uploads/.place-photo-cache`, so a repeated view costs nothing.

**The gate.** `src/handlers/place_photos.rs` serves only photos already on disk and answers
`404 No photo for this listing` on a cold miss UNLESS this marker file exists:

```
/opt/swift/state/place-photo-upstream.enabled
```

- Present → billed upstream fetching is ON: cold photos fetch + cache + serve.
- Absent → cost brake: only cached photos are served; every cold listing 404s.

**The mount (required).** The marker is read *inside the container process*, so
`/opt/swift/state` MUST be bind-mounted into the container — otherwise the host file is invisible
and the gate can never be switched on (this was the defect behind every mobile listing photo
404ing, 2026-12-24). The mount lives in `/opt/swift/docker/multidirectory/docker-compose.yml`:

```yaml
- /opt/swift/state:/opt/swift/state
```

**Current state: ENABLED (directory launched).** The pre-launch brake was removed 2026-12-24:
the marker file exists on the host and the mount is in place.

- Re-apply the brake (emergency cost control): `rm /opt/swift/state/place-photo-upstream.enabled`
  — no rebuild, no restart; cold photos 404 again and `google_calls` stops at 0.
- Re-enable: `touch /opt/swift/state/place-photo-upstream.enabled`.

## Photo cache warm-up

`POST /api/v1/cron/photo-warm?photos=N&city=<slug>` warms ONE city's card photos (cap `N`,
hard-max 200, ~45 s deadline) through the same `respond` path the public route uses, so it shares
the cache keys and the single-flight claim. Requires the internal key: `x-internal-key` header
(`MD_CRON_KEY`, then `CORESWIFT_INTERNAL_KEY`, in the container env). A missing/empty city slug
warms the city with the least work left; it answers `all_warm` (silently) when nothing is left.

The daily trickle is `/etc/cron.d/md-photo-warm` → `/opt/swift/scripts/md-photo-warm-cron.sh`
(04:40 ET, 30 photos/day, silent when warm). The script MUST carry the execute bit — it is
invoked by path, not `bash <script>` — otherwise the cron fails with `Permission denied`
(`md-install-photo-warm-cron.py` now `chmod 755`s it on install).

Coverage and BILLED-call totals are measurable at `GET /api/v1/place-photo/cache-stats`.
