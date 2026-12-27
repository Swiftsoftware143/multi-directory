// Clippy was disabled crate-wide here (`#![allow(clippy::all)]`, in place since 2026-07-28) until
// item 18 on 2026-11-11, which made every `cargo clippy -- -D warnings` in the pre-build gate a
// no-op. What remains below is a short, named list of deliberate style choices; every other lint —
// correctness included — is now enforced by the gate.
#![allow(clippy::type_complexity)] // handler/query types: a type alias per site adds noise, not clarity
#![allow(clippy::too_many_arguments)] // handler signatures mirror the HTTP wire contract 1:1
#![allow(clippy::format_in_format_args)] // pre-formatted statement/HTML fields (settlement, SSR cards)
#![allow(clippy::doc_lazy_continuation)] // doc-comment list layout in handler headers
#![allow(clippy::doc_overindented_list_items)] // same, the over-indented variant
#![recursion_limit = "256"]
mod ad_fulfillment;
#[allow(dead_code)] // CoreSwift integration surface — owned by the CoreSwift lane (item 19).
mod coreswift;
mod email;
mod entitlements;
mod guardrails;
mod reminders;
mod walk_scores;

mod auth;
mod beacon_middleware;
mod body_deadline;
mod bootstrap;
mod brand_theme;
mod branding_injector;
mod business_types;
mod config;
mod db;
mod error;
mod feeds;
mod games_rules;
mod handlers;
mod lead_input;
mod mcp;
mod merge_fields;
mod models;
mod owner_identity;
mod probe_harness;
mod providers;
mod routes;
mod security;
mod seo_canonical;
mod state;
mod system_tenant;
mod template_engine;
pub mod tracking_script;
mod utils;
mod webhook_dispatch;

use std::net::SocketAddr;
use std::time::Duration;
use tokio::signal;
use tower_http::{compression::CompressionLayer, cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::EnvFilter;

pub use error::AppError;
pub use state::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(true)
        .with_thread_ids(true)
        .init();

    // ── Bootstrap CLI (card B85, handover readiness) ────────────────────────────────────────
    // Handled BEFORE AppConfig::from_env(), which panics without JWT_SECRET. A buyer who has
    // just restored the code onto their own server needs exactly these two commands before
    // there is any app config at all.
    let cli: Vec<String> = std::env::args().collect();
    match cli.get(1).map(String::as_str) {
        Some("migrate") => std::process::exit(bootstrap::run_migrate(&cli[2..]).await),
        Some("create-admin") => std::process::exit(bootstrap::run_create_admin(&cli[2..]).await),
        Some("help") | Some("--help") | Some("-h") => {
            bootstrap::usage();
            std::process::exit(0);
        }
        _ => {}
    }

    let config = config::AppConfig::from_env();

    // -- DEPLOY GATE: prove the ROUTER GRAPH with NO database (fleet boot-proof contract) -----
    //   multi-directory check-routes
    //
    // An overlapping mount compiles clean and panics while axum CONSTRUCTS the router
    // ("Overlapping method route. Handler for GET /... already exists") — the container then
    // restart-loops and answers 502 with every cargo gate green. This mode builds the exact graph
    // the server would serve and exits: no listener, no background worker, no outbound tick, NO
    // QUERY. It sits BEFORE the first `db::connect_*` and before `run_migrations`, and builds the
    // state through `AppState::dbfree_for_route_proof` (lazy pools that dial nothing), so a probe
    // run can NEVER advance the live schema. `rules/bootproof/multi-directory.sh` carries
    // `# BOOTPROOF-CONTRACT: dbfree` and proves it with `DATABASE_URL` pointed at an unreachable
    // endpoint.
    if std::env::args().nth(1).as_deref() == Some("check-routes") {
        // POSITIVE CONTROL, on demand: mount the same path+method TWICE in a throwaway router and
        // let axum refuse it. `rules/bootproof/multi-directory.sh` runs this first and requires a
        // NON-ZERO exit: if axum ever stopped panicking on an overlap, the real-graph check below
        // would be a vacuous green. Nothing reaches here without the explicit flag, so the server
        // path is untouched.
        if std::env::args().any(|a| a == "--self-test-overlap") {
            // A STATIC path (no `:id`/`{id}` capture), so this cannot die on a path-syntax
            // difference across axum versions — it must die on the ONE overlap this exists to
            // prove ("Overlapping method route. Handler for GET /... already exists").
            let _overlap = axum::Router::<()>::new()
                .route("/bootproof-selftest", axum::routing::get(|| async { "a" }))
                .route("/bootproof-selftest", axum::routing::get(|| async { "b" }));
            println!("SELFTEST-DID-NOT-PANIC");
            std::process::exit(0);
        }
        // THE REAL GRAPH of the artifact about to be baked, built from a state that cannot reach
        // a socket: lazy pools (no dial until acquired, and nothing is acquired). A panic here is
        // an unwind out of `main`, so the process exits non-zero with the overlap on stderr — what
        // deploy step 0f refuses.
        let proof_state = AppState::dbfree_for_route_proof(&config);
        let _graph = routes::create_router(proof_state);
        println!("ROUTES-OK");
        std::process::exit(0);
    }

    // ── Three pools, three jobs (kanban t_dd1da2d2; ARCHITECTURE D4 / rule 7) ───────────────────
    //   request   — `DATABASE_URL`, the non-owner role `app_multi_directory`; every connection is
    //               scoped at checkout from `db::SCOPE` and fail-closed outside a scope.
    //   service   — the same role, always `app.service='on'`: boot backfills and background workers.
    //   migration — `MIGRATION_DATABASE_URL`, the OWNING role: `db::run_migrations` + boot DDL.
    // The split is the whole point (§6 trap #3): an app role that owned the tables it queries
    // would bypass ROW LEVEL SECURITY, so the role that runs customer queries owns nothing.
    let app_pool = match db::connect_app(&config.database_url, config.db_max_connections).await {
        Ok(p) => p,
        Err(e) => {
            tracing::error!(error = %e, role = %db::role_of(&config.database_url),
                "cannot connect as the APP role — refusing to serve");
            std::process::exit(1);
        }
    };
    let service_pool = match db::connect_service(&config.database_url, 8).await {
        Ok(p) => p,
        Err(e) => {
            tracing::error!(error = %e, role = %db::role_of(&config.database_url),
                "cannot connect the SERVICE pool — refusing to serve");
            std::process::exit(1);
        }
    };
    let migration_pool = match db::connect_owner(&config.migration_database_url).await {
        Ok(p) => p,
        Err(e) => {
            tracing::error!(error = %e, role = %db::role_of(&config.migration_database_url),
                "cannot connect the MIGRATION pool — refusing to serve");
            std::process::exit(1);
        }
    };
    tracing::info!(
        app_role = %db::role_of(&config.database_url),
        migration_role = %db::role_of(&config.migration_database_url),
        "database roles: customer queries run as the non-owner app role; migrations run as the owner"
    );

    // There is deliberately NO second database connection here. Multi-Directory used to
    // require IS_DATABASE_URL and open a live PgPool into the IncentiveSwift database for
    // the retired IQS funnel proxy / incentive-loyalty lookup. That coupling is gone: loyalty
    // is native Multi-Directory code (ZaarCash, tables loyalty_*) and CoreSwift CRM is the
    // only external integration, reached over HTTP. A buyer's install therefore boots with
    // DATABASE_URL alone.

    // Run migrations ON THE OWNING ROLE — the app role cannot run DDL and must not (an app role
    // that owned the tables it queries would bypass RLS).
    tracing::info!("Running database migrations...");
    db::run_migrations(&migration_pool).await;

    // Seed + cache the operator-editable franchise blocklist (David 2026-12-27): the guardrail
    // reads this list at runtime, so a chain name can be added/removed from the panel without a
    // code release. Seeded from the compile-time KNOWN_CHAINS (idempotent).
    match crate::utils::franchise::load_blocklist(&service_pool).await {
        Ok(n) => tracing::info!(terms = n, "franchise blocklist: seeded + cached"),
        Err(e) => tracing::warn!(
            error = %e,
            "franchise blocklist: load failed (compile-time fallback active)"
        ),
    }

    // Boot gate: every tenant table must be ENABLE + FORCE RLS with the tenant_isolation policy
    // (kanban t_dd1da2d2). A table that lost its policy, or one created without it, refuses boot
    // rather than serving a tenant table with no database backstop.
    if let Err(why) = db::verify_rls_posture(&migration_pool).await {
        tracing::error!(reason = %why, "tenant isolation posture broken — refusing to serve");
        std::process::exit(1);
    }

    // Boot gate: every super_admin password_hash must carry THIS app's argon2 parameters
    // (argon2id v=19 m=19456,t=2,p=1 — `Argon2::default()`). A foreign set is the signature of an
    // out-of-tree hasher (Node `argon2`/Python `argon2-cffi` defaults are m=65536,t=3,p=4) that
    // re-pointed the fleet credential directly, bypassing `create-admin` (measured 2026-12-11
    // 23:01:45Z). Refuse to serve rather than run with a console credential the fleet password
    // file cannot reproduce.
    if let Err(why) = security::password_guard::verify(&service_pool).await {
        tracing::error!(reason = %why, "super_admin password hash posture broken — refusing to serve");
        std::process::exit(1);
    }

    // BYOK credentials (provider_keys.api_key) are encrypted at rest under an env-only master
    // key. Say the posture out loud at boot: a missing key means provider-key writes fail
    // closed (never a plaintext write), and reads report the provider as unconfigured.
    if security::provider_key_crypto::is_configured() {
        tracing::info!("Provider key encryption: enabled (AES-256 at rest, enc:v1 format)");
    } else {
        tracing::error!(
            "Provider key encryption: DISABLED — PROVIDER_KEY_ENC_SECRET missing or shorter than \
             32 chars. Storing a provider key will fail rather than store it in the clear."
        );
    }

    // Kanban t_7863696b: every account that exists today holds a key it can view. One-time (a
    // `fleet_data_backfills` marker gates it) so an account whose keys were deliberately revoked is
    // never re-minted behind their back.
    match crate::handlers::api_key_auto::backfill_missing_keys(&service_pool).await {
        Ok(n) => tracing::info!(minted = n, "account API keys: backfill complete"),
        Err(e) => tracing::warn!(error = %e, "account API keys: backfill skipped"),
    }

    // Manual Walk Score / Bike Score pass (operator/verification path). Exactly the function
    // the hourly scheduler runs, so a manual pass and a scheduled pass cannot diverge.
    if cli.get(1).map(String::as_str) == Some("walk-scores") {
        let limit = cli
            .get(2)
            .and_then(|n| n.parse::<i64>().ok())
            .unwrap_or(200);
        match walk_scores::refresh_due(&service_pool, limit).await {
            Ok(r) => {
                println!(
                    "walk-scores: attempted={} stored={} failed={} unconfigured={}",
                    r.attempted, r.stored, r.failed, r.unconfigured
                );
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("walk-scores: refresh failed: {e}");
                std::process::exit(1);
            }
        }
    }

    // One-shot re-render of the paragraphs this app authored, so they carry the listing's
    // opening hours now that the fact set includes them (kanban t_2b630e2a). Only text that is
    // provably ours (an exact match for the pre-hours composition of the same row) is rewritten;
    // owner-written copy is never touched.
    if cli.get(1).map(String::as_str) == Some("refresh-copy") {
        let (rewritten, current, not_ours) =
            crate::utils::business_copy::refresh_machine_copy(&service_pool).await;
        println!(
            "refresh-copy: rewritten={rewritten} already_current={current} not_ours={not_ours}"
        );
        std::process::exit(0);
    }

    // One-shot re-file of listings whose own name and cached Places types contradict the category
    // they were published under (kanban t_b2f7201e). `--apply` writes; without it the pass only
    // reports the plan, so what is about to change can be read before anything moves.
    if cli.get(1).map(String::as_str) == Some("audit-categories") {
        let apply = cli.iter().any(|a| a == "--apply");
        match crate::utils::category_backfill::run(&service_pool, apply).await {
            Ok((r, changes)) => {
                for c in &changes {
                    println!("{}", c.line());
                }
                let mut by_from: std::collections::BTreeMap<&str, usize> =
                    std::collections::BTreeMap::new();
                for c in &changes {
                    *by_from.entry(c.from.as_str()).or_default() += 1;
                }
                println!(
                    "audit-categories: scanned={} supported={} unknown={} generic={} \
                     contradicted={} refiled={} unresolved={} copy_rewritten={} applied={}",
                    r.scanned,
                    r.supported,
                    r.unknown,
                    r.generic,
                    r.contradicted,
                    r.refiled,
                    r.unresolved,
                    r.copy_rewritten,
                    apply
                );
                for (from, n) in by_from {
                    println!("  from {from}: {n}");
                }
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("audit-categories: failed: {e}");
                std::process::exit(1);
            }
        }
    }

    // One-shot re-file of listings into a cuisine/niche slug when their cached Google type names it
    // (kanban t_93996ee5 — David's 1.0.7 audit: mexican/italian/chinese/… returned 0 businesses).
    // `--apply` writes; without it the pass prints the plan only.
    if cli.get(1).map(String::as_str) == Some("map-google-types") {
        let apply = cli.iter().any(|a| a == "--apply");
        match crate::utils::category_backfill::map_google_types(&service_pool, apply).await {
            Ok((r, refiles)) => {
                for c in &refiles {
                    println!("{}", c.line());
                }
                println!(
                    "map-google-types: scanned={} no_types={} already_correct={} kept_specific={} \
                     mapped={} refiled={} unresolved={} applied={}",
                    r.scanned,
                    r.no_types,
                    r.already_correct,
                    r.kept_specific,
                    r.mapped,
                    r.refiled,
                    r.unresolved,
                    apply
                );
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("map-google-types: failed: {e}");
                std::process::exit(1);
            }
        }
    }

    // The truth rule (kanban t_0f61ea40): a listing whose trade is not DECIDED by identity-grade
    // evidence must not carry a trade — never "<Trade> in <city>", never on `/<city>/<trade>`.
    // `--apply` clears those categories (and re-renders the paragraphs this app wrote for them).
    // Without it the pass prints the split first: the class is measured, not blind-cleared.
    if cli.get(1).map(String::as_str) == Some("retire-undecided") {
        let apply = cli.iter().any(|a| a == "--apply");
        let list = cli.iter().any(|a| a == "--list");
        match crate::utils::category_backfill::retire_undecided(&service_pool, apply).await {
            Ok((r, retired)) => {
                if list {
                    for c in &retired {
                        println!("{}", c.line());
                    }
                }
                let mut by_from: std::collections::BTreeMap<&str, usize> =
                    std::collections::BTreeMap::new();
                for c in &retired {
                    *by_from.entry(c.category.as_str()).or_default() += 1;
                }
                println!(
                    "retire-undecided: scanned={} decided={} undecided={} no_record={} \
                     contradicted={} generic={} retired={} copy_rewritten={} applied={}",
                    r.scanned,
                    r.decided,
                    r.undecided,
                    r.no_record,
                    r.contradicted,
                    r.generic,
                    r.retired,
                    r.copy_rewritten,
                    apply
                );
                for (from, n) in by_from {
                    println!("  from {from}: {n}");
                }
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("retire-undecided: failed: {e}");
                std::process::exit(1);
            }
        }
    }

    // One-shot fill of an empty `businesses.phone` / `businesses.website` from the Places cache
    // (kanban t_774bf5ce). `--apply` writes; without it the pass only reports the plan, so what is
    // about to change can be read before anything moves. No Google call is made — cached values
    // only, matched by exact place id or by normalised name + street + the listing's own city.
    if cli.get(1).map(String::as_str) == Some("fill-contact") {
        let apply = cli.iter().any(|a| a == "--apply");
        match crate::utils::contact_backfill::run(&service_pool, apply).await {
            Ok((r, changes)) => {
                for c in &changes {
                    println!("{}", c.line());
                }
                println!(
                    "fill-contact: scanned={} website_empty={} phone_empty={} \
                     website_recovered={} phone_recovered={} website_filled={} phone_filled={} \
                     by_place_id={} by_name_street={} skipped_claimed={} \
                     website_city_disagree={} \
                     phone_city_disagree={} website_no_match={} phone_no_match={} \
                     after_website_empty={} after_phone_empty={} applied={}",
                    r.scanned,
                    r.website_empty,
                    r.phone_empty,
                    r.website_recovered,
                    r.phone_recovered,
                    r.website_filled,
                    r.phone_filled,
                    r.by_place_id,
                    r.by_name_street,
                    r.skipped_claimed,
                    r.website_city_disagree,
                    r.phone_city_disagree,
                    r.website_no_match,
                    r.phone_no_match,
                    r.after_website_empty,
                    r.after_phone_empty,
                    apply
                );
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("fill-contact: failed: {e}");
                std::process::exit(1);
            }
        }
    }

    // One-shot check of the super_admin password-hash guard (operator/verification path) — the
    // same function the boot gate refuses on. Exits 0 when every super_admin hash carries the
    // app's own argon2 parameters, 1 when one is foreign (with the offending email + field on
    // stdout). Lets an operator prove the guard fires without taking the server down.
    if cli.get(1).map(String::as_str) == Some("verify-superadmin-hash") {
        match security::password_guard::verify(&service_pool).await {
            Ok(()) => {
                println!("superadmin-hash: OK (every super_admin hash carries the app's argon2 parameters)");
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("superadmin-hash: {e}");
                std::process::exit(1);
            }
        }
    }

    let state = AppState::new(app_pool, service_pool, config.clone());

    // kanban t_0b3cce4d — the brand host of every directory comes from DATA
    // (`networks.root_domain`), never from a constant: load it at boot and keep it
    // fresh, so a newly created directory is its own brand the moment the row is set.
    crate::seo_canonical::start_brand_host_refresh(state.service_db.clone());

    // Say the inbound body bound out loud at boot (kanban t_52b9f3c7): a client that sends a
    // request head with a declared body and then stops is answered 408 at this bound instead of
    // parking a task, a connection and a partially-read body buffer for ever.
    tracing::info!(
        "Request body-read deadline: {}s on every route that reads a body, 408 above that \
         (BODY_READ_DEADLINE_SECS overrides, clamped 5..=300)",
        config.body_read_deadline_secs
    );

    // Subfolder SEO: report any directory whose slug shadows a top-level route
    // (that directory can then not be reached at `/<slug>`). Silent when clean;
    // also queryable at GET /api/v1/seo/subfolder-clashes.
    {
        let clashes = handlers::subfolder::find_clashes(&state.service_db).await;
        for (slug, against) in &clashes {
            tracing::warn!(
                "SUBFOLDER CLASH: directory slug '{}' is shadowed by the top-level '{}' route — \
                 /{} will not serve the directory home (use /d/{})",
                slug,
                against,
                slug,
                slug
            );
        }
        if !clashes.is_empty() {
            tracing::warn!("{} subfolder slug clash(es) detected", clashes.len());
        }
    }

    // Start background reminder cron
    reminders::start_reminder_cron(state.service_db.clone());

    // Listing descriptions: fill blanks from each row's own facts at boot and every 30 minutes
    // (kanban t_6b831daa — 4,099 of 4,100 live detail pages shipped with no description at all).
    utils::business_copy::start_description_backfill(state.service_db.clone());

    // Photo cache: seed the served-from-disk map from the cache directory so a restart does not
    // make a fully warmed city look cold (which would spend a page's cold-miss budget on photos
    // that are already free).
    handlers::photo_cache::start_warm_map_seed();

    // Walk Score / Bike Score: quarterly refresh, batched hourly. A page view NEVER calls the
    // vendor — the detail endpoint only reads `business_walk_scores`.
    walk_scores::start_walk_score_cron(state.service_db.clone());

    // Photo re-sync: monthly refresh of stored Google photo references, batched hourly. Stored
    // Places photo names expire, so a ~30-day window keeps every listing's stored reference
    // current without a business claiming anything; the public proxy still re-resolves on demand.
    handlers::place_photos::start_photo_resync_cron(state.service_db.clone());

    // Start the enrichment cycle scheduler (T4) — the rotating re-enrichment that
    // was previously only a comment. It checks every 5 minutes for a due
    // enrichment_settings row and runs it; disabled settings are never touched.
    handlers::enrichment::start_enrichment_scheduler(state.service_db.clone());

    // Start the settlement scheduler (Round 14 / T1) — the monthly settlement and the
    // configured point-expiry policy driven by each network's own cycle_day, instead
    // of a button somebody has to remember to press. It calls the same
    // `settlement::execute_settlement` the manual endpoint does, and idempotency is
    // enforced by the database, so a scheduled run and a manual run cannot double-bill.
    handlers::settlement::start_settlement_scheduler(state.service_db.clone());

    // Sponsored-listing expiry: deactivate sponsorships the day after their end_date and
    // re-derive each card's is_featured from the active, in-date sponsorship signal (the city
    // import had bulk-set is_featured true on ~85% of cards). Same statements as migration 245,
    // re-run hourly so a running box never trusts a stale flag (kanban t_38d6c83f).
    handlers::monetization::start_sponsored_listing_expiry_sweep(state.service_db.clone());

    // Start the sitemap-submission scheduler (B91/B117 gap #10) — daily (cadence
    // is admin-editable) regeneration + search-engine submission of the sitemap.
    // Disabled settings are never touched; nothing is hardwired.
    handlers::seo_submission::start_submission_scheduler(
        state.service_db.clone(),
        state.config.base_domain.clone(),
        format!("http://{}:{}", state.config.host, state.config.port),
    );

    // Start the webhook delivery drain — the ONE place a recorded event is handed to the
    // subscribers an operator registered on the admin "API Access & Webhooks" screen. Covers the
    // events the database triggers record (imports included), not just the ones a handler sees.
    webhook_dispatch::start_webhook_dispatch(state.service_db.clone());

    // Rebuild every publication RSS feed on a 15-minute timer, polled or not (zaarhub-feeds-watch,
    // 2026-12-07). Without this the cache only moves when a request arrives, so a feed nobody polls
    // freezes while still answering 200 — the failure mode the guard exists to catch.
    feeds::start_feed_refresh_cron(state.service_db.clone());

    // super_admin password-hash guard: re-check every 30 s while serving, so an out-of-tree write
    // that lands AFTER boot (the 2026-12-11 23:01:45Z overwrite) is alerted immediately instead of
    // waiting for the next signin-watch poll or a restart.
    security::password_guard::start(state.service_db.clone());

    let app = routes::create_router(state.clone())
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        // Page speed / Core Web Vitals (work-queue line 72, gap #3): the SPA shell is a ~256KB
        // inline-JS index.html replayed for every route, and it was being served UNCOMPRESSED
        // (tower-http's compression-gzip feature was compiled in but the layer was never added).
        // This layer is OUTERMOST, so every compressible response (HTML/JSON/CSV) is gzip'd when
        // the client accepts it; images/PDFs are untouched by the default content-type predicate.
        .layer(CompressionLayer::new());

    let addr = format!("{}:{}", config.host, config.port);
    tracing::info!("Starting Multi-Directory API server on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind address");

    // kanban t_d5e5af7e: serve with ConnectInfo so `POST /api/v1/visitors/track` can record the
    // real request metadata instead of the placeholder "auto". The app binds 127.0.0.1 behind
    // nginx, so the handler prefers X-Forwarded-For / X-Real-IP and falls back to this peer addr.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .expect("Server error");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("Ctrl+C received, starting graceful shutdown");
        }
        _ = terminate => {
            tracing::info!("SIGTERM received, starting graceful shutdown");
        }
    }

    tokio::time::sleep(Duration::from_millis(500)).await;
    tracing::info!("Server shutdown complete");
}
