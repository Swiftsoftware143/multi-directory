# www-admin/ — RETIRED (kanban t_3d52de1a, 2026-12-02)

The second, legacy "Clearinghouse Admin" console that used to live here is **gone**. It was a
36 KB static SPA with its own token (`md_clearinghouse_token`), its own nav and its own views,
served at `https://zaarhub.com/admin/` by an nginx `alias` to
`/opt/swift/nginx/www-admin/multidirectory/`. It duplicated the real console and was not
maintained.

## What serves `/admin/` today

The app serves the split operator console — `frontend/admin/index.html` (one 24 KB shell framing
23 module files) — at `/admin`, `/admin/`, `/admin/login` **and** `/admin-panel`. The shell has its
own login screen, so there is exactly ONE console and ONE copy on disk
(`frontend/admin/`). `location /` in `sites/multi-directory.conf` proxies `/admin/*` to the Rust
service on `127.0.0.1:8089`; only `location = /admin/mcp` is special-cased (the MCP door, with its
own credential).

## Deleted here (recover from git history if ever needed)

`index.html`, `guide-admin.html`, `favicon.svg`, `favicon.ico` — from this folder, from the live
nginx root, and from the frontends repo. `bin/publish-multidirectory-frontend.sh`, whose only job
was copying them to the served root, was deleted with them.

Editing the console = editing `frontend/admin/` (bind-mounted into the container; no publisher
step). Nothing in this folder is served.
