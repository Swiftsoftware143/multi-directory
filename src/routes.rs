use crate::error::AppError;
use crate::handlers::*;
use crate::AppState;
use axum::{
    extract::{Request, State},
    middleware::{self, Next},
    response::Response,
    routing::{delete, get, patch, post, put},
    Router,
};
use std::sync::Arc;
use tracing::{debug, warn};

pub fn create_router(s: AppState) -> Router {
    // ??? Public API routes (no auth needed)
    let all_routes = Router::new()
        .route("/health", get(health_check))
        .route(
            "/auth/login",
            post(auth_handler::login).route_layer(middleware::from_fn(
                crate::security::rate_limit::login_rate_limit,
            )),
        )
        // Fleet single sign-on (kanban t_c0c153f8): nginx verified the shared mcontrol.fyi
        // session and forwards X-SSO-Email; this trades it for the console's own JWT.
        .route("/auth/sso", post(auth_handler::sso_login))
        .route(
            "/auth/register",
            post(auth_handler::register).route_layer(middleware::from_fn(
                crate::security::rate_limit::login_rate_limit,
            )),
        )
        .route(
            "/auth/business-register",
            post(auth_handler::business_register).route_layer(middleware::from_fn(
                crate::security::rate_limit::login_rate_limit,
            )),
        )
        .route(
            "/auth/forgot-password",
            post(auth_handler::forgot_password).route_layer(middleware::from_fn(
                crate::security::rate_limit::login_rate_limit,
            )),
        )
        .route(
            "/auth/reset-password",
            post(auth_handler::reset_password).route_layer(middleware::from_fn(
                crate::security::rate_limit::login_rate_limit,
            )),
        )
        .route(
            "/auth/set-password",
            post(auth_handler::set_password).route_layer(middleware::from_fn(
                crate::security::rate_limit::login_rate_limit,
            )),
        )
        // ? SSO Role Switcher (Stage 5)
        .route(
            "/auth/switch-role",
            post(sso::switch_role).route_layer(middleware::from_fn(
                crate::security::rate_limit::login_rate_limit,
            )),
        )
        .route("/auth/linked-accounts", get(sso::get_linked_accounts))
        .route(
            "/directories",
            get(directories::list_directories).post(directories::create_directory),
        )
        .route(
            "/directories/:slug",
            get(directories::get_directory)
                .put(directories::update_directory)
                .delete(directories::delete_directory),
        )
        // B97 — the network's PRIMARY directory is an explicit, admin-settable choice on the
        // directory id, never derived from created_at ordering (see migration 132).
        .route(
            "/directories/:id/primary",
            post(directories::set_primary_directory),
        )
        // B118 — back-fill the per-directory defaults (standard ad zones / standalone email
        // templates) on an existing directory. Idempotent; the same routine create runs.
        .route(
            "/directories/:slug/provision-defaults",
            post(directories::provision_defaults),
        )
        // Legacy /directory/:slug alias (used by older frontend code)
        .route("/directory/:slug", get(directories::get_directory))
        .route(
            "/directories/:slug/render",
            get(directories::render_directory),
        )
        .route(
            "/directories/:slug/categories",
            get(directories::list_categories).post(directories::create_category),
        )
        .route(
            "/directories/:slug/categories/:category_id",
            put(directories::update_category).delete(directories::delete_category),
        )
        .route(
            "/directories/:slug/businesses",
            get(businesses::list_businesses).post(businesses::create_business),
        )
        .route(
            "/directories/:slug/businesses/suggestions",
            get(businesses::search_suggestions),
        )
        // Legacy /directory/:slug/businesses alias
        .route(
            "/directory/:slug/businesses",
            get(businesses::list_businesses),
        )
        .route(
            "/directories/:slug/businesses/:business_id",
            get(businesses::get_business)
                .put(businesses::update_business)
                .delete(businesses::delete_business),
        )
        .route(
            "/directories/:slug/loyalty/programs",
            get(loyalty_native::list_programs).post(loyalty_native::create_program),
        )
        .route(
            "/directories/:slug/loyalty/programs/:program_id",
            get(loyalty_native::get_program_handler)
                .put(loyalty_native::update_program)
                .delete(loyalty_native::delete_program),
        )
        .route(
            "/directories/:slug/loyalty/programs/:program_id/enroll",
            post(loyalty_native::enroll_member),
        )
        .route(
            "/directories/:slug/loyalty/programs/:program_id/checkin",
            post(loyalty_native::checkin),
        )
        .route(
            "/directories/:slug/loyalty/programs/:program_id/tiers",
            get(loyalty_native::list_tiers).post(loyalty_native::create_tier),
        )
        .route(
            "/directories/:slug/loyalty/programs/:program_id/tiers/:tier_id",
            put(loyalty_native::update_tier).delete(loyalty_native::delete_tier),
        )
        .route(
            "/directories/:slug/loyalty/programs/:program_id/rewards",
            get(loyalty_native::list_rewards).post(loyalty_native::create_reward),
        )
        .route(
            "/directories/:slug/loyalty/programs/:program_id/rewards/earn",
            post(loyalty_native::earn_reward),
        )
        .route(
            "/directories/:slug/loyalty/programs/:program_id/milestones",
            get(loyalty_native::list_milestones).post(loyalty_native::create_milestone),
        )
        .route(
            "/directories/:slug/loyalty/programs/:program_id/milestones/:milestone_id",
            delete(loyalty_native::delete_milestone),
        )
        .route(
            "/directories/:slug/loyalty/members/:member_id/rewards",
            get(loyalty_native::list_earned),
        )
        .route(
            "/directories/:slug/loyalty/rewards/earned/:earned_id/approve",
            post(loyalty_native::approve_reward),
        )
        // Counter scan — the browser scanner (zaarhub.com/scanner) credits/checks in/redeems
        // against the member's own programme. Needs a staff bearer token.
        .route("/loyalty/scan", post(loyalty_native::counter_scan))
        // ── Loyalty Reward Bank + per-directory shelf (David 2026-12-22) ──
        .route(
            "/admin/reward-bank/items",
            get(loyalty_reward_bank::list_bank).post(loyalty_reward_bank::upsert_bank_item),
        )
        .route(
            "/admin/reward-bank/items/:id/verify",
            post(loyalty_reward_bank::verify_bank_item),
        )
        .route(
            "/admin/reward-bank/items/:id/codes",
            post(loyalty_reward_bank::load_codes),
        )
        .route(
            "/admin/reward-bank/items/:id/image",
            post(loyalty_reward_bank::upload_item_image)
                .delete(loyalty_reward_bank::delete_item_image),
        )
        .route(
            "/loyalty/reward-bank/items/:item_id/image",
            get(loyalty_reward_bank::serve_item_image),
        )
        .route(
            "/directories/:slug/loyalty/rewards",
            get(loyalty_reward_bank::list_rewards).post(loyalty_reward_bank::upsert_reward),
        )
        .route(
            "/directories/:slug/loyalty/mode",
            post(loyalty_reward_bank::set_mode),
        )
        .route(
            "/directories/:slug/loyalty/balance-scope",
            get(loyalty_reward_bank::get_balance_scope).put(loyalty_reward_bank::set_balance_scope),
        )
        .route(
            "/directories/:slug/loyalty/businesses",
            get(loyalty_reward_bank::list_businesses).post(loyalty_reward_bank::enroll_business),
        )
        .route(
            "/directories/:slug/loyalty/businesses/candidates",
            get(loyalty_reward_bank::candidate_businesses),
        )
        .route(
            "/directories/:slug/loyalty/businesses/:business_id",
            delete(loyalty_reward_bank::deactivate_business),
        )
        .route(
            "/directories/:slug/loyalty/customers",
            get(loyalty_reward_bank::list_customers),
        )
        .route(
            "/directories/:slug/loyalty/badges",
            get(loyalty_reward_bank::list_badges).post(loyalty_reward_bank::upload_badge),
        )
        // ── Customer flow (visitor) ──
        .route(
            "/directories/:slug/loyalty/me",
            get(loyalty_flow::my_loyalty),
        )
        .route(
            "/directories/:slug/loyalty/rewards/public",
            get(loyalty_flow::public_rewards),
        )
        .route(
            "/directories/:slug/loyalty/rewards/:id/redeem",
            post(loyalty_flow::redeem),
        )
        // ── Community layer (David 2026-12-23) ──
        .route(
            "/directories/:slug/community/posts",
            post(community::create_post),
        )
        .route(
            "/directories/:slug/community/feed",
            get(community::list_feed),
        )
        .route("/admin/community/posts", get(community::list_moderation))
        .route(
            "/admin/community/posts/:id/moderate",
            post(community::moderate),
        )
        .route(
            "/networks/:slug/clear/scan",
            post(clearinghouse::clearhouse_scan),
        )
        .route(
            "/networks/:slug/clear/treasury",
            get(clearinghouse::treasury_summary),
        )
        .route(
            "/networks/:slug/clear/caps",
            get(clearinghouse::category_caps).put(clearinghouse::upsert_category_cap),
        )
        .route(
            "/networks/:slug/clear/expire",
            post(clearinghouse::expire_points),
        )
        .route(
            "/networks/:slug/clear/logs",
            get(clearinghouse::clearing_logs),
        )
        // ── Clearinghouse settlement runs (T3): close the money loop ────────
        // Rates/caps/cycle day/currency/provider are DB-backed (point_treasury) and
        // editable in the admin Clearinghouse card. Runs are idempotent per period.
        .route(
            "/networks/:slug/settlement/settings",
            get(settlement::settlement_settings).put(settlement::update_settlement_settings),
        )
        .route(
            "/networks/:slug/settlement/preview",
            post(settlement::settlement_preview),
        )
        .route(
            "/networks/:slug/settlement/run",
            post(settlement::settlement_run),
        )
        .route(
            "/networks/:slug/settlement/runs",
            get(settlement::settlement_runs),
        )
        .route(
            "/networks/:slug/settlement/runs/:run_id/statements",
            get(settlement::settlement_statements),
        )
        .route(
            "/networks/:slug/settlement/runs/:run_id/statements.csv",
            get(settlement::settlement_statements_csv),
        )
        // The scheduler's own surface: what it will do (next run), what it last did,
        // and the manual "Send statements now" that goes through the very same path.
        .route(
            "/networks/:slug/settlement/schedule",
            get(settlement::settlement_schedule),
        )
        .route(
            "/networks/:slug/settlement/send-statements",
            post(settlement::send_statements_now),
        )
        // ── Ownership transfers (T2): initiate, accept, decline, cancel + audit ──
        // Fee, currency, fee_direction, host_stays and the re-home target directory
        // are entered on the transfer (admin card / owner portal) — never constants.
        .route(
            "/transfers",
            get(transfers::list_transfers).post(transfers::create_transfer),
        )
        .route("/transfers/options", get(transfers::transfer_options))
        .route(
            "/transfers/:id",
            get(transfers::get_transfer).put(transfers::update_transfer),
        )
        .route("/transfers/:id/accept", post(transfers::accept_transfer))
        .route("/transfers/:id/decline", post(transfers::decline_transfer))
        .route("/transfers/:id/cancel", post(transfers::cancel_transfer))
        .route(
            "/reviews",
            get(reviews::list_reviews).post(reviews::create_review),
        )
        .route(
            "/reviews/:id",
            get(reviews::get_review)
                .put(reviews::update_review)
                .delete(reviews::delete_review),
        )
        .route("/reviews/:id/approve", post(reviews::approve_review))
        .route("/reviews/:id/reject", post(reviews::reject_review))
        // B90: the business owner's public reply to a review (Thumbtack/Angie's-List parity).
        // Authenticated + owner-scoped inside the handler; deliberately NOT in the public allowlist.
        .route("/reviews/:id/respond", post(reviews::respond_to_review))
        .route(
            "/reviews/stats/:business_id",
            get(reviews::get_review_stats),
        )
        .route("/my-reviews", get(reviews::my_reviews))
        .route(
            "/directories/:slug/businesses/:business_id/reviews",
            get(reviews::list_business_reviews).post(reviews::create_review),
        )
        // ── Business-owner review surface (business-portal.html) ────────────────
        // docs/GAMIFICATION_ENGINE.md advertises these two `/business/reviews/*` paths and
        // docs/business-owner-guide.md tells a listing owner to approve/reject their own
        // reviews — but the router had no `/business/reviews` prefix, so every documented
        // business-side review call 404'd (measured 2026-10-10). All owner-scoped (the caller
        // must own the review's business); deliberately NOT in the public allowlist.
        .route(
            "/business/reviews/pending",
            get(reviews::business_pending_reviews),
        )
        .route(
            "/business/reviews/:id/respond",
            post(reviews::respond_to_review),
        )
        .route(
            "/business/reviews/:id/approve",
            post(reviews::business_approve_review),
        )
        .route(
            "/business/reviews/:id/reject",
            post(reviews::business_reject_review),
        )
        // "Report a problem" on a listing (card B90 cross-cutting). The public POST is anonymous
        // (see the is_public allowlist); the moderation queue is directory-scoped + tenant-guarded.
        .route("/businesses/:id/report", post(reports::create_report))
        // Moderation queues are DIRECTORY STAFF work. kanban W50: these three sat behind
        // `auth_guard` alone, so any signed-in account — including a shopper's visitor-account
        // session that claimed the platform tenant — read the operator's moderation counts.
        .route(
            "/admin/reports",
            get(reports::list_reports).route_layer(middleware::from_fn_with_state(
                s.clone(),
                staff_principal_guard,
            )),
        )
        .route(
            "/admin/reports/stats",
            get(reports::report_stats).route_layer(middleware::from_fn_with_state(
                s.clone(),
                staff_principal_guard,
            )),
        )
        .route(
            "/admin/reports/:id",
            patch(reports::update_report).route_layer(middleware::from_fn_with_state(
                s.clone(),
                staff_principal_guard,
            )),
        )
        // Local Q&A on a listing (card B90, Nextdoor-style). The public GET/POST are anonymous
        // (see the is_public allowlist); the answer/moderation queue is directory-scoped.
        .route(
            "/businesses/:id/questions",
            get(qa::list_questions).post(qa::create_question),
        )
        .route(
            "/admin/questions",
            get(qa::list_admin_questions).route_layer(middleware::from_fn_with_state(
                s.clone(),
                staff_principal_guard,
            )),
        )
        .route(
            "/admin/questions/:id",
            patch(qa::answer_question)
                .delete(qa::delete_question)
                .route_layer(middleware::from_fn_with_state(
                    s.clone(),
                    staff_principal_guard,
                )),
        )
        .route("/directories/:slug/branding", get(branding::get_branding))
        .route(
            "/directories/:slug/email-settings",
            get(newsletter::get_email_settings)
                .put(newsletter::upsert_email_settings)
                .delete(newsletter::delete_email_settings),
        )
        // Round 6 (U3) — Email/SMTP card: real credential test + real test send, both
        // proxied to the in-house email service; plus its advertised transport list.
        .route(
            "/directories/:slug/email-settings/test",
            post(newsletter::test_email_settings),
        )
        .route(
            "/directories/:slug/email-settings/test-send",
            post(newsletter::send_test_email),
        )
        .route(
            "/email-service/status",
            get(newsletter::email_service_status),
        )
        .route(
            "/directories/:slug/subscribers",
            get(newsletter::list_subscribers).post(newsletter::add_subscriber),
        )
        .route(
            "/directories/:slug/subscribers/import",
            post(newsletter::import_subscribers),
        )
        .route(
            "/directories/:slug/subscribers/:id/unsubscribe",
            post(newsletter::unsubscribe_subscriber),
        )
        .route(
            "/directories/newsletter",
            post(newsletter::add_global_subscriber),
        )
        // ── Audience lists, campaign sequences and media (kanban t_63ffc2de) ──
        // The three built-in lists per city + the explicit "move to Sponsors" transition, the
        // MD-side DEFINITION of a nurture sequence (CoreSwift owns the send), and the image
        // endpoint behind a stable /uploads url. Every handler verifies the bearer token itself.
        .route("/admin/audience/overview", get(audience::list_overview))
        .route("/admin/audience/:slug/:list", get(audience::list_members))
        .route(
            "/admin/audience/:slug/sponsors",
            get(audience::list_sponsor_members).post(audience::move_to_sponsors),
        )
        .route(
            "/admin/audience/:slug/sponsors/:listing_id",
            delete(audience::remove_sponsor),
        )
        .route(
            "/admin/campaign-sequences",
            get(audience::list_sequences).post(audience::create_sequence),
        )
        .route(
            "/admin/campaign-sequences/:id",
            get(audience::get_sequence)
                .put(audience::update_sequence)
                .delete(audience::delete_sequence),
        )
        .route(
            "/admin/campaign-sequences/:id/steps",
            post(audience::create_step),
        )
        .route(
            "/admin/campaign-sequences/:id/steps/:step_id",
            put(audience::update_step).delete(audience::delete_step),
        )
        .route("/admin/media", get(audience::list_media))
        .route("/admin/media/upload", post(audience::upload_media))
        .route("/admin/media/:id", delete(audience::delete_media))
        // ── Network admin: ONE management surface (kanban B96) ──────────────
        // Every per-city dataset in one place, with the city visible and filterable on
        // every row (businesses, suppliers, leads, claims, deals, events, articles,
        // subscribers). Operator-guarded; scope is the context bar's network/directory.
        .route(
            "/admin/network/counts",
            get(network_admin::network_counts)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/network/entities",
            get(network_admin::network_entities)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // Editable franchise / big-chain blocklist (David 2026-12-27): list/add/remove the
        // chain names the guardrail excludes, without a code release. Operator-guarded.
        .route(
            "/admin/franchise-blocklist",
            get(franchise_blocklist::list_blocklist)
                .post(franchise_blocklist::add_blocklist)
                .delete(franchise_blocklist::remove_blocklist)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ── Businesses: listings AND claimed businesses in ONE tab (kanban B73) ──
        // One operator-guarded list carrying the city, claim state, the linked
        // account/owner, rating and CoreSwift sync state per business, filterable by
        // claim state. Scope is the context bar's network/directory.
        .route(
            "/admin/businesses",
            get(admin_businesses::list_businesses)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // A claim whose email domain does not match its listing is INACTIVE until a human approves
        // it: the emailed link only confirms the claimant's address. Approving grants ownership
        // (verification, publication, owner login + email); rejecting frees the listing again.
        // Operator-guarded, same scope as the Businesses list that shows the buttons.
        .route(
            "/admin/claims/:id/approve",
            post(admin_businesses::approve_claim)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/claims/:id/reject",
            post(admin_businesses::reject_claim)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // Hand a draft/prospect record to its supplier (card B82): mint a one-time link that
        // ADOPTS the existing business instead of creating a duplicate. Operator-guarded.
        .route(
            "/admin/businesses/:id/listing-invite",
            post(listing_invite::create_listing_invite)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ── Satellite cities: manual placement management (t_5306e167) ───────────────────
        // An employee points/verifies a paid business's satellite + secondary-office appearances.
        .route(
            "/admin/businesses/:id/placements",
            get(admin_businesses::list_placements)
                .post(admin_businesses::add_placement)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/businesses/:id/placements/:directory_id",
            delete(admin_businesses::remove_placement)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ── Newsletter advert management (t_5306e167): per-city registration URL + image ──
        .route(
            "/admin/newsletter-config",
            get(newsletter_admin::list_newsletter_config)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/newsletter-config/:slug",
            put(newsletter_admin::update_newsletter_config)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/newsletter-config/:slug/image",
            post(newsletter_admin::upload_newsletter_image)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ── Supplier PROSPECTING (card B80): internal-only sourcing surface ─────────────
        // Search the free/open enrichment source for candidate suppliers, save a candidate as
        // an internal prospect (a `businesses` row with status='prospect' — hidden from public),
        // track outreach, and explicitly convert a prospect to a live supplier. Never public.
        // Operator-guarded; scope is the context bar's network/directory.
        .route(
            "/admin/prospecting/search",
            get(prospecting::search_candidates)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/prospecting/prospects",
            get(prospecting::list_prospects)
                .post(prospecting::save_prospect)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/prospecting/prospects/:business_id",
            put(prospecting::update_prospect)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/prospecting/prospects/:business_id/outreach",
            post(prospecting::add_outreach)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/prospecting/prospects/:business_id/convert",
            post(prospecting::convert_prospect)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ── B2B / suppliers: the second front made visible + moderatable (kanban B51) ──
        // Suppliers are businesses tagged with a supplier business_type (they arrive by
        // self-registration; this is NOT a sourcing engine). The operator can see the
        // participating suppliers, their products and orders, the shared-lead queue, and
        // suspend a supplier or remove a product. Scope = the context bar.
        .route(
            "/admin/b2b/suppliers",
            get(admin_b2b::list_suppliers)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/b2b/suppliers/:id",
            get(admin_b2b::get_supplier)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/b2b/suppliers/:id/status",
            post(admin_b2b::set_supplier_status)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/b2b/products/:id/status",
            post(admin_b2b::set_product_status)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/b2b/leads",
            get(admin_b2b::list_leads)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route("/templates", get(directories::list_templates))
        // ??? Blog routes (Phase 3)
        .route(
            "/blog-posts",
            get(blog::list_blog_posts).post(blog::create_blog_post),
        )
        .route(
            "/blog-posts/:id",
            get(blog::get_blog_post)
                .put(blog::update_blog_post)
                .delete(blog::delete_blog_post),
        )
        .route(
            "/directories/:slug/blog-posts",
            get(blog::list_directory_blog_posts),
        )
        // ??? Blog module aliases (Phase 3 Task 5)
        .route(
            "/blog",
            get(blog::list_blog_posts).post(blog::create_blog_post),
        )
        .route(
            "/blog/:id",
            get(blog::get_blog_post)
                .put(blog::update_blog_post)
                .delete(blog::delete_blog_post),
        )
        .route(
            "/directories/:slug/blog",
            get(blog::list_directory_blog_posts),
        )
        // Blog automation routes (Phase 5)
        .route(
            "/blog-templates",
            get(blog::list_templates).post(blog::create_template),
        )
        .route(
            "/blog-templates/:id",
            get(blog::get_template)
                .put(blog::update_template)
                .delete(blog::delete_template),
        )
        .route(
            "/blog-posts/ext",
            get(blog::list_blog_posts_ext).post(blog::create_blog_post_ext),
        )
        .route("/blog-posts/:id/ext", put(blog::update_blog_post_ext))
        .route(
            "/blog-posts/:id/publish",
            post(blog::publish_blog_post_handler),
        )
        .route(
            "/blog-posts/:id/review",
            post(blog::review_blog_post_handler),
        )
        .route("/blog-posts/scheduled", get(blog::list_scheduled_posts))
        .route("/blog/distribute", post(blog::distribute_blog_post))
        .route(
            "/blog/process-scheduled",
            post(blog::process_scheduled_posts_handler),
        )
        .route(
            "/directories/:slug/blog-posts/ext",
            get(blog::list_directory_blog_posts_ext),
        )
        .route(
            "/newsletters",
            get(newsletter::list_newsletters).post(newsletter::create_newsletter),
        )
        .route(
            "/newsletters/:id",
            get(newsletter::get_newsletter)
                .put(newsletter::update_newsletter)
                .delete(newsletter::delete_newsletter),
        )
        .route(
            "/newsletters/:id/generate",
            post(newsletter::generate_newsletter_content),
        )
        .route("/newsletters/:id/send", post(newsletter::send_newsletter))
        // Blog Generator (template-based AI content)
        .route("/blog-generate", post(blog_generator::generate_blog_posts))
        .route(
            "/blog-posts/:id/regenerate",
            post(blog_generator::regenerate_blog_post),
        )
        .route(
            "/blog-templates/:id/directories",
            get(blog_generator::get_template_directories)
                .post(blog_generator::set_template_directories),
        )
        // Blog Features (content decay, internal linking, AEO scoring, schema markup)
        .route("/blog/decay/scan", post(blog_features::scan_content_decay))
        .route(
            "/blog/decay/refresh/:id",
            post(blog_features::refresh_post_content),
        )
        .route(
            "/blog/internal-links/suggestions",
            get(blog_features::internal_link_suggestions),
        )
        .route(
            "/blog/internal-links/add",
            post(blog_features::add_internal_link),
        )
        .route(
            "/blog/internal-links/:post_id/:target_id",
            delete(blog_features::remove_internal_link),
        )
        .route("/blog/aeo/score/:id", post(blog_features::score_post_aeo))
        .route(
            "/blog/aeo/scan-all",
            post(blog_features::score_all_posts_aeo),
        )
        .route("/blog/aeo/report", get(blog_features::aeo_report))
        .route(
            "/blog/schema/generate/:id",
            post(blog_features::generate_schema_markup),
        )
        .route(
            "/blog/schema/generate-all",
            post(blog_features::generate_all_schema),
        )
        // Content Research & Strategy Engine
        .route(
            "/research/topics",
            get(content_research::list_topics).post(content_research::create_topic),
        )
        .route(
            "/research/topics/:id",
            put(content_research::update_topic).delete(content_research::delete_topic),
        )
        .route("/research/run", post(content_research::research_topic))
        .route(
            "/research/questions",
            get(content_research::get_research_questions),
        )
        .route(
            "/research/questions/:id/use-as-keyword",
            post(content_research::use_question_as_keyword),
        )
        .route(
            "/research/draft-post",
            post(content_research::draft_post_from_question),
        )
        .route("/research/bulk", post(content_research::bulk_research))
        .route(
            "/research/bulk/preview",
            post(content_research::bulk_research_preview),
        )
        .route(
            "/research/integrations",
            get(content_research::list_integrations).post(content_research::save_integration),
        )
        .route(
            "/research/integrations/:provider",
            delete(content_research::delete_integration),
        )
        .route(
            "/crm/contacts",
            get(crm::list_contacts).post(crm::create_contact),
        )
        .route(
            "/crm/contacts/:id",
            get(crm::get_contact)
                .put(crm::update_contact)
                .delete(crm::delete_contact),
        )
        .route("/crm/contacts/search", get(crm::search_contacts))
        .route(
            "/crm/pipelines",
            get(crm::list_pipelines).post(crm::create_pipeline),
        )
        .route(
            "/crm/pipelines/:id",
            get(crm::get_pipeline)
                .put(crm::update_pipeline)
                .delete(crm::delete_pipeline),
        )
        .route("/crm/deals", get(crm::list_deals).post(crm::create_deal))
        .route(
            "/crm/deals/:id",
            get(crm::get_deal)
                .put(crm::update_deal)
                .delete(crm::delete_deal),
        )
        .route(
            "/directories/:slug/crm/stats",
            get(crm::directory_crm_stats),
        )
        .route(
            "/legal-pages",
            get(legal::list_legal_pages).post(legal::create_legal_page),
        )
        .route(
            "/legal-pages/:id",
            get(legal::get_legal_page)
                .put(legal::update_legal_page)
                .delete(legal::delete_legal_page),
        )
        .route("/deals", get(deals::list_deals).post(deals::create_deal))
        .route("/deals/featured", get(deals::list_featured_deals))
        .route(
            "/deals/:id",
            get(deals::get_deal)
                .put(deals::update_deal)
                .delete(deals::delete_deal),
        )
        .route("/deals/:id/page", get(deals::get_deal_page))
        .route("/deals/:id/claim", post(deals::claim_deal))
        .route("/deals/:id/redeem", post(deals::redeem_deal))
        .route("/deals/:id/redemptions", get(deals::list_deal_redemptions))
        .route("/deals/redemptions/:rid/use", post(deals::use_redemption))
        .route("/deals/redemptions/expire", post(deals::expire_redemptions))
        .route(
            "/deals/redemptions/code/:code",
            get(deals::lookup_redemption),
        )
        .route("/directories/:slug/deals", get(deals::list_directory_deals))
        .route(
            "/directories/:slug/businesses/:business_id/deals",
            get(deals::list_business_deals),
        )
        .route("/submissions", get(submissions::list_submissions))
        .route(
            "/submissions",
            post(submissions::create_submission).route_layer(middleware::from_fn(
                crate::security::rate_limit::public_write_rate_limit,
            )),
        )
        .route(
            "/submissions/:id",
            get(submissions::get_submission)
                .put(submissions::update_submission)
                .delete(submissions::delete_submission),
        )
        .route(
            "/submissions/:id/approve",
            post(submissions::approve_submission),
        )
        .route(
            "/submissions/:id/reject",
            post(submissions::reject_submission),
        )
        // ??? SEO routes
        // Operator-only: seo.rs checks NO caller at all, and the app's flat role model hands every
        // public signup the tenant role `admin`, so an unguarded route let any free account read
        // every city's sitemap config, rewrite another city's config, and force a global
        // regeneration. The sibling /seo/submission-settings is operator-gated inside its handler;
        // the seo group now carries the same gate as the rest of the operation console.
        .route(
            "/seo/:page_type/:page_id",
            get(seo::get_seo_meta)
                .put(seo::update_seo_meta)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/seo/sitemap-config",
            get(seo::list_all_sitemap_configs)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/seo/sitemap-config/:directory_id",
            get(seo::get_sitemap_config)
                .put(seo::update_sitemap_config)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/seo/regenerate-sitemap",
            post(seo::regenerate_sitemap)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // W30 — satellite town approval. A town page used to publish on listing count alone,
        // with no human decision; now each town is approved one at a time and the city has a
        // master switch. `set_*` first: `:directory_id` then the town key.
        .route(
            "/seo/satellite-towns/:directory_id",
            get(satellite::list_satellite_towns)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/seo/satellite-towns/:directory_id/detect",
            post(satellite::detect_nearby_towns)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/seo/satellite-towns/:directory_id/:town_key",
            put(satellite::set_town_approval)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/seo/satellite-settings/:directory_id",
            put(satellite::set_satellite_include)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // B91/B117 gap #10 — nightly sitemap submission: admin-editable settings
        // (targets, cadence, enable) + a run-now endpoint; the scheduler in main
        // drives the configured passes.
        .route(
            "/seo/submission-settings",
            get(seo_submission::get_settings).put(seo_submission::update_settings),
        )
        .route("/seo/run-submission", post(seo_submission::run_now))
        .route("/sitemap.xml", get(seo::generate_sitemap))
        .route("/robots.txt", get(seo::get_robots_txt))
        // Subfolder routing clash report — directories whose slug shadows a
        // top-level route and therefore cannot be served at /<slug>.
        .route("/seo/subfolder-clashes", get(subfolder::clashes_handler))
        .route("/search/filters/:directory_id", get(search::get_filters))
        .route(
            "/search/config",
            get(search::list_search_configs).post(search::create_search_config),
        )
        .route(
            "/search/config/:directory_id",
            get(search::get_search_config).put(search::update_search_config),
        )
        .route("/search", get(search::search_businesses))
        .route("/search/suppliers", get(search::search_suppliers))
        .route("/blog-qa/search-all", get(blog_qa::search_all))
        .route("/cities", get(zaarhub_cities::list_cities))
        .route("/categories", get(categories::list_all_categories))
        .route(
            "/category-image/:slug",
            get(categories::serve_category_image),
        )
        // Public aliases for frontend
        .route("/stats/public", get(zaarhub::get_homepage))
        .route("/subscription-plans", get(monetization::list_plans))
        // Phase 2: Multi-category system
        .route(
            "/categories/filter-options",
            get(category_system::get_filter_options),
        )
        .route(
            "/businesses/:id/categories",
            get(category_system::get_business_categories)
                .put(category_system::set_business_categories)
                .post(category_system::set_business_categories),
        )
        .route(
            "/businesses/:id/categories/:category_id",
            delete(category_system::delete_business_category),
        )
        .route(
            "/businesses/bulk/categories",
            post(category_system::bulk_assign_categories),
        )
        .route(
            "/businesses/:id/category-requests",
            post(category_system::create_category_request),
        )
        .route(
            "/category-requests",
            get(category_system::list_category_requests),
        )
        .route(
            "/category-requests/:id/approve",
            post(category_system::approve_category_request),
        )
        .route(
            "/category-requests/:id/deny",
            post(category_system::deny_category_request),
        )
        // Community posts (BL27)
        .route(
            "/community/posts",
            get(blog::list_community_posts).post(blog::create_community_post),
        )
        .route(
            "/community/posts/:id",
            get(blog::get_blog_post)
                .put(blog::update_community_post)
                .delete(blog::delete_blog_post),
        )
        // Q&A Automation
        .route("/blog-qa/fetch-keywords", post(blog_qa::fetch_keywords))
        .route("/blog-qa/generate-posts", post(blog_qa::generate_posts))
        .route("/blog-qa/keywords", get(blog_qa::list_keywords))
        .route("/blog-qa/generate-digest", post(blog_qa::generate_digest))
        .route("/blog-qa/send-digest", post(blog_qa::send_digest))
        .route("/blog-qa/schedule-weekly", post(blog_qa::schedule_weekly))
        .route(
            "/integration-configs",
            get(blog_qa::list_configs).post(blog_qa::save_config),
        )
        .route(
            "/integration-configs/:provider",
            get(blog_qa::get_config).delete(blog_qa::delete_config),
        )
        // ??? Answer-First article generator + CoreSwift tenant setup
        .route(
            "/admin/articles/generate-answer-first",
            post(answer_first::generate_answer_first),
        )
        .route(
            "/admin/articles/suggest-competitors",
            post(answer_first::suggest_competitors),
        )
        .route(
            "/admin/core-swift/setup-tenant",
            post(answer_first::setup_core_swift_tenant),
        )
        .route(
            "/admin/core-swift/test-connection",
            post(answer_first::test_core_swift_connection),
        )
        // RFQ Marketplace (BL24)
        .route("/b2b/rfqs/stats", get(rfq::rfq_stats))
        .route("/b2b/rfqs/my", get(rfq::my_rfqs))
        .route("/b2b/rfqs", get(rfq::list_rfqs).post(rfq::create_rfq))
        .route("/b2b/rfqs/:id", get(rfq::get_rfq).patch(rfq::update_rfq))
        .route(
            "/b2b/rfqs/:id/bids",
            get(rfq::list_bids).post(rfq::submit_bid),
        )
        .route("/b2b/rfqs/:id/bids/:bid_id/accept", post(rfq::accept_bid))
        .route("/b2b/rfqs/:id/bids/:bid_id/reject", post(rfq::reject_bid))
        // NOTE: /b2b/rfqs/:id/messages deliberately lives in the AUTHENTICATED router below — an
        // RFQ thread is private to the posting business and its bidders, and the handler needs the
        // Claims the auth_guard injects in order to check that.
        // Lead Sharing (BL25)
        .route("/b2b/leads", post(lead_sharing::share_lead))
        .route("/b2b/leads/available", get(lead_sharing::available_leads))
        .route("/b2b/leads/my", get(lead_sharing::my_leads))
        .route("/b2b/leads/:id/claim", post(lead_sharing::claim_lead))
        // Co-op Buying Groups (BL26)
        .route(
            "/b2b/co-op/groups",
            get(coop::list_groups).post(coop::create_group),
        )
        .route("/b2b/co-op/groups/:id", get(coop::get_group))
        .route("/b2b/co-op/groups/:id/join", post(coop::join_group))
        .route("/b2b/co-op/groups/:id/deals", post(coop::create_deal))
        .route("/b2b/co-op/my-groups", get(coop::my_groups))
        .route("/b2b/co-op/deals/active", get(coop::active_deals))
        .route("/b2b/co-op/deals/:id/commit", post(coop::commit_to_deal))
        // B2B Marketplace (Phase 4 — BL23)
        .route(
            "/b2b/register",
            post(b2b::b2b_register).route_layer(middleware::from_fn(
                crate::security::rate_limit::login_rate_limit,
            )),
        )
        // Supplier onboarding invite link (card B82) — the token is the credential, so these
        // sit in `is_public` (mail-client links have no session). The admin mint above stays
        // behind `operator_guard`.
        .route(
            "/listing-invites/:token",
            get(listing_invite::get_listing_invite),
        )
        .route(
            "/listing-invites/:token/complete",
            post(listing_invite::complete_listing_invite),
        )
        .route(
            "/b2b/products",
            get(b2b::search_products).post(b2b::create_product),
        )
        .route("/b2b/products/my", get(b2b::my_products))
        .route("/b2b/products/export", get(b2b::export_products))
        .route("/b2b/products/import", post(b2b::import_products))
        .route(
            "/b2b/products/:id",
            get(b2b::get_product)
                .put(b2b::update_product)
                .delete(b2b::delete_product),
        )
        .route("/b2b/suppliers", get(b2b::list_suppliers))
        .route("/b2b/orders", post(b2b::place_order).get(b2b::my_orders))
        .route("/b2b/orders/:id", get(b2b::get_order))
        .route("/b2b/orders/:id/status", put(b2b::update_order_status))
        .route(
            "/b2b/messages",
            post(b2b::send_b2b_message).get(b2b::my_b2b_messages),
        )
        .route("/b2b/messages/:id/read", put(b2b::mark_message_read))
        // B2B Marketplace (Phase 3b — public)
        .route("/b2b/marketplace", get(b2b::marketplace))
        .route("/b2b/suppliers/:id/detail", get(b2b::supplier_detail))
        // B2B Supplier Discovery (Phase 3d — public)
        .route("/b2b/discover", get(b2b::discover_suppliers))
        // B2B Notifications (Phase 3e)
        .route("/b2b/notifications", get(b2b::my_notifications))
        .route(
            "/b2b/notifications/:id/read",
            put(b2b::mark_notification_read),
        )
        .route("/b2b/notifications/read-all", put(b2b::mark_all_read))
        // Supplier Portal (back office)
        .route(
            "/supplier/profile",
            get(supplier::get_supplier_profile).put(supplier::update_supplier_profile),
        )
        .route(
            "/supplier/delivery",
            put(supplier::update_delivery_settings),
        )
        .route(
            "/supplier/featured-product",
            put(supplier::set_featured_product),
        )
        .route("/supplier/stats", get(supplier::supplier_stats))
        .route("/b2b/orders/:id/fulfill", put(supplier::fulfill_order))
        .route(
            "/b2b/orders/:id/review",
            post(supplier::supplier_review_buyer),
        )
        // Scraper Engine — unified data import (BL15-21, BL24)
        .route("/scraper/providers", get(scraper::list_scraper_providers))
        .route("/scraper/import", post(scraper::data_import))
        .route(
            "/scraper/google-places",
            post(scraper::scrape_google_places),
        )
        .route(
            "/scraper/populate-category",
            post(scraper::populate_category),
        )
        .route("/listings", get(businesses::list_all_businesses))
        // ??? Analytics routes (Phase 3 Task 2)
        .route("/analytics/track", post(analytics::track_event))
        .route(
            "/analytics",
            get(analytics::list_events)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/analytics/by-directory/:directory_id",
            get(analytics::by_directory),
        )
        .route("/analytics/summary", get(analytics::get_summary))
        .route("/analytics/events", get(analytics::list_events))
        .route("/analytics/events/old", delete(analytics::purge_old_events))
        .route(
            "/analytics/demand-curve",
            get(demand_curve::get_demand_curve),
        )
        // ── Demand analytics (T1): the saleable data product ────────────────
        // Admin-auth, optionally scoped to one directory via ?directory_id=.
        // Settings (windows/bucket/top-N/export cap) are DB-backed and editable
        // from the admin "Demand Analytics" card.
        .route(
            "/analytics/demand/config",
            get(demand_analytics::demand_analytics_config)
                .put(demand_analytics::update_demand_analytics_config),
        )
        .route(
            "/analytics/demand/matrix",
            get(demand_analytics::demand_matrix),
        )
        .route(
            "/analytics/demand/rollups",
            get(demand_analytics::demand_rollups),
        )
        .route(
            "/analytics/demand/export",
            get(demand_analytics::demand_export),
        )
        // ??? Email routes
        .route(
            "/email/templates",
            get(email::list_templates)
                .post(email::create_template)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/email/templates/:id",
            get(email::get_template)
                .put(email::update_template)
                .delete(email::delete_template)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/email/placeholders",
            get(email::list_placeholders)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/email/templates/preview",
            post(email::preview_template)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/email/templates/:id/test-send",
            post(email::test_send_template)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/email/campaigns",
            get(email::list_campaigns).post(email::create_campaign),
        )
        .route(
            "/email/campaigns/:id",
            get(email::get_campaign)
                .put(email::update_campaign)
                .delete(email::delete_campaign),
        )
        .route("/email/campaigns/:id/send", post(email::send_campaign))
        // ??? Public / landing page routes
        .route("/d/:slug/blog", get(blog_pages::render_blog_list))
        .route(
            "/d/:slug/blog/:post_slug",
            get(blog_pages::render_blog_post),
        )
        .route("/public/homepage", get(public::homepage_data))
        // Dynamic OG image SVG generation (MUST come before :slug routes)
        .route(
            "/public/og/:page_type/:page_id",
            get(dynamic_og::dynamic_og_image),
        )
        // ??? Onboarding survey public endpoints (MUST come before :slug routes)
        .route(
            "/public/directories/:slug/survey/respond",
            post(onboarding_survey::public_submit_survey).route_layer(middleware::from_fn(
                crate::security::rate_limit::public_write_rate_limit,
            )),
        )
        .route(
            "/public/directories/:slug/survey",
            get(onboarding_survey::public_get_survey),
        )
        // Signup surfaces with no city (business / supplier portals): resolve the published
        // questionnaire for that audience and tell the client which directory slug to post to.
        .route(
            "/public/onboarding",
            get(onboarding_survey::public_get_onboarding_network),
        )
        // ? Public articles XML feed (RSS) (MUST come before :slug routes)
        .route(
            "/public/directories/:slug/articles.xml",
            get(articles_feed::articles_xml_feed),
        )
        .route(
            "/public/directories/:slug/news-sitemap.xml",
            get(blog_seo::news_sitemap),
        )
        .route(
            "/public/directories/:slug/blog/feed.xml",
            get(blog_seo::blog_rss_feed),
        )
        .route("/public/:slug", get(public::directory_data))
        .route("/public/:slug/:business_id", get(public::business_data))
        .route(
            "/landing-pages",
            get(public_pages::list_landing_pages).post(public_pages::create_landing_page),
        )
        .route(
            "/landing-pages/:id",
            get(public_pages::get_landing_page)
                .put(public_pages::update_landing_page)
                .delete(public_pages::delete_landing_page),
        )
        .route(
            "/landing-pages/:slug/publish",
            post(public_pages::toggle_publish),
        )
        .route(
            "/public-themes",
            get(public_pages::list_public_themes).post(public_pages::create_public_theme),
        )
        .route(
            "/public-themes/:id",
            get(public_pages::get_public_theme)
                .put(public_pages::update_public_theme)
                .delete(public_pages::delete_public_theme),
        )
        // ??? Public Pages module (Phase 3 Task 4) - aliases at /public-pages
        .route(
            "/public-pages",
            get(public_pages::list_landing_pages).post(public_pages::create_landing_page),
        )
        .route(
            "/public-pages/:id",
            get(public_pages::get_landing_page)
                .put(public_pages::update_landing_page)
                .delete(public_pages::delete_landing_page),
        )
        .route(
            "/directories/:slug/public-pages",
            get(public::list_directory_public_pages),
        )
        .route(
            "/public-pages/featured",
            get(public_pages::list_landing_pages),
        )
        .route(
            "/public-pages/:slug/publish",
            post(public_pages::toggle_publish),
        )
        // ??? Import/Export routes
        .route("/import", post(import_export::import_data))
        .route(
            "/import/logs",
            get(import_export::list_import_logs)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route("/import/logs/:id", get(import_export::get_import_log))
        .route(
            "/export/businesses/:directory_id",
            get(import_export::export_businesses),
        )
        .route(
            "/export/reviews/:directory_id",
            get(import_export::export_reviews),
        )
        .route(
            "/export/contacts/:directory_id",
            get(import_export::export_contacts),
        )
        // Complete per-entity export (B112): one entity, or a whole directory in bulk.
        .route(
            "/export/entity/kinds",
            get(entity_export::export_entity_kinds),
        )
        .route(
            "/export/entity/:kind/:id",
            get(entity_export::export_entity),
        )
        .route("/export/bulk/:kind", get(entity_export::export_bulk))
        .route(
            "/export/templates",
            get(import_export::list_export_templates).post(import_export::create_export_template),
        )
        .route(
            "/export/templates/:id",
            get(import_export::get_export_template)
                .put(import_export::update_export_template)
                .delete(import_export::delete_export_template),
        )
        .route(
            "/export/templates/:id/run",
            post(import_export::run_export_template),
        )
        // ??? Monetization routes (Phase 3 Task 3) - aliases at /monetization
        .route(
            "/monetization",
            get(monetization::monetization_dashboard)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/monetization/tiers",
            get(monetization::list_tiers).post(monetization::create_tier),
        )
        .route(
            "/monetization/tiers/:id",
            get(monetization::get_tier)
                .put(monetization::update_tier)
                .delete(monetization::delete_tier),
        )
        .route(
            "/monetization/subscriptions",
            get(monetization::list_subscriptions).post(monetization::create_subscription),
        )
        .route(
            "/monetization/subscriptions/:id",
            get(monetization::get_subscription)
                .put(monetization::update_subscription)
                .delete(monetization::delete_subscription),
        )
        // ??? Original monetization routes (keep backward compat)
        .route(
            "/tiers",
            get(monetization::list_tiers).post(monetization::create_tier),
        )
        .route(
            "/tiers/:id",
            get(monetization::get_tier)
                .put(monetization::update_tier)
                .delete(monetization::delete_tier),
        )
        .route(
            "/subscriptions",
            get(monetization::list_subscriptions).post(monetization::create_subscription),
        )
        .route(
            "/subscriptions/:id",
            get(monetization::get_subscription)
                .put(monetization::update_subscription)
                .delete(monetization::delete_subscription),
        )
        .route("/subscriptions/plans", get(monetization::list_plans))
        .route(
            "/subscriptions/upgrade",
            post(monetization::upgrade_subscription),
        )
        .route(
            "/subscriptions/downgrade",
            post(monetization::downgrade_subscription),
        )
        .route(
            "/subscriptions/features",
            get(monetization::check_feature_access),
        )
        .route(
            "/businesses/:id/subscription",
            get(monetization::business_subscription),
        )
        // (moved to category_system above)
        // ? Business self-serve ad submission (auth required)
        .route(
            "/businesses/:business_id/ads/submit",
            post(monetization::submit_business_ad),
        )
        .route(
            "/businesses/:business_id/ads",
            get(monetization::list_business_ads),
        )
        .route(
            "/businesses/:business_id/ads/earnings",
            get(monetization::get_business_ad_earnings),
        )
        .route(
            "/ad-zones",
            get(monetization::list_ad_zones).post(monetization::create_ad_zone),
        )
        .route(
            "/ad-zones/:id",
            get(monetization::get_ad_zone)
                .put(monetization::update_ad_zone)
                .delete(monetization::delete_ad_zone),
        )
        // &#128176; Sponsor & Ad Management (Phase 4)
        .route(
            "/sponsors",
            get(monetization::list_sponsors).post(monetization::create_sponsor),
        )
        .route(
            "/sponsors/:id",
            put(monetization::update_sponsor).delete(monetization::delete_sponsor),
        )
        .route(
            "/sponsors/:id/creatives",
            get(monetization::list_creatives).post(monetization::create_creative),
        )
        .route(
            "/creatives/:id",
            put(monetization::update_creative).delete(monetization::delete_creative),
        )
        .route(
            "/schedules",
            get(monetization::list_schedules).post(monetization::create_schedule),
        )
        .route(
            "/schedules/:id",
            put(monetization::update_schedule).delete(monetization::delete_schedule),
        )
        .route(
            "/ad-bookings",
            get(monetization::list_bookings).post(monetization::create_booking),
        )
        .route("/ad-bookings/:id", get(monetization::get_booking))
        .route(
            "/ad-bookings/:id/activate",
            post(monetization::activate_booking),
        )
        // .route("/ads/active/:directory_id", get(monetization::get_active_ads)) -- moved to public
        .route(
            "/earnings/:directory_id",
            get(monetization::get_earnings_summary),
        )
        .route("/approvals", get(monetization::list_approvals))
        .route("/approvals/:id/status", put(monetization::update_approval))
        .route(
            "/directories/:slug/ad-zones",
            get(monetization::directory_ad_zones),
        )
        // ??? Directory tier routes (Phase 3 Task 3)
        .route(
            "/monetization/directory-tiers",
            get(monetization::list_directory_tiers).post(monetization::create_directory_tier),
        )
        .route(
            "/monetization/directory-tiers/:id",
            get(monetization::get_directory_tier)
                .put(monetization::update_directory_tier)
                .delete(monetization::delete_directory_tier),
        )
        .route(
            "/monetization/directories/:slug/tier",
            get(monetization::directory_tier_by_slug),
        )
        // ??? Sponsored listing routes (Phase 3 Task 3)
        .route(
            "/monetization/sponsored-listings",
            get(monetization::list_sponsored_listings).post(monetization::create_sponsored_listing),
        )
        .route(
            "/monetization/sponsored-listings/:id",
            get(monetization::get_sponsored_listing)
                .put(monetization::update_sponsored_listing)
                .delete(monetization::delete_sponsored_listing),
        )
        .route(
            "/monetization/directories/:slug/sponsored-listings",
            get(monetization::directory_sponsored_listings),
        )
        // ??? Directory Notification routes (Phase 4)
        .route(
            "/monetization/notifications",
            get(monetization::list_notifications).post(monetization::create_notification),
        )
        .route(
            "/monetization/notifications/:id",
            put(monetization::update_notification).delete(monetization::delete_notification),
        )
        // ??? Call Tracking routes
        .route(
            "/call-logs",
            get(call_tracking::list_call_logs).post(call_tracking::create_call_log),
        )
        .route("/call-logs/:id", get(call_tracking::get_call_log))
        .route("/call-logs/:id/lead", put(call_tracking::update_call_lead))
        .route("/call-logs/stats", get(call_tracking::call_log_stats))
        .route(
            "/directories/:slug/call-logs",
            get(call_tracking::directory_call_logs),
        )
        // Per-directory tracking numbers. `directory_phone_numbers` existed with zero
        // callers (an unmounted handler); mounted here so the admin console's Calls card
        // can scope numbers to one directory instead of the fleet-wide list.
        .route(
            "/directories/:slug/phone-numbers",
            get(call_tracking::directory_phone_numbers),
        )
        // Per-directory category tree + visitor stats. The old `category_visitor_summary`
        // handler had zero routes (unmounted); the owner portal's Categories page needs the
        // parent/child tree and per-category analytics it computes. Handler guards the dir admin.
        .route(
            "/directories/:slug/category-stats",
            get(visitors::directory_category_stats),
        )
        .route(
            "/businesses/:id/call-logs",
            get(call_tracking::business_call_logs),
        )
        // Fleet-wide number management is operator-only: these carry PII (the number,
        // its forwarding target and owner) and, before this guard, any *authenticated*
        // tenant token could enumerate every number on the platform.
        .route(
            "/phone-numbers",
            get(call_tracking::list_phone_numbers)
                .post(call_tracking::create_phone_number)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/phone-numbers/:id",
            get(call_tracking::get_phone_number)
                .put(call_tracking::update_phone_number)
                .delete(call_tracking::delete_phone_number)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/phone-numbers/:id/provision",
            post(call_tracking::provision_phone_number)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ??? Phase 4: Data Company — Google Places, verifications, enrichment, bulk export
        .route(
            "/places/autocomplete",
            get(data_company::places_autocomplete),
        )
        .route("/places/details", get(data_company::place_details))
        .route("/yelp/search", get(data_company::yelp_search))
        .route("/yelp/details", get(data_company::yelp_details))
        .route(
            "/verifications",
            get(data_company::list_verifications).post(data_company::create_verification),
        )
        .route(
            "/verifications/:id",
            get(data_company::get_verification).put(data_company::update_verification),
        )
        .route(
            "/businesses/:id/verifications",
            get(data_company::business_verifications),
        )
        .route("/enrich/business", post(data_company::enrich_business))
        .route("/enrich/logs", get(data_company::list_enrichment_logs))
        // ── Enrichment cycle (T4): the rotating re-enrichment, admin-controlled ──
        // Cadence/batch/enabled live in enrichment_settings; the search provider is
        // read from provider_keys at call time (never hardcoded). A run with no
        // provider configured records a SKIP instead of faking success.
        .route(
            "/enrich/settings",
            get(enrichment::get_enrichment_settings).put(enrichment::update_enrichment_settings),
        )
        .route("/enrich/status", get(enrichment::enrichment_status))
        .route("/enrich/run", post(enrichment::run_enrichment_now))
        // B83 item 2 — ONE search: query every ENABLED enrichment source CONCURRENTLY and
        // return one merged record with per-field provenance (card B83).
        .route("/enrich/search", post(enrichment::search_all_sources))
        .route("/export/bulk", get(data_company::bulk_export))
        // ??? Phase 4: Automation — directory events, n8n bridge
        .route(
            "/directory-events",
            get(automation::list_events)
                .post(automation::create_event)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/directory-events/unprocessed",
            get(automation::unprocessed_events)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/directory-events/:id/process",
            post(automation::mark_event_processed)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route("/n8n/webhook", post(automation::n8n_webhook_receiver))
        .route("/n8n/health", get(automation::n8n_health))
        .route(
            "/available-providers",
            get(provider_keys_handler::list_available_providers),
        )
        .route("/webhooks/stripe", post(checkout_handler::stripe_webhook))
        .route("/webhooks/paypal", post(checkout_handler::paypal_webhook))
        // Data Pipeline (BL20) — public ingress endpoint
        .route("/pipeline/ingest", post(pipeline::pipeline_ingest))
        // 🏭 Published industry list — the verticals a directory can be built on (is_active only).
        // Read by the admin panel's Industries section; the route sits behind the app's normal
        // auth guard (it is NOT on the public allowlist).
        .route(
            "/industries/available",
            get(industries::list_available_industries),
        )
        // � Directory SEO & Content Infrastructure
        .route(
            "/directories/:id/services",
            get(services_locations::list_services).post(services_locations::create_service),
        )
        .route(
            "/directories/:id/services/:svc_id",
            put(services_locations::update_service).delete(services_locations::delete_service),
        )
        .route(
            "/directories/:id/locations",
            get(services_locations::list_locations).post(services_locations::create_location),
        )
        .route(
            "/directories/:id/locations/:loc_id",
            put(services_locations::update_location).delete(services_locations::delete_location),
        )
        .route(
            "/directories/:id/services/import",
            post(services_locations::csv_import),
        )
        .route(
            "/directories/:id/locations/import",
            post(services_locations::csv_import),
        )
        .route(
            "/directories/:id/programmatic-pages",
            get(content_seo::list_programmatic_pages),
        )
        .route(
            "/directories/:id/programmatic-pages/:page_id",
            get(content_seo::get_programmatic_page),
        )
        .route(
            "/directories/:id/programmatic-pages/generate",
            post(content_seo::generate_programmatic_pages),
        )
        .route(
            "/directories/:id/programmatic-pages/bulk-status",
            post(content_seo::bulk_update_page_status),
        )
        // ??? Trap Door hyper-niche SEO pages
        .route(
            "/directories/:id/trap-doors/generate",
            post(trap_doors::generate_trap_doors),
        )
        .route(
            "/directories/:id/trap-doors/preview",
            post(trap_doors::preview_trap_doors),
        )
        .route(
            "/directories/:id/trap-doors/available-factors",
            get(trap_doors::available_factors),
        )
        .route(
            "/directories/:id/trap-doors/pages",
            get(trap_doors::list_trap_door_pages),
        )
        .route(
            "/directories/:id/trap-doors/analytics",
            get(trap_doors::trap_door_analytics),
        )
        .route(
            "/directories/:id/trap-doors/scheduled-generate",
            post(trap_doors::scheduled_generate_trap_doors),
        )
        .route(
            "/programmatic-pages/:page_id/track",
            post(trap_doors::track_page_event),
        )
        .route(
            "/directories/:id/topics",
            get(content_seo::list_topics).post(content_seo::create_topic),
        )
        .route(
            "/directories/:id/topics/:topic_id",
            put(content_seo::update_topic).delete(content_seo::delete_topic),
        )
        .route(
            "/directories/:id/topics/bulk",
            post(content_seo::bulk_topic_action),
        )
        .route(
            "/directories/:id/topics/suggestions",
            get(content_seo::suggest_topics),
        )
        .route(
            "/directories/:id/authors",
            get(content_seo::list_authors).post(content_seo::create_author),
        )
        .route(
            "/directories/:id/authors/:author_id",
            put(content_seo::update_author).delete(content_seo::delete_author),
        )
        .route(
            "/directories/:id/ai-draft",
            post(content_seo::generate_ai_draft),
        )
        .route(
            "/directories/:id/repurpose",
            post(content_seo::repurpose_content),
        )
        .route(
            "/directories/:id/internal-links",
            get(content_seo::internal_link_suggestions),
        )
        .route(
            "/directories/:id/seo-fallbacks",
            get(seo_config::list_seo_fallbacks),
        )
        .route(
            "/directories/:id/seo-fallbacks/:page_type",
            put(seo_config::upsert_seo_fallback),
        )
        .route(
            "/directories/:id/schema-configs",
            get(seo_config::list_schema_configs),
        )
        .route(
            "/directories/:id/schema-configs/:schema_type",
            put(seo_config::upsert_schema_config),
        )
        .route(
            "/directories/:id/seo-settings",
            get(seo_config::get_dir_seo_settings).put(seo_config::update_dir_seo_settings),
        )
        .route(
            "/directories/:id/sitemap",
            get(seo_config::generate_sitemap),
        )
        .route("/auth/me", get(auth_handler::me))
        .route("/auth/password", put(auth_handler::change_password))
        // Card B52 — operator-only surfaces: auth_guard checks the JWT, never the role, so a free
        // visitor signup read these (visitor emails, global revenue, audit log, all tenants' keys).
        .route(
            "/dashboard/stats",
            get(admin::dashboard_stats)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // The buyer's OWN numbers — same shape, scoped to the directories their tenant owns. The
        // platform route above stays operator-only (B52); without this a customer's dashboard
        // asked for the platform view, was refused, and every tile stayed "—".
        .route("/me/dashboard-stats", get(admin::my_dashboard_stats))
        .route(
            "/domains",
            get(domains::list_domains)
                .post(domains::register_domain)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/domains/:domain_id",
            delete(domains::remove_domain)
                .put(domains::update_domain)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/domains/:domain_id/verify",
            post(domains::verify_domain)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // Feature 2 — is a mapping actually LIVE (DNS resolves + the URL answers)? Records what
        // was observed and refuses to call a domain live while its DNS points elsewhere.
        .route(
            "/domains/:domain_id/check",
            post(domains::check_domain_live)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // Feature 2 — the per-directory view: every host/path attached to one directory, plus the
        // subdomain to suggest under its network's root domain.
        .route(
            "/directories/:id/domains",
            get(domains::list_directory_domains)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route("/branding/:directory_id", put(branding::update_branding))
        .route(
            "/branding/:directory_id/upload",
            post(branding::upload_branding_asset),
        )
        .route(
            "/branding/:directory_id/extract",
            post(branding::extract_colors),
        )
        .route(
            "/members",
            get(admin::admin_members)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route("/portfolio/sync", post(admin::portfolio_sync))
        .route("/plans/:plan_id/domains", get(domains::check_plan_domains))
        // ??? Phase 4: API key management
        .route(
            "/api-keys",
            get(api_complete::list_api_keys)
                .post(api_complete::create_api_key)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/api-keys/:id",
            get(api_complete::get_api_key)
                .put(api_complete::update_api_key)
                .delete(api_complete::delete_api_key)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/api-keys/:id/usage",
            get(api_complete::get_api_key_usage)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route("/api-keys/verify", post(api_complete::verify_api_key))
        // ── the account's OWN keys (kanban t_7863696b) ─────────────────────────────────────
        // Tenant-scoped, not operator-scoped: these are the controls a customer uses in their
        // own settings — list, view (re-auth), regenerate (atomic).
        .route("/me/api-keys", get(api_key_auto::my_keys))
        .route(
            "/me/api-keys/:id/reveal",
            post(api_key_auto::reveal_api_key),
        )
        .route(
            "/me/api-keys/:id/regenerate",
            post(api_key_auto::regenerate_api_key),
        )
        // ── a DIRECTORY's own key (kanban t_421ba945) ──────────────────────────────────────
        // Operator-only, directory-scoped: mint / list / rotate / revoke / reveal the one credential
        // a per-directory principal uses against /admin/mcp. Every query is scoped by directory_id,
        // so a key can never span two directories and a foreign directory id answers 404.
        .route(
            "/directories/:id/api-keys",
            get(api_key_auto::list_directory_keys)
                .post(api_key_auto::create_directory_key)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/directories/:id/api-keys/:key_id",
            delete(api_key_auto::revoke_directory_key)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/directories/:id/api-keys/:key_id/rotate",
            post(api_key_auto::rotate_directory_key)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/directories/:id/api-keys/:key_id/reveal",
            // SESSION-ONLY (no `operator_guard` here): the handler classifies the bearer itself —
            // an API key is refused 403 (a read-only key must never read back a read+write key),
            // a missing credential is 401, and only a live operator session reaches the reveal.
            post(api_key_auto::reveal_directory_key),
        )
        // ??? Phase 4: Webhook management
        .route(
            "/webhooks",
            get(api_complete::list_webhooks)
                .post(api_complete::create_webhook)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/webhooks/:id",
            get(api_complete::get_webhook)
                .put(api_complete::update_webhook)
                .delete(api_complete::delete_webhook)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/webhooks/:id/deliveries",
            get(api_complete::list_webhook_deliveries)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ── Business SEO Articles (card B91 / B117 gap #2) — src/handlers/business_articles.rs
        // had SEVEN handlers and ZERO routes; business_articles held 0 rows and the engine was
        // curl-only. Operator-guarded generate/list/update/delete/weekly are wired here; the public
        // impression/click beacon is an anonymous POST (see `is_public`).
        .route(
            "/directories/:id/business-articles",
            get(business_articles::list_articles)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/directories/:id/business-articles/generate",
            post(business_articles::generate_article)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/business-articles/:id",
            put(business_articles::update_article)
                .delete(business_articles::delete_article)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/business-articles/:id/generate-weekly",
            post(business_articles::generate_weekly)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // Public impression/click beacon fired by the rendered article page (no session).
        .route(
            "/business-articles/:id/track",
            post(business_articles::track_article_event),
        )
        // The article engine's public READ. `GET /api/v1/articles/:slug` is promised by the
        // served help page ("Serve article publicly") but was never mounted, so the documented
        // address answered the API 404 and the article was unreachable there. The rendered page
        // canonicalises to the one public url per record (`/<city>/articles/<slug>`), so it is a
        // view of the same article, not a second indexable url.
        .route("/articles/:slug", get(business_articles::serve_article))
        // ??? Provider keys management
        .route(
            "/provider-keys",
            get(provider_keys_handler::list_provider_keys)
                .post(provider_keys_handler::upsert_provider_key)
                // Live directory credentials: staff/directory principals only — an owner's
                // visitor-account session must never read or write them (it carries the
                // platform tenant, so tenant_guard alone let it through).
                .route_layer(middleware::from_fn_with_state(
                    s.clone(),
                    staff_principal_guard,
                )),
        )
        .route(
            "/provider-keys/:provider",
            put(provider_keys_handler::upsert_provider_key)
                .delete(provider_keys_handler::delete_provider_key)
                .route_layer(middleware::from_fn_with_state(
                    s.clone(),
                    staff_principal_guard,
                )),
        )
        // B39 — the scoped view: what key is in force for ONE directory, and where it comes
        // from (own / inherited from its network / platform). Masked previews only.
        .route(
            "/provider-keys/effective",
            get(provider_keys_handler::list_effective_keys).route_layer(
                middleware::from_fn_with_state(s.clone(), staff_principal_guard),
            ),
        )
        .route(
            "/provider-keys/:provider/test",
            get(provider_keys_handler::test_provider_key)
                // Fleet standard: a REAL probe (coreswift hits the hub), so a
                // revoked key cannot report "configured: true".
                .post(coreswift_integration_handler::test_provider_key_live)
                .route_layer(middleware::from_fn_with_state(
                    s.clone(),
                    staff_principal_guard,
                )),
        )
        // ── Integration Center: canonical CoreSwift spoke endpoints ──
        // Fleet standard /opt/swift/docs/integration-center-standard-2026-09-20.md
        // THE INBOUND PATH: MultiDirectory captures the lead, CoreSwift is the hub.
        .route(
            "/integrations/coreswift/status",
            get(coreswift_integration_handler::coreswift_status)
                .route_layer(middleware::from_fn_with_state(s.clone(), tenant_guard)),
        )
        .route(
            "/integrations/coreswift/lists",
            get(coreswift_integration_handler::coreswift_lists),
        )
        .route(
            "/integrations/coreswift/push",
            post(coreswift_integration_handler::coreswift_push),
        )
        // ── Card B67: the NATIVE connection — connect / test / status / lists / disconnect.
        // Operator-only (credentials move captures between accounts), the same guard the rest
        // of the operator surface uses.
        .route(
            "/integrations/coreswift/connection/targets",
            get(coreswift_integration_handler::coreswift_connection_targets)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/integrations/coreswift/connection",
            get(coreswift_integration_handler::coreswift_connection_get)
                .post(coreswift_integration_handler::coreswift_connection_save)
                .delete(coreswift_integration_handler::coreswift_connection_delete)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/integrations/coreswift/connection/test",
            post(coreswift_integration_handler::coreswift_connection_test)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/integrations/coreswift/connection/lists",
            get(coreswift_integration_handler::coreswift_connection_lists)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ── Card B111: native per-entity sync — push ONE record or ALL of a kind in a directory,
        // with resumable per-record state. Directory-admin scoped (claims_from_headers + assert
        // directory admin, like the export routes), so the admin panel drives it with its own token.
        .route(
            "/integrations/coreswift/sync/kinds",
            get(entity_sync::sync_kinds),
        )
        .route(
            "/integrations/coreswift/sync/state",
            get(entity_sync::sync_state),
        )
        .route(
            "/integrations/coreswift/sync/push",
            post(entity_sync::sync_push),
        )
        .route(
            "/integrations/coreswift/sync/push-all",
            post(entity_sync::sync_push_all),
        )
        // ── CoreSwift dispatch doors — the directory side (Builds' lane) ──
        // The "Best of" admin tab drives every route in this block (the census gate:
        // each route has a console caller). The webhook below is the machine-only
        // exception — CoreSwift POSTs it, no console screen calls it.
        .route(
            "/integrations/coreswift/dispatch/niches",
            get(dispatch::niches),
        )
        .route(
            "/integrations/coreswift/dispatch/contractors",
            get(dispatch::contractors),
        )
        .route(
            "/integrations/coreswift/dispatch/contractors/:contractor_id",
            get(dispatch::get_contractor),
        )
        .route(
            "/integrations/coreswift/dispatch/contractors/:contractor_id/jobs",
            get(dispatch::get_contractor_jobs),
        )
        .route(
            "/integrations/coreswift/dispatch/jobs",
            get(dispatch::list_jobs).post(dispatch::create_job),
        )
        .route(
            "/integrations/coreswift/dispatch/jobs/:job_id",
            get(dispatch::get_job),
        )
        // Inbound webhook CoreSwift registers for its outbound `job.status_changed`
        // event. Public (machine-only) — see route_policy.rs PUBLIC_ROUTES.
        .route(
            "/webhooks/coreswift/job-status-changed",
            post(dispatch::webhook_job_status),
        )
        // Round 5 T0 — named keys: delete ONE key by id, and promote one key to default.
        .route(
            "/provider-keys/id/:id",
            delete(provider_keys_handler::delete_provider_key_by_id)
                .put(provider_keys_handler::update_provider_key_by_id)
                .route_layer(middleware::from_fn_with_state(
                    s.clone(),
                    staff_principal_guard,
                )),
        )
        .route(
            "/provider-keys/id/:id/default",
            post(provider_keys_handler::set_default_provider_key).route_layer(
                middleware::from_fn_with_state(s.clone(), staff_principal_guard),
            ),
        )
        // B39 — deactivate a key (the value stays; the resolver stops choosing it) or bring it back.
        .route(
            "/provider-keys/id/:id/active",
            post(provider_keys_handler::set_provider_key_active).route_layer(
                middleware::from_fn_with_state(s.clone(), staff_principal_guard),
            ),
        )
        // Feature 2 support — networks list + the root domain a subdomain mapping hangs off.
        // B91/B117 completeness inventory gap #3 — the network CRUD handlers (get/create/
        // update/delete/list-directories/branding) existed in handlers/networks.rs but were
        // UNROUTED, so a network could only be created via SQL. Routed here, operator-guarded
        // like the list it joins: a platform operator creates, edits and brands a network
        // from the admin panel. The delete handler refuses while directories still hang off it.
        .route(
            "/networks",
            get(networks::list_networks)
                .post(networks::create_network)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/networks/:id",
            get(networks::get_network)
                .put(networks::update_network)
                .delete(networks::delete_network)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/networks/:id/directories",
            get(networks::list_network_directories)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/networks/:id/branding",
            get(networks::get_network_branding)
                .put(networks::update_network_branding)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/networks/:id/root-domain",
            put(networks::set_root_domain)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ??? Payment provider management
        .route(
            "/payment-providers",
            get(checkout_handler::list_payment_providers)
                .post(checkout_handler::upsert_payment_provider),
        )
        .route(
            "/payment-providers/:provider_type",
            delete(checkout_handler::delete_payment_provider),
        )
        .route(
            "/checkout/create",
            post(checkout_handler::create_checkout_session),
        )
        .route(
            "/checkout/sessions",
            get(checkout_handler::list_checkout_sessions),
        )
        .route(
            "/checkout/session/:id",
            get(checkout_handler::get_checkout_session),
        )
        // 🏭 Industry taxonomy (`template_categories`) — the verticals a directory can be built
        // on. Managed end-to-end from the admin panel's Industries section: add, rename,
        // re-describe, reorder, publish/unpublish — no SQL, no code change. Operator-guarded
        // (these are the platform's own catalogue rows, not per-tenant data).
        .route(
            "/industries/catalogue",
            get(industries::list_catalogue)
                .post(industries::create_industry)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/industries/catalogue/:slug",
            put(industries::update_industry)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ? Visitor account routes (no auth — self-contained)
        .route(
            "/visitor/register",
            post(portal::visitor_register).route_layer(middleware::from_fn(
                crate::security::rate_limit::login_rate_limit,
            )),
        )
        .route(
            "/visitor/login",
            post(portal::visitor_login).route_layer(middleware::from_fn(
                crate::security::rate_limit::login_rate_limit,
            )),
        )
        .route(
            "/visitor/profile",
            get(portal::visitor_profile).put(portal::update_visitor_profile),
        )
        // ? Visitor wallet — the signed-in visitor's own loyalty wallet
        .route("/visitor/wallet", get(visitors::get_my_wallet))
        .route("/visitor/referrals", get(feed::my_referral))
        .route(
            "/visitor/referrals/generate",
            post(feed::generate_referral_code),
        )
        // ? Daily puzzles (ZaarHub app add-on) — guest-capable, optionally signed-in. Public:
        // the games are played by anonymous neighbors (guest_id in the body) as well as signed-in
        // ones; the handlers read the optional visitor token themselves.
        .route(
            "/games/visit",
            post(games::visit).route_layer(middleware::from_fn(
                crate::security::rate_limit::public_write_rate_limit,
            )),
        )
        .route(
            "/games/start",
            post(games::start).route_layer(middleware::from_fn(
                crate::security::rate_limit::public_write_rate_limit,
            )),
        )
        .route(
            "/games/attempts/:id/hint",
            post(games::hint).route_layer(middleware::from_fn(
                crate::security::rate_limit::public_write_rate_limit,
            )),
        )
        .route(
            "/games/attempts/:id/finish",
            post(games::finish).route_layer(middleware::from_fn(
                crate::security::rate_limit::public_write_rate_limit,
            )),
        )
        .route("/games/leaderboard", get(games::leaderboard))
        .route("/games/leaderboard/me", put(games::join_board))
        .route(
            "/games/save-streak",
            post(games::save_streak).route_layer(middleware::from_fn(
                crate::security::rate_limit::public_write_rate_limit,
            )),
        )
        // Per-directory games config (admin panel) — directory-admin scoped, like the loyalty
        // shelf; the handler itself asserts the caller administers that directory.
        .route(
            "/directories/:slug/games/config",
            get(games::get_game_config).put(games::set_game_config),
        )
        .route(
            "/directories/:slug/games/sponsors",
            post(games::create_game_sponsor),
        )
        // ── Referral programme (card B48) — operator-guarded admin half ─────────────────────
        // The visitor half (own code + stats) is directly above; these are the operator
        // controls: the pending queue, verify/reject, and the per-directory reward amounts.
        // Every call is operator-guarded, so the reward config can never be edited by a tenant.
        .route(
            "/admin/referrals",
            get(referral::list_referrals)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/referrals/:id/verify",
            post(referral::verify_referral)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/referrals/:id/reject",
            post(referral::reject_referral)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/referral-settings",
            get(referral::get_referral_settings)
                .put(referral::put_referral_settings)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ── Signup rewards (card B49) — operator-guarded admin half ───────────────────────
        // ONE per-directory rule, fired by EVERY signup path (customer, supplier, business
        // owner). Operator-guarded so a tenant can never edit the award amounts.
        .route(
            "/admin/signup-reward-settings",
            get(loyalty_native::get_signup_reward_settings)
                .put(loyalty_native::put_signup_reward_settings)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route("/visitor/loyalty/perks", get(visitors::my_redeemed_perks))
        // ? Anonymous tracking beacon (page views, sessions, events)
        .route("/visitors/track", post(visitors::track_visitor))
        .route("/visitors/page-view", post(visitors::track_page_view))
        .route("/visitors/event", post(visitors::track_visitor_event))
        .route("/visitors/session/:id/end", post(visitors::end_session))
        .route(
            "/visitors/business/:business_id",
            get(visitors::business_visitor_summary),
        )
        .route(
            "/visitors/business/:business_id/events",
            get(visitors::business_visitor_events),
        )
        .route("/visitor/favorites", get(visitors::list_favorites))
        .route(
            "/visitor/favorites/check/:business_id",
            get(visitors::check_favorite),
        )
        .route(
            "/visitor/favorites/:business_id",
            post(visitors::toggle_favorite),
        )
        // "Follow a business" (card B90, Nextdoor-style). Handlers extract the visitor JWT
        // themselves (routes are before auth_guard); the public POST/GET are in the allowlist.
        .route("/visitor/follows", get(visitors::list_follows))
        .route(
            "/visitor/follows/check/:business_id",
            get(visitors::check_follow),
        )
        .route(
            "/visitor/follows/:business_id",
            post(visitors::toggle_follow),
        )
        // "Recommend a business" (card B90, Nextdoor-style) — a public endorsement with a public
        // count, distinct from Save/Follow. Same shape as follows: the handlers extract the visitor
        // JWT themselves (routes are before auth_guard); the public GET-check and the visitor POST
        // are in the allowlist.
        .route(
            "/visitor/recommendations/check/:business_id",
            get(visitors::check_recommend),
        )
        .route(
            "/visitor/recommendations/:business_id",
            post(visitors::toggle_recommend),
        )
        .route(
            "/visitor/recommendations",
            get(visitors::list_recommendations),
        )
        // ? Micro-Polls (v2: public GET, visitor/require auth for vote/create/close)
        .route("/polls", get(polls::list_polls).post(polls::create_poll))
        .route("/polls/:id", get(polls::get_poll))
        .route("/polls/:id/vote", post(polls::cast_vote))
        .route("/polls/:id/close", post(polls::close_poll))
        // ? Community Events with RSVP (Stage 3)
        .route(
            "/events",
            get(events::list_events).post(events::create_event),
        )
        .route("/events/:id", get(events::get_event))
        .route("/events/:id/rsvp", post(events::rsvp_event))
        .route("/events/:id/attendees", get(events::list_attendees))
        .route("/events/:id/cancel", post(events::cancel_event))
        .route("/events/:id/edit", post(events::edit_event))
        .route("/events-page", get(events::events_page))
        // Neighborhood Feed routes (Stage 4)
        .route("/feed", get(feed::get_feed))
        .route("/feed-page", get(feed::feed_page))
        // Server-rendered saved places page (auth via auth_guard)
        .route("/saved-places", get(public::saved_places_page))
        // ? Portal + Loyalty routes (authenticated — JWT required)
        .route("/portal/business/profile", get(portal::business_profile))
        .route(
            "/portal/business/dashboard",
            get(business_dashboard::business_dashboard),
        )
        // Owner-scoped CSV export of every city page that mentions a business (work-queue
        // line 86/90) — the detail behind the back-office "Download report" button.
        .route(
            "/portal/business/:business_id/page-links.csv",
            get(business_dashboard::business_page_links_csv),
        )
        // Owner-scoped PDF client report (work-queue line 86 item 3) — the same
        // data as the CSV, rendered as a downloadable report.
        .route(
            "/portal/business/:business_id/report.pdf",
            get(business_dashboard::business_report_pdf),
        )
        // Owner-scoped listing meta (card B131): the business portal's CTA control used to
        // PUT a non-existent /biz/:id/meta and 404 on every save. Private (auth_guard below).
        .route(
            "/portal/business/:id/meta",
            put(portal::update_business_meta),
        )
        // Stripe Connect onboarding for payouts (card B143). The business owner connects a
        // Stripe account so the clearinghouse can reimburse THIS business, not just the
        // operator's network-level destination. Private (auth_guard below).
        .route(
            "/portal/business/payouts",
            get(business_payouts::payouts_status),
        )
        .route(
            "/portal/business/payouts/connect",
            post(business_payouts::payouts_connect),
        )
        .route(
            "/portal/business/payouts/refresh",
            post(business_payouts::payouts_refresh),
        )
        .route(
            "/portal/business/payouts/disconnect",
            post(business_payouts::payouts_disconnect),
        )
        // The IQS funnel proxy and the IS campaigns proxy were RETIRED with the IncentiveSwift
        // database coupling (kanban t_20e0bcd5). Loyalty is native Multi-Directory code and
        // CoreSwift CRM is the only external integration — there is no /iqs/* or /campaigns/list
        // route and no second database pool in this app any more.
        // Connected Services — API key integration for IS and CoreSwift
        .route(
            "/connected-services",
            get(connected_services::list_connected_services),
        )
        .route(
            "/connected-services/connect",
            post(connected_services::connect_service),
        )
        .route(
            "/connected-services/verify",
            post(connected_services::verify_service_key),
        )
        .route(
            "/connected-services/coreswift/check",
            get(connected_services::check_coreswift_connection),
        )
        .route(
            "/connected-services/:service",
            delete(connected_services::disconnect_service),
        )
        // RETIRED 2026-09-23 (David): the IncentiveSwift campaigns proxy
        // (`GET /connected-services/incentiveswift/campaigns`) was the only consumer of
        // the IS connect flow and is gone with it. CoreSwift lives on the routes above.
        // ??? Event Provider Pipeline (Phase 2A)
        .route(
            "/admin/directories/:directory_id/event-providers",
            get(event_providers::list_providers).post(event_providers::create_provider),
        )
        .route(
            "/admin/directories/:directory_id/event-providers/:provider_id",
            put(event_providers::update_provider).delete(event_providers::delete_provider),
        )
        .route(
            "/admin/event-providers/:provider_id/test",
            post(event_providers::test_provider),
        )
        .route(
            "/admin/event-providers/:provider_id/sync",
            post(event_providers::sync_provider),
        )
        .route(
            "/admin/event-providers/:provider_id/sync-status",
            get(event_providers::sync_status),
        )
        // RFQ threads: private to the poster and its bidders, so they sit behind auth_guard which
        // injects the Claims the handler checks (moved here from the unauthenticated router).
        .route(
            "/b2b/rfqs/:id/messages",
            get(rfq::get_rfq_messages).post(rfq::post_rfq_message),
        )
        .layer(middleware::from_fn_with_state(s.clone(), auth_guard))
        // ? Directory feature config (public GET, admin PUT)
        .route(
            "/directories/:id/features",
            get(portal::get_directory_features).put(portal::update_directory_features),
        )
        // ? Public endpoints (no auth required)
        .route(
            "/messages/:business_id",
            post(messaging::send_message).route_layer(middleware::from_fn(
                crate::security::rate_limit::public_write_rate_limit,
            )),
        )
        // Card B90 (Thumbtack parity) — "get multiple quotes for one job": fan a quote request out
        // to the other pros matched by category and area. Public like a direct message.
        .route(
            "/quotes/broadcast",
            post(messaging::broadcast_quote).route_layer(middleware::from_fn(
                crate::security::rate_limit::public_write_rate_limit,
            )),
        )
        .route(
            "/businesses/:id/claim",
            post(visitors::claim_business).route_layer(middleware::from_fn(
                crate::security::rate_limit::public_write_rate_limit,
            )),
        )
        // The public business page's preferred reviews call (approved rows only, no reviewer
        // address). Registered here so that page stops paying a 404 before its fallback.
        .route(
            "/businesses/:id/reviews",
            get(reviews::list_business_reviews_public),
        )
        // Two-step claim confirmation link (card B76) — the token IS the credential, so no JWT.
        .route("/claims/verify/:token", get(visitors::verify_claim_email))
        .route(
            "/businesses/:id/images",
            post(businesses::upload_business_images)
                .get(businesses::list_business_images)
                .put(businesses::set_business_images),
        )
        .route("/city-requests", get(visitors::get_city_requests))
        .route(
            "/city-requests",
            post(visitors::request_city).route_layer(middleware::from_fn(
                crate::security::rate_limit::public_write_rate_limit,
            )),
        )
        // ??? ZaarHub community frontend API (non-overlapping legacy routes, others migrated to zaarhub_cities)
        .route("/zaarhub/activity", get(zaarhub::get_activity))
        .route("/zaarhub/homepage", get(zaarhub::get_homepage))
        // Company identity for the site-wide footer (card 15 follow-up): public presentation
        // data (site name, headquarters city+state, contact email/phone) so the footer on every
        // page can render the same value the owner entered once. Read-only, no secrets.
        .route("/zaarhub/company", get(zaarhub::company_info))
        // The listing's own photo, when the stored reference is a Google photo NAME
        // (`places/…/photos/…`) that no browser can load directly. Public: it is a picture on a
        // public page. Answers 404 when the photo cannot be fetched, so the page hides the frame
        // instead of showing a broken image.
        .route(
            "/place-photo/:business_id/:index",
            get(place_photos::place_photo),
        )
        // Aggregate photo-cache counters (hits, misses, BILLED Google calls, bytes on disk).
        // Numbers only — no keys, no listing data — so the cache's effect is measurable.
        .route("/place-photo/cache-stats", get(place_photos::cache_stats))
        // Photo cache warm-up: ONE capped batch per call for the city that needs it most, so a
        // city reaches full card-photo coverage without a visitor paying the cold-call budget.
        // Billed Google calls happen here, so it follows the /cron/* identity rule (internal key
        // or a platform operator) and is never callable anonymously.
        .route(
            "/cron/photo-warm",
            post(place_photos::warm_up)
                .route_layer(middleware::from_fn_with_state(s.clone(), cron_guard)),
        )
        .route(
            "/zaarhub/business/:slug/:id",
            get(zaarhub::get_business_detail),
        )
        .route("/zaarhub/deals", get(zaarhub::list_featured_deals))
        .route("/zaarhub/events", get(zaarhub::list_featured_events))
        .route(
            "/spotlight/:id/feature",
            post(zaarhub::toggle_spotlight_featured),
        )
        // ??? ZaarHub City Pages API (Phase 4 — city_pages + business_listings CRUD)
        .route("/zaarhub/cities", get(zaarhub_cities::list_cities))
        .route("/zaarhub/cities/:slug", get(zaarhub::get_city_page))
        .route(
            "/zaarhub/cities/:slug/listings",
            get(zaarhub_cities::list_city_listings),
        )
        // Public city blog listing (published posts only) — backs the city blog list view.
        .route(
            "/zaarhub/cities/:slug/blog-posts",
            get(zaarhub::list_city_blog_posts),
        )
        .route("/zaarhub/listings/:id", get(zaarhub_cities::get_listing))
        .route("/zaarhub/categories", get(zaarhub_cities::list_categories))
        .route("/zaarhub/search", get(zaarhub_cities::search_listings))
        // Public loyalty enrolment list (t_42476493): the directory's active enrolled
        // businesses with their subscription multiplier, for listing badges with no auth.
        .route(
            "/directories/:slug/loyalty/businesses/public",
            get(loyalty_flow::public_businesses),
        )
        // ??? Editor's Picks (public GET + admin PATCH)
        .route(
            "/zaarhub/editors-picks",
            get(zaarhub_cities::list_editors_picks),
        )
        .route(
            "/zaarhub/admin/listings/:id/editors-pick",
            patch(zaarhub_cities::toggle_editors_pick),
        )
        // ??? ZaarHub Claim/Redemption endpoints (public, Phase 5)
        .route(
            "/zaarhub/listings/:id/offers",
            get(zaarhub_cities::listing_offers),
        )
        .route("/zaarhub/offers/:id", get(zaarhub_cities::get_offer))
        .route(
            "/zaarhub/offers/:id/claim",
            post(zaarhub_cities::claim_offer),
        )
        .route(
            "/zaarhub/claims/:visitor_id",
            get(zaarhub_cities::visitor_claims),
        )
        // Per-account Legal Library — public read of the resolved legal text (pop-up at the
        // point of use). Serves published text only, never another account's draft.
        .route(
            "/zaarhub/legal/resolved",
            get(legal_library::resolved_legal),
        )
        // ??? ZaarHub Analytics (public read-only)
        .route(
            "/zaarhub/analytics/overview",
            get(zaarhub_analytics::overview),
        )
        .route(
            "/zaarhub/analytics/cities",
            get(zaarhub_analytics::city_performance),
        )
        .route(
            "/zaarhub/analytics/offers",
            get(zaarhub_analytics::top_offers),
        )
        .route(
            "/zaarhub/analytics/claims",
            get(zaarhub_analytics::recent_claims),
        )
        .route(
            "/zaarhub/analytics/categories",
            get(zaarhub_analytics::category_breakdown),
        )
        // ── Operator support sessions (kanban t_498836c3) ──────────────────────────────
        // Leg 3 of David's tenancy rule: the operator switches INTO a tenant instead of being
        // handed its password. Both routes are operator-only; the minted token carries the target
        // account's own role, never the operator's. See handlers/impersonate.rs.
        .route(
            "/admin/impersonate",
            post(impersonate::impersonate)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // kanban t_a9c33fea — the ONE admin path a support session may call: the one that ends it.
        // It sits behind the same guard as every sibling (`operator_guard` admits exactly this path
        // for a session carrying the `impersonating` claim), and the handler does the durable stop
        // and hands back the operator's own fresh session.
        .route(
            "/admin/stop-impersonation",
            post(impersonate::stop_impersonation)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/admin/tenants",
            get(impersonate::list_tenants)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ??? ZaarHub Admin (legal pages + site config)
        .route(
            "/zaarhub/admin/legal",
            get(zaarhub_admin::list_legal_pages)
                .post(zaarhub_admin::save_legal_page)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/zaarhub/admin/legal/:slug",
            get(zaarhub_admin::get_legal_page)
                .delete(zaarhub_admin::delete_legal_page)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // Per-account Legal Library (fleet standard 2026-12-15). The handlers read the caller's
        // claims themselves (`resolve_admin_directory`: the operator may pass any directory_id, a
        // tenant-scoped admin only its own), so no route_layer guard — `auth_guard` alone keeps
        // the route private, and the API-key arm exchanges an `md_…` key for a session JWT.
        .route(
            "/zaarhub/admin/legal-library",
            get(legal_library::list_legal_library),
        )
        .route(
            "/zaarhub/admin/legal-library/:doc_key",
            put(legal_library::set_legal_document),
        )
        // B119: shared merge-field vocabulary + real-value preview for every editor.
        .route(
            "/zaarhub/admin/merge-fields",
            get(zaarhub_admin::list_merge_fields)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/zaarhub/admin/merge-fields/preview",
            post(zaarhub_admin::preview_merge_fields)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/zaarhub/admin/config",
            get(zaarhub_admin::get_site_config)
                .patch(zaarhub_admin::update_site_config)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ZaarHub Admin — Google Places provider key (save/test for Populate Businesses)
        .route(
            "/zaarhub/admin/provider-keys/google-places",
            get(zaarhub_admin::get_gplaces_key)
                .post(zaarhub_admin::save_gplaces_key)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/zaarhub/admin/provider-keys/google-places/test",
            post(zaarhub_admin::test_gplaces_key)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/zaarhub/admin/places/search",
            get(zaarhub_admin::places_text_search)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // Item 18 follow-on — a city's own centre, so the Populate panel's Radius control has
        // something to bias against for a city created after migration 170's seed.
        .route(
            "/zaarhub/admin/cities/:slug/coordinates",
            put(zaarhub_admin::set_city_coordinates)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // B120 — SELLABLE STANDARD: the sale handover. Activating a directory (operator-only)
        // creates the buyer's own admin login and transfers ownership of that ONE directory to
        // them; the public directory identity is untouched.
        .route(
            "/zaarhub/admin/directories/:slug/activate",
            post(zaarhub_admin::activate_directory)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // Portfolio-company accounts (kanban t_9479f495): give ONE of the owner's own companies an
        // account of its own. The minted tenant is marked `is_portfolio`, so it never appears in the
        // Customers list — the marker is what keeps the separation true once a company has an
        // account at all. Operator-only and idempotent (a second press mints nothing).
        .route(
            "/admin/portfolio/:id/account",
            post(zaarhub_admin::portfolio_account)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // Round 5 T3 - discovery queue: persisted per directory, franchise-filtered,
        // deduped against the directory's own businesses.
        .route(
            "/zaarhub/admin/discovery/queue",
            get(crate::handlers::discovery_queue::list_queue)
                .post(crate::handlers::discovery_queue::push_results)
                .delete(crate::handlers::discovery_queue::clear_queue)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/zaarhub/admin/discovery/queue/add-selected",
            post(crate::handlers::discovery_queue::add_selected)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // Round 6 (U2) — queue review UI: tick/untick rows + override an auto-mapped category.
        .route(
            "/zaarhub/admin/discovery/queue/select",
            post(crate::handlers::discovery_queue::set_selection)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/zaarhub/admin/discovery/queue/category",
            post(crate::handlers::discovery_queue::set_category)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // W25 — Refresh from Google: one batched job that refreshes the city's unclaimed listings
        // in place and adds what Google knows and the directory does not. Guarded inside the
        // handler by assert_directory_admin, so the city's own admin (a buyer) can run it for
        // their city while nobody else can.
        .route(
            "/zaarhub/admin/google-refresh/run",
            post(crate::handlers::google_refresh::run),
        )
        .route(
            "/zaarhub/admin/google-refresh/status",
            get(crate::handlers::google_refresh::status),
        )
        .route(
            "/zaarhub/admin/google-refresh/schedule",
            put(crate::handlers::google_refresh::set_schedule),
        )
        .route(
            "/zaarhub/admin/google-refresh/radius",
            put(crate::handlers::google_refresh::set_radius),
        )
        .route(
            "/zaarhub/admin/google-refresh/industry",
            put(crate::handlers::google_refresh::set_industry),
        )
        .route(
            "/ads/active/:directory_id",
            get(monetization::get_active_ads),
        )
        // ??? Public Spotlight & Notifications endpoints (Phase 4)
        .route(
            "/spotlight/:directory_id",
            get(monetization::get_spotlight_businesses),
        )
        .route(
            "/notifications/:directory_id",
            get(monetization::get_active_notifications),
        )
        // ZaarHub config is managed via PUT /directories/:id/features
        // ? Booking routes (no auth required)
        .route(
            "/directories/:slug/businesses/:business_id/available-slots",
            get(bookings::get_available_slots),
        )
        .route(
            "/directories/:slug/businesses/:business_id/book",
            post(bookings::create_booking),
        )
        // ? Public booking page (no auth required, also outside the auth middleware)
        .route("/book/:slug/:business_id", get(booking_page::booking_page))
        // ? Public IncentiveSwift campaign widget (no auth required, outside the auth middleware)
        .route(
            "/campaign/:slug/:business_id",
            get(campaign_widget::campaign_widget),
        )
        // ? Stage 5: Service Booking system (visitor booking flow)
        .route(
            "/bookings",
            post(bookings::create_service_booking).get(bookings::list_visitor_bookings),
        )
        .route("/bookings/:id", get(bookings::get_booking))
        .route(
            "/bookings/:id/status",
            post(bookings::update_booking_status),
        )
        .route("/bookings/:id/cancel", post(bookings::cancel_booking))
        .route(
            "/business/:business_id/bookings",
            get(bookings::list_business_bookings),
        )
        // ? Stage 5: Service Catalog (business services/products)
        .route(
            "/services",
            get(service_catalog::list_services).post(service_catalog::create_service),
        )
        .route(
            "/services/:id",
            get(service_catalog::get_service)
                .put(service_catalog::update_service)
                .delete(service_catalog::delete_service),
        )
        .route(
            "/businesses/:business_id/services",
            get(service_catalog::list_services_for_business),
        )
        // ? My Bookings server-rendered page
        .route("/my-bookings", get(public::my_bookings_page))
        // ? BL29: Pricing engine — admin routes
        .route(
            "/pricing/services",
            get(pricing::list_services)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        .route(
            "/pricing/services/:service_key",
            put(pricing::update_service_price),
        )
        .route(
            "/pricing/bundles",
            get(pricing::list_bundles).post(pricing::create_bundle),
        )
        .route(
            "/pricing/bundles/:id",
            get(pricing::get_bundle)
                .put(pricing::update_bundle)
                .delete(pricing::delete_bundle),
        )
        .route("/pricing/grandfather", post(pricing::set_grandfathered))
        .route(
            "/pricing/grandfather/:business_id",
            get(pricing::get_grandfathered),
        )
        // ? BL29: Pricing engine — public endpoint (no auth)
        .route("/pricing/public", get(pricing::public_pricing))
        // ??? Contact Intelligence Pipeline — monthly cron for unclaimed business enrichment
        // Card B56: NOT public — internal key or platform-operator JWT only.
        .route(
            "/cron/contact-intelligence",
            post(contact_intelligence::contact_intelligence_pipeline)
                .route_layer(middleware::from_fn_with_state(s.clone(), cron_guard)),
        )
        // W25 — Refresh from Google: one scheduled batch per city that is due. Same identity
        // rule as every other /cron/* trigger: internal key or a platform operator.
        .route(
            "/cron/google-refresh",
            post(crate::handlers::google_refresh::cron_refresh)
                .route_layer(middleware::from_fn_with_state(s.clone(), cron_guard)),
        )
        // ??? Content Queue routes (Phase 5 Task 3)
        .route(
            "/admin/content-queue",
            get(content_queue::list_queue).post(content_queue::add_job),
        )
        .route(
            "/admin/content-queue/:id",
            put(content_queue::update_job).delete(content_queue::cancel_job),
        )
        .route(
            "/admin/content-queue/bulk",
            post(content_queue::bulk_add_jobs),
        )
        // Card B56: NOT public — internal key or platform-operator JWT only.
        .route(
            "/cron/content-queue-worker",
            post(content_queue::process_content_queue)
                .route_layer(middleware::from_fn_with_state(s.clone(), cron_guard)),
        )
        // ??? Tag Automation + Tracked Links (Task 4)
        .route(
            "/admin/tag-rules",
            get(tag_automation::list_rules).post(tag_automation::create_rule),
        )
        .route(
            "/admin/tag-rules/:id",
            put(tag_automation::update_rule).delete(tag_automation::delete_rule),
        )
        .route(
            "/admin/tag-rules/execute",
            post(tag_automation::execute_rules_for_contact),
        )
        .route(
            "/admin/tracked-links",
            get(tag_automation::list_tracked_links).post(tag_automation::create_tracked_link),
        )
        .route(
            "/admin/tracked-links/:id",
            put(tag_automation::update_tracked_link).delete(tag_automation::delete_tracked_link),
        )
        .route(
            "/admin/tracked-links/bulk",
            post(tag_automation::bulk_create_tracked_links),
        )
        .route(
            "/admin/tracked-links/stats/:id",
            get(tag_automation::get_link_stats),
        )
        // ??? Onboarding Survey admin endpoints
        .route(
            "/admin/directories/:id/survey",
            get(onboarding_survey::get_survey_config).put(onboarding_survey::upsert_survey_config),
        )
        // Blog guardrails: review/auto mode, the daily cap, the minimum score and the queue.
        .route(
            "/admin/directories/:id/blog-guides",
            get(blog::list_blog_guides_handler),
        )
        .route(
            "/admin/directories/:id/blog-guardrails",
            get(blog::get_blog_guardrails_handler).put(blog::put_blog_guardrails_handler),
        )
        .route(
            "/admin/blog/review-queue",
            get(blog::blog_review_queue_handler),
        )
        // Business facts — the first-hand details drafts must use.
        .route(
            "/admin/directories/:id/business-facts",
            get(business_facts::list_facts).post(business_facts::create_fact),
        )
        .route(
            "/admin/business-facts/:id",
            axum::routing::put(business_facts::update_fact).delete(business_facts::delete_fact),
        )
        // Search Console + GA4: the real feedback loop (queries, decay, traffic).
        .route(
            "/admin/directories/:id/search-insights/connect",
            post(search_insights::connect),
        )
        .route(
            "/admin/directories/:id/search-insights/sync",
            post(search_insights::sync),
        )
        .route(
            "/admin/directories/:id/search-insights/summary",
            get(search_insights::summary),
        )
        .route(
            "/admin/directories/:id/search-insights",
            get(search_insights::status),
        )
        .route(
            "/admin/directories/:id/survey/toggle",
            post(onboarding_survey::toggle_survey),
        )
        // ✍️ Onboarding questionnaire builder + responses view (card B65)
        // The builder's type picker is served from the backend constant — never hardcoded.
        .route(
            "/admin/onboarding/question-types",
            get(onboarding_questionnaire::question_types),
        )
        // Card B68: the CoreSwift contact data points a question can be mapped onto, as a
        // pick-list for the builder (the hub's own contract — never hardcoded per directory).
        .route(
            "/admin/onboarding/coreswift-fields",
            get(onboarding_questionnaire::coreswift_fields),
        )
        .route(
            "/admin/directories/:id/questionnaires",
            get(onboarding_questionnaire::list_questionnaires),
        )
        .route(
            "/admin/directories/:id/questionnaires/:audience",
            get(onboarding_questionnaire::get_questionnaire)
                .put(onboarding_questionnaire::upsert_questionnaire)
                .delete(onboarding_questionnaire::delete_questionnaire),
        )
        .route(
            "/admin/directories/:id/questionnaires/:audience/responses",
            get(onboarding_questionnaire::list_responses),
        )
        // Card B68 drill-down: one response -> the person, every answer + its data point, and
        // everything that same person has answered elsewhere.
        .route(
            "/admin/directories/:id/questionnaires/:audience/responses/:response_id",
            get(onboarding_questionnaire::get_response_detail),
        )
        // ??? Cross-platform tag sync
        .route("/admin/tag-sync", post(tag_sync::sync_tag_across_platforms))
        // ??? City Requests admin endpoints
        .route(
            "/admin/directories/:id/city-requests",
            get(visitors::admin_get_city_requests),
        )
        .route(
            "/admin/directories/:id/city-requests/:request_id/mark-added",
            post(visitors::admin_mark_city_added),
        )
        // ? Business messaging - owner routes (auth required)
        .route("/messages/:business_id", get(messaging::list_messages))
        .route(
            "/messages/:business_id/unread",
            get(messaging::unread_count),
        )
        .route("/messages/:id/read", patch(messaging::mark_read))
        // ── ZaarCash loyalty messaging (card B92) ──────────────────────────────────────────
        // Public read: the homepage and every city page fetch their resolved, honest section
        // state from here. Admin read/write: operator-guarded (on/off + copy + CTA per network
        // or per standalone directory — a buyer edits their own programme from the panel).
        .route("/loyalty/messaging", get(loyalty_messaging::get_messaging))
        .route(
            "/loyalty-messaging/settings",
            get(loyalty_messaging::get_settings)
                .put(loyalty_messaging::put_settings)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ── Homepage configuration (card B86) ──────────────────────────────────────────────
        // Public read: the homepage fetches its resolved surface / hero / sections here.
        // Admin read+write: operator-guarded (a buyer configures their own home from the panel,
        // no SQL). The homepage belongs to the NETWORK or a standalone directory, never a city.
        .route("/homepage/config", get(homepage_config::get_public))
        .route(
            "/homepage-config/settings",
            get(homepage_config::get_settings)
                .put(homepage_config::put_settings)
                .route_layer(middleware::from_fn_with_state(s.clone(), operator_guard)),
        )
        // ── Request-body read deadline (kanban t_52b9f3c7) ──────────────────────────────────
        // Mounted INNERMOST: the FIRST layer added to a router is the one closest to the
        // handler, so `auth_guard` (added on the next line, after this one) stays OUTSIDE it.
        // A request with no credential is therefore answered 401 without the server ever
        // waiting for its body — proved live (probe leg O1: protected route, declared-but-absent
        // body, no credential -> 401 at t+0.01 s, while the same request WITH a session is
        // answered 408 at the bound).
        //
        // `route_layer` and not `layer`: it applies to the routes registered here (every
        // /api/v1 route) but NOT to this router's fallback, so a request that matches no route
        // is still answered at once (probe leg S3: POST /api/v1/<unmatched> -> 404 at
        // t+0.01 s, never held).
        //
        // Scope is decided by the middleware itself (method + declared body), so a route inside
        // this router that reads no body is passed through untouched — measured, not asserted
        // (probe legs N1/N2/S1/S2/S4, scope-census.txt). The deadline is NOT mounted on the
        // outer router at all (every route there is a GET) nor on the SPA fallback.
        .route_layer(middleware::from_fn_with_state(
            crate::body_deadline::BodyReadDeadline::from_secs(s.config.body_read_deadline_secs),
            crate::body_deadline::body_read_deadline_middleware,
        ))
        .layer(middleware::from_fn_with_state(s.clone(), auth_guard));

    // ??? Serve SPA frontend at root
    // Resolve the frontend directory at runtime so it works both in Docker
    // (bind-mounted at /opt/swift/multidirectory-rust/frontend) and on baremetal
    // (checked out at /opt/swift/apps/multi-directory/frontend).
    let frontend_path = [
        "/opt/swift/multidirectory-rust/frontend",
        "/opt/swift/apps/multi-directory/frontend",
        "./frontend",
    ]
    .iter()
    .map(std::path::Path::new)
    .find(|p| p.join("index.html").exists())
    .map(|p| p.to_string_lossy().to_string())
    .unwrap_or_else(|| "/opt/swift/multidirectory-rust/frontend".to_string());

    // ??? Load SPA index.html into memory for fast fallback
    let index_path = std::path::Path::new(&frontend_path).join("index.html");
    let index_html = std::fs::read_to_string(&index_path).unwrap_or_else(|_| {
        "<!DOCTYPE html><html><head><title>Multi-Directory</title></head><body><h1>Multi-Directory</h1><p>App starting...</p></body></html>".to_string()
    });

    // Load login.html or fall back to index.html
    let login_path = std::path::Path::new(&frontend_path).join("login.html");
    let login_html = std::fs::read_to_string(&login_path).unwrap_or_else(|_| index_html.clone());

    let index_content: Arc<str> = Arc::from(index_html);
    let login_content: Arc<str> = Arc::from(login_html);

    // ??? Clone index_content for the second closure
    let index_content2 = index_content.clone();

    // Clone state for host resolution before it enters move closures
    let _state_for_host = s.clone();
    let _config_for_host = s.config.clone();

    // ??? Combine: /api/v1/* API routes + static file server at /* + SPA fallback
    let app = Router::new()
        .route("/l/:short_code", get(tag_automation::track_link_click))
        // Trap door public pages
        .route("/p/:slug", get(trap_doors::serve_trap_door_page))
        // Dynamic OG images also available at root level (mirrors /api/v1/public/og/...)
        .route(
            "/public/og/:page_type/:page_id",
            get(dynamic_og::dynamic_og_image),
        )
        // ??? ZaarHub SSR city landing pages (public, SEO-optimized) — must be before fallback
        .route("/zaarhub/:slug/:id", get(zaarhub_ssr::render_listing_page))
        .route("/zaarhub/:slug", get(zaarhub_ssr::render_city_page))
        .route("/zaarhub", get(zaarhub_ssr::render_cities_index))
        // ??? ZaarHub legal pages (public SSR)
        .route("/legal/:slug", get(zaarhub_ssr::render_legal_page))
        // ??? ZaarHub newsletter signup surface (public SSR; posts to the same global
        //     endpoint as the city pages' footer form). Trailing-slash twin so a crawler
        //     that appends "/" never lands on a 404.
        .route("/register", get(zaarhub_ssr::render_register_page))
        .route("/register/", get(zaarhub_ssr::render_register_page))
        // ??? B2B Moat SSR pages (public: RFQ marketplace, co-op hub, lead exchange)
        .route("/rfq-marketplace", get(b2b_ssr::render_rfq_marketplace))
        .route("/rfq-marketplace/", get(b2b_ssr::render_rfq_marketplace))
        .route("/coop-hub", get(b2b_ssr::render_coop_hub))
        .route("/coop-hub/", get(b2b_ssr::render_coop_hub))
        .route("/lead-exchange", get(b2b_ssr::render_lead_exchange))
        .route("/lead-exchange/", get(b2b_ssr::render_lead_exchange))
        // ??? ZaarHub PR newsroom (public SSR; UNAPPROVED draft preview only — phase 1,
        //     no approval row, no distribution row). Index twins /newsroom + /newsroom/ +
        //     /newsroom.html; release permalinks /newsroom/<slug>/ (+ .html twin).
        .route("/newsroom", get(newsroom::render_newsroom_index))
        .route("/newsroom/", get(newsroom::render_newsroom_index))
        .route("/newsroom.html", get(newsroom::render_newsroom_index))
        .route("/newsroom/:slug", get(newsroom::render_newsroom_release))
        .route("/newsroom/:slug/", get(newsroom::render_newsroom_release))
        // ??? ZaarHub SEO (sitemap + robots)
        .route("/zaarhub-sitemap.xml", get(zaarhub_seo::sitemap_xml))
        .route("/zaarhub-robots.txt", get(zaarhub_seo::robots_txt))
        // ??? Subfolder SEO (2026-09-23): dynamic sitemap + robots that carry the
        // `/<directory-slug>/...` URLs. These shadow the static files of the same
        // name on purpose — the static copies are single-URL placeholders.
        .route("/sitemap.xml", get(subfolder::sitemap_handler))
        .route("/sitemap-static.xml", get(subfolder::sitemap_static_handler))
        .route("/sitemap-cities.xml", get(subfolder::sitemap_cities_handler))
        .route(
            "/sitemap-categories.xml",
            get(subfolder::sitemap_categories_handler),
        )
        .route(
            "/sitemap-businesses.xml",
            get(subfolder::sitemap_businesses_handler),
        )
        .route("/sitemap-articles.xml", get(subfolder::sitemap_articles_handler))
        .route("/robots.txt", get(subfolder::robots_handler))
        // ── Blog RSS at the pretty URL the feed advertises (2026-10-10) ──
        // blog_seo's feed sets its channel link and `<atom:link rel="self">` to
        // `<origin>/<dir-slug>/blog/feed.xml` (see origin_and_prefix), but the app only
        // served the feed at `/api/v1/public/directories/:slug/blog/feed.xml`. The pretty
        // path therefore fell to the fallback, where `is_asset_path()` sees `.xml` and
        // answers a plain 404 "Not found" — i.e. the self URL the feed advertises was
        // dead (measured 2026-10-10). Serve the same handler at the advertised path.
        .route("/:slug/blog/feed.xml", get(blog_seo::blog_rss_feed))
        // ── Publication RSS feeds (kanban t_f199b266) ──
        // Ten public feeds, one per ZaarHub publication, at /feeds/<slug>.xml.
        // Served by the app (nginx proxies every path here), built and cached so
        // Letterman being down degrades to the last good copy instead of a 5xx.
        .route("/feeds/:file", get(crate::feeds::serve_feed))
        // B142 — the IndexNow ownership key file. IndexNow only accepts a keyLocation at
        // the HOST ROOT (a nested path such as /api/v1/... is refused with HTTP 422), and
        // it re-fetches this PUBLIC url before it trusts a submission. 404 when unset, so
        // an unconfigured platform serves nothing.
        .route("/indexnow-key.txt", get(seo_submission::indexnow_key_file))
        // Uploaded media (kanban t_63ffc2de): a stable, publicly fetchable url for an image
        // uploaded through POST /api/v1/admin/media/upload. MUST be a real route (the SPA
        // fallback used to swallow /uploads/* and every stored asset url was dead).
        .route("/uploads/*path", get(audience::serve_media))
        // ── MCP door ──
        // POST /admin/mcp — the admin MCP door (kanban t_6a165e41). Its OWN credential (an `md_…`
        // API key, resolved per-call by the door) is the boundary: the door answers 401 with the
        // JSON-RPC unauthorized code itself, so it is mounted PUBLIC (security/route_policy.rs)
        // and never behind auth_guard's session-JWT requirement.
        .route("/admin/mcp", post(crate::mcp::handle))
        .nest("/api/v1", all_routes)
        .fallback_service(tower::service_fn(
            move |req: axum::http::Request<axum::body::Body>| {
                let frontend = frontend_path.clone();
                let _index_clone = index_content.clone();
                let login_clone = login_content.clone();
                let index_clone2 = index_content2.clone();
                let _pool_for_host = _state_for_host.db.clone();
                let _base_domain = _config_for_host.base_domain.clone();
                async move {
                    // ── Host-based directory resolution ──
                    // Check if Host header matches a registered domain mapping
                    let host = req
                        .headers()
                        .get("Host")
                        .and_then(|v| v.to_str().ok())
                        .map(|h| h.trim().to_lowercase());

                    let path = req.uri().path().to_string();

                    // ── Hard 404 for unknown API routes ──
                    // Unmatched /api/* used to fall through to the SPA fallback and come
                    // back as 200 text/html, so a dead frontend→backend call looked like
                    // success and failed silently. API misses are now an explicit 404 JSON.
                    // Non-API paths are untouched (SPA fallback further down).
                    if path == "/api" || path.starts_with("/api/") {
                        return Ok::<_, std::convert::Infallible>(
                            axum::response::Response::builder()
                                .status(axum::http::StatusCode::NOT_FOUND)
                                .header(axum::http::header::CONTENT_TYPE, "application/json")
                                .body(axum::body::Body::from(
                                    r#"{"code":404,"error":true,"message":"Unknown API route"}"#,
                                ))
                                .unwrap(),
                        );
                    }

                    if let Some(ref host) = host {
                        let app_domain = _base_domain.to_lowercase();
                        let www_domain = format!("www.{}", app_domain);
                        let is_app = host == &app_domain
                            || host == &www_domain
                            || host == "localhost"
                            || host == "directory.mcontrol.fyi"
                            || host.starts_with("127.0.0.1")
                            || host.starts_with("192.168.")
                            || host.starts_with("10.");

                        if !is_app
                            && !path.starts_with("/api/")
                            && !path.starts_with("/admin")
                            && path != "/health"
                        {
                            let domain = host.split(':').next().unwrap_or(host).to_string();

                            // t_c16b2e1e: domain_mappings.directory_id is NULLABLE; the INNER JOIN
                            // already excludes a NULL mapping (d.id is NOT NULL), so this is
                            // LATENT, but the element is unused and Option keeps the decode
                            // null-safe without changing the resolved slug.
                            let result = sqlx::query_as::<_, (Option<uuid::Uuid>, String)>(
                                r#"SELECT dm.directory_id, d.slug
                                   FROM domain_mappings dm
                                   JOIN directories d ON d.id = dm.directory_id
                                   WHERE dm.domain = $1 AND dm.status = 'active'
                                   LIMIT 1"#,
                            )
                            .bind(&domain)
                            .fetch_optional(&_pool_for_host)
                            .await;

                            let mut resolved_slug: Option<String> = match result {
                                Ok(Some((_, slug))) => Some(slug),
                                _ => None,
                            };

                            // Feature 2 — a network SUBDOMAIN (<directory-slug>.<root_domain>)
                            // resolves without a mapping row of its own, so setting the network's
                            // root domain lights up every city at once. Dormant while root_domain
                            // is unset, so nothing that works today changes.
                            if resolved_slug.is_none() {
                                if let Ok(Some(slug)) = sqlx::query_scalar::<_, String>(
                                    r#"SELECT d.slug FROM directories d
                                       JOIN networks n ON n.id = d.network_id
                                       WHERE n.root_domain IS NOT NULL AND n.root_domain <> ''
                                         AND $1 = d.slug || '.' || n.root_domain
                                       LIMIT 1"#,
                                )
                                .bind(&domain)
                                .fetch_optional(&_pool_for_host)
                                .await
                                {
                                    resolved_slug = Some(slug);
                                }
                            }

                            if let Some(slug) = resolved_slug {
                                if !path.starts_with(&format!("/d/{}", slug)) {
                                    let pq = req
                                        .uri()
                                        .path_and_query()
                                        .map(|pq| pq.as_str())
                                        .unwrap_or("/");

                                    let new_path = if pq == "/" {
                                        format!("/d/{}", slug)
                                    } else {
                                        format!("/d/{}{}", slug, pq)
                                    };

                                    return Ok::<_, std::convert::Infallible>(
                                        axum::response::Response::builder()
                                            .status(axum::http::StatusCode::FOUND)
                                            .header("Location", &new_path)
                                            .body(axum::body::Body::empty())
                                            .unwrap(),
                                    );
                                }
                            }
                        }
                    }
                    let path = req.uri().path();

                    // t_3d52de1a — ONE operator entry point. /admin, /admin/ and /admin/login
                    // serve the SAME split shell as /admin-panel: the shell carries its own login
                    // screen (core.js shows the login form when there is no token) and then the
                    // console, so there is exactly one console on disk. The generic /login
                    // (business + visitor) still serves the legacy login page unchanged.
                    if path == "/admin/login" || path == "/admin/" || path == "/admin" {
                        let admin_index =
                            std::path::Path::new(&frontend).join("admin").join("index.html");
                        if let Ok(content) = tokio::fs::read(&admin_index).await {
                            return Ok::<_, std::convert::Infallible>(
                                axum::response::Response::builder()
                                    .status(axum::http::StatusCode::OK)
                                    .header(
                                        axum::http::header::CONTENT_TYPE,
                                        "text/html; charset=utf-8",
                                    )
                                    .body(axum::body::Body::from(content))
                                    .unwrap(),
                            );
                        }
                        // Shell not on disk yet (half-finished deploy): fall back to the legacy
                        // login page rather than a blank screen.
                        return Ok::<_, std::convert::Infallible>(
                            axum::response::Response::builder()
                                .status(axum::http::StatusCode::OK)
                                .header(
                                    axum::http::header::CONTENT_TYPE,
                                    "text/html; charset=utf-8",
                                )
                                .body(axum::body::Body::from(login_clone.as_ref().to_string()))
                                .unwrap(),
                        );
                    }

                    // ??? Serve clean login page for the generic login routes
                    if path == "/login" || path == "/login.html" {
                        return Ok::<_, std::convert::Infallible>(
                            axum::response::Response::builder()
                                .status(axum::http::StatusCode::OK)
                                .header(
                                    axum::http::header::CONTENT_TYPE,
                                    "text/html; charset=utf-8",
                                )
                                .body(axum::body::Body::from(login_clone.as_ref().to_string()))
                                .unwrap(),
                        );
                    }

                    // kanban t_c3fc54f9 — ONE operator console. The console is now a shell plus
                    // one module per area, under frontend/admin/; these two arms serve the shell at
                    // the URLs it has always used and the module files it loads. If frontend/admin
                    // is not on disk yet, the old monolith is served instead — a half-finished
                    // deploy can never leave the operator with a blank page.
                    if path == "/admin-panel"
                        || path == "/admin-panel.html"
                        || path == "/admin-panel/"
                    {
                        let admin_path =
                            std::path::Path::new(&frontend).join("admin").join("index.html");
                        if let Ok(content) = tokio::fs::read(&admin_path).await {
                            return Ok::<_, std::convert::Infallible>(
                                axum::response::Response::builder()
                                    .status(axum::http::StatusCode::OK)
                                    .header(
                                        axum::http::header::CONTENT_TYPE,
                                        "text/html; charset=utf-8",
                                    )
                                    .body(axum::body::Body::from(content))
                                    .unwrap(),
                            );
                        }
                    }

                    // Console module assets: /admin-panel/modules/<name>.js and the shell's
                    // core.js/boot.js, read from the SAME frontend/admin tree — one copy on disk.
                    // `..` is refused so a crafted path cannot walk out of the console dir.
                    if let Some(rest) = path.strip_prefix("/admin-panel/") {
                        if !rest.is_empty() && !rest.contains("..") {
                            let asset =
                                std::path::Path::new(&frontend).join("admin").join(rest);
                            if asset.is_file() {
                                if let Ok(content) = tokio::fs::read(&asset).await {
                                    let ext = asset
                                        .extension()
                                        .and_then(|e| e.to_str())
                                        .unwrap_or("");
                                    let mime = match ext {
                                        "html" => "text/html; charset=utf-8",
                                        "css" => "text/css; charset=utf-8",
                                        "js" => "application/javascript; charset=utf-8",
                                        "json" => "application/json",
                                        "svg" => "image/svg+xml",
                                        "png" => "image/png",
                                        "woff2" => "font/woff2",
                                        _ => "application/octet-stream",
                                    };
                                    return Ok::<_, std::convert::Infallible>(
                                        axum::response::Response::builder()
                                            .status(axum::http::StatusCode::OK)
                                            .header(axum::http::header::CONTENT_TYPE, mime)
                                            .body(axum::body::Body::from(content))
                                            .unwrap(),
                                    );
                                }
                            }
                        }
                    }

                    // kanban t_c3fc54f9 — the sibling admin pages were folded into the ONE
                    // console as modules. Their old URLs still work: one 302 each, with the
                    // screen's fragment in Location, so a bookmark lands on that area.
                    let folded = match path {
                        "/admin/pricing"
                        | "/admin/pricing/"
                        | "/pricing-admin"
                        | "/pricing-admin.html" => Some("/admin-panel#sib-plans"),
                        "/admin-ops"
                        | "/admin-ops.html"
                        | "/admin-ops/"
                        | "/admin/ops"
                        | "/admin/ops/" => Some("/admin-panel#sib-operator"),
                        "/blog-features"
                        | "/blog-features/"
                        | "/blog-features-admin.html" => Some("/admin-panel#sib-blog"),
                        "/zaarhub-admin"
                        | "/zaarhub-admin.html" => Some("/admin-panel#sib-branding"),
                        "/zaarhub-analytics"
                        | "/zaarhub-analytics.html" => Some("/admin-panel#sib-analytics"),
                        _ => None,
                    };
                    if let Some(loc) = folded {
                        return Ok::<_, std::convert::Infallible>(
                            axum::response::Response::builder()
                                .status(axum::http::StatusCode::FOUND)
                                .header(axum::http::header::LOCATION, loc)
                                .body(axum::body::Body::empty())
                                .unwrap(),
                        );
                    }

                    // Serve content research admin panel
                    if path == "/research" || path == "/research/" {
                        let research_path =
                            std::path::Path::new(&frontend).join("content-research.html");
                        if research_path.exists() {
                            if let Ok(html) = tokio::fs::read(&research_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(html))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    // ??? Serve portal pages by redirecting to the HTML file (fallback file serve handles it)
                    if path == "/portal"
                        || path == "/portal/"
                        || path.starts_with("/portal/business")
                    {
                        let portal_path =
                            std::path::Path::new(&frontend).join("business-portal.html");
                        if portal_path.exists() {
                            if let Ok(content) = tokio::fs::read(&portal_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .header(axum::http::header::CACHE_CONTROL, "no-cache")
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }
                    if path == "/visitor"
                        || path == "/visitor/"
                        || path.starts_with("/visitor/portal")
                    {
                        let portal_path =
                            std::path::Path::new(&frontend).join("visitor-portal.html");
                        if portal_path.exists() {
                            if let Ok(content) = tokio::fs::read(&portal_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    // ??? Serve hotel-savings FAQ and Terms pages
                    if path == "/hotel-savings/faq" {
                        let faq_path =
                            std::path::Path::new(&frontend).join("hotel-savings-faq.html");
                        if faq_path.exists() {
                            if let Ok(content) = tokio::fs::read(&faq_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }
                    if path == "/hotel-savings/terms" {
                        let terms_path =
                            std::path::Path::new(&frontend).join("hotel-savings-terms.html");
                        if terms_path.exists() {
                            if let Ok(content) = tokio::fs::read(&terms_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    // ??? Serve public legal terms page
                    if path == "/legal-terms" || path == "/legal-terms/" {
                        let legal_path = std::path::Path::new(&frontend).join("legal-terms.html");
                        if legal_path.exists() {
                            if let Ok(content) = tokio::fs::read(&legal_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    // ??? Serve supplier portal (B2B: distributors, wholesalers, farms, associations)
                    // Supplier onboarding invite link (card B82) — the public "complete your
                    // listing" page a one-time invite opens (no session needed).
                    if path == "/complete-listing"
                        || path == "/complete-listing/"
                        || path == "/complete-listing.html"
                    {
                        let cl_path = std::path::Path::new(&frontend).join("complete-listing.html");
                        if cl_path.exists() {
                            if let Ok(content) = tokio::fs::read(&cl_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    if path == "/supplier"
                        || path == "/supplier/"
                        || path.starts_with("/supplier/dashboard")
                        || path == "/distributor"
                        || path == "/distributor/"
                        || path.starts_with("/distributor/dashboard")
                    {
                        let portal_path =
                            std::path::Path::new(&frontend).join("supplier-portal.html");
                        if portal_path.exists() {
                            if let Ok(content) = tokio::fs::read(&portal_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    // ??? Serve browsable Supplier Directory (auth-gated B2B directory for business owners)
                    if path == "/supplier-directory"
                        || path == "/supplier-directory/"
                        || path == "/suppliers"
                        || path == "/suppliers/"
                    {
                        let dir_path =
                            std::path::Path::new(&frontend).join("supplier-directory.html");
                        if dir_path.exists() {
                            if let Ok(content) = tokio::fs::read(&dir_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    // ??? ZaarHub: Business detail page (/biz/:id)
                    if path.starts_with("/biz/") {
                        let detail_path =
                            std::path::Path::new(&frontend).join("business-detail.html");
                        if detail_path.exists() {
                            if let Ok(content) = tokio::fs::read(&detail_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    // Friendly top-level aliases → their canonical page. A 301 keeps the
                    // link equity on the real URL and stops these three from being hard
                    // 404s (the content exists at /legal/* and /zaarhub).
                    for (from, to) in [
                        ("/about", "/legal/about"),
                        ("/contact", "/legal/contact"),
                        ("/businesses", "/zaarhub"),
                    ] {
                        if path.trim_end_matches('/') == from {
                            return Ok::<_, std::convert::Infallible>(
                                axum::response::Response::builder()
                                    .status(axum::http::StatusCode::MOVED_PERMANENTLY)
                                    .header(axum::http::header::LOCATION, to)
                                    .body(axum::body::Body::empty())
                                    .unwrap(),
                            );
                        }
                    }

                    // ??? ZaarHub: Business owner landing page
                    if path == "/grow" || path == "/grow/" {
                        let grow_path = std::path::Path::new(&frontend).join("grow.html");
                        if grow_path.exists() {
                            if let Ok(content) = tokio::fs::read(&grow_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    // ??? ZaarHub: Claim listing page
                    if path == "/claim" || path == "/claim/" || path.starts_with("/claim?") {
                        let claim_path = std::path::Path::new(&frontend).join("claim.html");
                        if claim_path.exists() {
                            if let Ok(content) = tokio::fs::read(&claim_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    // ??? ZaarHub: Loyalty Scanner (business QR scan + purchase verification)
                    if path == "/scanner"
                        || path == "/scanner/"
                        || path == "/scan"
                        || path == "/scan/"
                    {
                        let scanner_path = std::path::Path::new(&frontend).join("scanner.html");
                        if scanner_path.exists() {
                            if let Ok(content) = tokio::fs::read(&scanner_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    // ??? Scanner PWA assets — manifest and service worker
                    if path == "/scanner-manifest.json" {
                        let mf_path = std::path::Path::new(&frontend).join("scanner-manifest.json");
                        if mf_path.exists() {
                            if let Ok(content) = tokio::fs::read(&mf_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "application/manifest+json",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }
                    if path == "/sw-scanner.js" {
                        let sw_path = std::path::Path::new(&frontend).join("sw-scanner.js");
                        if sw_path.exists() {
                            if let Ok(content) = tokio::fs::read(&sw_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "application/javascript; charset=utf-8",
                                        )
                                        .header("Service-Worker-Allowed", "/")
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    // ??? ZaarHub: User saved/reviews/perks dashboard
                    if path == "/user/saved" || path == "/user/saved/" {
                        let user_path = std::path::Path::new(&frontend).join("user-saved.html");
                        if user_path.exists() {
                            if let Ok(content) = tokio::fs::read(&user_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    // &#10052;&#65039; ZaarHub public community frontend
                    // kanban t_f97664fe: EXACT paths only. `/zaarhub/<city>` is a real
                    // server-rendered route (zaarhub_ssr::render_city_page, registered on
                    // the router above and matched before this fallback); the old
                    // `starts_with("/zaarhub/")` swallowed every junk path under the
                    // prefix and answered it with the 200 community shell — that is where
                    // the Search Console soft-404 `/zaarhub/cities/` came from. The
                    // frontend is hash-routed (`#/city/<slug>`), so no sub-path needs the
                    // shell.
                    if path == "/zaarhub"
                        || path == "/zaarhub/"
                        || path == "/z"
                        || path == "/z/"
                    {
                        let zh_path = std::path::Path::new(&frontend).join("zaarhub.html");
                        if zh_path.exists() {
                            if let Ok(content) = tokio::fs::read(&zh_path).await {
                                return Ok::<_, std::convert::Infallible>(
                                    axum::response::Response::builder()
                                        .status(axum::http::StatusCode::OK)
                                        .header(
                                            axum::http::header::CONTENT_TYPE,
                                            "text/html; charset=utf-8",
                                        )
                                        .body(axum::body::Body::from(content))
                                        .unwrap(),
                                );
                            }
                        }
                    }

                    let clean_path = path.trim_start_matches('/').to_string();
                    let is_root = clean_path.is_empty();
                    // A DIRECTORY url must answer that directory's index.html. `/guides` and
                    // `/guides/` used to fall past the file check (a directory `exists()` but is
                    // not a file) and land on the hard-404 page while `/guides/index.html`
                    // answered 200 — so the guides hub, which every guide links back to, had a
                    // dead address (measured 2026-11-11). Same trap waits for any future
                    // `/subdir/` url.
                    let mut file_path = std::path::Path::new(&frontend).join(&clean_path);
                    if file_path.is_dir() {
                        file_path = file_path.join("index.html");
                    }

                    // Guides are role-scoped server-side (David): the supplier,
                    // admin and business guides must be refused — not merely
                    // hidden — to anyone without the matching role. `session_gate`
                    // (the outermost layer) already verified a presented bearer
                    // token or `zaarhub_session` cookie and left the caller's
                    // `Claims` in the extensions, so an anonymous or customer
                    // request is refused here before the file is read.
                    if let Some(required) = guide_required_roles(&clean_path) {
                        let claims = req
                            .extensions()
                            .get::<crate::auth::models::Claims>()
                            .cloned();
                        if !guide_access_allowed(&_pool_for_host, claims.as_ref(), required).await {
                            return Ok::<_, std::convert::Infallible>(
                                axum::response::Response::builder()
                                    .status(axum::http::StatusCode::FORBIDDEN)
                                    .header(
                                        axum::http::header::CONTENT_TYPE,
                                        "text/html; charset=utf-8",
                                    )
                                    .body(axum::body::Body::from(GUIDE_FORBIDDEN_HTML))
                                    .unwrap(),
                            );
                        }
                    }

                    if file_path.exists() && file_path.is_file() {
                        if let Ok(content) = tokio::fs::read(&file_path).await {
                            let ext =
                                file_path.extension().and_then(|e| e.to_str()).unwrap_or("");
                            let mime = match ext {
                                "html" => "text/html; charset=utf-8",
                                "css" => "text/css; charset=utf-8",
                                "js" => "application/javascript; charset=utf-8",
                                "json" => "application/json",
                                "png" => "image/png",
                                "jpg" | "jpeg" => "image/jpeg",
                                "svg" => "image/svg+xml",
                                "ico" => "image/x-icon",
                                "woff2" => "font/woff2",
                                _ => "application/octet-stream",
                            };
                            // The homepage consumes the SAME brand tokens as
                            // the server-rendered city pages (`brand_theme`),
                            // so the two surfaces cannot drift apart again.
                            let content = if is_root && ext == "html" {
                                let theme =
                                    crate::brand_theme::theme_for_home(&_pool_for_host).await;
                                let mut themed =
                                    theme.inject(&String::from_utf8_lossy(&content));
                                // B88 / t_68393020: the homepage carries a server-rendered hub
                                // page — one real `<h1>`, an introduction sized to the live
                                // catalogue, every active directory as a crawlable
                                // `<a href="/{slug}">`, the best-rated business in each city
                                // linking to its real `/{city}/businesses/{slug}` page, and the
                                // top categories. The SPA removes `#zh-home-ssr` on boot, so a
                                // visitor still gets the app and a crawler gets the content.
                                let home_ssr = crate::handlers::subfolder::home_ssr_html(
                                    &_pool_for_host,
                                )
                                .await;
                                if !home_ssr.is_empty() {
                                    match themed.rfind("</body>") {
                                        Some(pos) => themed.insert_str(pos, &home_ssr),
                                        None => themed.push_str(&home_ssr),
                                    }
                                }
                                // Card W36: the homepage is the top of the trail but never
                                // a dead end — the served HTML carries the cities, the
                                // owner entry points and a "you are here" marker.
                                let home_nav = crate::handlers::subfolder::home_nav_html(
                                    &_pool_for_host,
                                )
                                .await;
                                if !home_nav.is_empty() {
                                    match themed.find("<!--ZH-NAV-->") {
                                        Some(pos) => themed.replace_range(
                                            pos..pos + "<!--ZH-NAV-->".len(),
                                            &home_nav,
                                        ),
                                        None => themed.push_str(&home_nav),
                                    }
                                }
                                themed.into_bytes()
                            } else {
                                content
                            };
                            return Ok::<_, std::convert::Infallible>(
                                axum::response::Response::builder()
                                    .status(axum::http::StatusCode::OK)
                                    .header(axum::http::header::CONTENT_TYPE, mime)
                                    .body(axum::body::Body::from(content))
                                    .unwrap(),
                            );
                        }
                    }

                    // Redirect /saved-places to /api/v1/saved-places (server-rendered page)
                    if path == "/saved-places" {
                        return Ok::<_, std::convert::Infallible>(
                            axum::response::Response::builder()
                                .status(axum::http::StatusCode::FOUND)
                                .header("Location", "/api/v1/saved-places")
                                .body(axum::body::Body::empty())
                                .unwrap(),
                        );
                    }

                    // Redirect /feed to /api/v1/feed-page (server-rendered neighborhood feed)
                    if path == "/feed" || path == "/feed/" {
                        return Ok::<_, std::convert::Infallible>(
                            axum::response::Response::builder()
                                .status(axum::http::StatusCode::FOUND)
                                .header("Location", "/api/v1/feed-page")
                                .body(axum::body::Body::empty())
                                .unwrap(),
                        );
                    }

                    // Redirect /events to /api/v1/events-page (server-rendered events calendar)
                    if path == "/events" || path.starts_with("/events?") {
                        let query = req
                            .uri()
                            .query()
                            .map(|q| format!("?{}", q))
                            .unwrap_or_default();
                        return Ok::<_, std::convert::Infallible>(
                            axum::response::Response::builder()
                                .status(axum::http::StatusCode::FOUND)
                                .header("Location", format!("/api/v1/events-page{}", query))
                                .body(axum::body::Body::empty())
                                .unwrap(),
                        );
                    }

                    // ── Subfolder SEO pages (2026-09-23) ──
                    // Directories are served at /<slug> (e.g. /palm-bay) with their
                    // sub-pages under the same prefix. Server-rendered with canonical,
                    // OG/Twitter tags and JSON-LD so search engines see exactly one URL
                    // per record, generated automatically from the record's own fields.
                    // Reserved top-level names and static assets are skipped inside.
                    {
                        let query = req.uri().query().unwrap_or("");
                        let proto = req
                            .headers()
                            .get("x-forwarded-proto")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("https");
                        if let Some(resp) = crate::handlers::subfolder::try_render_with_query(
                            &_pool_for_host,
                            host.as_deref(),
                            proto,
                            &_base_domain,
                            path,
                            query,
                            index_clone2.as_ref(),
                        )
                        .await
                        {
                            return Ok::<_, std::convert::Infallible>(resp);
                        }
                    }

                    // ── Hard 404 for a missing static asset ──
                    // A file-shaped path that does not resolve to a file on disk used to
                    // fall through to the SPA shell below and be answered `200 text/html`.
                    // Cloudflare then stored that 200 text/html for the whole edge TTL
                    // (14400 s), so a file published at that path afterwards stayed
                    // invisible for up to 4 h — and a JS asset delivered as HTML breaks the
                    // page ("Unexpected token '<'"). A *route* may legitimately be answered
                    // by the shell; a *missing file* never may.
                    // No Cache-Control header here on purpose: the vhost includes
                    // security-headers.conf, whose negative-cache guard already sends
                    // `no-store` on 404 — a second app-level header would conflict at the edge.
                    if !file_path.exists() && is_asset_path(path) {
                        return Ok::<_, std::convert::Infallible>(
                            axum::response::Response::builder()
                                .status(axum::http::StatusCode::NOT_FOUND)
                                .header(
                                    axum::http::header::CONTENT_TYPE,
                                    "text/plain; charset=utf-8",
                                )
                                .body(axum::body::Body::from("Not found"))
                                .unwrap(),
                        );
                    }

                    // ── Hard 404 for a path that matches no real route ─────────────
                    // kanban t_f97664fe. The frontend SPA is HASH-routed
                    // (`#/city/<slug>`, `#/deals`, `#/search/<q>` …); its only PATH entry
                    // points are `/`, `/city/<slug>[/biz/<id>]` and `/d/<slug>`. Directory
                    // pages (`/<slug>`, `/<slug>/businesses`, …) are server-rendered above
                    // and never reach here. Everything else that got this far used to be
                    // answered with the 200 shell — the classic soft 404 Search Console
                    // reported for /meta /end /search/ /transfers/ /home /zaarhub/cities/.
                    // A crawler now gets 404 + a noindex body, so a junk url cannot be
                    // indexed even when something links to it.
                    if !is_spa_shell_route(path) {
                        return Ok::<_, std::convert::Infallible>(
                            crate::handlers::subfolder::not_found_page(
                                "There is no page at that address.",
                            ),
                        );
                    }

                    // SPA fallback: serve full index.html for all unmatched routes
                    {
                        // White-label: if the path targets a directory (/d/{slug}),
                        // inject that directory's branding into the served HTML.
                        let mut html = index_clone2.as_ref().to_string();
                        // Attribute the entry view to its directory, server-side. The visitor
                        // beacon fires its first page_view at boot — before the SPA has resolved
                        // the city from the path (frontend/index.html sets window.__dir_id only
                        // after /zaarhub/cities/{slug} answers) — so without this the whole first
                        // view AND its session row landed with no directory, and the demand
                        // product read "unknown" for every city. Resolve the entry slug the SPA
                        // router itself uses (/city/{slug}, /d/{slug} or /{slug}) and hand the
                        // directory id to the beacon, which reads window.__dir_id when it starts
                        // the session. Deferred scripts (the beacon) run before window 'load',
                        // and the SPA only sets that global on 'load', so the value survives.
                        if let Some(entry) = spa_entry_slug(path) {
                            // The owner's custom head/body/footer code has to reach the page a
                            // VISITOR loads, not only the crawler render: /city/<slug> is answered
                            // by this cached SPA shell. Fetch the same three fields here and insert
                            // them, so an analytics/verification tag saved in the portal actually
                            // runs in the browser (item 11).
                            let dir_row: Option<(
                                uuid::Uuid,
                                Option<String>,
                                Option<String>,
                                Option<String>,
                            )> = match sqlx::query_as(
                                "SELECT id, head_injection, body_injection, footer_injection \
                                 FROM directories WHERE slug = $1 AND status = 'active' LIMIT 1",
                            )
                            .bind(&entry)
                            .fetch_optional(&_pool_for_host)
                            .await
                            {
                                Ok(r) => r,
                                Err(e) => {
                                    warn!("spa entry attribution lookup failed for {entry}: {e}");
                                    None
                                }
                            };
                            if let Some((dir_id, head_inj, body_inj, foot_inj)) = dir_row {
                                let tag = format!(
                                    "<script>window.__dir_id=\"{dir_id}\";window.__ssr_dir=\"{dir_id}\";</script>"
                                );
                                if let Some(pos) = html.find("<head>") {
                                    html.insert_str(pos + "<head>".len(), &tag);
                                }
                                crate::handlers::subfolder::inject_code_into_html(
                                    &mut html,
                                    head_inj.as_deref(),
                                    body_inj.as_deref(),
                                    foot_inj.as_deref(),
                                );
                            }
                        }
                        let slug = crate::branding_injector::slug_from_dir_path(path);
                        let branding = if let Some(slug) = slug {
                            crate::branding_injector::fetch_branding_by_slug(&_pool_for_host, &slug)
                                .await
                        } else {
                            None
                        };
                        html = crate::branding_injector::inject_branding(&html, branding.as_ref());
                        // Same shared brand tokens as `/` and the city pages.
                        html = crate::brand_theme::theme_for_home(&_pool_for_host)
                            .await
                            .inject(&html);
                        // B88 / t_68393020: on the homepage, append the server-rendered hub
                        // page — one real `<h1>`, intro copy, every active directory as a
                        // crawlable `<a href="/{slug}">`, a featured business per city and the
                        // top categories. The SPA removes `#zh-home-ssr` when it boots
                        // (frontend/index.html).
                        if path == "/" {
                            let home_ssr =
                                crate::handlers::subfolder::home_ssr_html(&_pool_for_host).await;
                            if !home_ssr.is_empty() {
                                match html.rfind("</body>") {
                                    Some(pos) => html.insert_str(pos, &home_ssr),
                                    None => html.push_str(&home_ssr),
                                }
                            }
                        }
                        Ok(axum::response::Response::builder()
                            .status(axum::http::StatusCode::OK)
                            .header(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")
                            .body(axum::body::Body::from(html))
                            .unwrap())
                    }
                }
            },
        ))
        // kanban t_8bfbbf7f: the outer router's own routes (SSR pages, sitemap/robots, uploaded
        // media) answer to the SAME committed allowlist. `route_layer` and not `layer`, so the
        // SPA fallback below is untouched -- it serves the SPA shell for every unmatched path,
        // which is this app's deliberate public surface.
        .route_layer(middleware::from_fn_with_state(s.clone(), auth_guard))
        .with_state(s.clone())
        // Instrument every public HTML page (static pages, SPA fallback, renders) with the
        // visitor-tracking script. Blog and directory pages already do this themselves; this
        // covers everything else so a new page cannot ship untracked.
        .layer(axum::middleware::from_fn(
            crate::beacon_middleware::inject_tracking_beacon,
        ))
        // kanban t_f97664fe — ONE canonical public host. Three hostnames serve this
        // app (zaarhub.com, www.zaarhub.com, directory.mcontrol.fyi, the last
        // being the factory's home). Documents rendered by the app already build a
        // pinned canonical; this pins the ones served as static files, which build
        // no url server-side at all — the SPA shell at `/` and `/portal` most of all.
        .layer(axum::middleware::from_fn(crate::seo_canonical::seo_headers))
        // kanban t_dd9d99c9 — OUTERMOST, so it sees every request before routing: the session
        // behind a presented bearer token is verified once, here, instead of at each of the 28
        // handlers that parse the header themselves (see `session_gate`).
        .layer(middleware::from_fn_with_state(s.clone(), session_gate))
        // kanban t_dd1da2d2 — the DATABASE SCOPE of a request that has no session yet. Outermost,
        // so every request starts in the SERVICE scope and the pre-auth identity lookups
        // (session_gate, auth_guard's key/session/impersonation reads) and the public router can
        // read cross-tenant. An authenticated tenant request gets its OWN nested scope inside
        // auth_guard, and a nested scope wins.
        .layer(middleware::from_fn(db_scope_middleware));

    app
}

/// The DATABASE SCOPE of a request that carries no session yet (kanban t_dd1da2d2; ARCHITECTURE
/// D4 / rule 7). The app connects as `app_multi_directory` — a role that owns no table and has no
/// BYPASSRLS — and every tenant table is ENABLE + FORCE ROW LEVEL SECURITY, so a connection whose
/// `app.tenant_id`/`app.service` are unset sees NOTHING (fail closed). That is the right default
/// for a customer request and the wrong one for the pre-auth and public paths, which run here in
/// the service scope. An authenticated tenant request never stays in this scope — `auth_guard`
/// nests a tenant scope over the handler, and a nested scope wins.
async fn db_scope_middleware(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    crate::db::service_scope(next.run(req)).await
}

/// Auth guard middleware — requires JWT on all routes except public ones
async fn auth_guard(
    State(s): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let path = req.uri().path().to_string();
    let has_auth = req.headers().get("Authorization").is_some();

    // Public paths that don't need authentication
    // The allowlist lives in `security::route_policy` (kanban t_8bfbbf7f): a mounted route is
    // PRIVATE unless a committed entry says otherwise. Kept as a call so the policy is testable
    // (`cargo test route_policy`) and a route added later is private without anyone having to
    // remember this guard exists.
    let is_public = crate::security::route_policy::is_public(req.method(), &path, req.headers());

    if is_public {
        return Ok(next.run(req).await);
    }

    // Every request used to write one WARN line here (three per request, because the nested
    // routers each run this layer) carrying the first 40 characters of the Authorization
    // header: 61,782 of the 68,682 log lines in a day were this line, and it put a JWT prefix
    // in the log. Refusals below still warn; the ordinary "we got here" trace is debug-only.
    debug!("AUTH_GUARD: private path={}, has_auth={}", path, has_auth);

    // For all other routes, require valid JWT
    use crate::auth::middleware::{create_token, verify_token};

    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized)?;

    // An issued API key — the `md_…` value from the admin "API Access" screen — signs in as the
    // user who owns it. Before this, a key could be created, listed and verified but unlocked
    // nothing: every guarded route demanded a browser session, so the screen issued credentials
    // that could never be used. The raw key is matched by SHA-256 (never the visible prefix) and
    // immediately exchanged for a short-lived session token, so handlers downstream — both the
    // `Extension<Claims>` readers and the ones that re-read the header — see an ordinary sign-in.
    let token = auth_header.strip_prefix("Bearer ").unwrap_or(auth_header);
    if token.starts_with("md_") {
        let ident = crate::auth::middleware::resolve_api_key(&s.db, token)
            .await
            .ok_or_else(|| AppError::Unauthorized)?;

        // Per-minute ceiling, counted from the same usage rows the operator's Usage panel reads.
        if ident.rate_limit_per_minute > 0 {
            let recent: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM api_key_usage \
                 WHERE api_key_id = $1 AND created_at > NOW() - INTERVAL '1 minute'",
            )
            .bind(ident.key_id)
            .fetch_one(&s.db)
            .await
            .unwrap_or(0);
            if recent >= ident.rate_limit_per_minute as i64 {
                return Err(AppError::TooManyRequests(
                    "API key rate limit reached — retry in a minute".to_string(),
                ));
            }
        }

        let minted = create_token(&ident.claims, &s.config.jwt_secret)
            .map_err(|_| AppError::Unauthorized)?;
        req.headers_mut().insert(
            axum::http::header::AUTHORIZATION,
            axum::http::HeaderValue::from_str(&format!("Bearer {minted}"))
                .map_err(|_| AppError::Unauthorized)?,
        );
        req.extensions_mut().insert(ident.claims.clone());
        // Mark this request as authenticated via API key (not a console session), so a
        // SESSION-ONLY handler (reveal) can refuse a read-only key 403 even though the header
        // was just rewritten to a JWT.
        req.extensions_mut()
            .insert(crate::auth::middleware::ViaApiKey);

        let method = req.method().to_string();
        // The handler runs in the key's tenant scope (service scope for a platform operator);
        // the bookkeeping below runs back in the OUTER service scope after this unwinds.
        let resp = crate::db::scoped(tenant_scope_for(&ident.claims), next.run(req)).await;

        // Best-effort bookkeeping — a request is never failed over an audit row. This is what
        // makes the screen's "Last used" column and per-key usage panel tell the truth.
        let _ = sqlx::query(
            "INSERT INTO api_key_usage (api_key_id, endpoint, method, status_code) \
             VALUES ($1, $2, $3, $4)",
        )
        .bind(ident.key_id)
        .bind(&path)
        .bind(&method)
        .bind(resp.status().as_u16() as i32)
        .execute(&s.db)
        .await;
        let _ = sqlx::query("UPDATE api_keys SET last_used_at = NOW() WHERE id = $1")
            .bind(ident.key_id)
            .execute(&s.db)
            .await;

        return Ok(resp);
    }

    // kanban W50 — the token's role/tenant are what it was MINTED with; the identity row decides
    // what it still grants. A visitor-account principal is normalised to the visitor shape below.
    let mut claims =
        verify_token(token, &s.config.jwt_secret).map_err(|_| AppError::Unauthorized)?;
    let mut row_role: Option<String> = None;

    // Kanban t_fb37dfc0 — the signature only proves the token was MINTED by us; it says nothing
    // about whether the account it names still exists. Re-read the principal here, at the one
    // boundary every private route passes through, so a deleted or disabled account's bearer is
    // refused with 401 (exactly like an expired token) on every method, for handlers that never
    // touch `users` themselves. A database that cannot answer is a 500 from `?`, never a pass.
    //
    // Kanban t_dd9d99c9 — the SAME read now also returns the instant the account last changed or
    // reset its password, so a session minted BEFORE that instant is refused here too. A password
    // change used to revoke nothing: the token kept working for the rest of its 24 h.
    //
    // `session_gate` (the outermost layer, see below) already performed exactly this check for
    // every request that carried a bearer token, and marked the request it validated — skip the
    // duplicate primary-key read when that marker is present.
    if !req.extensions().get::<SessionValidated>().is_some() {
        match crate::auth::middleware::session_state(&s.db, &claims.sub).await? {
            Some(state) if crate::auth::middleware::session_is_acceptable(&state, &claims) => {
                row_role = Some(state.role);
            }
            Some(state) => {
                warn!(
                    "AUTH_GUARD: refused path={} for dead/revoked session sub={} (active={} rotated={} row_role={})",
                    path,
                    claims.sub,
                    state.is_active,
                    state.valid_from.is_some(),
                    state.role
                );
                return Err(AppError::Unauthorized);
            }
            None => {
                warn!(
                    "AUTH_GUARD: refused path={} for deleted/disabled principal sub={}",
                    path, claims.sub
                );
                return Err(AppError::Unauthorized);
            }
        }
    }

    // kanban W50 — apply the identity row's shape. When the state read above ran, `row_role` says
    // whether this principal is a visitor account (`visitor_accounts`) rather than staff
    // (`users`). When `session_gate` already validated the bearer, it left its own (already
    // normalised) `Claims` in the extensions — prefer those, so the two boundaries cannot disagree.
    if let Some(role) = row_role.as_deref() {
        if role == "visitor" {
            claims.role = "visitor".to_string();
            claims.tid = uuid::Uuid::nil().to_string();
        }
    } else if let Some(validated) = req.extensions().get::<crate::auth::models::Claims>() {
        claims = validated.clone();
    }

    // kanban t_a9c33fea — an ENDED operator support session must not keep working for the rest of
    // its hour. `session_gate` already reached this verdict for every request that carried the
    // bearer (and stripped the header), so this is the same rule at the private-route boundary:
    // defence in depth for any path that arrives here without the marker, and the 401 the console
    // needs when a stale tab replays a token the operator already killed.
    if crate::auth::middleware::impersonation_session_ended(&s.db, &claims).await? {
        warn!(
            "AUTH_GUARD: refused path={} for an ENDED support session sub={} operator={:?}",
            path, claims.sub, claims.impersonating
        );
        return Err(AppError::Unauthorized);
    }

    // Insert claims into request extensions for handlers that need them
    let scope = tenant_scope_for(&claims);
    req.extensions_mut().insert(claims);

    Ok(crate::db::scoped(scope, next.run(req)).await)
}

/// The database scope for an authenticated request (kanban t_dd1da2d2): the caller's tenant,
/// except the platform operator (`super_admin`) runs in the SERVICE scope because it reads across
/// tenants BY DESIGN (list all tenants, global email log, provider-key config, …). A tenant request
/// is fail-closed on its tenant; a principal with no usable tenant id (a visitor, tid = nil) is
/// fail-closed too — the nil uuid matches nothing.
fn tenant_scope_for(claims: &crate::auth::models::Claims) -> Option<uuid::Uuid> {
    if crate::handlers::tenant_scope::is_platform_operator(claims) {
        return None;
    }
    Some(uuid::Uuid::parse_str(&claims.tid).unwrap_or(uuid::Uuid::nil()))
}

/// Marker: [`session_gate`] already proved this request's bearer token names a live account whose
/// password has not rotated since the token was minted. Set on the request's extensions; lets
/// [`auth_guard`] skip the duplicate read. Never trusted from outside — it can only be inserted by
/// a middleware in this process.
#[derive(Clone, Copy, Debug)]
pub struct SessionValidated;

/// The OUTERMOST layer: verify the session behind ANY bearer token this request carries.
///
/// kanban t_dd9d99c9 — "second doors". `auth_guard` is a `route_layer`, so it only runs for routes
/// that are NOT on the committed public allowlist (`security::route_policy`). But a large part of
/// this app's surface is deliberately public *and* personalising: `GET /reviews` (a moderator's
/// pending queue), `GET /feed`, `/visitor/favorites|follows|recommendations`, `/bookmarks`,
/// `/saved-places`, `/my-bookings`, the `/b2b` and RFQ readers, `/quotes/broadcast` … Those
/// handlers parse `Authorization` themselves with `verify_token` and ask only "is the signature
/// good", so a revoked, deleted or disabled session would still collect 200 from them — and for
/// `GET /reviews?status=pending` that is a moderator capability.
///
/// Census: `grep -rn 'verify_token(' src/` — 28 call sites outside `auth/middleware.rs`, across
/// `handlers/{visitors,polls,feed,events,reviews,b2b,rfq,supplier,lead_sharing,coop,portal,public,
/// bookings,sso,tenant_scope,onboarding_survey,listing_invite}.rs`. Rather than teach 28 handlers a
/// new check (and leave the 29th to be written later), the check runs ONCE, outside every route:
///
///   * token is live  → keep the header, mark the request [`SessionValidated`];
///   * token is dead  → REMOVE the `Authorization` header. Private routes then refuse 401 from
///     `auth_guard` exactly as if no token had been sent, and public handlers simply read the
///     request as anonymous — which is what a revoked session is. Their public behaviour (a
///     listing page still renders) is preserved; only the personalisation/privilege is gone.
///   * row unreadable → leave the header alone (an outage is not a revocation); the route's own
///     `auth_guard`/handler surfaces the error.
///
/// An API key (`md_…`) is NOT a session: it is validated against its own row in `auth_guard` and
/// must keep working after a password change, so it is skipped here.
async fn session_gate(
    State(s): State<AppState>,
    mut req: axum::extract::Request,
    next: middleware::Next,
) -> axum::response::Response {
    // The session may arrive as a bearer token (fetch/API) or as the
    // `zaarhub_session` cookie (full-page navigation to a guide, which cannot
    // set an Authorization header). Prefer the header, fall back to the cookie
    // so server-side role-scoped pages can see who is asking.
    let presented = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
        .or_else(|| session_cookie_token(req.headers()).map(|t| format!("Bearer {t}")));

    // A live session is echoed back as an HttpOnly cookie so a later full-page
    // navigation carries the same identity; a dead one is cleared.
    let mut live_token: Option<String> = None;
    let mut clear_cookie = false;

    if let Some(raw) = presented {
        let token = raw
            .strip_prefix("Bearer ")
            .unwrap_or(&raw)
            .trim()
            .to_string();
        if !token.is_empty() && !token.starts_with("md_") {
            match crate::auth::middleware::session_verdict(&s.db, &token, &s.config.jwt_secret)
                .await
            {
                crate::auth::middleware::SessionVerdict::Live(claims) => {
                    // kanban W50 — a visitor-account session is re-minted into the visitor shape
                    // (nil tenant, `visitor` role) and the header REPLACED, so every handler and
                    // guard that re-parses `Authorization` — `tenant_guard`, `report_stats`,
                    // `counter_scan` … — sees the row's real authority, not the role/tenant its
                    // stale 24 h token was minted with. Same claims, same expiry; only the shape
                    // the boundary enforces. Ordinary staff/operator sessions are untouched.
                    if claims.role == "visitor" {
                        if let Ok(fresh) =
                            crate::auth::middleware::create_token(&claims, &s.config.jwt_secret)
                        {
                            if let Ok(value) =
                                axum::http::HeaderValue::from_str(&format!("Bearer {fresh}"))
                            {
                                req.headers_mut()
                                    .insert(axum::http::header::AUTHORIZATION, value);
                                live_token = Some(fresh);
                            }
                        }
                    } else {
                        live_token = Some(token.clone());
                    }
                    req.extensions_mut().insert(SessionValidated);
                    req.extensions_mut().insert(claims);
                }
                crate::auth::middleware::SessionVerdict::Dead => {
                    warn!(
                        "SESSION_GATE: stripped a dead/revoked bearer on {} {}",
                        req.method(),
                        req.uri().path()
                    );
                    req.headers_mut().remove(axum::http::header::AUTHORIZATION);
                    clear_cookie = true;
                }
                crate::auth::middleware::SessionVerdict::Unknown => {}
            }
        }
    }

    let mut resp = next.run(req).await;

    if let Some(token) = live_token {
        if let Ok(value) = axum::http::HeaderValue::from_str(&session_cookie_value(&token)) {
            resp.headers_mut()
                .insert(axum::http::header::SET_COOKIE, value);
        }
    }
    if clear_cookie {
        if let Ok(value) = axum::http::HeaderValue::from_str(
            "zaarhub_session=; HttpOnly; Path=/; SameSite=Lax; Max-Age=0",
        ) {
            resp.headers_mut()
                .insert(axum::http::header::SET_COOKIE, value);
        }
    }
    resp
}

/// Card B52 — role gate for PLATFORM-OPERATOR-ONLY routes.
///
/// `auth_guard` only proves the JWT is valid; it never inspects the role, and these handlers did
/// not either. A free public visitor signup therefore collected HTTP 200 from the operator/admin
/// API surface — `/members` (the 500 latest visitor emails), global analytics, the audit log,
/// import logs, every tenant's API/provider keys and the ZaarHub site config.
///
/// The bearer token is verified HERE from the Authorization header rather than read from
/// `Extension<Claims>`: router layering does not guarantee the extension is present on every path,
/// and a missing one turns into an HTTP 500 instead of a clean refusal. 403 (not 401) because the
/// token is valid — the role is what is missing.
async fn operator_guard(
    State(s): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(req.headers(), &s.config.jwt_secret)?;
    // kanban t_a9c33fea — ONE carve-out, in the pure predicate so it is unit-tested: a session
    // that carries an `impersonating` claim may reach the single admin path that ENDS it, and
    // nothing else on this surface. `handlers::impersonate::stop_impersonation` re-checks and does
    // the actual work; this guard only decides whether the route may run at all.
    if crate::auth::middleware::operator_surface_denied(req.uri().path(), &claims) {
        return Err(AppError::Forbidden(
            "Platform operator access required".to_string(),
        ));
    }
    req.extensions_mut().insert(claims);
    Ok(next.run(req).await)
}

/// True when the last segment of `path` claims a static-asset file extension.
///
/// Used by the SPA fallback: a request for `<something>.<asset-ext>` that resolves to no
/// file on disk must be a 404, never the SPA shell (the shell is only a valid answer for a
/// *route*). The match is case-insensitive, and a bare dot without a stem (`.env`) does not
/// count, so no existing page path changes behaviour.
fn is_asset_path(path: &str) -> bool {
    let last = path.rsplit('/').next().unwrap_or("");
    let Some((stem, ext)) = last.rsplit_once('.') else {
        return false;
    };
    if stem.is_empty() || ext.is_empty() {
        return false;
    }
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "ico"
            | "png"
            | "jpg"
            | "jpeg"
            | "gif"
            | "svg"
            | "webp"
            | "avif"
            | "css"
            | "js"
            | "mjs"
            | "json"
            | "zip"
            | "woff"
            | "woff2"
            | "ttf"
            | "otf"
            | "eot"
            | "map"
            | "txt"
            | "xml"
            | "webmanifest"
    )
}

/// A guide file name maps to the roles allowed to open it; `None` means the
/// guide is public (the visitor/customer surface). This is the "server-side"
/// half of role scoping — David's rule: typing the supplier/admin guide URL
/// while logged out or as a customer must be refused here, not merely hidden
/// from a menu.
pub fn guide_required_roles(clean_path: &str) -> Option<&'static [&'static str]> {
    if !clean_path.starts_with("guides/") {
        return None;
    }
    let name = clean_path.rsplit('/').next().unwrap_or(clean_path);
    match name {
        "supplier-guide.html" => Some(&["supplier"]),
        "admin-guide.html" => Some(&["super_admin", "admin"]),
        "business-owner-guide.html" | "merchant-guide.html" => Some(&["business_owner"]),
        "api-keys-setup.html" => Some(&["business_owner", "supplier"]),
        _ => None,
    }
}

/// `role` is the authenticated caller's role (`None` = anonymous). The platform
/// operator (`super_admin`) may open every guide; anyone else must hold one of
/// the guide's required roles.
pub fn guide_role_allowed(role: Option<&str>, required: &[&str]) -> bool {
    match role {
        Some("super_admin") => true,
        Some(r) => required.contains(&r),
        None => false,
    }
}

/// Full access decision for a restricted guide, including the "supplier" case.
///
/// "supplier" is not a role: a supplier is any principal that has claimed a
/// supplier-type business (the same join the supplier portal uses), and such
/// principals carry the ordinary `visitor` shape. So when a guide requires
/// `supplier`, the role fast-path cannot answer it — resolve it from the DB.
async fn guide_access_allowed(
    db: &sqlx::PgPool,
    claims: Option<&crate::auth::models::Claims>,
    required: &[&str],
) -> bool {
    let Some(claims) = claims else {
        return false;
    };
    if guide_role_allowed(Some(claims.role.as_str()), required) {
        return true;
    }
    if required.contains(&"supplier") {
        if let Ok(sub) = uuid::Uuid::parse_str(&claims.sub) {
            if crate::handlers::b2b::resolve_supplier_business(db, sub)
                .await
                .is_ok()
            {
                return true;
            }
        }
    }
    false
}

/// The session may reach the server as a bearer token (fetch/API) or as the
/// `zaarhub_session` cookie (full-page navigation to a guide, which cannot set
/// an Authorization header). Pull the cookie token out of the header map.
fn session_cookie_token(headers: &axum::http::HeaderMap) -> Option<String> {
    let cookie = headers.get(axum::http::header::COOKIE)?.to_str().ok()?;
    for part in cookie.split(';') {
        let part = part.trim();
        if let Some(v) = part.strip_prefix("zaarhub_session=") {
            let v = v.trim().trim_matches('"');
            if !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn session_cookie_value(token: &str) -> String {
    format!("zaarhub_session={token}; HttpOnly; Path=/; SameSite=Lax; Max-Age=86400")
}

/// Page served when a guide is requested without its required role.
const GUIDE_FORBIDDEN_HTML: &str = "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Guide restricted</title></head><body style=\"font-family:system-ui,sans-serif;display:flex;align-items:center;justify-content:center;min-height:100vh;margin:0;background:#f8fafc;color:#0f172a\"><div style=\"max-width:440px;text-align:center;padding:24px\"><h1 style=\"font-size:1.4rem\">This guide is for a different account type</h1><p style=\"color:#475569\">Sign in with the right account to open it.</p><p><a href=\"/guides/index.html\" style=\"color:#157D97\">Read the guides</a> &middot; <a href=\"/\" style=\"color:#157D97\">ZaarHub home</a></p></div></body></html>";

#[cfg(test)]
mod guide_scope_tests {
    use super::{guide_required_roles, guide_role_allowed};

    #[test]
    fn scoped_guides_require_their_role() {
        assert_eq!(
            guide_required_roles("guides/supplier-guide.html"),
            Some(&["supplier"][..])
        );
        assert_eq!(
            guide_required_roles("guides/admin-guide.html"),
            Some(&["super_admin", "admin"][..])
        );
        assert_eq!(
            guide_required_roles("guides/business-owner-guide.html"),
            Some(&["business_owner"][..])
        );
        assert_eq!(
            guide_required_roles("guides/merchant-guide.html"),
            Some(&["business_owner"][..])
        );
        assert_eq!(
            guide_required_roles("guides/api-keys-setup.html"),
            Some(&["business_owner", "supplier"][..])
        );
    }

    #[test]
    fn public_and_customer_guides_stay_open() {
        for p in [
            "guides/index.html",
            "guides/visitor-guide.html",
            "guides/participant-guide.html",
            "guides/loyalty-guide.html",
            "guides/sign-in-guide.html",
            "guide.html",
        ] {
            assert_eq!(guide_required_roles(p), None, "{p} should stay public");
        }
    }

    #[test]
    fn role_match_is_exact_and_operator_overrides() {
        let supplier = guide_required_roles("guides/supplier-guide.html").unwrap();
        assert!(guide_role_allowed(Some("supplier"), supplier));
        assert!(!guide_role_allowed(Some("visitor"), supplier));
        assert!(!guide_role_allowed(Some("business_owner"), supplier));
        assert!(!guide_role_allowed(None, supplier));
        assert!(guide_role_allowed(Some("super_admin"), supplier));
    }
}

#[cfg(test)]
mod spa_shell_route_tests {
    use super::is_spa_shell_route;

    #[test]
    fn real_client_routes_are_served() {
        for p in [
            "/",
            "/city/palm-bay",
            "/city/palm-bay/",
            "/city/palm-bay/biz/8f14e45f",
            "/d/palm-bay",
            "/d/palm-bay/deals",
            "/d/palm-bay/businesses/joes-diner",
        ] {
            assert!(is_spa_shell_route(p), "{p} should be served by the shell");
        }
    }

    #[test]
    fn junk_paths_are_not_served() {
        for p in [
            "/this-path-does-not-exist-xyz123",
            "/meta",
            "/end",
            "/search/",
            "/transfers/",
            "/home",
            "/zaarhub/cities/",
            "/city",
            "/d",
            "/city/palm-bay/not-a-sub-view/extra",
            "/city//palm-bay",
        ] {
            assert!(!is_spa_shell_route(p), "{p} should be a 404");
        }
    }
}

#[cfg(test)]
mod asset_path_tests {
    use super::is_asset_path;

    #[test]
    fn asset_shaped_paths_are_detected() {
        for p in [
            "/t-c76-probe-1234567.ico",
            "/frontend/admin-abc123.js",
            "/leaflet.css",
            "/a/b/logo.PNG",
            "/favicon.svg",
            "/palm-bay/hero.webp",
            "/fonts/inter.woff2",
            "/bundle.js.map",
            "/site.webmanifest",
        ] {
            assert!(is_asset_path(p), "{p} should be asset-shaped");
        }
    }

    #[test]
    fn spa_routes_are_never_asset_shaped() {
        for p in [
            "/",
            "/login",
            "/portal",
            "/pricing",
            "/palm-bay",
            "/palm-bay/businesses/joes-pizza",
            "/d/zaarhub",
            "/st.cloud",
            "/cities",
            "/blog/some-post",
        ] {
            assert!(!is_asset_path(p), "{p} should not be asset-shaped");
        }
    }
}

/// Card B56 — the internal key accepted on `/cron/*`.
///
/// Read from the environment at call time (no compile-time bake, no tenant credential — this is
/// a fleet/infra secret, not a per-directory provider key). `MD_CRON_KEY` wins when set; the
/// fleet-wide `CORESWIFT_INTERNAL_KEY` (already present in this container's env, and the same
/// header the app itself sends to CoreSwift) is the fallback so existing schedulers keep working.
/// Unset everywhere ⇒ `None` ⇒ every `/cron/*` call fails closed with 401.
fn cron_internal_key() -> Option<String> {
    for var in ["MD_CRON_KEY", "INTERNAL_API_KEY", "CORESWIFT_INTERNAL_KEY"] {
        if let Ok(v) = std::env::var(var) {
            if !v.trim().is_empty() {
                return Some(v);
            }
        }
    }
    None
}

/// Constant-time-ish comparison of the presented `x-internal-key` against the configured key.
fn cron_internal_key_ok(headers: &axum::http::HeaderMap) -> bool {
    let Some(expected) = cron_internal_key() else {
        return false;
    };
    let Some(provided) = headers.get("x-internal-key").and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let (a, b) = (provided.as_bytes(), expected.as_bytes());
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Card B56 — gate for the background-job triggers.
///
/// `POST /cron/content-queue-worker` answered **200 to an anonymous caller** and
/// `POST /cron/contact-intelligence` ran long enough to blow a 25s client timeout, so anyone on
/// the internet could start enrichment batches against the whole `businesses` table. Both routes
/// now accept exactly two identities: the internal key, or a platform-operator JWT (so an
/// operator can still kick a run by hand from the admin console). Everything else is 401 —
/// anonymous *and* an unrelated authenticated account.
async fn cron_guard(
    State(s): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    if cron_internal_key_ok(req.headers()) {
        return Ok(next.run(req).await);
    }
    match crate::handlers::tenant_scope::claims_from_headers(req.headers(), &s.config.jwt_secret) {
        Ok(claims) if crate::handlers::tenant_scope::is_platform_operator(&claims) => {
            Ok(next.run(req).await)
        }
        _ => Err(AppError::Unauthorized),
    }
}

/// Gate for the surfaces that hold the DIRECTORY's own credentials (`provider_keys`).
///
/// A business owner administers their LISTING; the directory's integrations — mail, maps, AI,
/// scraping keys — are the directory administrator's. An owner's session is a visitor-account
/// principal, and its token carries a tenant (the platform tenant), so `tenant_guard` alone let
/// an owner read the network's key metadata and CREATE a network-scoped key, which every city
/// would then use. The boundary is the identity table: `users` = staff/directory side,
/// `visitor_accounts` = shoppers and listing owners. Operators pass; staff accounts pass; a
/// visitor-account principal is refused 403.
async fn staff_principal_guard(
    State(s): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    use crate::handlers::tenant_scope::{caller_user, claims_from_headers, is_platform_operator};
    let claims = claims_from_headers(req.headers(), &s.config.jwt_secret)?;
    if !is_platform_operator(&claims) {
        let is_staff: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE id = $1)")
            .bind(caller_user(&claims)?)
            .fetch_one(&s.db)
            .await?;
        if !is_staff {
            return Err(AppError::Forbidden(
                "Directory admin access required".to_string(),
            ));
        }
    }
    req.extensions_mut().insert(claims);
    Ok(next.run(req).await)
}

/// Card B52 — role gate for TENANT-SCOPED routes a business/directory portal legitimately calls.
///
/// The handler already scopes its rows to the caller's own tenant (`tid`), so the only thing to
/// refuse is the `visitor` role: a visitor token carries the nil tenant and must never reach a
/// tenant API. `admin`, `super_admin` and `business_owner` keep working. 403 on refusal.
async fn tenant_guard(
    State(s): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let claims =
        crate::handlers::tenant_scope::claims_from_headers(req.headers(), &s.config.jwt_secret)?;
    if crate::auth::middleware::is_visitor(&claims) {
        return Err(AppError::Forbidden(
            "Tenant admin access required".to_string(),
        ));
    }
    // kanban W50 — belt and braces for a token minted before the fix: the ROLE CLAIM is not the
    // authority, the identity row is. A principal whose `sub` names a `visitor_accounts` row is
    // never a tenant admin, whatever its 24 h token says.
    let is_visitor_account: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM visitor_accounts WHERE id = $1)")
            .bind(crate::handlers::tenant_scope::caller_user(&claims)?)
            .fetch_one(&s.db)
            .await?;
    if is_visitor_account {
        return Err(AppError::Forbidden(
            "Tenant admin access required".to_string(),
        ));
    }
    req.extensions_mut().insert(claims);
    Ok(next.run(req).await)
}

/// GET /api/v1/health
async fn health_check() -> impl axum::response::IntoResponse {
    (
        axum::http::StatusCode::OK,
        axum::Json(serde_json::json!({
            "status": "ok",
            "service": "multidirectory-api",
            "version": env!("CARGO_PKG_VERSION")
        })),
    )
}

/// True when `path` is a REAL client route of the SPA shell (`frontend/index.html`).
///
/// kanban t_f97664fe. The shell is hash-routed: every view lives behind `#/…`
/// (`#/city/<slug>`, `#/deals`, `#/search/<q>`, `#/saved`, `#/about` …). Its only
/// PATH entry points are the ones the client router reads out of `location.pathname`
/// before it looks at the hash (`MD_ENTRY` in index.html):
///
///   * `/`                                  — the directory home
///   * `/city/<slug>` (+ `/city/<slug>/biz/<id>`)
///   * `/d/<slug>` (+ a directory sub-view: deals / events / blog)
///
/// Directory pages (`/<slug>`, `/<slug>/businesses`, `/<slug>/articles/<a>` …) are
/// server-rendered before this fallback and never reach it. Keeping this list
/// explicit is what lets an unknown path answer 404 instead of the 200 shell.
fn is_spa_shell_route(path: &str) -> bool {
    let trimmed = path.trim_start_matches('/').trim_end_matches('/');
    if trimmed.is_empty() {
        return true; // "/"
    }
    let segs: Vec<&str> = trimmed.split('/').collect();
    if segs.iter().any(|s| s.is_empty()) {
        return false; // "//" or "/city//x" — not a route we generate
    }
    match segs[0] {
        // `/city/<slug>` and `/city/<slug>/biz/<id>`.
        "city" => segs.len() >= 2 && segs.len() <= 4 && (segs.len() < 3 || segs[2] == "biz"),
        // `/d/<slug>` and `/d/<slug>/<sub-view>` — the white-label directory
        // namespace Nginx/the app itself generates from a mapped domain.
        "d" => segs.len() >= 2 && segs.len() <= 4,
        // A single segment is a directory slug, which the subfolder SEO renderer
        // claims above; reaching here means no such directory exists.
        _ => false,
    }
}

/// The directory slug a public SPA entry path points at, using the SAME rule as the client
/// router (`MD_ENTRY` in frontend/index.html): `/city/{slug}`, `/d/{slug}`, or a single-segment
/// `/{slug}`. Anything else — the root, a deeper non-city path — yields None, so the SPA
/// fallback only ever attributes a view to a slug that is a real, active directory.
fn spa_entry_slug(path: &str) -> Option<String> {
    let trimmed = path.trim_start_matches('/');
    if trimmed.is_empty() {
        return None;
    }
    let segs: Vec<&str> = trimmed.split('/').collect();
    if (segs[0] == "city" || segs[0] == "d") && segs.len() > 1 && !segs[1].is_empty() {
        return Some(segs[1].to_string());
    }
    if segs.len() == 1 && !segs[0].is_empty() {
        return Some(segs[0].to_string());
    }
    None
}
