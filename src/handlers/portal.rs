//! Portal handlers for Business Owner Dashboard and Visitor Accounts.
//! BL13 — Memberships & Subscriber Dashboard for ZaarHub.

use axum::{
    extract::{Extension, Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::middleware::{create_token, is_super_admin, verify_token};
use crate::auth::models::Claims;
use crate::error::{ApiResult, AppError};
use crate::AppState;

// ── Data Types ──

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ClaimedBusinessRow {
    pub id: Uuid,
    pub business_id: Uuid,
    pub owner_email: String,
    pub owner_name: Option<String>,
    pub owner_phone: Option<String>,
    pub user_id: Option<Uuid>,
    pub is_active: Option<bool>,
    pub created_at: Option<chrono::DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct BusinessProfile {
    pub id: Uuid,
    pub name: String,
    pub category: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub images: Option<Value>,
    pub booking_checkout_url: Option<String>,
    pub booking_charge_timing: Option<String>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct BusinessVerificationRow {
    pub status: Option<String>,
    pub verified_at: Option<chrono::DateTime<Utc>>,
}

/// A claim that a human operator has not decided yet (measured 2026-11-12): since a claim whose
/// email domain does not match the listing stays `is_active = false`, the portal used to answer
/// with an EMPTY business list and say "No claimed businesses yet — claim your listing", telling an
/// owner who had just claimed it to do the thing they already did. A rejected claim is deleted, so
/// every inactive row here is genuinely waiting for review.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct PendingClaimInfo {
    pub claim_id: Uuid,
    pub business_id: Uuid,
    pub business_name: String,
    pub city: Option<String>,
    pub state: Option<String>,
    pub owner_email: String,
    pub submitted_at: Option<chrono::DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct BusinessPortalResponse {
    pub claimed_businesses: Vec<BusinessWithSubscription>,
    pub pending_claims: Vec<PendingClaimInfo>,
}

#[derive(Debug, Serialize)]
pub struct BusinessWithSubscription {
    pub claim: ClaimedBusinessRow,
    pub business: BusinessProfile,
    pub subscription: Option<BusinessSubscriptionInfo>,
    pub verification: Option<BusinessVerificationRow>,
}

#[derive(Debug, Serialize)]
pub struct BusinessSubscriptionInfo {
    pub id: Option<Uuid>,
    pub tier_id: Option<Uuid>,
    pub tier_name: Option<String>,
    pub status: Option<String>,
    pub billing_cycle: Option<String>,
    pub price_paid: Option<rust_decimal::Decimal>,
    pub start_date: Option<chrono::NaiveDate>,
    pub end_date: Option<chrono::NaiveDate>,
    pub auto_renew: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct VisitorRegisterRequest {
    pub email: String,
    pub name: Option<String>,
    pub phone: Option<String>,
    pub directory_id: Option<Uuid>,
    /// Card B48 — an optional referral code from `?ref=CODE`. When present and live, the
    /// pending referral row for that code is attached to this new account.
    #[serde(default)]
    pub referral_code: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct VisitorLoginRequest {
    pub email: String,
    pub password: String,
}

/// PUT /api/v1/visitor/profile body. Every field is optional; a missing or blank field is
/// left unchanged, so the Save Profile button can send just what it edits. (t_4fd9fd2a.)
#[derive(Debug, Deserialize)]
pub struct UpdateVisitorProfileRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct VisitorAccount {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub name: Option<String>,
    pub phone: Option<String>,
    pub directory_id: Option<Uuid>,
    pub is_active: bool,
    pub last_login_at: Option<chrono::DateTime<Utc>>,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct VisitorAccountResponse {
    pub id: Uuid,
    pub email: String,
    pub name: Option<String>,
    pub phone: Option<String>,
    pub directory_id: Option<Uuid>,
    pub directory_slug: Option<String>,
    pub is_active: bool,
    pub created_at: chrono::DateTime<Utc>,
    pub is_business_owner: bool,
}

/// Resolve a visitor's directory slug from their directory_id. None when the account has no
/// directory yet, or the directory row is gone — the app falls back to directory_id plus the
/// directories list, so a null slug here is never fatal (it removes one extra GET /directories).
async fn directory_slug_for(
    db: &sqlx::PgPool,
    directory_id: Option<Uuid>,
) -> Result<Option<String>, sqlx::Error> {
    match directory_id {
        Some(did) => {
            sqlx::query_scalar::<_, String>("SELECT slug FROM directories WHERE id = $1")
                .bind(did)
                .fetch_optional(db)
                .await
        }
        None => Ok(None),
    }
}

#[derive(Debug, Deserialize)]
pub struct FeatureConfigUpdate {
    #[serde(default)]
    pub deals: Option<bool>,
    #[serde(default)]
    pub blogging: Option<bool>,
    #[serde(default)]
    pub community_posts: Option<bool>,
    #[serde(default)]
    pub b2b_marketplace: Option<bool>,
    #[serde(default)]
    pub visitor_accounts: Option<bool>,
    #[serde(default)]
    pub gamification: Option<bool>,
    // ZaarHub network visibility per-directory
    #[serde(default)]
    pub network_visible: Option<bool>,
    #[serde(default)]
    pub homepage_featured: Option<bool>,
    #[serde(default)]
    pub show_deals: Option<bool>,
    #[serde(default)]
    pub show_events: Option<bool>,
    #[serde(default)]
    pub show_reviews: Option<bool>,
    #[serde(default)]
    pub show_activity: Option<bool>,
    // B90: per-directory hiring / quality guarantee (Angie's-List style public trust statement).
    #[serde(default)]
    pub guarantee_enabled: Option<bool>,
    #[serde(default)]
    pub guarantee_title: Option<String>,
    #[serde(default)]
    pub guarantee_text: Option<String>,
    // B90: Angie's-List-style cost guides — per-directory "typical cost" rows, admin-set.
    // Replaced wholesale (the admin panel owns the full list); read back by the city page.
    #[serde(default)]
    pub cost_guides: Option<Value>,
    // B90: Nextdoor-style local notices — per-directory short announcements, admin-set.
    // Replaced wholesale (the admin panel owns the full list); read back on city + home.
    #[serde(default)]
    pub notices: Option<Value>,
    // Generic feature_config passthrough. The admin B2B-toggles card PUTs the whole
    // `{feature_config:{...}}` object; without this field serde dropped it and the save was a
    // silent no-op, so b2b_marketplace etc. were never persisted.
    #[serde(default)]
    pub feature_config: Option<serde_json::Map<String, Value>>,
}

// ── Portal: Business Profile ──

/// GET /api/v1/portal/business/profile
/// Returns the logged-in business owner's claimed businesses + subscription status
pub async fn business_profile(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> ApiResult<impl IntoResponse> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

    // Find claimed businesses for this user_id OR owner_email
    // The public claim route records the owner's EMAIL only, so the email is the link between a
    // claimed listing and its owner. Resolve it from whichever identity table holds the account:
    // `/auth/login` prefers `users` (where every business-portal signup lands), so reading
    // `visitor_accounts` alone hid the listing from exactly the owners this portal creates.
    let visitor_email: Option<String> = crate::owner_identity::caller_email(&s.db, user_id).await?;

    let claims_rows = sqlx::query_as::<_, ClaimedBusinessRow>(
        r#"SELECT id, business_id, owner_email, owner_name, owner_phone, user_id, is_active, created_at
           FROM claimed_businesses
           WHERE is_active
             AND (user_id = $1
                  OR ($2 IS NOT NULL AND lower(owner_email) = lower($2)))
           ORDER BY created_at DESC"#
    )
    .bind(user_id)
    .bind(&visitor_email)
    .fetch_all(&s.db)
    .await?;

    let mut businesses_with_subs = Vec::new();

    for claim in &claims_rows {
        // Fetch business details (with category name from join)
        let biz = sqlx::query_as::<_, (Uuid, String, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, Option<Value>, Option<String>, Option<String>)>(
            r#"SELECT b.id, b.name, dc.name as category, b.city, b.state, b.phone, b.website, b.images,
                      b.booking_checkout_url, b.booking_charge_timing
               FROM businesses b
               LEFT JOIN directory_categories dc ON dc.id = b.category_id
               WHERE b.id = $1"#
        )
        .bind(claim.business_id)
        .fetch_optional(&s.db)
        .await?;

        let business_profile = match biz {
            Some((
                id,
                name,
                category,
                city,
                state,
                phone,
                website,
                images,
                booking_checkout_url,
                booking_charge_timing,
            )) => BusinessProfile {
                id,
                name,
                category,
                city,
                state,
                phone,
                website,
                images,
                booking_checkout_url,
                booking_charge_timing,
            },
            None => continue,
        };

        // Fetch subscription info
        let sub = sqlx::query_as::<_, (Option<Uuid>, Option<Uuid>, Option<String>, Option<String>, Option<String>, Option<rust_decimal::Decimal>, Option<chrono::NaiveDate>, Option<chrono::NaiveDate>, Option<bool>)>(
            r#"SELECT bs.id, bs.tier_id, pt.name, bs.status, bs.billing_cycle, bs.price_paid, bs.start_date, bs.end_date, bs.auto_renew
               FROM business_subscriptions bs
               LEFT JOIN plan_tiers pt ON pt.id = bs.tier_id
               WHERE bs.business_id = $1
               ORDER BY bs.created_at DESC
               LIMIT 1"#
        )
        .bind(claim.business_id)
        .fetch_optional(&s.db)
        .await?;

        let subscription = sub.map(
            |(
                id,
                tier_id,
                tier_name,
                status,
                billing_cycle,
                price_paid,
                start_date,
                end_date,
                auto_renew,
            )| {
                BusinessSubscriptionInfo {
                    id,
                    tier_id,
                    tier_name,
                    status,
                    billing_cycle,
                    price_paid,
                    start_date,
                    end_date,
                    auto_renew,
                }
            },
        );

        // Fetch verification status
        let verification = sqlx::query_as::<_, BusinessVerificationRow>(
            r#"SELECT status, verified_at FROM business_verifications WHERE business_id = $1"#,
        )
        .bind(claim.business_id)
        .fetch_optional(&s.db)
        .await?;

        businesses_with_subs.push(BusinessWithSubscription {
            claim: claim.clone(),
            business: business_profile,
            subscription,
            verification,
        });
    }

    // Claims still waiting for an operator decision. Without this the owner signs in to an empty
    // portal after claiming (2026-11-12) and is told to claim the listing they just claimed.
    let pending_claims = sqlx::query_as::<_, PendingClaimInfo>(
        r#"SELECT cb.id AS claim_id, cb.business_id, b.name AS business_name,
                  b.city, b.state, cb.owner_email, cb.created_at AS submitted_at
           FROM claimed_businesses cb
           JOIN businesses b ON b.id = cb.business_id
           WHERE COALESCE(cb.is_active, false) = false
             AND (cb.user_id = $1
                  OR ($2 IS NOT NULL AND lower(cb.owner_email) = lower($2)))
           ORDER BY cb.created_at DESC"#,
    )
    .bind(user_id)
    .bind(&visitor_email)
    .fetch_all(&s.db)
    .await?;

    Ok(Json(json!(BusinessPortalResponse {
        claimed_businesses: businesses_with_subs,
        pending_claims,
    })))
}

// ── Visitor Account Routes ──

/// POST /api/v1/visitor/register
pub async fn visitor_register(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<VisitorRegisterRequest>,
) -> ApiResult<impl IntoResponse> {
    if req.email.is_empty() {
        return Err(AppError::Validation("Email is required".to_string()));
    }

    // Trim + lowercase + refuse anything that is not an address, BEFORE the first SELECT: this is
    // the value the duplicate check must see and the value the INSERT will store (t_01f183b1).
    let email = crate::security::email_addr::normalize(&req.email).map_err(AppError::Validation)?;

    // Check if visitor already exists
    let existing = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM visitor_accounts WHERE lower(email) = $1",
    )
    .bind(&email)
    .fetch_one(&s.db)
    .await
    .unwrap_or(0);

    if existing > 0 {
        return Err(AppError::Duplicate(
            "A visitor account with this email already exists".to_string(),
        ));
    }

    // David's sign-up rule: NO password is collected and the caller is NOT logged in. The account
    // is created with the pending sentinel; the single-use "set your password" link (mailed below)
    // is the only door that turns it into a usable login.

    // If directory_id is provided, validate it exists
    if let Some(dir_id) = req.directory_id {
        let dir_exists =
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM directories WHERE id = $1")
                .bind(dir_id)
                .fetch_one(&s.db)
                .await
                .unwrap_or(0);

        if dir_exists == 0 {
            return Err(AppError::Validation("Directory not found".to_string()));
        }
    }

    // Fleet probe-residue policy convention (c): a harness registration may mark the login row it
    // mints with the `X-Swift-Harness` header, so the residue sweeper can tell fleet machinery
    // from a real shopper. Header only, NULL for every real signup (byte-identical to before).
    let probe = crate::probe_harness::from_headers(&headers);

    // Create visitor account
    let visitor = sqlx::query_as::<_, VisitorAccount>(
        "INSERT INTO visitor_accounts (email, password_hash, name, phone, directory_id, probe_harness) VALUES ($1, $2, $3, $4, $5, $6) RETURNING *"
    )
    .bind(&email)
    .bind(crate::auth::PENDING_PASSWORD_HASH)
    .bind(&req.name)
    .bind(&req.phone)
    .bind(req.directory_id)
    .bind(&probe)
    .fetch_one(&s.db)
    .await?;

    // Card B48 — attach a referral when the signup carried a code. The code's own row is
    // adopted first; once that is used, each further signup writes its own referral row, so a
    // member can refer more than one person. A bad/expired code never fails the registration.
    if let Some(code) = req
        .referral_code
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty())
    {
        let attached = sqlx::query(
            "UPDATE referrals SET referee_type = 'visitor', referee_id = $1, referee_email = $2, \
             referee_name = $3, status = 'pending', updated_at = now() \
             WHERE referral_code = $4 AND referee_id IS NULL AND status = 'pending' \
             RETURNING id",
        )
        .bind(visitor.id)
        .bind(&email)
        .bind(&req.name)
        .bind(code)
        .fetch_optional(&s.db)
        .await;

        match attached {
            Ok(Some(_)) => {}
            Ok(None) => {
                use sqlx::Row as _;
                let referrer = sqlx::query(
                    "SELECT referrer_type, referrer_id, referrer_email FROM referrals \
                     WHERE referral_code = $1 AND status <> 'expired' ORDER BY created_at ASC LIMIT 1",
                )
                .bind(code)
                .fetch_optional(&s.db)
                .await
                .ok()
                .flatten();
                match referrer {
                    Some(r) => {
                        let rtype: String = r
                            .try_get("referrer_type")
                            .unwrap_or_else(|_| "visitor".to_string());
                        let rid: Option<Uuid> = r.try_get("referrer_id").ok();
                        let remail: Option<String> = r.try_get("referrer_email").unwrap_or(None);
                        if let Some(rid) = rid {
                            if let Err(e) = sqlx::query(
                                "INSERT INTO referrals (referrer_type, referrer_id, referrer_email, \
                                 referee_type, referee_id, referee_email, referee_name, referral_code, \
                                 direction, status) \
                                 VALUES ($1, $2, $3, 'visitor', $4, $5, $6, $7, 'inbound', 'pending')",
                            )
                            .bind(&rtype)
                            .bind(rid)
                            .bind(&remail)
                            .bind(visitor.id)
                            .bind(&email)
                            .bind(&req.name)
                            .bind(code)
                            .execute(&s.db)
                            .await
                            {
                                eprintln!("[referral] signup attach failed for code {code}: {e}");
                            }
                        }
                    }
                    None => {
                        eprintln!(
                            "[referral] signup code {code} matched no live referral — skipped"
                        )
                    }
                }
            }
            Err(e) => eprintln!("[referral] signup attach failed for code {code}: {e}"),
        }
    }

    // One predicate decides whether this signup may fan out at all (t_f57a3ef3) — the same
    // `probe_harness::classify_claim` the claim path uses, never a second list. A reserved
    // fixture domain (or a harness marker) is fleet machinery, not a customer.
    let probe = crate::probe_harness::from_headers(&headers);
    let signup_origin = crate::probe_harness::classify_claim(probe.as_deref(), &visitor.email);
    // Fire cross-platform tag sync for visitor signup (fire-and-forget)
    if signup_origin.is_customer() {
        let ts_db = s.service_db.clone();
        let ts_email = visitor.email.clone();
        let ts_name = visitor.name.clone();
        let ts_phone = visitor.phone.clone();
        let ts_dir_id = visitor.directory_id;
        let ts_probe = probe.clone();
        tokio::spawn(async move {
            let (dir_slug, city) = if let Some(did) = ts_dir_id {
                let slug: Option<String> =
                    sqlx::query_scalar("SELECT slug FROM directories WHERE id = $1")
                        .bind(did)
                        .fetch_optional(&ts_db)
                        .await
                        .unwrap_or(None)
                        .flatten();
                let s = slug.unwrap_or_default();
                let c = s.replace("-", " ");
                (s, c)
            } else {
                (String::new(), String::new())
            };

            let tags = vec!["Customer".to_string(), city.clone()];
            let city_list = if city.is_empty() {
                None
            } else {
                Some(format!("{} - Subscribers", city))
            };

            crate::handlers::tag_sync::fire_tag_sync(
                &ts_db,
                ts_email,
                ts_name,
                None,
                ts_phone,
                tags,
                city_list,
                Some("subscribers".to_string()),
                Some(dir_slug),
                Some("visitor_signup".to_string()),
                None,
                None,
                ts_probe,
            );
        });
    } else {
        tracing::info!(
            "[signup] CoreSwift tag-sync suppressed for visitor register: origin={}",
            signup_origin.log_class()
        );
    }

    // Enrol the new shopper in the network-wide loyalty programme — native Multi-Directory code.
    // (This replaces a call into IncentiveSwift at a hardcoded localhost:8083. Loyalty is now ours;
    // the only external seam left is the onboarding/IQS survey proxy.)
    {
        let db = s.service_db.clone();
        let vid = visitor.id;
        tokio::spawn(async move {
            crate::handlers::loyalty_native::enroll_visitor_in_network_loyalty(&db, &vid).await;
        });
    }

    // Card B49 — award the directory's CUSTOMER signup reward (once, only if the admin has
    // switched it on). Best-effort: a failure is logged and can never fail the signup.
    {
        let db = s.service_db.clone();
        let vid = visitor.id;
        let dir = visitor.directory_id;
        tokio::spawn(async move {
            match crate::handlers::loyalty_native::award_signup_reward(&db, dir, &vid, "visitor")
                .await
            {
                Ok(Some(a)) if a.units > 0 => tracing::info!(
                    "[loyalty] signup reward: credited {} {} to visitor {vid}",
                    a.units,
                    a.currency_name
                ),
                Ok(_) => {}
                Err(e) => tracing::warn!("[loyalty] signup reward failed for visitor {vid}: {e}"),
            }
        });
    }

    // Mint the single-use "set your password" token and mail it. No auto-login: the caller is
    // directed to their inbox, and the account stays unusable until the link is followed.
    let setup_token =
        crate::auth::mint_set_password_token(&s.db, &email, Some(visitor.id), None).await?;

    if let Err(e) = crate::email::send_set_password_email(
        &s.db,
        visitor.directory_id,
        &email,
        visitor.name.as_deref(),
        &setup_token,
    )
    .await
    {
        tracing::warn!("[signup] set-password email not delivered to {email}: {e}");
    }

    let directory_slug = directory_slug_for(&s.db, visitor.directory_id).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Account created — check your email to set your password",
            "visitor": VisitorAccountResponse {
                id: visitor.id,
                email: visitor.email,
                name: visitor.name,
                phone: visitor.phone,
                directory_id: visitor.directory_id,
                directory_slug,
                is_active: visitor.is_active,
                created_at: visitor.created_at,
                is_business_owner: false,
            },
        })),
    ))
}

/// POST /api/v1/visitor/login
pub async fn visitor_login(
    State(s): State<AppState>,
    Json(req): Json<VisitorLoginRequest>,
) -> ApiResult<impl IntoResponse> {
    if req.email.is_empty() || req.password.is_empty() {
        return Err(AppError::Validation(
            "Email and password are required".to_string(),
        ));
    }

    // Same trim+lowercase as the writers, with lower(email) on the column so rows stored before
    // the normalisation existed still resolve (t_01f183b1).
    let email_key = crate::security::email_addr::lookup_key(&req.email);

    let visitor = sqlx::query_as::<_, VisitorAccount>(
        "SELECT * FROM visitor_accounts WHERE lower(email) = $1",
    )
    .bind(&email_key)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| {
        tracing::warn!("Visitor login failed: user not found for {}", &req.email);
        AppError::InvalidCredentials
    })?;

    if !visitor.is_active {
        return Err(AppError::Forbidden("Account is deactivated".to_string()));
    }

    // Verify password. A stored hash that cannot be parsed is a refusal, not a 500 (measured live
    // 2026-10-30: a visitor row with a sentinel hash answered 500 at this endpoint).
    if !crate::security::password_check::matches(&visitor.password_hash, &req.password) {
        return Err(AppError::InvalidCredentials);
    }

    // Update last_login
    sqlx::query("UPDATE visitor_accounts SET last_login_at = NOW() WHERE id = $1")
        .bind(visitor.id)
        .execute(&s.db)
        .await?;

    // Generate JWT
    let now_ts = Utc::now().timestamp() as usize;
    let claims = Claims {
        sub: visitor.id.to_string(),
        tid: Uuid::nil().to_string(),
        role: "visitor".to_string(),
        exp: now_ts + s.config.jwt_access_expiry as usize,
        iat: now_ts,
        aud: Some("multidirectory-api".to_string()),
        iss: Some("multidirectory".to_string()),
        impersonating: None,
    };
    let token = create_token(&claims, &s.config.jwt_secret)?;

    // Line 47 (account entry): a visitor who has claimed a business is also a business owner, so
    // the account menu can offer the owner dashboard from the same top-right entry point.
    let is_business_owner = crate::auth::handlers::claimed_business_for(&s.db, visitor.id)
        .await
        .is_some();

    let directory_slug = directory_slug_for(&s.db, visitor.directory_id).await?;

    Ok(Json(json!({
        "access_token": token,
        "token_type": "Bearer",
        "expires_in": s.config.jwt_access_expiry,
        "visitor": VisitorAccountResponse {
            id: visitor.id,
            email: visitor.email,
            name: visitor.name,
            phone: visitor.phone,
            directory_id: visitor.directory_id,
            directory_slug,
            is_active: visitor.is_active,
            created_at: visitor.created_at,
            is_business_owner,
        },
    })))
}

/// GET /api/v1/visitor/profile
/// Returns visitor profile with saved deals, favorites, badges
pub async fn visitor_profile(
    State(s): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<impl IntoResponse> {
    // Manually verify visitor JWT from Authorization header (route is before auth_guard)
    let auth_header = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized)?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::Unauthorized)?;

    let claims = verify_token(token, &s.config.jwt_secret).map_err(|_| AppError::Unauthorized)?;

    let visitor_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

    let visitor =
        sqlx::query_as::<_, VisitorAccount>("SELECT * FROM visitor_accounts WHERE id = $1")
            .bind(visitor_id)
            .fetch_optional(&s.db)
            .await?
            .ok_or(AppError::NotFound("Visitor not found".to_string()))?;

    // Get saved deals — deals where this visitor claimed/flagged
    let saved_deals =
        sqlx::query_as::<_, (Uuid, String, Option<String>, Option<String>, Option<String>)>(
            // deal_claims links a claim to a visitor by email only (it has no visitor_account_id)
            // and stamps claimed_at, not created_at — the old WHERE/ORDER BY named three columns
            // that do not exist, so this read errored out on every page load and the swallow turned
            // it into a silently empty list (t_4f883b9a).
            r#"SELECT d.id, d.title, d.description, d.discount_value::text AS discount_value, d.image_url
           FROM deals d
           JOIN deal_claims dc ON dc.deal_id = d.id
           WHERE dc.visitor_email = $1
           ORDER BY dc.claimed_at DESC
           LIMIT 20"#,
        )
        .bind(&visitor.email)
        .fetch_all(&s.db)
        .await
        .unwrap_or_else(|e| {
            // Secondary read: never take the visitor dashboard down with it, but never swallow it
            // silently either — the decode mismatch this used to hide is t_4f883b9a.
            eprintln!("portal saved_deals query failed: {e}");
            Vec::new()
        });

    // The visitor's saved businesses. This used to be a hardcoded empty list, so the shopper's
    // Favorites section and the Saved Places screen claimed they had saved nothing no matter how
    // many businesses they bookmarked (measured 2026-10-15). Same shape as
    // GET /api/v1/visitor/favorites so every screen reading either call agrees.
    let favorites = sqlx::query_as::<_, crate::handlers::visitors::FavoriteBusinessRow>(
        r#"SELECT
            vf.id,
            vf.created_at as saved_at,
            b.id as business_id,
            b.name as business_name,
            b.slug as business_slug,
            b.city,
            b.state,
            dc.name as category_name,
            b.images,
            b.rating,
            b.review_count,
            b.phone,
            d.slug as directory_slug
        FROM visitor_favorites vf
        JOIN businesses b ON b.id = vf.business_id
        LEFT JOIN directory_categories dc ON dc.id = b.category_id
        JOIN directories d ON d.id = vf.directory_id
        WHERE vf.visitor_account_id = $1
        ORDER BY vf.created_at DESC"#,
    )
    .bind(visitor_id)
    .fetch_all(&s.db)
    .await
    .unwrap_or_else(|e| {
        // Never take the visitor dashboard down with a secondary read, but never swallow it
        // silently either (same policy as the saved_deals read above).
        eprintln!("portal favorites query failed: {e}");
        Vec::new()
    });

    let is_business_owner = crate::auth::handlers::claimed_business_for(&s.db, visitor.id)
        .await
        .is_some();

    let directory_slug = directory_slug_for(&s.db, visitor.directory_id).await?;

    Ok(Json(json!({
        "visitor": {
            "id": visitor.id,
            "email": visitor.email,
            "name": visitor.name,
            "phone": visitor.phone,
            "directory_id": visitor.directory_id,
            "directory_slug": directory_slug,
            "is_active": visitor.is_active,
            "created_at": visitor.created_at,
            "is_business_owner": is_business_owner,
        },
        "saved_deals": saved_deals.into_iter().map(|(id, title, desc, discount, img)| {
            json!({
                "id": id,
                "title": title,
                "description": desc,
                "discount_value": discount,
                "image_url": img,
            })
        }).collect::<Vec<_>>(),
        "favorites": favorites,
        "badges": [],
    })))
}

/// PUT /api/v1/visitor/profile — the signed-in visitor edits their own name / email / phone.
///
/// t_4fd9fd2a: the Save Profile button in frontend/user-saved.html PUTs this path, but the route
/// was registered GET-only, so every save returned 405 and the page showed "Failed to update".
/// The visitor routes sit BEFORE the auth guard (see create_router), so this repeats the same
/// manual JWT check `visitor_profile` uses instead of leaning on an auth layer that is not there.
pub async fn update_visitor_profile(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<UpdateVisitorProfileRequest>,
) -> ApiResult<impl IntoResponse> {
    let auth_header = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or(AppError::Unauthorized)?;
    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(AppError::Unauthorized)?;
    let claims = verify_token(token, &s.config.jwt_secret).map_err(|_| AppError::Unauthorized)?;
    let visitor_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

    // Blank / absent fields mean "leave unchanged" (COALESCE below) — the Save button sends only
    // name + email. An email that IS supplied must be a real address (same normaliser as register,
    // so a saved address still matches the lower(email) lookup used at login).
    let name = req
        .name
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string);
    let phone = req
        .phone
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string);
    let email = match req
        .email
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(raw) => {
            Some(crate::security::email_addr::normalize(raw).map_err(AppError::Validation)?)
        }
        None => None,
    };

    // Friendly conflict before the UPDATE; the unique index remains the hard backstop underneath.
    if let Some(ref new_email) = email {
        let taken = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM visitor_accounts WHERE lower(email) = $1 AND id <> $2",
        )
        .bind(new_email)
        .bind(visitor_id)
        .fetch_one(&s.db)
        .await
        .unwrap_or(0);
        if taken > 0 {
            return Err(AppError::Duplicate(
                "A visitor account with this email already exists".to_string(),
            ));
        }
    }

    let affected = sqlx::query(
        "UPDATE visitor_accounts SET name = COALESCE($1, name), email = COALESCE($2, email), \
         phone = COALESCE($3, phone), updated_at = NOW() WHERE id = $4",
    )
    .bind(&name)
    .bind(&email)
    .bind(&phone)
    .bind(visitor_id)
    .execute(&s.db)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.is_unique_violation() => {
            AppError::Duplicate("A visitor account with this email already exists".to_string())
        }
        _ => AppError::Database(e),
    })?;

    if affected.rows_affected() == 0 {
        return Err(AppError::NotFound("Visitor not found".to_string()));
    }

    let visitor =
        sqlx::query_as::<_, VisitorAccount>("SELECT * FROM visitor_accounts WHERE id = $1")
            .bind(visitor_id)
            .fetch_one(&s.db)
            .await?;

    Ok(Json(json!({
        "status": "updated",
        "visitor": {
            "id": visitor.id,
            "email": visitor.email,
            "name": visitor.name,
            "phone": visitor.phone,
            "directory_id": visitor.directory_id,
            "is_active": visitor.is_active,
            "created_at": visitor.created_at,
        }
    })))
}

// ── Directory Feature Config ──

/// GET /api/v1/directories/:id/features
/// Public — returns the feature config for a directory
pub async fn get_directory_features(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let feature_config: Option<Value> =
        sqlx::query_scalar(r#"SELECT feature_config FROM directories WHERE id = $1"#)
            .bind(id)
            .fetch_optional(&s.db)
            .await?
            .flatten();

    let zaarhub_config: Value = sqlx::query_scalar(
        r#"SELECT COALESCE(zaarhub_config, '{}'::jsonb) FROM directories WHERE id = $1"#,
    )
    .bind(id)
    .fetch_one(&s.db)
    .await
    .unwrap_or(json!({}));

    match feature_config {
        Some(config) => Ok(Json(json!({
            "directory_id": id,
            "feature_config": config,
            "zaarhub_config": zaarhub_config,
        }))),
        None => Err(AppError::NotFound("Directory not found".to_string())),
    }
}

/// PUT /api/v1/directories/:id/features
/// Admin-only — updates the feature config for a directory
pub async fn update_directory_features(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
    Json(req): Json<FeatureConfigUpdate>,
) -> ApiResult<impl IntoResponse> {
    if !is_super_admin(&claims) {
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }

    // Check directory exists
    let exists = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM directories WHERE id = $1")
        .bind(id)
        .fetch_one(&s.db)
        .await?;

    if exists == 0 {
        return Err(AppError::NotFound("Directory not found".to_string()));
    }

    // Build the new config from current + updates
    let current_config: Value = sqlx::query_scalar(
        r#"SELECT COALESCE(feature_config, '{}'::jsonb) FROM directories WHERE id = $1"#,
    )
    .bind(id)
    .fetch_one(&s.db)
    .await
    .unwrap_or(json!({}));

    let mut config = current_config.as_object().cloned().unwrap_or_default();

    if let Some(v) = req.deals {
        config.insert("deals".to_string(), json!(v));
    }
    if let Some(v) = req.blogging {
        config.insert("blogging".to_string(), json!(v));
    }
    if let Some(v) = req.community_posts {
        config.insert("community_posts".to_string(), json!(v));
    }
    if let Some(v) = req.b2b_marketplace {
        config.insert("b2b_marketplace".to_string(), json!(v));
    }
    if let Some(v) = req.visitor_accounts {
        config.insert("visitor_accounts".to_string(), json!(v));
    }
    if let Some(v) = req.gamification {
        config.insert("gamification".to_string(), json!(v));
    }
    // Generic passthrough: the admin card sends the whole feature_config object.
    if let Some(fc) = &req.feature_config {
        for (k, v) in fc.iter() {
            config.insert(k.clone(), v.clone());
        }
    }

    let new_config = Value::Object(config);

    sqlx::query(r#"UPDATE directories SET feature_config = $1, updated_at = NOW() WHERE id = $2"#)
        .bind(&new_config)
        .bind(id)
        .execute(&s.db)
        .await?;

    // Also handle ZaarHub-specific config in zaarhub_config column
    let any_zh = [
        req.network_visible.is_some(),
        req.homepage_featured.is_some(),
        req.show_deals.is_some(),
        req.show_events.is_some(),
        req.show_reviews.is_some(),
        req.show_activity.is_some(),
        req.guarantee_enabled.is_some(),
        req.guarantee_title.is_some(),
        req.guarantee_text.is_some(),
        req.cost_guides.is_some(),
        req.notices.is_some(),
    ]
    .iter()
    .any(|&x| x);

    if any_zh {
        // Current ZaarHub config, so a partial guarantee update preserves the other keys.
        let current_zh: Value = sqlx::query_scalar(
            r#"SELECT COALESCE(zaarhub_config, '{}'::jsonb) FROM directories WHERE id = $1"#,
        )
        .bind(id)
        .fetch_one(&s.db)
        .await
        .unwrap_or(json!({}));

        // The patch set is a JSON OBJECT bound as a parameter, so the statement itself is one
        // compile-time literal and nothing is built as text at run time (gate rule 5d). Semantics
        // are unchanged: `jsonb || jsonb` merges the same keys (jsonb is order-insensitive), and
        // the leading `|| '{}'::jsonb` that the old interpolated literal carried is kept verbatim.
        let mut zh_patch = serde_json::Map::new();
        if let Some(v) = req.network_visible {
            zh_patch.insert("network_visible".to_string(), json!(v));
        }
        if let Some(v) = req.homepage_featured {
            zh_patch.insert("homepage_featured".to_string(), json!(v));
        }
        if let Some(v) = req.show_deals {
            zh_patch.insert("show_deals".to_string(), json!(v));
        }
        if let Some(v) = req.show_events {
            zh_patch.insert("show_events".to_string(), json!(v));
        }
        if let Some(v) = req.show_reviews {
            zh_patch.insert("show_reviews".to_string(), json!(v));
        }
        if let Some(v) = req.show_activity {
            zh_patch.insert("show_activity".to_string(), json!(v));
        }

        // B90: hiring / quality guarantee. Merge into the existing {enabled,title,text}
        // object so a partial update (e.g. only the toggle) keeps title/text intact.
        if req.guarantee_enabled.is_some()
            || req.guarantee_title.is_some()
            || req.guarantee_text.is_some()
        {
            let mut g = current_zh
                .get("guarantee")
                .cloned()
                .filter(|v| v.is_object())
                .unwrap_or_else(|| json!({}));
            if let Some(obj) = g.as_object_mut() {
                if let Some(v) = req.guarantee_enabled {
                    obj.insert("enabled".to_string(), json!(v));
                }
                if let Some(v) = &req.guarantee_title {
                    obj.insert("title".to_string(), json!(v));
                }
                if let Some(v) = &req.guarantee_text {
                    obj.insert("text".to_string(), json!(v));
                }
            }
            zh_patch.insert("guarantee".to_string(), g);
        }

        // B90: cost guides. The admin panel sends the full ordered list, so replace it.
        if let Some(v) = &req.cost_guides {
            zh_patch.insert("cost_guides".to_string(), v.clone());
        }

        // B90: local notices. The admin panel sends the full ordered list, so replace it.
        if let Some(v) = &req.notices {
            zh_patch.insert("notices".to_string(), v.clone());
        }

        if !zh_patch.is_empty() {
            const ZH_PATCH_SQL: &str = "UPDATE directories SET zaarhub_config = zaarhub_config || '{}'::jsonb || $2::jsonb, updated_at = NOW() WHERE id = $1";
            sqlx::query(ZH_PATCH_SQL)
                .bind(id)
                .bind(Value::Object(zh_patch))
                .execute(&s.db)
                .await?;
        }
    }

    // Fetch the full updated zaarhub_config to return
    let zaarhub_config: Value = sqlx::query_scalar(
        r#"SELECT COALESCE(zaarhub_config, '{}'::jsonb) FROM directories WHERE id = $1"#,
    )
    .bind(id)
    .fetch_one(&s.db)
    .await
    .unwrap_or(json!({}));

    Ok(Json(json!({
        "directory_id": id,
        "feature_config": new_config,
        "zaarhub_config": zaarhub_config,
    })))
}

// ── Business owner: listing meta (card B131) ────────────────────────────────
// The business portal's "Call to action" control (business-portal.html saveCtaType) used to
// PUT /api/v1/biz/:id/meta, a route that has never existed — every save 404'd (the `/biz/`
// prefix is a PAGE route, not an API one). This is the owner-scoped replacement: it verifies
// the caller owns the business outright or holds an active claim, then upserts
// business_meta.meta_data->'cta_type' exactly like the supplier portal's /supplier/profile.
#[derive(Debug, Deserialize)]
pub struct UpdateBusinessMetaRequest {
    pub cta_type: Option<String>,
    /// Booking checkout embed (work-queue "BOOKING CHECKOUT"): iframe URL or embed snippet the
    /// owner pastes. An empty/whitespace string CLEARS it; omitting the field leaves it untouched.
    pub booking_checkout_url: Option<String>,
    /// 'after' (pay once confirmed) or 'at_booking' (pay up-front to book). Omitted = unchanged.
    pub booking_charge_timing: Option<String>,
    /// Owner-added search tags (David: businesses add their own tags). Hidden from the public UI,
    /// merged with the auto category tags for search only. `Some(vec![])` clears them.
    pub owner_tags: Option<Vec<String>>,
}

pub async fn update_business_meta(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(business_id): Path<Uuid>,
    Json(req): Json<UpdateBusinessMetaRequest>,
) -> ApiResult<impl IntoResponse> {
    if let Some(ref cta) = req.cta_type {
        let cta = cta.trim();
        if !cta.is_empty() && !crate::utils::is_valid_cta_type(cta) {
            return Err(AppError::BadRequest(format!(
                "Invalid CTA type '{}'. Must be one of: {}",
                cta,
                crate::utils::VALID_CTA_TYPES.join(", ")
            )));
        }
    }

    let exists: Option<Uuid> = sqlx::query_scalar("SELECT id FROM businesses WHERE id = $1")
        .bind(business_id)
        .fetch_optional(&s.db)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound("Business not found".to_string()));
    }

    // Ownership: outright owner, active claimant, the owning directory's owner, or super_admin.
    // NOT `role == "admin"` — `/auth/register` mints that role for every new signup, so trusting
    // it let any account edit a listing it had nothing to do with (same class of hole as the
    // review-reply bypass fixed alongside this, 2026-10-14).
    if !crate::handlers::reviews::can_moderate(&s.db, &claims, Some(business_id)).await? {
        return Err(AppError::Forbidden(
            "You can only edit a business you own or have claimed.".to_string(),
        ));
    }

    if let Some(ref cta) = req.cta_type {
        let trimmed = cta.trim();
        let value = if trimmed.is_empty() { "none" } else { trimmed };
        let meta_patch = json!({ "cta_type": value });
        sqlx::query(
            r#"INSERT INTO business_meta (business_id, template, meta_data)
               VALUES ($1, $2, $3::jsonb)
               ON CONFLICT (business_id, template)
               DO UPDATE SET meta_data = business_meta.meta_data || $3::jsonb,
                             updated_at = NOW()"#,
        )
        .bind(business_id)
        .bind(crate::template_engine::TEMPLATE_BUSINESS_DETAIL)
        .bind(&meta_patch)
        .execute(&s.db)
        .await?;
    }

    // Booking checkout embed (work-queue "BOOKING CHECKOUT"): store verbatim — the listing page
    // interprets it safely. Empty/whitespace CLEARS it; omitting the field leaves it untouched.
    if let Some(ref url) = req.booking_checkout_url {
        let trimmed = url.trim();
        let value: Option<String> = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        };
        sqlx::query(
            "UPDATE businesses SET booking_checkout_url = $1, updated_at = NOW() WHERE id = $2",
        )
        .bind(value)
        .bind(business_id)
        .execute(&s.db)
        .await?;
    }

    // Booking charge timing: exactly two valid values; anything else (including empty) is 'after'.
    if let Some(ref timing) = req.booking_charge_timing {
        let t = timing.trim();
        let value = if t == "at_booking" {
            "at_booking"
        } else {
            "after"
        };
        sqlx::query(
            "UPDATE businesses SET booking_charge_timing = $1, updated_at = NOW() WHERE id = $2",
        )
        .bind(value)
        .bind(business_id)
        .execute(&s.db)
        .await?;
    }

    // Owner-added search tags (David: businesses add their own tags). Hidden from the public UI;
    // merged with the auto category tags for search only. An explicit `[]` clears them.
    if let Some(ref tags) = req.owner_tags {
        let clean: Vec<String> = tags
            .iter()
            .map(|t| t.trim().to_ascii_lowercase())
            .filter(|t| !t.is_empty())
            .collect();
        sqlx::query("UPDATE businesses SET owner_tags = $1, updated_at = NOW() WHERE id = $2")
            .bind(&clean)
            .bind(business_id)
            .execute(&s.db)
            .await?;
    }

    Ok(Json(json!({
        "status": "updated",
        "cta_type": req.cta_type,
        "booking_checkout_url": req.booking_checkout_url,
        "booking_charge_timing": req.booking_charge_timing,
        "owner_tags": req.owner_tags,
    })))
}
