//! Tenant / directory / business scope guards — Round 13 IDOR audit.
//!
//! Multi-Directory's model: the platform operator (role `super_admin`) runs the shared
//! city directories, and every other user is a tenant-scoped `admin` (business owner,
//! supplier, or a future directory-owning customer). Every handler that takes an object
//! id from the caller must confirm the object is reachable by that caller, otherwise a
//! tenant can read or write another tenant's rows by guessing an id (IDOR).
//!
//! Rules implemented here:
//!   * `super_admin`                     -> platform operator, sees everything.
//!   * directory owned by `owner_id`     -> users.tenant_id must equal the caller's `tid`.
//!   * business                          -> claimed by the caller, owned by the caller's
//!                                          user, or inside a directory the caller's tenant owns.
//!
//! Failures return 404 (`NotFound`) rather than 403 so the endpoint does not confirm that
//! an object with that id exists at all.

use axum::http::HeaderMap;
use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::middleware::verify_token;
use crate::auth::models::Claims;
use crate::error::AppError;

/// Tenant id embedded in the caller's JWT.
pub fn caller_tenant(claims: &Claims) -> Result<Uuid, AppError> {
    Uuid::parse_str(&claims.tid).map_err(|_| AppError::Unauthorized)
}

/// Caller's user id.
pub fn caller_user(claims: &Claims) -> Result<Uuid, AppError> {
    Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)
}

/// The platform operator — the account that operates the shared directories.
pub fn is_platform_operator(claims: &Claims) -> bool {
    claims.role == "super_admin"
}

/// Verify the caller's JWT straight from the request headers.
///
/// Handlers must NOT rely on `Extension<Claims>`: a route's position in the router does not
/// guarantee `auth_guard` injected the claims (the public-path bypass returns before injection,
/// and per-router layering means a route added after a `.layer()` call is not covered), and a
/// missing extension panics into an HTTP 500 for *every* caller. Reading and verifying the bearer
/// token inside the handler holds no matter which router group the route ends up in.
pub fn claims_from_headers(headers: &HeaderMap, jwt_secret: &str) -> Result<Claims, AppError> {
    headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(AppError::Unauthorized)
        .and_then(|t| verify_token(t, jwt_secret).map_err(|_| AppError::Unauthorized))
}

/// Guard for a row that carries an owning `user_id` (api_keys, webhooks): the caller must be the
/// platform operator or a user of the same tenant as the row's owner. 404 on failure.
pub async fn assert_user_row_tenant(
    db: &PgPool,
    claims: &Claims,
    table: &str,
    id: Uuid,
    not_found: &str,
) -> Result<(), AppError> {
    if is_platform_operator(claims) {
        return Ok(());
    }
    let tid = caller_tenant(claims)?;
    // `table` is a compile-time literal at every call site, never caller input, and the closed set
    // is exactly two names — so the statement is one of two COMPLETE compile-time literals and no
    // statement text is built at run time (gate rule 5d).
    const ROW_TENANT_API_KEYS: &str =
        "SELECT EXISTS (SELECT 1 FROM api_keys t JOIN users u ON u.id = t.user_id \
         WHERE t.id = $1 AND u.tenant_id = $2)";
    const ROW_TENANT_WEBHOOKS: &str =
        "SELECT EXISTS (SELECT 1 FROM webhooks t JOIN users u ON u.id = t.user_id \
         WHERE t.id = $1 AND u.tenant_id = $2)";
    let sql = match table {
        "api_keys" => ROW_TENANT_API_KEYS,
        "webhooks" => ROW_TENANT_WEBHOOKS,
        other => {
            return Err(AppError::Internal(format!(
                "assert_user_row_tenant: unknown table '{other}'"
            )))
        }
    };
    let ok = sqlx::query_scalar::<_, bool>(sql)
        .bind(id)
        .bind(tid)
        .fetch_one(db)
        .await?;
    if ok {
        Ok(())
    } else {
        Err(AppError::NotFound(not_found.to_string()))
    }
}

/// Resolve a directory slug to its id (404 when it does not exist).
pub async fn directory_id_by_slug(db: &PgPool, slug: &str) -> Result<Uuid, AppError> {
    sqlx::query_scalar::<_, Uuid>("SELECT id FROM directories WHERE slug = $1")
        .bind(slug)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| AppError::NotFound("directory not found".into()))
}

/// Resolve the loyalty balance scope for a directory: `Network` = one ZaarCash balance per person
/// across the whole network (wallets have `directory_id IS NULL`), `Directory` = a separate
/// balance per directory (wallets carry their `directory_id`). Reads the network's `balance_scope`
/// column (migration 237); absent rows default to `Network` so a fresh install behaves as before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BalanceScope {
    Network,
    Directory,
}

pub async fn loyalty_balance_scope<'e, E>(
    db: E,
    directory_id: Uuid,
) -> Result<BalanceScope, AppError>
where
    E: sqlx::Executor<'e, Database = sqlx::Postgres>,
{
    let scope: Option<String> = sqlx::query_scalar(
        "SELECT n.balance_scope FROM directories d \
         JOIN networks n ON n.id = d.network_id \
         WHERE d.id = $1",
    )
    .bind(directory_id)
    .fetch_optional(db)
    .await?;
    Ok(match scope.as_deref() {
        Some("directory") => BalanceScope::Directory,
        _ => BalanceScope::Network,
    })
}

/// The wallet directory key for a given directory under its network's scope: `None` for a
/// network-wide wallet, `Some(directory_id)` for a per-directory wallet. Every loy_wallets read
/// or write resolves this once and matches on `directory_id IS NOT DISTINCT FROM $key`.
pub async fn wallet_directory_key<'e, E>(
    db: E,
    directory_id: Uuid,
) -> Result<Option<Uuid>, AppError>
where
    E: sqlx::Executor<'e, Database = sqlx::Postgres>,
{
    Ok(match loyalty_balance_scope(db, directory_id).await? {
        BalanceScope::Network => None,
        BalanceScope::Directory => Some(directory_id),
    })
}

/// May this caller administer (read secrets of / write config for) this directory?
pub async fn can_admin_directory(
    db: &PgPool,
    claims: &Claims,
    directory_id: Uuid,
) -> Result<bool, AppError> {
    if is_platform_operator(claims) {
        return Ok(true);
    }
    let tid = caller_tenant(claims)?;
    let ok = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM directories d \
         JOIN users u ON u.id = d.owner_id \
         WHERE d.id = $1 AND u.tenant_id = $2)",
    )
    .bind(directory_id)
    .bind(tid)
    .fetch_one(db)
    .await?;
    Ok(ok)
}

/// Guard for directory-scoped routes addressed by directory id. 404 on failure.
pub async fn assert_directory_admin(
    db: &PgPool,
    claims: &Claims,
    directory_id: Uuid,
) -> Result<(), AppError> {
    if can_admin_directory(db, claims, directory_id).await? {
        Ok(())
    } else {
        Err(AppError::NotFound("directory not found".into()))
    }
}

/// Guard for directory-scoped routes addressed by slug. Returns the directory id.
pub async fn assert_directory_admin_by_slug(
    db: &PgPool,
    claims: &Claims,
    slug: &str,
) -> Result<Uuid, AppError> {
    let id = directory_id_by_slug(db, slug).await?;
    assert_directory_admin(db, claims, id).await?;
    Ok(id)
}

// ── CONTENT WRITERS (W39) ───────────────────────────────────────────────────────────────────────
//
// `can_admin_directory` above answers "may this caller read the directory's SECRETS / write its
// config". Content (blog articles and everything filed against a directory) needs the same rule
// but is reached from screens that only know a directory id, so before W39 the blog CRUD routes
// accepted any id the caller sent: a signed-in tenant could read another city's articles and
// PUT/DELETE them by id. These three functions are the ONE rule for "may this caller create, edit
// or delete CONTENT for this directory":
//   * the platform operator (`super_admin`) — every directory;
//   * the directory's own owner (`directories.owner_id`) and any user of that owner's TENANT
//     (staff of the company that bought the city);
//   * the owner of the NETWORK the directory belongs to (the brand owner administers its cities).
// Everyone else — business owners included — may not write a city's content. `None` from
// `writable_directory_ids` means unrestricted (operator), never "none allowed".

/// May this caller create/edit/delete content filed against `directory_id`?
pub async fn can_write_directory_content(
    db: &PgPool,
    claims: &Claims,
    directory_id: Uuid,
) -> Result<bool, AppError> {
    if is_platform_operator(claims) {
        return Ok(true);
    }
    let uid = caller_user(claims)?;
    let tid = caller_tenant(claims).ok();
    let ok = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS ( \
            SELECT 1 FROM directories d WHERE d.id = $1 AND d.owner_id = $2 \
            UNION ALL \
            SELECT 1 FROM directories d JOIN networks n ON n.id = d.network_id \
             WHERE d.id = $1 AND n.owner_id = $2 \
            UNION ALL \
            SELECT 1 FROM directories d JOIN users u ON u.id = d.owner_id \
             WHERE d.id = $1 AND $3::uuid IS NOT NULL AND u.tenant_id = $3 \
         )",
    )
    .bind(directory_id)
    .bind(uid)
    .bind(tid)
    .fetch_one(db)
    .await?;
    Ok(ok)
}

/// Guard for content routes addressed by directory id. 404 on failure, so a probe cannot learn
/// whether another tenant's directory exists.
pub async fn assert_directory_content_writer(
    db: &PgPool,
    claims: &Claims,
    directory_id: Uuid,
) -> Result<(), AppError> {
    if can_write_directory_content(db, claims, directory_id).await? {
        Ok(())
    } else {
        Err(AppError::NotFound("directory not found".into()))
    }
}

/// The directory ids this caller may write content for. `None` = unrestricted (platform
/// operator). An empty `Some(vec![])` is a real answer: this tenant owns no directory.
pub async fn writable_directory_ids(
    db: &PgPool,
    claims: &Claims,
) -> Result<Option<Vec<Uuid>>, AppError> {
    if is_platform_operator(claims) {
        return Ok(None);
    }
    let uid = caller_user(claims)?;
    let tid = caller_tenant(claims).ok();
    let rows: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT d.id FROM directories d \
           LEFT JOIN networks n ON n.id = d.network_id \
           LEFT JOIN users u ON u.id = d.owner_id \
          WHERE d.owner_id = $1 \
             OR n.owner_id = $1 \
             OR ($2::uuid IS NOT NULL AND u.tenant_id = $2)",
    )
    .bind(uid)
    .bind(tid)
    .fetch_all(db)
    .await?;
    Ok(Some(rows.into_iter().map(|r| r.0).collect()))
}

/// May this caller administer this business (owner, claimant, or directory operator)?
pub async fn can_admin_business(
    db: &PgPool,
    claims: &Claims,
    business_id: Uuid,
) -> Result<bool, AppError> {
    if is_platform_operator(claims) {
        return Ok(true);
    }
    let tid = caller_tenant(claims)?;
    let uid = caller_user(claims)?;
    let ok = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS ( \
            SELECT 1 FROM claimed_businesses c \
             WHERE c.business_id = $1 AND c.user_id = $3 AND c.is_active \
            UNION ALL \
            SELECT 1 FROM claimed_businesses c \
             WHERE c.business_id = $1 AND c.visitor_account_id = $3 AND c.is_active \
            UNION ALL \
            SELECT 1 FROM businesses b JOIN users u ON u.id = b.owner_id \
             WHERE b.id = $1 AND u.tenant_id = $2 \
            UNION ALL \
            SELECT 1 FROM businesses b \
              JOIN directories d ON d.id = b.directory_id \
              JOIN users du ON du.id = d.owner_id \
             WHERE b.id = $1 AND du.tenant_id = $2 \
         )",
    )
    .bind(business_id)
    .bind(tid)
    .bind(uid)
    .fetch_one(db)
    .await?;
    Ok(ok)
}

/// Guard for business-scoped routes. 404 on failure.
pub async fn assert_business_admin(
    db: &PgPool,
    claims: &Claims,
    business_id: Uuid,
) -> Result<(), AppError> {
    if can_admin_business(db, claims, business_id).await? {
        Ok(())
    } else {
        Err(AppError::NotFound("business not found".into()))
    }
}

/// Guard for business-scoped routes the business dashboard calls. A business is the caller's when
/// they administer it (owner, claim by user id, or directory operator) OR when the caller's user
/// email matches the active public claim on it — the claim form records `owner_email` only and
/// never `user_id`, so an email match is the only ownership link a self-serve owner has. 404 on
/// failure so a stranger cannot confirm the business exists.
///
/// ONE exception: when the caller holds a claim on the listing that is not yet ACTIVE (email
/// verified / operator approval pending), it answers 403 with the real reason instead of 404.
/// The caller submitted that claim, so nothing is leaked that they do not already know, and a
/// bare "business not found" left a just-claimed owner staring at a dead Photos screen with no
/// hint that approval was the missing step (t_fcf467ca).
pub async fn assert_business_admin_or_claimant(
    db: &PgPool,
    claims: &Claims,
    business_id: Uuid,
) -> Result<(), AppError> {
    if can_admin_business(db, claims, business_id).await? {
        return Ok(());
    }
    let uid = caller_user(claims)?;
    // The caller's email comes from EITHER account table. A business owner who signed up through
    // the public visitor form lives in `visitor_accounts`, not `users`, so looking only at `users`
    // made this guard answer 404 for the very owners the public claim route creates — the portal's
    // ad-earnings card (and every other route behind this guard) silently vanished for them
    // (measured live 2026-10-14: GET /businesses/:id/ads/earnings 404 while the list route, which
    // uses `can_admin_business`'s visitor branch, answered 200). Same rule as
    // `handlers::reviews::owned_by` and `handlers::business_payouts::resolve_business_id`.
    let claimed = sqlx::query_scalar::<_, bool>(
        r#"SELECT EXISTS (SELECT 1 FROM claimed_businesses c
             WHERE c.business_id = $1 AND c.is_active
               AND (
                    c.visitor_account_id = $2
                 OR c.user_id = $2
                 -- The email branch matches ONLY a claim that carries no account id, so a claim
                 -- already linked to somebody else can never be shadowed by it.
                 OR (c.visitor_account_id IS NULL AND c.user_id IS NULL
                     AND lower(c.owner_email) = lower(COALESCE(
                           (SELECT email FROM visitor_accounts WHERE id = $2),
                           (SELECT email FROM users WHERE id = $2))))
               ))"#,
    )
    .bind(business_id)
    .bind(uid)
    .fetch_one(db)
    .await?;
    if claimed {
        return Ok(());
    }
    // A claim on this listing that is not effective yet, held by this caller: say so plainly
    // instead of pretending the business does not exist (see the doc comment above).
    let pending = sqlx::query_scalar::<_, bool>(
        r#"SELECT EXISTS (SELECT 1 FROM claimed_businesses c
             WHERE c.business_id = $1 AND NOT c.is_active
               AND (
                    c.visitor_account_id = $2
                 OR c.user_id = $2
                 OR (c.visitor_account_id IS NULL AND c.user_id IS NULL
                     AND lower(c.owner_email) = lower(COALESCE(
                           (SELECT email FROM visitor_accounts WHERE id = $2),
                           (SELECT email FROM users WHERE id = $2))))
               ))"#,
    )
    .bind(business_id)
    .bind(uid)
    .fetch_one(db)
    .await?;
    if pending {
        return Err(AppError::Forbidden(
            "Your claim on this listing is still awaiting approval. You can add and manage its \
             photos the moment an operator approves the claim."
                .into(),
        ));
    }
    Err(AppError::NotFound("business not found".into()))
}

/// Guard for a submission: the submission's directory must be one the caller administers
/// (a submission with no directory belongs to the platform operator alone).
pub async fn assert_submission_admin(
    db: &PgPool,
    claims: &Claims,
    submission_id: Uuid,
) -> Result<(), AppError> {
    if is_platform_operator(claims) {
        return Ok(());
    }
    let tid = caller_tenant(claims)?;
    let ok = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS ( \
            SELECT 1 FROM submissions s \
              JOIN directories d ON d.id = s.directory_id \
              JOIN users u ON u.id = d.owner_id \
             WHERE s.id = $1 AND u.tenant_id = $2 \
         )",
    )
    .bind(submission_id)
    .bind(tid)
    .fetch_one(db)
    .await?;
    if ok {
        Ok(())
    } else {
        Err(AppError::NotFound("Submission not found".into()))
    }
}

/// Guard for a deal: the deal's business or directory must be one the caller administers.
///
/// A listing owner reaches their deals through the business portal, which signs them in as a
/// `visitor` account (`handlers::portal::visitor_login` mints `sub = visitor_accounts.id`,
/// `tid = nil`, `role = "visitor"`). The claim that links them to the listing is written by the
/// supplier-register / invite / PUBLIC claim flows, and the public claim route runs before the
/// claimant has any account, so it records `owner_email` only. The original arms matched
/// `claimed_businesses.user_id` alone, so every self-serve owner — the common case — got a 404
/// on their own deal: measured live 2026-10-15, the owner's Edit/Delete in the portal answered
/// "Deal not found" while the same probe against a business-scoped route (which uses
/// `can_admin_business`, i.e. the `visitor_account_id` branch) answered 200.
///
/// The business arm therefore applies the SAME ownership rule as `handlers::reviews::owned_by`
/// and `assert_business_admin_or_claimant`: an outright owner, a claim by account id on EITHER
/// account table, or an email-only claim. The email branch matches ONLY a claim that carries no
/// account id, so a claim already linked to somebody else can never be shadowed by it. Failures
/// stay 404 (never 403) so the endpoint cannot confirm the deal id exists.
pub async fn assert_deal_admin(
    db: &PgPool,
    claims: &Claims,
    deal_id: Uuid,
) -> Result<(), AppError> {
    if is_platform_operator(claims) {
        return Ok(());
    }
    let tid = caller_tenant(claims)?;
    let uid = caller_user(claims)?;
    let ok = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS ( \
            SELECT 1 FROM deals dl \
              JOIN directories d ON d.id = dl.directory_id \
              JOIN users du ON du.id = d.owner_id \
             WHERE dl.id = $1 AND du.tenant_id = $2 \
            UNION ALL \
            SELECT 1 FROM deals dl \
              JOIN claimed_businesses c ON c.business_id = dl.business_id \
             WHERE dl.id = $1 AND c.is_active \
               AND ( \
                    c.user_id = $3 \
                 OR c.visitor_account_id = $3 \
                 OR (c.visitor_account_id IS NULL AND c.user_id IS NULL \
                     AND lower(c.owner_email) = lower(COALESCE( \
                           (SELECT email FROM visitor_accounts WHERE id = $3), \
                           (SELECT email FROM users WHERE id = $3)))) \
               ) \
            UNION ALL \
            SELECT 1 FROM deals dl \
              JOIN businesses b ON b.id = dl.business_id \
              JOIN users bu ON bu.id = b.owner_id \
             WHERE dl.id = $1 AND bu.tenant_id = $2 \
         )",
    )
    .bind(deal_id)
    .bind(tid)
    .bind(uid)
    .fetch_one(db)
    .await?;
    if ok {
        Ok(())
    } else {
        Err(AppError::NotFound("Deal not found".into()))
    }
}
