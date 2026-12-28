use crate::email::send_reset_email;
// Auth handler functions.

use axum::{
    extract::{Extension, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use serde_json::json;
use uuid::Uuid;

use super::middleware::create_token;
use super::models::*;
use crate::error::{ApiResult, AppError};
use crate::AppState;

/// The business a counter/portal caller administers, in the shape `/auth/me` reports it.
///
/// The scanner page holds nothing but a bearer token. It used to display the caller's email
/// prefix as the business name (its login response is nested, so every top-level `name` lookup
/// missed), and it posted that string with each scan — which the scan ledger then recorded as the
/// business name. The claim is the only ownership link both account tables share, so resolve the
/// business from it once here and let the page show and post the real thing.
pub(crate) async fn claimed_business_for(
    db: &sqlx::PgPool,
    account_id: Uuid,
) -> Option<(Uuid, String)> {
    sqlx::query_as::<_, (Uuid, String)>(
        r#"SELECT b.id, b.name
             FROM claimed_businesses c
             JOIN businesses b ON b.id = c.business_id
            WHERE c.is_active
              AND (c.user_id = $1 OR c.visitor_account_id = $1)
            ORDER BY c.created_at DESC
            LIMIT 1"#,
    )
    .bind(account_id)
    .fetch_optional(db)
    .await
    .ok()
    .flatten()
}

/// `/auth/me` body: the account itself plus, when it administers a business, that business's
/// id and name at the TOP level — the shape the counter scanner reads.
fn me_payload(user: User, business: Option<(Uuid, String)>) -> serde_json::Value {
    let (business_id, business_name) = match business {
        Some((id, name)) => (Some(id.to_string()), Some(name)),
        None => (None, None),
    };
    json!({
        "user": UserResponse::from(user),
        "business_id": business_id,
        "business_name": business_name,
    })
}

/// POST /api/v1/auth/register
pub async fn register(
    State(s): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> ApiResult<impl IntoResponse> {
    if req.email.is_empty() || req.password.is_empty() || req.name.is_empty() {
        return Err(AppError::Validation(
            "Name, email, and password are required".to_string(),
        ));
    }
    if req.password.len() < 6 {
        return Err(AppError::Validation(
            "Password must be at least 6 characters".to_string(),
        ));
    }

    // The login identity: trim + lowercase + refuse anything that is not an address, BEFORE the
    // first SELECT. `users.email` is the only address a credentials mail can ever reach, and the
    // duplicate check below must see the same value the INSERT will store (t_01f183b1).
    let email = crate::security::email_addr::normalize(&req.email).map_err(AppError::Validation)?;

    // Check if user already exists
    let existing =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users WHERE lower(email) = $1")
            .bind(&email)
            .fetch_one(&s.db)
            .await
            .unwrap_or(0);

    if existing > 0 {
        return Err(AppError::Duplicate(
            "A user with this email already exists".to_string(),
        ));
    }

    // Hash password
    use argon2::{
        password_hash::{rand_core::OsRng, SaltString},
        Argon2, PasswordHasher,
    };
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2
        .hash_password(req.password.as_bytes(), &salt)
        .map_err(|e| AppError::Hash(e.to_string()))?
        .to_string();

    // Create tenant
    let tenant_name = req
        .tenant_name
        .unwrap_or_else(|| format!("{}'s Directory", req.name));
    let tenant_slug = req.tenant_slug.unwrap_or_else(|| {
        req.name
            .to_lowercase()
            .replace(' ', "-")
            .chars()
            .take(30)
            .collect()
    });

    // `tenants.slug` is UNIQUE, but it is derived from the display name (or taken from the
    // request), so the SECOND person to sign up under a name already in use got a bare 500
    // "Database error" and could not create an account at all. Walk to the next free slug.
    let tenant_id = Uuid::new_v4();
    let slug_base = match tenant_slug.trim_matches('-') {
        "" => "directory".to_string(),
        s => s.chars().take(40).collect(),
    };
    let mut slug = slug_base.clone();
    // Resolve the slug with SELECTs BEFORE the transaction: a unique violation inside a Postgres
    // transaction aborts it, so the old retry-the-INSERT loop could never have worked once the
    // tenant insert moved into a transaction (which it did, below, so the account and its API key
    // commit together). Walk `-2 … -9` first, then a random suffix, so the loop converges.
    let mut attempt = 0u32;
    loop {
        let taken: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM tenants WHERE slug = $1)")
                .bind(&slug)
                .fetch_one(&s.db)
                .await?;
        if !taken {
            break;
        }
        attempt += 1;
        if attempt > 16 {
            return Err(AppError::Duplicate(
                "Could not find a free account slug — try a different directory name".to_string(),
            ));
        }
        slug = if attempt <= 8 {
            format!("{slug_base}-{}", attempt + 1)
        } else {
            format!(
                "{}-{}",
                slug_base,
                &Uuid::new_v4().simple().to_string()[..8]
            )
        };
    }

    // ── ONE transaction: the account, its admin user AND that account's API key ─────────────
    // Kanban t_7863696b: an account is not provisioned until it holds a key. Minting inside this
    // transaction means a rolled-back signup leaves no orphan key and a committed signup can never
    // end without one.
    let mut tx = s.db.begin().await?;

    sqlx::query(
        "INSERT INTO tenants (id, name, slug, is_active) VALUES (\x241, \x242, \x243, true)",
    )
    .bind(tenant_id)
    .bind(&tenant_name)
    .bind(&slug)
    .execute(&mut *tx)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(dbe) if dbe.is_unique_violation() => AppError::Duplicate(
            "An account with this slug already exists — try a different directory name".to_string(),
        ),
        _ => e.into(),
    })?;

    // Create user
    let user_id = Uuid::new_v4();
    let now = Utc::now();
    sqlx::query(
        "INSERT INTO users (id, tenant_id, email, password_hash, name, role, is_active, created_at, updated_at) VALUES (\x241, \x242, \x243, \x244, \x245, 'admin', true, \x246, \x246)",
    )
    .bind(user_id)
    .bind(tenant_id)
    .bind(&email)
    .bind(&password_hash)
    .bind(&req.name)
    .bind(now)
    .execute(&mut *tx)
    .await?;

    // The account's API key, in the SAME transaction (sealed for display, hashed for auth).
    let api_key = crate::handlers::api_key_auto::mint_on(
        &mut tx,
        user_id,
        Some(tenant_id),
        "auto-provisioned",
    )
    .await?;

    tx.commit().await?;

    // Loyalty is native Multi-Directory code — there is no per-user IncentiveSwift account to
    // provision here. The only external seam is the onboarding/IQS survey proxy, which the app
    // authenticates as the platform. (This block used to POST to a hardcoded localhost:8083 for a
    // programme that did not exist there, so it failed on every signup.)

    // Create JWT
    let now_ts = Utc::now().timestamp() as usize;
    let claims = Claims {
        sub: user_id.to_string(),
        tid: tenant_id.to_string(),
        role: "admin".to_string(),
        exp: now_ts + s.config.jwt_access_expiry as usize,
        iat: now_ts,
        aud: Some("multidirectory-api".to_string()),
        iss: Some("multidirectory".to_string()),
        impersonating: None,
    };
    let token = create_token(&claims, &s.config.jwt_secret)?;

    let refresh_claims = Claims {
        sub: user_id.to_string(),
        tid: tenant_id.to_string(),
        role: "admin".to_string(),
        exp: now_ts + s.config.jwt_refresh_expiry as usize,
        iat: now_ts,
        aud: Some("multidirectory-api".to_string()),
        iss: Some("multidirectory".to_string()),
        impersonating: None,
    };
    let refresh_token = create_token(&refresh_claims, &s.config.jwt_secret)?;

    let user_response = UserResponse {
        id: user_id,
        tenant_id,
        email,
        name: req.name,
        role: "admin".to_string(),
        is_active: true,
        last_login_at: None,
        created_at: now,
    };

    Ok((
        StatusCode::CREATED,
        Json(json!(RegisterResponse {
            access_token: token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: s.config.jwt_access_expiry,
            user: user_response,
            tenant: TenantResponse {
                id: tenant_id,
                name: tenant_name,
                slug: tenant_slug,
                is_active: true,
            },
            api_key: json!({
                "id": api_key.id.to_string(),
                "name": api_key.name,
                "prefix": api_key.prefix,
                "key": api_key.raw_key,
                "note": "Your account's API key. View and copy it any time in Settings > API access."
            }),
        })),
    ))
}

/// The bare lowercase host of a URL the caller typed for their business website — `https://www.Acme.COM/`
/// becomes `acme.com`. Used to match a sign-up against a listing's `website` column and to compare
/// the claimant's email domain for auto-acceptance.
fn website_host(url: &str) -> String {
    let s = url.trim().to_ascii_lowercase();
    let s = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("http://"))
        .unwrap_or(&s);
    let s = s.strip_prefix("www.").unwrap_or(s);
    let host = s.split('/').next().unwrap_or(s);
    host.trim_end_matches('.').to_string()
}

/// POST /api/v1/auth/business-register — the business claim-onboarding door.
///
/// No password is collected up front: the owner proves they belong to the company with a
/// business-only email and the website, and receives a one-time "set your password" link by email.
/// The website is the ownership key — a listing whose website matches is claimed immediately
/// (auto-accepted when the email domain also matches the website), and everything else waits for a
/// human to approve it in the admin panel.
pub async fn business_register(
    State(s): State<AppState>,
    Json(req): Json<BusinessRegisterRequest>,
) -> ApiResult<impl IntoResponse> {
    if req.name.trim().is_empty()
        || req.business_name.trim().is_empty()
        || req.email.trim().is_empty()
        || req.website.trim().is_empty()
    {
        return Err(AppError::Validation(
            "Name, business name, email, and website are required".to_string(),
        ));
    }

    // The login identity — the same trim+lowercase+refuse as /auth/register (t_01f183b1).
    let email = crate::security::email_addr::normalize(&req.email).map_err(AppError::Validation)?;

    // Business email only: refuse shared consumer mailboxes (David, 2026-12-28).
    if crate::security::email_addr::is_free_email_domain(&email) {
        return Err(AppError::Validation(
            "Please use a business email on your company's own domain (e.g. david@acme.com), \
             not a free mailbox like Gmail or Yahoo"
                .to_string(),
        ));
    }

    let existing =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users WHERE lower(email) = $1")
            .bind(&email)
            .fetch_one(&s.db)
            .await
            .unwrap_or(0);
    if existing > 0 {
        return Err(AppError::Duplicate(
            "A user with this email already exists".to_string(),
        ));
    }

    let website_host = website_host(&req.website);

    // Resolve the directory (optional slug) → directory_id + the account tenant the user belongs to.
    let directory = match req
        .directory_slug
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(slug) => {
            sqlx::query_as::<_, (Uuid, Option<Uuid>)>(
                "SELECT id, account_tenant_id FROM directories WHERE slug = $1",
            )
            .bind(slug)
            .fetch_optional(&s.db)
            .await?
        }
        None => None,
    };
    let directory_id = directory.map(|(id, _)| id);
    let tenant_id = directory
        .and_then(|(_, t)| t)
        .unwrap_or_else(|| Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap());

    // Find the listing whose website host matches the one the owner gave us.
    let listing = if website_host.is_empty() {
        None
    } else {
        sqlx::query_as::<_, (Uuid, String)>(
            r#"SELECT id, name FROM businesses
                WHERE lower(regexp_replace(coalesce(website,''), '^(https?://)?(www\.)?([^/:]+).*$', '\3')) = $1
                  AND ($2::uuid IS NULL OR directory_id = $2)
                LIMIT 1"#,
        )
        .bind(&website_host)
        .bind(directory_id)
        .fetch_optional(&s.db)
        .await?
    };

    // Create the account with NO credential yet — the set-password link is the only door that
    // replaces PENDING_PASSWORD_HASH (an account whose owner never opened the mail cannot sign in).
    let user_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO users (id, tenant_id, email, password_hash, name, role, is_active, business_name, website) \
         VALUES ($1, $2, $3, $4, $5, 'business', true, $6, $7)",
    )
    .bind(user_id)
    .bind(tenant_id)
    .bind(&email)
    .bind(PENDING_PASSWORD_HASH)
    .bind(req.name.trim())
    .bind(req.business_name.trim())
    .bind(req.website.trim())
    .execute(&s.db)
    .await?;

    // Claim the matching listing: auto-accept when the email domain matches the website host,
    // otherwise the claim stays inactive until a human approves it (routes.rs B76 note).
    let email_domain = crate::probe_harness::email_domain(&email);
    let auto_accepted = match listing {
        Some((biz_id, _biz_name)) => {
            let auto = !email_domain.is_empty() && email_domain == website_host;
            sqlx::query(
                "INSERT INTO claimed_businesses (business_id, owner_email, owner_name, user_id, is_active) \
                 VALUES ($1, $2, $3, $4, $5)",
            )
            .bind(biz_id)
            .bind(&email)
            .bind(req.name.trim())
            .bind(user_id)
            .bind(auto)
            .execute(&s.db)
            .await?;
            auto
        }
        None => {
            // No listing matched the website — the business is new. Create a pending listing + a
            // pending claim so the admin queue can review and approve it.
            let biz_id = Uuid::new_v4();
            let biz_slug = format!(
                "{}-{}",
                req.business_name
                    .trim()
                    .to_lowercase()
                    .replace(|c: char| !c.is_alphanumeric(), "-")
                    .trim_matches('-'),
                &biz_id.to_string()[..8]
            );
            sqlx::query(
                "INSERT INTO businesses (id, name, slug, website, is_active) \
                 VALUES ($1, $2, $3, $4, false)",
            )
            .bind(biz_id)
            .bind(req.business_name.trim())
            .bind(&biz_slug)
            .bind(req.website.trim())
            .execute(&s.db)
            .await?;
            sqlx::query(
                "INSERT INTO claimed_businesses (business_id, owner_email, owner_name, user_id, is_active) \
                 VALUES ($1, $2, $3, $4, false)",
            )
            .bind(biz_id)
            .bind(&email)
            .bind(req.name.trim())
            .bind(user_id)
            .execute(&s.db)
            .await?;
            false
        }
    };

    // The "sign-in link" David described: mint a one-time set-password token and email it.
    // An auto-accepted claim gets the link immediately; a pending claim gets it from
    // approve_claim once a human approves it (the owner waits for the approval email instead).
    if auto_accepted {
        let token = mint_set_password_token(&s.db, &email, None, Some(user_id)).await?;
        if let Err(e) = crate::email::send_set_password_email(
            &s.db,
            directory_id,
            &email,
            Some(req.name.trim()),
            &token,
        )
        .await
        {
            tracing::error!(
                "business-register: failed to send set-password email to {}: {}",
                email,
                e
            );
        }
    }

    let pending = !auto_accepted;
    let message = if pending {
        "Thanks! We'll review your claim and email you a sign-in link once it's approved."
            .to_string()
    } else {
        "Check your email for a sign-in link to finish setting up your account.".to_string()
    };

    Ok((
        StatusCode::CREATED,
        Json(BusinessRegisterResponse { message, pending }),
    ))
}

/// POST /api/v1/auth/login
pub async fn login(
    State(s): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> ApiResult<impl IntoResponse> {
    // Try users table first, then fall back to visitor_accounts
    use sqlx::Row;

    // Same trim+lowercase as the writers, paired with lower(email) on the column so rows stored
    // before the normalisation existed still resolve (t_01f183b1).
    let email_key = crate::security::email_addr::lookup_key(&req.email);

    // ── RESOLVE THE CREDENTIAL ROW (cross-tenant, SERVICE scope) ──────────────────────────────
    // `users` is ENABLE + FORCE ROW LEVEL SECURITY (migration 221): a lookup keyed on email alone —
    // with no tenant yet known — is invisible to every scope except the service scope, so this read
    // MUST run cross-tenant. It is the ONLY read the login path makes before it has proven an
    // identity; everything after is narrowed to the resolved user's tenant. `visitor_accounts`
    // carries no `tenant_id` and no RLS, so its fallback is unaffected either way, but it lives in
    // the same block so the boundary is one place. (t_7fcda037)
    let db = s.db.clone();
    let (user, is_visitor) = crate::db::service_scope(async {
        let row = sqlx::query(
            "SELECT id, tenant_id, email, password_hash, name, role, is_active, last_login_at, created_at, updated_at FROM users WHERE lower(email) = $1"
        )
        .bind(&email_key)
        .fetch_optional(&db)
        .await?;

        if let Some(r) = row {
            return Ok::<_, AppError>((
                User {
                    id: r.try_get("id")?,
                    tenant_id: r.try_get("tenant_id")?,
                    email: r.try_get("email")?,
                    password_hash: r.try_get("password_hash")?,
                    name: r.try_get("name")?,
                    role: r.try_get("role")?,
                    is_active: r.try_get("is_active")?,
                    last_login_at: r.try_get("last_login_at")?,
                    created_at: r.try_get("created_at")?,
                    updated_at: r.try_get("updated_at")?,
                },
                false,
            ));
        }

        // Fall back to visitor_accounts (ZaarHub business portal users)
        let vrow = sqlx::query(
            "SELECT id, email, password_hash, name, is_active FROM visitor_accounts WHERE lower(email) = $1"
        )
        .bind(&email_key)
        .fetch_optional(&db)
        .await?
        .ok_or_else(|| {
            tracing::warn!("Login failed: user not found for {}", &req.email);
            AppError::InvalidCredentials
        })?;

        let is_active: bool = vrow.try_get("is_active")?;
        if !is_active {
            tracing::warn!("Login failed: account deactivated for {}", &req.email);
            return Err(AppError::Forbidden("Account is deactivated".to_string()));
        }

        Ok::<_, AppError>((
            User {
                id: vrow.try_get("id")?,
                // kanban W50 — a visitor account is NOT a tenant principal. This used to carry the
                // SwiftSoftware platform tenant (where the OPERATOR lives) plus `company_admin`, so
                // an owner's bearer passed `tenant_guard` and every tenant-scoped query answered
                // with the operator's own data. The documented shape (what `POST /visitor/login`
                // mints) is the nil tenant and the `visitor` role; `auth::middleware::`
                // visitor_normalized_claims` enforces the same at the boundary.
                tenant_id: Uuid::nil(),
                email: vrow.try_get("email")?,
                password_hash: vrow.try_get("password_hash")?,
                name: vrow.try_get("name")?,
                role: "visitor".to_string(),
                is_active: true,
                last_login_at: None,
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            },
            true,
        ))
    })
    .await?;

    if !user.is_active {
        tracing::warn!("Login failed: account deactivated for {}", &user.email);
        return Err(AppError::Forbidden("Account is deactivated".to_string()));
    }

    // Verify password. ONE failure mode: a wrong password AND a stored hash that cannot be parsed
    // both answer "invalid credentials". This line used to map a parse failure to
    // `AppError::Hash`, so a damaged row answered `500 Password hashing error` to an anonymous
    // caller and told it which accounts were broken (measured live 2026-10-30).
    if !crate::security::password_check::matches(&user.password_hash, &req.password) {
        return Err(AppError::InvalidCredentials);
    }

    // ── EVERYTHING AFTER RESOLUTION is narrowed to the resolved tenant ─────────────────────────
    // (t_7fcda037) The identity is now proven: the last_login write and the tenant read run under
    // the user's OWN tenant scope, not the service scope the credential lookup needed. For a
    // visitor the nil tenant is harmless — `visitor_accounts` and `tenants` carry no RLS.
    // Update last_login. `table` is one of two hardcoded names, so the statement is one of two
    // COMPLETE compile-time literals — no statement text is built at run time (gate rule 5d).
    const TOUCH_LAST_LOGIN_USERS: &str = "UPDATE users SET last_login_at = NOW() WHERE id = \x241";
    const TOUCH_LAST_LOGIN_VISITORS: &str =
        "UPDATE visitor_accounts SET last_login_at = NOW() WHERE id = \x241";
    let update_query = if is_visitor {
        TOUCH_LAST_LOGIN_VISITORS
    } else {
        TOUCH_LAST_LOGIN_USERS
    };
    let user_id = user.id;
    let user_tenant_id = user.tenant_id;
    let tenant = crate::db::scoped(Some(user_tenant_id), async {
        sqlx::query(update_query).bind(user_id).execute(&db).await?;

        // Get tenant info (skip for visitors — use a placeholder)
        if is_visitor {
            return Ok::<_, AppError>(None);
        }
        let tenant_row =
            sqlx::query("SELECT id, name, slug, is_active FROM tenants WHERE id = \x241")
                .bind(user_tenant_id)
                .fetch_optional(&db)
                .await?;
        tenant_row
            .map(|r| -> Result<TenantResponse, sqlx::Error> {
                Ok(TenantResponse {
                    id: r.try_get("id")?,
                    name: r.try_get("name")?,
                    slug: r.try_get("slug")?,
                    is_active: r.try_get("is_active")?,
                })
            })
            .transpose()
            .map_err(AppError::from)
    })
    .await?;

    // Generate JWT
    let now_ts = Utc::now().timestamp() as usize;
    let claims = Claims {
        sub: user.id.to_string(),
        tid: user.tenant_id.to_string(),
        role: user.role.clone(),
        exp: now_ts + s.config.jwt_access_expiry as usize,
        iat: now_ts,
        aud: Some("multidirectory-api".to_string()),
        iss: Some("multidirectory".to_string()),
        impersonating: None,
    };
    let token = create_token(&claims, &s.config.jwt_secret)?;

    let refresh_claims = Claims {
        sub: user.id.to_string(),
        tid: user.tenant_id.to_string(),
        role: user.role.clone(),
        exp: now_ts + s.config.jwt_refresh_expiry as usize,
        iat: now_ts,
        aud: Some("multidirectory-api".to_string()),
        iss: Some("multidirectory".to_string()),
        impersonating: None,
    };
    let refresh_token = create_token(&refresh_claims, &s.config.jwt_secret)?;

    Ok(Json(json!(LoginResponse {
        access_token: token,
        refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: s.config.jwt_access_expiry,
        user: user.into(),
        tenant,
    })))
}

/// GET /api/v1/auth/me
pub async fn me(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> ApiResult<impl IntoResponse> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

    let row = sqlx::query(
        "SELECT id, tenant_id, email, password_hash, name, role, is_active, last_login_at, created_at, updated_at FROM users WHERE id = \x241"
    )
    .bind(user_id)
    .fetch_optional(&s.db)
    .await?;

    use sqlx::Row;
    if let Some(row) = row {
        let user = User {
            id: row.try_get("id")?,
            tenant_id: row.try_get("tenant_id")?,
            email: row.try_get("email")?,
            password_hash: row.try_get("password_hash")?,
            name: row.try_get("name")?,
            role: row.try_get("role")?,
            is_active: row.try_get("is_active")?,
            last_login_at: row.try_get("last_login_at")?,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
        };

        let business = claimed_business_for(&s.db, user.id).await;
        return Ok(Json(me_payload(user, business)));
    }

    // Fall back to visitor_accounts (ZaarHub business-portal and counter-scanner accounts),
    // mirroring the login path. Before this, /auth/me answered 404 "User not found" for every
    // visitor account, so the scanner's saved-session arm (scanner.html init) treated a still
    // valid token as dead, wiped the session and forced a re-login on every visit — even though
    // /auth/login and /loyalty/scan both accept these accounts. Same account type login accepts,
    // same role login assigns ("company_admin"), so the two endpoints agree.
    let vrow = sqlx::query(
        "SELECT id, email, name, is_active, last_login_at, created_at, updated_at FROM visitor_accounts WHERE id = \x241"
    )
    .bind(user_id)
    .fetch_optional(&s.db)
    .await?
    .ok_or(AppError::NotFound("User not found".to_string()))?;

    let user = User {
        id: vrow.try_get("id")?,
        // kanban W50 — a visitor account carries the nil tenant and the `visitor` role, exactly as
        // login now mints it. It is never a tenant/staff principal.
        tenant_id: Uuid::nil(),
        email: vrow.try_get("email")?,
        // Never surfaced: UserResponse omits password_hash. Kept empty so no secret leaves the DB.
        password_hash: String::new(),
        name: vrow.try_get("name")?,
        role: "visitor".to_string(),
        is_active: vrow.try_get("is_active")?,
        last_login_at: vrow.try_get("last_login_at")?,
        created_at: vrow.try_get("created_at")?,
        updated_at: vrow.try_get("updated_at")?,
    };

    let business = claimed_business_for(&s.db, user_id).await;
    Ok(Json(me_payload(user, business)))
}

/// PUT /api/v1/auth/password
pub async fn change_password(
    State(s): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<ChangePasswordRequest>,
) -> ApiResult<impl IntoResponse> {
    use argon2::{
        password_hash::{rand_core::OsRng, SaltString},
        Argon2, PasswordHasher,
    };

    if req.new_password.len() < 6 {
        return Err(AppError::Validation(
            "New password must be at least 6 characters".to_string(),
        ));
    }

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

    let row = sqlx::query("SELECT password_hash, role FROM users WHERE id = \x241")
        .bind(user_id)
        .fetch_optional(&s.db)
        .await?
        .ok_or(AppError::Unauthorized)?;

    use sqlx::Row;
    let password_hash: String = row.try_get("password_hash")?;
    let role: String = row.try_get("role")?;

    // The platform's own super_admin credential is fleet-managed: signin-watch checks it against
    // /root/.swift_admin_pw on every app. A self-service change here would drift it off the fleet
    // password and lock the console out — the exact failure measured on 2026-12-11 (t_06523445).
    // The only door is `multidirectory create-admin --operator --force`.
    if role == "super_admin" {
        return Err(AppError::Forbidden(
            "super_admin credentials are fleet-managed; change them with `multidirectory create-admin --operator`"
                .to_string(),
        ));
    }

    // Verify current password. A stored hash that cannot be parsed is a refusal, not a 500.
    if !crate::security::password_check::matches(&password_hash, &req.current_password) {
        return Err(AppError::InvalidCredentials);
    }

    // Hash new password
    let salt = SaltString::generate(&mut OsRng);
    let new_hash = Argon2::default()
        .hash_password(req.new_password.as_bytes(), &salt)
        .map_err(|e| AppError::Hash(e.to_string()))?
        .to_string();

    // kanban t_dd9d99c9 — a password CHANGE must end the sessions that predate it. `NOW()` lands
    // in `users.sessions_valid_from`, which `routes::session_gate` / `routes::auth_guard` compare
    // against every token's `iat`; without this stamp the old bearer kept working for its full
    // 24 h life, which is exactly the "I changed my password because I thought I was compromised"
    // case. A session minted in this same second still works on purpose (`iat` is
    // second-granularity, so it cannot be told apart from the re-login that follows).
    sqlx::query(
        "UPDATE users SET password_hash = \x241, sessions_valid_from = NOW(), updated_at = NOW() \
         WHERE id = \x242",
    )
    .bind(&new_hash)
    .bind(user_id)
    .execute(&s.db)
    .await?;

    Ok((
        StatusCode::OK,
        Json(json!({"message": "Password updated successfully"})),
    ))
}

/// POST /api/v1/auth/forgot-password
pub async fn forgot_password(
    State(s): State<AppState>,
    Json(req): Json<ForgotPasswordRequest>,
) -> ApiResult<impl IntoResponse> {
    // The user must never be told a reset link was sent when nothing can leave. Check the mail
    // transport BEFORE looking the account up, so the answer is byte-for-byte identical whether or
    // not the address is registered (no account-existence oracle), and refuse honestly when the
    // platform has no email provider configured. Config-only: a provider outage is not reported
    // here (email::mail_transport_ready).
    if let Err(reason) = crate::email::mail_transport_ready(&s.db).await {
        tracing::error!(
            "forgot-password refused: no email could be delivered ({}) — save an Email/SMTP \
             transport in the admin panel (Integration Center / Email) and retry",
            reason
        );
        return Err(AppError::ServiceUnavailable(
            "We can't email a reset link yet: this site's email provider is not set up. \
             Please contact support so they can enable password resets."
                .to_string(),
        ));
    }

    // Read-side: the same trim+lowercase as the writers, so an address stored normalised resolves
    // no matter how the caller typed it (t_01f183b1). A malformed value matches nothing and the
    // endpoint keeps its generic response — never an account-existence oracle.
    let email_key = crate::security::email_addr::lookup_key(&req.email);

    let row_opt = sqlx::query("SELECT id FROM users WHERE lower(email) = $1")
        .bind(&email_key)
        .fetch_optional(&s.db)
        .await?;

    if let Some(row) = row_opt {
        use sqlx::Row;
        let user_id: Uuid = row.try_get("id")?;
        let token = Uuid::new_v4().to_string();
        let expires_at = Utc::now() + chrono::Duration::hours(24);

        sqlx::query(
            "UPDATE password_resets SET used = true WHERE user_id = \x241 AND used = false",
        )
        .bind(user_id)
        .execute(&s.db)
        .await
        .ok();

        sqlx::query(
            "INSERT INTO password_resets (user_id, token, expires_at) VALUES (\x241, \x242, \x243)",
        )
        .bind(user_id)
        .bind(&token)
        .bind(expires_at)
        .execute(&s.db)
        .await?;

        match send_reset_email(&s.db, &email_key, &token).await {
            Ok(_) => tracing::info!("Password reset email sent to {}", email_key),
            Err(e) => tracing::error!(
                "Failed to send password reset email to {}: {}",
                email_key,
                e
            ),
        }
        // Send password reset email via SMTP
    }

    Ok((
        StatusCode::OK,
        Json(json!({"message": "If the email exists, a password reset link has been sent"})),
    ))
}

/// POST /api/v1/auth/reset-password
pub async fn reset_password(
    State(s): State<AppState>,
    Json(req): Json<ResetPasswordRequest>,
) -> ApiResult<impl IntoResponse> {
    use argon2::{
        password_hash::{rand_core::OsRng, SaltString},
        Argon2, PasswordHasher,
    };

    if req.new_password.len() < 6 {
        return Err(AppError::Validation(
            "New password must be at least 6 characters".to_string(),
        ));
    }

    let reset_row = sqlx::query(
        "SELECT id, user_id FROM password_resets WHERE token = \x241 AND used = false AND expires_at > NOW()",
    )
    .bind(&req.token)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::BadRequest("Invalid or expired reset token".to_string()))?;

    use sqlx::Row;
    let reset_id: Uuid = reset_row.try_get("id")?;
    let reset_user_id: Uuid = reset_row.try_get("user_id")?;

    // Same fleet-managed guard as change_password (t_06523445): a reset token must never
    // re-point a super_admin's password off the fleet credential.
    let role_row = sqlx::query("SELECT role FROM users WHERE id = \x241")
        .bind(reset_user_id)
        .fetch_optional(&s.db)
        .await?;
    if let Some(r) = role_row {
        let target_role: String = r.try_get("role")?;
        if target_role == "super_admin" {
            return Err(AppError::Forbidden(
                "super_admin credentials are fleet-managed; change them with `multidirectory create-admin --operator`"
                    .to_string(),
            ));
        }
    }

    let salt = SaltString::generate(&mut OsRng);
    let new_hash = Argon2::default()
        .hash_password(req.new_password.as_bytes(), &salt)
        .map_err(|e| AppError::Hash(e.to_string()))?
        .to_string();

    // kanban t_dd9d99c9 — a RESET is a password change too: it is the door a user takes when they
    // believe the account is compromised, so the sessions that existed before it must die with it.
    // Same stamp, same comparison (`iat` vs `sessions_valid_from`) as the change arm above.
    sqlx::query(
        "UPDATE users SET password_hash = \x241, sessions_valid_from = NOW(), updated_at = NOW() \
         WHERE id = \x242",
    )
    .bind(&new_hash)
    .bind(reset_user_id)
    .execute(&s.db)
    .await?;

    sqlx::query("UPDATE password_resets SET used = true WHERE id = \x241")
        .bind(reset_id)
        .execute(&s.db)
        .await?;

    Ok((
        StatusCode::OK,
        Json(json!({"message": "Password has been reset successfully"})),
    ))
}

/// The stored credential for an account that has NOT yet set a password.
///
/// A signup/join creates the row but does NOT take a password; the single-use "set your
/// password" link is the only door that replaces this sentinel. `password_check::matches`
/// refuses any input against it (an unparseable hash is "not this password"), so an account
/// whose owner never opened the mail can never be used to sign in — the "unverified address
/// is not a usable login" half of the rule. `"!"` is deliberately NOT an argon2 hash so the
/// pending state is visible in the data (`password_hash = '!'` = no credential yet).
pub const PENDING_PASSWORD_HASH: &str = "!";

/// Mint a single-use "set your password" token for an account, returning the token string.
///
/// The caller then emails the token inside a `set-password` link. Exactly one of
/// `visitor_account_id` / `user_id` must be `Some` — the same invariant the table's CHECK
/// enforces — and `email` records the address the token was minted for. Expires in 24 hours.
pub async fn mint_set_password_token(
    db: &sqlx::PgPool,
    email: &str,
    visitor_account_id: Option<Uuid>,
    user_id: Option<Uuid>,
) -> Result<String, AppError> {
    let token = Uuid::new_v4().to_string();
    let expires_at = Utc::now() + chrono::Duration::hours(24);
    sqlx::query(
        "INSERT INTO set_password_tokens (email, user_id, visitor_account_id, token, expires_at) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(email)
    .bind(user_id)
    .bind(visitor_account_id)
    .bind(&token)
    .bind(expires_at)
    .execute(db)
    .await
    .map_err(AppError::Database)?;
    Ok(token)
}

/// POST /api/v1/auth/set-password — the single-use link from a signup/join.
///
/// Presents the token and a chosen password; the account behind the token gains a real
/// credential and the token is burned. A second use is refused because the token row is
/// `used = true` by then, and an expired token is refused too. Never auto-logs the caller in:
/// once the password is set they sign in through the normal login door.
pub async fn set_password(
    State(s): State<AppState>,
    Json(req): Json<SetPasswordRequest>,
) -> ApiResult<impl IntoResponse> {
    use argon2::{
        password_hash::{rand_core::OsRng, SaltString},
        Argon2, PasswordHasher,
    };

    if req.password.len() < 6 {
        return Err(AppError::Validation(
            "Password must be at least 6 characters".to_string(),
        ));
    }

    let row = sqlx::query(
        "SELECT id, user_id, visitor_account_id FROM set_password_tokens \
         WHERE token = \x241 AND used = false AND expires_at > NOW()",
    )
    .bind(&req.token)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::BadRequest("Invalid or expired set-password link".to_string()))?;

    use sqlx::Row;
    let setup_id: Uuid = row.try_get("id")?;
    let user_id: Option<Uuid> = row.try_get("user_id")?;
    let visitor_account_id: Option<Uuid> = row.try_get("visitor_account_id")?;

    let salt = SaltString::generate(&mut OsRng);
    let new_hash = Argon2::default()
        .hash_password(req.password.as_bytes(), &salt)
        .map_err(|e| AppError::Hash(e.to_string()))?
        .to_string();

    match (user_id, visitor_account_id) {
        (Some(uid), None) => {
            // super_admin credentials are fleet-managed — never re-point them off the
            // managed credential (same guard as change_password / reset_password).
            let role: Option<String> =
                sqlx::query_scalar("SELECT role FROM users WHERE id = \x241")
                    .bind(uid)
                    .fetch_optional(&s.db)
                    .await?;
            if role.as_deref() == Some("super_admin") {
                return Err(AppError::Forbidden(
                    "super_admin credentials are fleet-managed; change them with `multidirectory create-admin --operator`"
                        .to_string(),
                ));
            }
            sqlx::query(
                "UPDATE users SET password_hash = \x241, sessions_valid_from = NOW(), updated_at = NOW() \
                 WHERE id = \x242",
            )
            .bind(&new_hash)
            .bind(uid)
            .execute(&s.db)
            .await?;
        }
        (None, Some(vid)) => {
            sqlx::query(
                "UPDATE visitor_accounts SET password_hash = \x241, updated_at = NOW() WHERE id = \x242",
            )
            .bind(&new_hash)
            .bind(vid)
            .execute(&s.db)
            .await?;
        }
        _ => {
            return Err(AppError::BadRequest(
                "Invalid set-password link".to_string(),
            ));
        }
    }

    // Burn the token AFTER the credential is written, so a mid-flight failure leaves the link
    // usable for a retry rather than stranding the account with no password and a dead token.
    sqlx::query("UPDATE set_password_tokens SET used = true, used_at = NOW() WHERE id = \x241")
        .bind(setup_id)
        .execute(&s.db)
        .await?;

    Ok((
        StatusCode::OK,
        Json(json!({"message": "Password set — you can now sign in"})),
    ))
}

/// POST /api/v1/auth/sso — fleet single sign-on for the operator console (kanban t_c0c153f8).
///
/// The operator console lives under mcontrol.fyi/directory. nginx verifies the ONE fleet cookie
/// (mc_session, issued by Mission Control) on every /directory/ request and forwards the signed-in
/// identity as the `X-SSO-Email` header (nginx always overwrites that header, so a public client
/// cannot forge it). This route trades that header for the console's own JWT so the admin SPA
/// never asks for a password a second time. It reads ONLY an active staff row in `users` (never a
/// visitor account) and mints the same claims /auth/login mints for that row.
pub async fn sso_login(
    State(s): State<AppState>,
    headers: axum::http::HeaderMap,
) -> ApiResult<impl IntoResponse> {
    let email = headers
        .get("x-sso-email")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim().to_string())
        .unwrap_or_default();
    let email_key = crate::security::email_addr::lookup_key(&email);
    if email_key.is_empty() {
        return Err(AppError::Unauthorized);
    }

    let db = s.db.clone();
    // `users` is FORCE ROW LEVEL SECURITY: an email lookup with no tenant yet known must run in
    // the service scope (the same rule /auth/login follows).
    let user: User = crate::db::service_scope(async {
        use sqlx::Row;
        let row = sqlx::query(
            "SELECT id, tenant_id, email, password_hash, name, role, is_active, last_login_at, created_at, updated_at FROM users WHERE lower(email) = $1",
        )
        .bind(&email_key)
        .fetch_optional(&db)
        .await?
        .ok_or(AppError::Unauthorized)?;
        Ok::<_, AppError>(User {
            id: row.try_get("id")?,
            tenant_id: row.try_get("tenant_id")?,
            email: row.try_get("email")?,
            password_hash: row.try_get("password_hash")?,
            name: row.try_get("name")?,
            role: row.try_get("role")?,
            is_active: row.try_get("is_active")?,
            last_login_at: row.try_get("last_login_at")?,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
        })
    })
    .await?;
    if !user.is_active {
        return Err(AppError::Unauthorized);
    }

    let now_ts = Utc::now().timestamp() as usize;
    let claims = Claims {
        sub: user.id.to_string(),
        tid: user.tenant_id.to_string(),
        role: user.role.clone(),
        exp: now_ts + s.config.jwt_access_expiry as usize,
        iat: now_ts,
        aud: Some("multidirectory-api".to_string()),
        iss: Some("multidirectory".to_string()),
        impersonating: None,
    };
    let token = create_token(&claims, &s.config.jwt_secret)?;
    let refresh_claims = Claims {
        exp: now_ts + s.config.jwt_refresh_expiry as usize,
        ..claims.clone()
    };
    let refresh_token = create_token(&refresh_claims, &s.config.jwt_secret)?;

    let tenant_id = user.tenant_id;
    let tenant = crate::db::service_scope(async {
        use sqlx::Row;
        let row = sqlx::query("SELECT id, name, slug, is_active FROM tenants WHERE id = $1")
            .bind(tenant_id)
            .fetch_optional(&s.db)
            .await?;
        Ok::<_, AppError>(match row {
            Some(r) => Some(TenantResponse {
                id: r.try_get("id")?,
                name: r.try_get("name")?,
                slug: r.try_get("slug")?,
                is_active: r.try_get("is_active")?,
            }),
            None => None,
        })
    })
    .await?;

    Ok(Json(json!(LoginResponse {
        access_token: token,
        refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: s.config.jwt_access_expiry,
        user: user.into(),
        tenant,
    })))
}
