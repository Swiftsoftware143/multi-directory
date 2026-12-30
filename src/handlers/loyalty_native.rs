//! Native Loyalty engine for Multi-Directory.
//!
//! Cloned from IncentiveSwift's loyalty engine, re-keyed to Multi-Directory entities:
//!   - tenant:   account_id  -> directory_id   (directories.id)
//!   - member:   contact_id  -> visitor_account_id (visitor_accounts.id)
//!   - business: business_id -> business_id    (businesses.id)
//!   - (no campaign_id / entry_id — directories have no campaigns)
//!
//! Every directory owns its loyalty programs; each directory admin creates and
//! configures their own programs. Members are consumer visitor accounts.

use crate::error::AppError;
use crate::handlers::tenant_scope::{
    caller_user, can_admin_business, claims_from_headers, is_platform_operator,
};
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

/// 100 units of a programme currency = US$1. A platform-wide constant (deliberately NOT a column):
/// the admin panel renders every rate in dollars with it, and deals.rs settles bills with it.
pub const UNITS_PER_DOLLAR: f64 = 100.0;

// ─────────────────────────────────────────────────────────────────────────────
// Program config
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct LoyaltyProgram {
    pub id: Uuid,
    /// NULL for a network-wide programme (the normal case: ZaarHub loyalty covers every city).
    pub directory_id: Option<Uuid>,
    /// Set when the programme is network-wide (ZaarHub is ONE directory across many cities).
    pub network_id: Option<Uuid>,
    pub name: String,
    pub recognition_method: String,
    pub points_per_checkin: i32,
    pub max_checkins_per_day: i32,
    pub point_decay_days: Option<i32>,
    pub points_expire_days: i32,
    pub currency_name: String,
    pub currency_icon: String,
    pub currency_color: String,
    pub points_per_visit: i32,
    pub points_per_redemption: i32,
    /// Currency units credited per $1 of earnable spend. 0 = earning disabled. Default 1.
    pub earn_rate: f64,
    /// Multiplier applied to earn_rate for 'Best of' businesses. Default 2 = double; 1 = no boost.
    /// Data/config (a loyalty_programs column), never a hardcoded number.
    pub best_of_multiplier: f64,
    /// Max % of a bill a member may settle with the currency (0-100). Default 10.
    pub redemption_cap_pct: i32,
    /// Balance required before a member may redeem. 100 units = $1, so 100 = $1. Default 100.
    pub min_redeem_balance: i32,
    /// Free / fully-discounted items earn nothing. Default on.
    pub exclude_free_items: bool,
    /// Minimum LIFETIME units earned before redemption is allowed, so a joining award cannot
    /// be drained immediately. 0 = no floor. Admin-configurable. Default 0.
    pub min_lifetime_floor: i32,
    pub tiers_enabled: bool,
    pub milestones_enabled: bool,
    pub streak_enabled: bool,
    pub streak_bonus: i32,
    pub streak_days: i32,
    pub referral_bonus: i32,
    pub birthday_bonus: i32,
    pub social_share_points: i32,
    pub is_active: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Deserialize)]
pub struct ProgramInput {
    pub name: String,
    pub recognition_method: Option<String>,
    pub points_per_checkin: Option<i32>,
    pub max_checkins_per_day: Option<i32>,
    pub point_decay_days: Option<i32>,
    pub points_expire_days: Option<i32>,
    pub currency_name: Option<String>,
    pub currency_icon: Option<String>,
    pub currency_color: Option<String>,
    pub points_per_visit: Option<i32>,
    /// Points credited when a member redeems a deal. 0 = disabled.
    pub points_per_redemption: Option<i32>,
    /// Currency units credited per $1 of earnable spend. 0 = disabled. Default 1.
    pub earn_rate: Option<f64>,
    /// Multiplier applied to earn_rate for 'Best of' businesses. Default 2 = double; 1 = no boost.
    pub best_of_multiplier: Option<f64>,
    /// Max % of a bill payable in the currency (clamped 0-100). Default 10.
    pub redemption_cap_pct: Option<i32>,
    /// Balance required before a member may redeem. 100 units = $1. Default 100.
    pub min_redeem_balance: Option<i32>,
    /// Free / fully-discounted items earn nothing. Default true.
    pub exclude_free_items: Option<bool>,
    /// Minimum LIFETIME units earned before redemption is allowed. Default 0.
    pub min_lifetime_floor: Option<i32>,
    pub tiers_enabled: Option<bool>,
    pub milestones_enabled: Option<bool>,
    pub streak_enabled: Option<bool>,
    pub streak_bonus: Option<i32>,
    pub streak_days: Option<i32>,
    pub referral_bonus: Option<i32>,
    pub birthday_bonus: Option<i32>,
    pub social_share_points: Option<i32>,
    pub is_active: Option<bool>,
}

// ─────────────────────────────────────────────────────────────────────────────
// Members
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct LoyaltyMember {
    pub id: Uuid,
    pub program_id: Uuid,
    pub visitor_account_id: Uuid,
    pub points_balance: i32,
    pub lifetime_points: i32,
    pub tier_id: Option<Uuid>,
    pub current_streak: i32,
    pub longest_streak: i32,
    pub last_activity_date: Option<chrono::DateTime<chrono::Utc>>,
    pub birthday: Option<chrono::NaiveDate>,
    pub referral_code: Option<String>,
    pub total_referrals: i32,
    pub qr_code: Option<String>,
    pub member_since: chrono::DateTime<chrono::Utc>,
    pub last_checkin_at: Option<chrono::DateTime<chrono::Utc>>,
}

// ─────────────────────────────────────────────────────────────────────────────
// Data-layer helpers (directory-scoped)
// ─────────────────────────────────────────────────────────────────────────────

pub async fn get_program(pool: &PgPool, program_id: &Uuid) -> Result<LoyaltyProgram, AppError> {
    let p = sqlx::query_as::<_, LoyaltyProgram>(
        r#"SELECT id, directory_id, network_id, name, recognition_method, points_per_checkin,
                  max_checkins_per_day, point_decay_days, points_expire_days,
                  currency_name, currency_icon, currency_color, points_per_visit, points_per_redemption,
                  earn_rate, best_of_multiplier, redemption_cap_pct, min_redeem_balance, exclude_free_items,
                  min_lifetime_floor,
                  tiers_enabled, milestones_enabled, streak_enabled, streak_bonus,
                  streak_days, referral_bonus, birthday_bonus, social_share_points,
                  is_active, created_at, updated_at
           FROM loyalty_programs WHERE id = $1 AND is_active = true"#,
    )
    .bind(program_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Loyalty program not found or not active".into()))?;

    Ok(p)
}

pub async fn resolve_directory_id(pool: &PgPool, slug: &str) -> Result<Uuid, AppError> {
    let id = sqlx::query_scalar::<_, Uuid>("SELECT id FROM directories WHERE slug = $1")
        .bind(slug)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Directory '{slug}' not found")))?;
    Ok(id)
}

/// The programme that governs a directory. ZaarHub is ONE directory across ten city directories
/// with ONE network-wide programme, so the scope is the directory's *network*: nothing about
/// loyalty may depend on a city-scoped programme existing.
pub async fn programme_for_directory(
    pool: &PgPool,
    directory_id: &Uuid,
) -> Result<Option<LoyaltyProgram>, AppError> {
    let program = sqlx::query_as::<_, LoyaltyProgram>(
        r#"SELECT id, directory_id, network_id, name, recognition_method, points_per_checkin,
                  max_checkins_per_day, point_decay_days, points_expire_days,
                  currency_name, currency_icon, currency_color, points_per_visit, points_per_redemption,
                  earn_rate, best_of_multiplier, redemption_cap_pct, min_redeem_balance, exclude_free_items,
                  min_lifetime_floor,
                  tiers_enabled, milestones_enabled, streak_enabled, streak_bonus,
                  streak_days, referral_bonus, birthday_bonus, social_share_points,
                  is_active, created_at, updated_at
           FROM (SELECT *, (network_id IS NOT NULL) AS _network_first
                 FROM loyalty_programs
                 WHERE is_active
                   AND ((network_id IS NOT NULL
                         AND network_id = (SELECT network_id FROM directories WHERE id = $1))
                        OR (network_id IS NULL AND directory_id = $1))) picked
           ORDER BY _network_first DESC, created_at
           LIMIT 1"#,
    )
    .bind(directory_id)
    .fetch_optional(pool)
    .await?;

    Ok(program)
}

// ─────────────────────────────────────────────────────────────────────────────
// Signup rewards (card B49) — a per-directory, admin-configurable award any signup path fires
// ─────────────────────────────────────────────────────────────────────────────

/// Default per-audience signup awards — ZERO, i.e. OFF until an admin sets a value.
/// Nothing is credited by default: the panel says "off" rather than promising a currency
/// the configuration does not deliver.
pub fn default_signup_rewards() -> Value {
    json!({ "visitor": 0, "supplier": 0, "business": 0 })
}

/// Resolve a directory's signup rewards: `zaarhub_config.signup_rewards` merged over the
/// defaults, so every audience always resolves and a partly-configured directory works.
pub async fn signup_reward_amounts(db: &PgPool, directory_id: Option<Uuid>) -> Value {
    let mut out = default_signup_rewards();
    let Some(dir) = directory_id else {
        return out;
    };
    let row = sqlx::query("SELECT zaarhub_config FROM directories WHERE id = $1")
        .bind(dir)
        .fetch_optional(db)
        .await
        .ok()
        .flatten();
    let Some(row) = row else {
        return out;
    };
    use sqlx::Row as _;
    let cfg: Option<Value> = row.try_get("zaarhub_config").unwrap_or(None);
    if let Some(Value::Object(map)) = cfg {
        if let Some(Value::Object(custom)) = map.get("signup_rewards") {
            if let Some(dst) = out.as_object_mut() {
                for (k, v) in custom.iter() {
                    if v.is_i64() || v.is_u64() {
                        dst.insert(k.clone(), v.clone());
                    }
                }
            }
        }
    }
    out
}

/// The configured award for one audience on a directory (0 = off).
pub async fn signup_reward_units(db: &PgPool, directory_id: Option<Uuid>, audience: &str) -> i32 {
    signup_reward_amounts(db, directory_id)
        .await
        .get(audience)
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32
}

/// Award the signup reward for `audience` to a visitor account: once per account per signup
/// path, and only when the directory's rule is switched on. Best-effort by contract — the
/// caller logs a failure and the signup itself is never affected.
///
/// This is what makes EVERY signup path award, not just the visitor one: the caller passes
/// "visitor", "supplier" or "business" and the same admin-configured rule applies, so a
/// B2B supplier registration and a business claim credit the same balance as a customer.
pub async fn award_signup_reward(
    pool: &PgPool,
    directory_id: Option<Uuid>,
    visitor_account_id: &Uuid,
    audience: &str,
) -> Result<Option<CreditedAward>, AppError> {
    // Resolve the city whose programme governs this award. A supplier registers network-wide
    // with no city, so fall back to a directory of the active network programme.
    let dir = match directory_id {
        Some(d) => Some(d),
        None => sqlx::query_scalar::<_, Uuid>(
            "SELECT d.id FROM directories d \
                 JOIN loyalty_programs p ON p.network_id = d.network_id \
                 WHERE p.is_active AND p.network_id IS NOT NULL \
                 ORDER BY d.is_primary DESC NULLS LAST, d.created_at LIMIT 1",
        )
        .fetch_optional(pool)
        .await
        .unwrap_or(None),
    };
    let Some(dir) = dir else {
        return Ok(None);
    };

    let units = signup_reward_units(pool, Some(dir), audience).await;
    if units <= 0 {
        return Ok(None);
    }

    // Exactly one award per visitor account per signup path.
    let activity_type = format!("signup_{audience}");
    let already: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM loyalty_activity a \
         JOIN loyalty_members m ON m.id = a.member_id \
         WHERE m.visitor_account_id = $1 AND a.activity_type = $2",
    )
    .bind(visitor_account_id)
    .bind(&activity_type)
    .fetch_one(pool)
    .await
    .unwrap_or(0);
    if already > 0 {
        return Ok(None);
    }

    let description = format!("Signup reward ({audience})");
    credit_visitor_units(
        pool,
        &dir,
        visitor_account_id,
        units,
        &activity_type,
        &description,
    )
    .await
}

/// Native, network-scoped loyalty enrolment. Called when a visitor signs up: the visitor joins
/// the single network-wide programme (no per-city programme, no external service). Best-effort by
/// design — enrolment must never fail a signup.
pub async fn enroll_visitor_in_network_loyalty(pool: &PgPool, visitor_account_id: &Uuid) {
    // t_959ee844: directory_id is NULLABLE (37 live NULLs). T=Uuid made the decode fail and .ok()
    // swallowed it; T=Option<Uuid> makes "this visitor has no city" an explicit state.
    let directory_id: Option<Uuid> = sqlx::query_scalar::<_, Option<Uuid>>(
        "SELECT directory_id FROM visitor_accounts WHERE id = $1",
    )
    .bind(visitor_account_id)
    .fetch_optional(pool)
    .await
    .ok()
    // one flatten for the row layer (fetch_optional), one for the NULL layer (T=Option)
    .flatten()
    .flatten();

    // 1) the programme for the visitor's city's network, 2) otherwise the network programme itself
    let program_id: Option<Uuid> = match directory_id {
        Some(dir) => match programme_for_directory(pool, &dir).await {
            Ok(Some(p)) => Some(p.id),
            Ok(None) => None,
            Err(e) => {
                tracing::warn!("[loyalty] programme lookup failed on signup: {e}");
                None
            }
        },
        None => None,
    };
    let program_id = match program_id {
        Some(id) => Some(id),
        None => sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM loyalty_programs WHERE is_active AND network_id IS NOT NULL
             ORDER BY created_at LIMIT 1",
        )
        .fetch_optional(pool)
        .await
        .unwrap_or(None),
    };

    let Some(program_id) = program_id else {
        tracing::info!(
            "[loyalty] no active programme — visitor {visitor_account_id} not enrolled (admin creates one in the panel)"
        );
        return;
    };

    match find_or_create_member(pool, &program_id, visitor_account_id).await {
        Ok(member_id) => tracing::info!(
            "[loyalty] visitor {visitor_account_id} enrolled in network programme {program_id} as member {member_id}"
        ),
        Err(e) => tracing::warn!(
            "[loyalty] native enrolment failed for visitor {visitor_account_id}: {e}"
        ),
    }
}

/// Find or create a member for (program, visitor account). Network-scoped programmes carry the
/// network on the membership row, which is what the database's partial unique index enforces.
pub async fn find_or_create_member(
    pool: &PgPool,
    program_id: &Uuid,
    visitor_account_id: &Uuid,
) -> Result<Uuid, AppError> {
    if let Some(id) = find_member(pool, program_id, visitor_account_id).await? {
        return Ok(id);
    }

    sqlx::query(
        "INSERT INTO loyalty_members (id, program_id, visitor_account_id, points_balance, lifetime_points, network_id)
         SELECT $1, p.id, $3, 0, 0, p.network_id FROM loyalty_programs p WHERE p.id = $2
         ON CONFLICT DO NOTHING",
    )
    .bind(Uuid::new_v4())
    .bind(program_id)
    .bind(visitor_account_id)
    .execute(pool)
    .await?;

    find_member(pool, program_id, visitor_account_id)
        .await?
        .ok_or_else(|| AppError::Internal("could not create loyalty membership".into()))
}

/// The visitor's membership of a programme — directly, or through the network the programme
/// belongs to (one membership per visitor per network).
async fn find_member(
    pool: &PgPool,
    program_id: &Uuid,
    visitor_account_id: &Uuid,
) -> Result<Option<Uuid>, AppError> {
    let id = sqlx::query_scalar(
        "SELECT id FROM loyalty_members
          WHERE visitor_account_id = $2
            AND (program_id = $1
                 OR (network_id IS NOT NULL
                     AND network_id = (SELECT network_id FROM loyalty_programs WHERE id = $1)))
          ORDER BY (program_id = $1) DESC
          LIMIT 1",
    )
    .bind(program_id)
    .bind(visitor_account_id)
    .fetch_optional(pool)
    .await?;

    Ok(id)
}

/// Record a check-in and update balances (+ activity ledger).
pub async fn record_checkin(
    pool: &PgPool,
    _program_id: &Uuid,
    member_id: &Uuid,
    points: i32,
    method: &str,
) -> Result<(), AppError> {
    let checkin_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO loyalty_checkins (id, member_id, points_awarded, method) VALUES ($1, $2, $3, $4)",
    )
    .bind(checkin_id)
    .bind(member_id)
    .bind(points)
    .bind(method)
    .execute(pool)
    .await?;

    sqlx::query(
        "UPDATE loyalty_members SET points_balance = points_balance + $1, lifetime_points = lifetime_points + $1, last_checkin_at = now() WHERE id = $2",
    )
    .bind(points)
    .bind(member_id)
    .execute(pool)
    .await?;

    // activity ledger
    let act_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO loyalty_activity (id, member_id, activity_type, description, points_earned) VALUES ($1, $2, 'checkin', 'Check-in', $3)",
    )
    .bind(act_id)
    .bind(member_id)
    .bind(points)
    .execute(pool)
    .await?;

    // A check-in is an earn: the member's level follows their LIFETIME total, so move them
    // up the moment this check-in crosses one of the programme's tier thresholds.
    refresh_member_tier(pool, member_id).await?;

    Ok(())
}

// ─────────────────────────────────────────────────────────────────────────────
// Tiers — a member's level follows their LIFETIME earnings
// ─────────────────────────────────────────────────────────────────────────────

/// Place the member in the loyalty tier their LIFETIME earnings qualify for: the highest
/// tier whose `min_points` they have reached, or none while they are below the lowest.
///
/// This is the only writer of `loyalty_members.tier_id`, and it runs after every earn
/// (check-in, purchase, one-off award), so a member moves up the moment they cross a
/// threshold. It honours the programme's `tiers_enabled` switch: a programme with tiers
/// switched off (or none defined) leaves `tier_id` NULL — nothing is ever invented.
pub async fn refresh_member_tier(pool: &PgPool, member_id: &Uuid) -> Result<(), AppError> {
    sqlx::query(
        r#"UPDATE loyalty_members m
              SET tier_id = (
                    SELECT t.id FROM loyalty_tiers t
                      JOIN loyalty_programs p ON p.id = t.loyalty_program_id
                     WHERE p.tiers_enabled
                       AND t.loyalty_program_id = m.program_id
                       AND t.min_points <= m.lifetime_points
                     ORDER BY t.min_points DESC, t.created_at ASC
                     LIMIT 1)
            WHERE m.id = $1"#,
    )
    .bind(member_id)
    .execute(pool)
    .await?;
    Ok(())
}

/// The member's current tier as `(name, colour, multiplier)`, or `None` when they hold none.
/// Read-only: it lets a caller (the counter scanner) tell the member's real level, so the
/// screen can never show a level the member does not actually have.
pub async fn member_tier(
    pool: &PgPool,
    member_id: &Uuid,
) -> Result<Option<(String, String, f64)>, AppError> {
    let row = sqlx::query_as::<_, (String, String, f64)>(
        r#"SELECT t.name, t.color, t.multiplier::float8
             FROM loyalty_members m
             JOIN loyalty_tiers t ON t.id = m.tier_id
            WHERE m.id = $1"#,
    )
    .bind(member_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

// ─────────────────────────────────────────────────────────────────────────────
// The native earn path (used by onboarding — no external service, no campaign)
// ─────────────────────────────────────────────────────────────────────────────

/// What a one-off native award credited.
#[derive(Debug, Clone, Serialize)]
pub struct CreditedAward {
    pub member_id: Uuid,
    pub program_id: Uuid,
    pub currency_name: String,
    pub currency_icon: String,
    pub units: i32,
    pub balance_after: i32,
}

/// Credit `units` of the programme currency to a visitor account as a one-off award
/// (onboarding completion today, any other one-shot action later).
///
/// This is the *native* earn path: the membership is created when the visitor has none yet,
/// one `loyalty_activity` row records why the currency moved, and the balance moves by exactly
/// `units` in the same transaction. The programme is resolved the same way every other native
/// loyalty read resolves it — the directory's network programme first (ZaarHub's single
/// programme governs all ten cities), so a supplier or a business owner earns into the same
/// balance as a customer.
///
/// `Ok(None)` = no active programme governs this directory. That is a skip the caller logs,
/// never an error, and nothing is silently credited to a programme the admin did not create.
pub async fn credit_visitor_units(
    pool: &PgPool,
    directory_id: &Uuid,
    visitor_account_id: &Uuid,
    units: i32,
    activity_type: &str,
    description: &str,
) -> Result<Option<CreditedAward>, AppError> {
    let program = match programme_for_directory(pool, directory_id).await? {
        Some(p) => p,
        None => {
            // fall back to the network-wide programme (the same fallback signup enrolment uses)
            match sqlx::query_as::<_, LoyaltyProgram>(
                r#"SELECT id, directory_id, network_id, name, recognition_method, points_per_checkin,
                          max_checkins_per_day, point_decay_days, points_expire_days,
                          currency_name, currency_icon, currency_color, points_per_visit,
                          points_per_redemption, earn_rate, best_of_multiplier, redemption_cap_pct, min_redeem_balance,
                          exclude_free_items, min_lifetime_floor, tiers_enabled, milestones_enabled, streak_enabled,
                          streak_bonus, streak_days, referral_bonus, birthday_bonus,
                          social_share_points, is_active, created_at, updated_at
                   FROM loyalty_programs
                   WHERE is_active AND network_id IS NOT NULL
                   ORDER BY created_at LIMIT 1"#,
            )
            .fetch_optional(pool)
            .await?
            {
                Some(p) => p,
                None => return Ok(None),
            }
        }
    };

    let member_id = find_or_create_member(pool, &program.id, visitor_account_id).await?;

    if units <= 0 {
        return Ok(Some(CreditedAward {
            member_id,
            program_id: program.id,
            currency_name: program.currency_name,
            currency_icon: program.currency_icon,
            units: 0,
            balance_after: 0,
        }));
    }

    let mut tx = pool.begin().await?;

    sqlx::query(
        "INSERT INTO loyalty_activity (id, member_id, activity_type, description, points_earned)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(Uuid::new_v4())
    .bind(member_id)
    .bind(activity_type)
    .bind(description)
    .bind(i64::from(units))
    .execute(&mut *tx)
    .await?;

    let balance_after: i32 = sqlx::query_scalar(
        "UPDATE loyalty_members
            SET points_balance = points_balance + $1,
                lifetime_points = lifetime_points + $1,
                last_activity_date = NOW()
          WHERE id = $2
          RETURNING points_balance",
    )
    .bind(units)
    .bind(member_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    // Milestones are part of the same earn event: if this credit just pushed the member over a
    // threshold that the admin configured, the bonus is credited now, in the same call, so a
    // member never has to earn again to collect it. No-op unless the programme enables them.
    let milestone_units = award_qualified_milestones(pool, &program, &member_id).await?;
    let units = units.saturating_add(i32::try_from(milestone_units).unwrap_or(i32::MAX));
    let balance_after = if milestone_units > 0 {
        sqlx::query_scalar::<_, i32>("SELECT points_balance FROM loyalty_members WHERE id = $1")
            .bind(member_id)
            .fetch_one(pool)
            .await?
    } else {
        balance_after
    };

    // Every credit (purchase, one-off award) can cross a tier threshold — refresh the member's
    // level after the milestone bonuses land, so the total that decides the tier is final.
    refresh_member_tier(pool, &member_id).await?;

    Ok(Some(CreditedAward {
        member_id,
        program_id: program.id,
        currency_name: program.currency_name,
        currency_icon: program.currency_icon,
        units,
        balance_after,
    }))
}

/// Award every milestone the member has just qualified for and has not completed yet.
///
/// A milestone is *met* when one of the member's running totals crosses its `trigger_value`:
///   * `checkin_count` / `checkins` / `checkin` — lifetime check-ins
///   * `balance` / `points_balance`             — current spendable balance
///   * anything else (incl. `lifetime_points`)  — lifetime currency earned
///
/// Bonuses are applied in ascending `trigger_value` order and the running totals are advanced as
/// they land, so a milestone unlocked by an earlier milestone's bonus fires in the same pass.
/// `loyalty_milestones_completed`'s UNIQUE(member_id, milestone_id) is the once-per-member guard —
/// a bonus is therefore credited at most once per member per milestone, even under a race.
/// Returns the units credited by milestones (0 when the programme has them switched off).
pub async fn award_qualified_milestones(
    pool: &PgPool,
    program: &LoyaltyProgram,
    member_id: &Uuid,
) -> Result<i64, AppError> {
    if !program.milestones_enabled {
        return Ok(0);
    }

    let pending: Vec<(Uuid, String, String, i64, i64)> = sqlx::query_as(
        r#"SELECT m.id, m.name, m.trigger_type, m.trigger_value, m.bonus_points
             FROM loyalty_milestones m
            WHERE m.loyalty_program_id = $1
              AND NOT EXISTS (
                    SELECT 1 FROM loyalty_milestones_completed c
                     WHERE c.milestone_id = m.id AND c.member_id = $2)
            ORDER BY m.trigger_value ASC, m.created_at ASC"#,
    )
    .bind(program.id)
    .bind(member_id)
    .fetch_all(pool)
    .await?;

    if pending.is_empty() {
        return Ok(0);
    }

    let (mut balance, mut lifetime, checkins): (i32, i32, i64) = sqlx::query_as(
        r#"SELECT m.points_balance,
                  m.lifetime_points,
                  (SELECT COUNT(*) FROM loyalty_checkins c WHERE c.member_id = m.id)
             FROM loyalty_members m WHERE m.id = $1"#,
    )
    .bind(member_id)
    .fetch_one(pool)
    .await?;

    let mut credited: i64 = 0;
    for (id, name, trigger_type, trigger_value, bonus_points) in pending {
        let met = match trigger_type.as_str() {
            "checkin_count" | "checkins" | "checkin" => checkins >= trigger_value,
            "balance" | "points_balance" => i64::from(balance) >= trigger_value,
            _ => i64::from(lifetime) >= trigger_value,
        };
        if !met {
            continue;
        }

        let mut tx = pool.begin().await?;
        let inserted = sqlx::query(
            "INSERT INTO loyalty_milestones_completed (id, member_id, milestone_id, points_awarded)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (member_id, milestone_id) DO NOTHING",
        )
        .bind(Uuid::new_v4())
        .bind(member_id)
        .bind(id)
        .bind(bonus_points)
        .execute(&mut *tx)
        .await?;

        // already completed (a concurrent award won the race) — nothing left to credit
        if inserted.rows_affected() == 0 {
            tx.rollback().await?;
            continue;
        }

        if bonus_points > 0 {
            let units = i32::try_from(bonus_points).unwrap_or(i32::MAX);
            sqlx::query(
                "UPDATE loyalty_members
                    SET points_balance = points_balance + $1,
                        lifetime_points = lifetime_points + $1,
                        last_activity_date = NOW()
                  WHERE id = $2",
            )
            .bind(units)
            .bind(member_id)
            .execute(&mut *tx)
            .await?;

            sqlx::query(
                "INSERT INTO loyalty_activity (id, member_id, activity_type, description, points_earned)
                 VALUES ($1, $2, 'milestone', $3, $4)",
            )
            .bind(Uuid::new_v4())
            .bind(member_id)
            .bind(format!("Milestone reached: {name}"))
            .bind(bonus_points)
            .execute(&mut *tx)
            .await?;

            balance = balance.saturating_add(units);
            lifetime = lifetime.saturating_add(units);
            credited += bonus_points;
        }

        tx.commit().await?;
    }

    if credited > 0 {
        tracing::info!("[loyalty] member {member_id} earned {credited} units via milestones");
    }
    Ok(credited)
}

// ─────────────────────────────────────────────────────────────────────────────
// Handlers — directory-scoped, public-read / admin-write
// ─────────────────────────────────────────────────────────────────────────────

/// GET /api/v1/directories/:slug/loyalty/programs — list the programmes that govern a directory
/// The slug selects the *network*: ZaarHub's single programme is returned for every one of its
/// city directories, and a programme that is city-scoped only applies when the directory has no
/// network.
pub async fn list_programs(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<Value>, AppError> {
    let directory_id = resolve_directory_id(&state.db, &slug).await?;

    let programs: Vec<LoyaltyProgram> = sqlx::query_as::<_, LoyaltyProgram>(
        r#"SELECT id, directory_id, network_id, name, recognition_method, points_per_checkin,
                  max_checkins_per_day, point_decay_days, points_expire_days,
                  currency_name, currency_icon, currency_color, points_per_visit, points_per_redemption,
                  earn_rate, best_of_multiplier, redemption_cap_pct, min_redeem_balance, exclude_free_items,
                  min_lifetime_floor,
                  tiers_enabled, milestones_enabled, streak_enabled, streak_bonus,
                  streak_days, referral_bonus, birthday_bonus, social_share_points,
                  is_active, created_at, updated_at
           FROM loyalty_programs
           WHERE (network_id IS NOT NULL
                  AND network_id = (SELECT network_id FROM directories WHERE id = $1))
              OR (network_id IS NULL AND directory_id = $1)
           ORDER BY (directory_id IS NULL) DESC, created_at"#,
    )
    .bind(directory_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(json!({ "programs": programs })))
}

/// POST /api/v1/directories/:slug/loyalty/programs — create the programme (admin)
/// Network-wide by design: when the directory belongs to a network the programme is created for
/// the network (directory_id NULL) and an existing one is returned untouched instead of creating
/// a duplicate. This is the rule that keeps ZaarHub at exactly one programme.
pub async fn create_program(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Json(body): Json<ProgramInput>,
) -> Result<Json<Value>, AppError> {
    if body.name.trim().is_empty() {
        return Err(AppError::Validation("Program name is required".into()));
    }
    let directory_id = resolve_directory_id(&state.db, &slug).await?;
    let network_id: Option<Uuid> =
        sqlx::query_scalar("SELECT network_id FROM directories WHERE id = $1")
            .bind(directory_id)
            .fetch_one(&state.db)
            .await?;

    if let Some(existing) = programme_for_directory(&state.db, &directory_id).await? {
        return Ok(Json(json!({ "program": existing, "already_exists": true })));
    }

    let id = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO loyalty_programs (id, directory_id, name, recognition_method, points_per_checkin, max_checkins_per_day, point_decay_days, points_expire_days, currency_name, currency_icon, currency_color, points_per_visit, tiers_enabled, milestones_enabled, streak_enabled, streak_bonus, streak_days, referral_bonus, birthday_bonus, social_share_points, is_active, points_per_redemption, network_id, earn_rate, redemption_cap_pct, min_redeem_balance, exclude_free_items, min_lifetime_floor, best_of_multiplier)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23,$24,$25,$26,$27,$28,$29)",
    )
    .bind(id)
    .bind(if network_id.is_some() { None } else { Some(directory_id) })
    .bind(&body.name)
    .bind(body.recognition_method.as_deref().unwrap_or("both"))
    .bind(body.points_per_checkin.unwrap_or(10))
    .bind(body.max_checkins_per_day.unwrap_or(1))
    .bind(body.point_decay_days)
    .bind(body.points_expire_days.unwrap_or(365))
    .bind(body.currency_name.as_deref().unwrap_or("Points"))
    .bind(body.currency_icon.as_deref().unwrap_or("⭐"))
    .bind(body.currency_color.as_deref().unwrap_or("#157D97"))
    .bind(body.points_per_visit.unwrap_or(5))
    .bind(body.tiers_enabled.unwrap_or(false))
    .bind(body.milestones_enabled.unwrap_or(false))
    .bind(body.streak_enabled.unwrap_or(false))
    .bind(body.streak_bonus.unwrap_or(0))
    .bind(body.streak_days.unwrap_or(7))
    .bind(body.referral_bonus.unwrap_or(0))
    .bind(body.birthday_bonus.unwrap_or(0))
    .bind(body.social_share_points.unwrap_or(0))
    .bind(body.is_active.unwrap_or(true))
    .bind(body.points_per_redemption.unwrap_or(0))
    .bind(network_id)
    .bind(body.earn_rate.map(|v| v.max(0.0)).unwrap_or(1.0))
    .bind(body.redemption_cap_pct.map(|v| v.clamp(0, 100)).unwrap_or(10))
    .bind(
        body.min_redeem_balance
            .map(|v| v.max(0))
            .unwrap_or(100),
    )
    .bind(body.exclude_free_items.unwrap_or(true))
    .bind(body.min_lifetime_floor.unwrap_or(0).max(0))
    .bind(body.best_of_multiplier.map(|v| v.max(1.0)).unwrap_or(2.0))
    .execute(&state.db)
    .await?;

    let program = get_program(&state.db, &id).await?;
    Ok(Json(json!({ "program": program })))
}

/// Authorise a programme id against a directory slug. A programme is in scope when it is scoped
/// to the directory itself or to the directory's network (the ZaarHub case: one network-wide
/// programme serving all ten cities). Returns the resolved directory id.
async fn assert_program_in_scope(
    pool: &PgPool,
    slug: &str,
    program_id: &Uuid,
) -> Result<Uuid, AppError> {
    let directory_id = resolve_directory_id(pool, slug).await?;
    let program = get_program(pool, program_id).await?;
    let directory_network: Option<Uuid> =
        sqlx::query_scalar("SELECT network_id FROM directories WHERE id = $1")
            .bind(directory_id)
            .fetch_one(pool)
            .await?;

    let in_scope = match (program.directory_id, program.network_id) {
        (_, Some(program_network)) => Some(program_network) == directory_network,
        (Some(program_directory), None) => program_directory == directory_id,
        (None, None) => false,
    };

    if !in_scope {
        return Err(AppError::NotFound(
            "Program not found for this directory or its network".into(),
        ));
    }

    Ok(directory_id)
}

/// GET /api/v1/directories/:slug/loyalty/programs/:program_id
pub async fn get_program_handler(
    State(state): State<AppState>,
    Path((slug, program_id)): Path<(String, Uuid)>,
) -> Result<Json<Value>, AppError> {
    assert_program_in_scope(&state.db, &slug, &program_id).await?;
    let program = get_program(&state.db, &program_id).await?;
    Ok(Json(json!({ "program": program })))
}

/// PUT /api/v1/directories/:slug/loyalty/programs/:program_id — update program (admin)
pub async fn update_program(
    State(state): State<AppState>,
    Path((slug, program_id)): Path<(String, Uuid)>,
    Json(body): Json<ProgramInput>,
) -> Result<Json<Value>, AppError> {
    assert_program_in_scope(&state.db, &slug, &program_id).await?;

    sqlx::query(
        "UPDATE loyalty_programs SET
            name = COALESCE($2, name),
            recognition_method = COALESCE($3, recognition_method),
            points_per_checkin = COALESCE($4, points_per_checkin),
            max_checkins_per_day = COALESCE($5, max_checkins_per_day),
            points_expire_days = COALESCE($6, points_expire_days),
            currency_name = COALESCE($7, currency_name),
            currency_icon = COALESCE($8, currency_icon),
            currency_color = COALESCE($9, currency_color),
            tiers_enabled = COALESCE($10, tiers_enabled),
            milestones_enabled = COALESCE($11, milestones_enabled),
            streak_enabled = COALESCE($12, streak_enabled),
            streak_bonus = COALESCE($13, streak_bonus),
            streak_days = COALESCE($14, streak_days),
            referral_bonus = COALESCE($15, referral_bonus),
            birthday_bonus = COALESCE($16, birthday_bonus),
            social_share_points = COALESCE($17, social_share_points),
            is_active = COALESCE($18, is_active),
            points_per_redemption = COALESCE($19, points_per_redemption),
            earn_rate = COALESCE($20, earn_rate),
            redemption_cap_pct = COALESCE($21, redemption_cap_pct),
            min_redeem_balance = COALESCE($22, min_redeem_balance),
            exclude_free_items = COALESCE($23, exclude_free_items),
            min_lifetime_floor = COALESCE($24, min_lifetime_floor),
            best_of_multiplier = COALESCE($25, best_of_multiplier),
            updated_at = now()
         WHERE id = $1",
    )
    .bind(program_id)
    .bind(&body.name)
    .bind(&body.recognition_method)
    .bind(body.points_per_checkin)
    .bind(body.max_checkins_per_day)
    .bind(body.points_expire_days)
    .bind(&body.currency_name)
    .bind(&body.currency_icon)
    .bind(&body.currency_color)
    .bind(body.tiers_enabled)
    .bind(body.milestones_enabled)
    .bind(body.streak_enabled)
    .bind(body.streak_bonus)
    .bind(body.streak_days)
    .bind(body.referral_bonus)
    .bind(body.birthday_bonus)
    .bind(body.social_share_points)
    .bind(body.is_active)
    .bind(body.points_per_redemption)
    .bind(body.earn_rate.map(|v| v.max(0.0)))
    .bind(body.redemption_cap_pct.map(|v| v.clamp(0, 100)))
    .bind(body.min_redeem_balance.map(|v| v.max(0)))
    .bind(body.exclude_free_items)
    .bind(body.min_lifetime_floor.map(|v| v.max(0)))
    .bind(body.best_of_multiplier.map(|v| v.max(1.0)))
    .execute(&state.db)
    .await?;

    let program = get_program(&state.db, &program_id).await?;
    Ok(Json(json!({ "program": program })))
}

/// DELETE /api/v1/directories/:slug/loyalty/programs/:program_id — delete (admin)
pub async fn delete_program(
    State(state): State<AppState>,
    Path((slug, program_id)): Path<(String, Uuid)>,
) -> Result<Json<Value>, AppError> {
    assert_program_in_scope(&state.db, &slug, &program_id).await?;
    let res = sqlx::query("DELETE FROM loyalty_programs WHERE id = $1")
        .bind(program_id)
        .execute(&state.db)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Program not found".into()));
    }
    Ok(Json(json!({ "deleted": true })))
}

/// POST /api/v1/directories/:slug/loyalty/programs/:program_id/enroll — enroll a visitor
/// Body: { visitor_account_id }
#[derive(Debug, Deserialize)]
pub struct EnrollInput {
    pub visitor_account_id: Uuid,
}

pub async fn enroll_member(
    State(state): State<AppState>,
    Path((slug, program_id)): Path<(String, Uuid)>,
    Json(body): Json<EnrollInput>,
) -> Result<Json<Value>, AppError> {
    let directory_id = assert_program_in_scope(&state.db, &slug, &program_id).await?;

    let member_id = find_or_create_member(&state.db, &program_id, &body.visitor_account_id).await?;

    // Drill down into CoreSwift CRM (fire-and-forget)
    let db = state.service_db.clone();
    let dir = directory_id;
    let mid = member_id;
    tokio::spawn(async move {
        if let Err(e) = crate::coreswift::push_loyalty_member(&db, dir, mid).await {
            tracing::warn!("[loyalty] CoreSwift drill-down failed on enroll: {e}");
        }
    });

    Ok(Json(json!({ "member_id": member_id })))
}

/// POST /api/v1/directories/:slug/loyalty/programs/:program_id/checkin
/// Body: { visitor_account_id, method }
#[derive(Debug, Deserialize)]
pub struct CheckinInput {
    pub visitor_account_id: Uuid,
    pub method: Option<String>,
}

pub async fn checkin(
    State(state): State<AppState>,
    Path((slug, program_id)): Path<(String, Uuid)>,
    Json(body): Json<CheckinInput>,
) -> Result<Json<Value>, AppError> {
    let directory_id = assert_program_in_scope(&state.db, &slug, &program_id).await?;
    let program = get_program(&state.db, &program_id).await?;

    let member_id = find_or_create_member(&state.db, &program_id, &body.visitor_account_id).await?;

    // daily cap
    let today_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM loyalty_checkins WHERE member_id = $1 AND checked_in_at::date = CURRENT_DATE",
    )
    .bind(member_id)
    .fetch_one(&state.db)
    .await?;

    if today_count >= program.max_checkins_per_day as i64 {
        return Err(AppError::Validation("Daily check-in limit reached".into()));
    }

    let method = body.method.as_deref().unwrap_or("manual_lookup");
    record_checkin(
        &state.db,
        &program_id,
        &member_id,
        program.points_per_checkin,
        method,
    )
    .await?;

    // A check-in is an earn event too, so a `checkin_count` milestone the admin configured pays
    // out the moment the member crosses it — in the same request, not on some later event.
    let milestone_units = award_qualified_milestones(&state.db, &program, &member_id).await?;

    // Drill down into CoreSwift CRM (fire-and-forget)
    let db = state.service_db.clone();
    let dir = directory_id;
    let mid = member_id;
    tokio::spawn(async move {
        if let Err(e) = crate::coreswift::push_loyalty_member(&db, dir, mid).await {
            tracing::warn!("[loyalty] CoreSwift drill-down failed on check-in: {e}");
        }
    });

    // return updated member
    let member: LoyaltyMember = sqlx::query_as::<_, LoyaltyMember>(
        r#"SELECT id, program_id, visitor_account_id, points_balance, lifetime_points, tier_id,
                  current_streak, longest_streak, last_activity_date, birthday, referral_code,
                  total_referrals, qr_code, member_since, last_checkin_at
           FROM loyalty_members WHERE id = $1"#,
    )
    .bind(member_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({
        "member": member,
        "points_awarded": program.points_per_checkin,
        "milestone_units": milestone_units
    })))
}

/// GET /api/v1/directories/:slug/loyalty/members/:visitor_account_id — member summary
pub async fn get_member(
    State(state): State<AppState>,
    Path((slug, visitor_account_id)): Path<(String, Uuid)>,
) -> Result<Json<Value>, AppError> {
    let directory_id = resolve_directory_id(&state.db, &slug).await?;

    // Network-aware: ZaarHub membership is network-wide, so the visitor's membership of the
    // directory's network counts just as much as a city-scoped one.
    let member: Option<LoyaltyMember> = sqlx::query_as::<_, LoyaltyMember>(
        r#"SELECT m.id, m.program_id, m.visitor_account_id, m.points_balance, m.lifetime_points, m.tier_id,
                  m.current_streak, m.longest_streak, m.last_activity_date, m.birthday, m.referral_code,
                  m.total_referrals, m.qr_code, m.member_since, m.last_checkin_at
           FROM loyalty_members m
           JOIN loyalty_programs p ON p.id = m.program_id
           WHERE m.visitor_account_id = $1
             AND (m.network_id = (SELECT network_id FROM directories WHERE id = $2)
                  OR p.directory_id = $2)
           ORDER BY m.member_since DESC LIMIT 1"#,
    )
    .bind(visitor_account_id)
    .bind(directory_id)
    .fetch_optional(&state.db)
    .await?;

    match member {
        Some(m) => Ok(Json(json!({ "member": m }))),
        None => Ok(Json(json!({ "member": null }))),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Counter scan — the server side of the browser scanner (zaarhub.com/scanner).
// POST /api/v1/loyalty/scan
//
// A staff account scans the customer's wallet QR and asks for one of three things:
//   checkin    — award the programme's per-check-in currency (daily-capped)
//   purchase   — credit currency at the programme's admin-set earn rate for the spend
//   redemption — spend currency, refused below the programme's minimum balance and
//                clamped to its redemption cap when the bill is supplied
// Every number comes from the programme the member actually belongs to, so a
// network-wide programme (ZaarHub's) works at any city's counter and a buyer's own
// programme works with their own numbers. Nothing is hardcoded (t_*: B102).
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CounterScanInput {
    pub qr_code: Option<String>,
    pub business_id: Option<String>,
    pub scan_type: Option<String>,
    pub purchase_amount: Option<f64>,
    pub transaction_amount: Option<f64>,
    pub points: Option<i32>,
    pub transaction_id: Option<String>,
    /// The scanner page already sends these two (`frontend/scanner.html`): the receipt's
    /// free-text note and the business's category. Both used to be dropped — the note the
    /// staff typed never reached the ledger.
    pub notes: Option<String>,
    pub business_category: Option<String>,
}

/// Record the scan itself in `loyalty_scans`.
///
/// This table is the ledger the "Verified customer" review badge is computed from
/// (`src/handlers/reviews.rs` counts a member's scans at the business) and it is the scan
/// history the business export lists. Before this a real counter scan left no row here — the
/// points were credited but the scan the customer actually made was invisible, so a genuine
/// customer could never earn the trust badge. `clearinghouse_processed` stays false: this is a
/// native counter scan, not one the clearinghouse settled.
#[allow(clippy::too_many_arguments)]
async fn record_scan(
    pool: &PgPool,
    member_id: &Uuid,
    program_id: &Uuid,
    business_id: &Uuid,
    business_name: &str,
    scan_type: &str,
    points_awarded: i32,
    points_balance: i32,
    transaction_amount: Option<Decimal>,
    transaction_id: Option<&str>,
    business_category: Option<&str>,
    notes: Option<&str>,
) -> Result<(), AppError> {
    sqlx::query(
        r#"INSERT INTO loyalty_scans (id, member_id, program_id, business_id, business_name,
                                      scan_type, points_awarded, points_balance, transaction_amount,
                                      transaction_id, business_category, notes)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)"#,
    )
    .bind(Uuid::new_v4())
    .bind(member_id)
    .bind(program_id)
    .bind(business_id)
    .bind(business_name)
    .bind(scan_type)
    .bind(points_awarded)
    .bind(points_balance)
    .bind(transaction_amount)
    .bind(transaction_id)
    .bind(business_category)
    .bind(notes)
    .execute(pool)
    .await?;
    Ok(())
}

/// POST /api/v1/loyalty/scan
pub async fn counter_scan(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CounterScanInput>,
) -> Result<Json<Value>, AppError> {
    let claims = claims_from_headers(&headers, &state.config.jwt_secret)?;

    let qr = body
        .qr_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::BadRequest("Scan a customer QR code first".into()))?;

    // The wallet QR carries loyalty_members.qr_code; when a member has none the wallet falls
    // back to the member id, so both are accepted.
    let (member_id, program_id, visitor_account_id): (Uuid, Uuid, Uuid) = sqlx::query_as(
        "SELECT id, program_id, visitor_account_id FROM loyalty_members
          WHERE qr_code = $1 OR id::text = $1 LIMIT 1",
    )
    .bind(qr)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Loyalty card not recognised".into()))?;

    // The business the scan belongs to. Never trust the body blindly: an operator may name any
    // business, anyone else may name only one they administer — otherwise fall back to the
    // business resolved from the caller's own account.
    let named = body
        .business_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|s| Uuid::parse_str(s).ok());
    let business_id = match named {
        Some(b) if is_platform_operator(&claims) => b,
        Some(b) if can_admin_business(&state.db, &claims, b).await? => b,
        _ => crate::handlers::b2b::resolve_buyer_business(&state.db, caller_user(&claims)?).await?,
    };

    let (db_business_name, directory_id, db_best_of): (String, Uuid, bool) = sqlx::query_as(
        "SELECT COALESCE(name, 'Business'), directory_id, COALESCE(best_of, false) FROM businesses WHERE id = $1",
    )
    .bind(business_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("business not found".into()))?;

    // The display name is ALWAYS the one on the business row. The page used to send its own
    // (the signed-in account's email prefix, because it never learned the business name), and
    // that string was recorded on every scan — so the customer's scan history, the business
    // export and the review badge all named the wrong business. A caller-supplied label must
    // never overwrite the row the scan is filed under.
    let business_name = db_business_name;

    // The receipt the scanner already collects (frontend/scanner.html generates it and shows
    // it to staff as the transaction id). It used to be discarded, so a resubmitted scan
    // credited the member twice and a receipt could not be traced back to its ledger row.
    let txn = body
        .transaction_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let scan_category = body
        .business_category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let scan_notes = body
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    // Never credit the same receipt twice at one business. The browser hands each scan a fresh
    // id, so this only fires on a genuine resubmission/retry — and it refuses rather than
    // silently double-awarding.
    if let Some(t) = txn {
        let already: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM loyalty_scans WHERE business_id = $1 AND transaction_id = $2 LIMIT 1",
        )
        .bind(business_id)
        .bind(t)
        .fetch_optional(&state.db)
        .await?;
        if already.is_some() {
            return Err(AppError::Conflict(format!(
                "Receipt {t} was already recorded at this business — it is not credited twice."
            )));
        }
    }

    let program = get_program(&state.db, &program_id).await?;

    let member_name: Option<String> =
        sqlx::query_scalar("SELECT name FROM visitor_accounts WHERE id = $1")
            .bind(visitor_account_id)
            .fetch_optional(&state.db)
            .await?
            .flatten();

    let mut resp = match body.scan_type.as_deref().unwrap_or("checkin") {
        "purchase" => {
            let amount = body
                .purchase_amount
                .or(body.transaction_amount)
                .unwrap_or(0.0)
                .max(0.0);
            // A membership level can carry its own reward rate ("currency per $1"). Apply the
            // rate of the level the member holds *before* this purchase, so reaching a level
            // lifts every future purchase. No level (or a rate of 1.0) leaves earnings unchanged.
            let level_multiplier = member_tier(&state.db, &member_id)
                .await?
                .map(|(_, _, m)| m)
                .filter(|m| *m > 0.0)
                .unwrap_or(1.0);
            // 'Best of' umbrella brands earn the programme's configured multiplier on top of the
            // base rate (default 2 = double). A normal business has best_of = false and earns the
            // ordinary earn_rate — the multiplier is never applied and the 10 = $1 path is intact.
            let best_of_multiplier = if db_best_of {
                program.best_of_multiplier.max(1.0)
            } else {
                1.0
            };
            let units = if program.earn_rate > 0.0 {
                (amount * program.earn_rate * level_multiplier * best_of_multiplier).floor() as i32
            } else {
                0
            };
            let description = if db_best_of && best_of_multiplier != 1.0 {
                format!(
                    "Earned {units} {} at {business_name} (Best of ×{best_of_multiplier})",
                    program.currency_name
                )
            } else if level_multiplier != 1.0 {
                format!(
                    "Earned {units} {} at {business_name} (level reward rate ×{level_multiplier})",
                    program.currency_name
                )
            } else {
                format!(
                    "Earned {units} {} at {business_name}",
                    program.currency_name
                )
            };
            let award = credit_visitor_units(
                &state.db,
                &directory_id,
                &visitor_account_id,
                units,
                "purchase",
                &description,
            )
            .await?;
            let (awarded, balance, recorded) = match award {
                Some(a) => (a.units, a.balance_after, true),
                None => (0, 0, false),
            };
            // The scan itself is the ledger row the "Verified customer" badge is computed from:
            // write it so a real counter purchase leaves a trace the review can stand on.
            if recorded {
                record_scan(
                    &state.db,
                    &member_id,
                    &program_id,
                    &business_id,
                    &business_name,
                    "purchase",
                    awarded,
                    balance,
                    Some(Decimal::new((amount * 100.0).round() as i64, 2)),
                    txn,
                    scan_category,
                    scan_notes,
                )
                .await?;
            }
            json!({
                "status": "credited",
                "points_awarded": awarded,
                "points_balance": balance,
                "member_name": member_name,
                "currency_name": program.currency_name,
                "currency_icon": program.currency_icon,
                "message": if program.earn_rate > 0.0 {
                    format!("{awarded} {} credited", program.currency_name)
                } else {
                    "Earning is switched off for this programme".to_string()
                }
            })
        }
        "redemption" | "redeem" => {
            let points = body
                .points
                .or_else(|| body.purchase_amount.map(|v| v.round() as i32))
                .unwrap_or(0);
            if points <= 0 {
                return Err(AppError::BadRequest(
                    "Enter how many units to redeem".into(),
                ));
            }
            let balance: i32 = sqlx::query_scalar(
                "SELECT COALESCE(points_balance, 0) FROM loyalty_members WHERE id = $1",
            )
            .bind(member_id)
            .fetch_one(&state.db)
            .await?;
            if points > balance {
                return Err(AppError::BadRequest(format!(
                    "Not enough {} — balance is {balance}",
                    program.currency_name
                )));
            }
            if program.min_redeem_balance > 0 && balance < program.min_redeem_balance {
                return Err(AppError::BadRequest(format!(
                    "Minimum balance of {} {} (US${:.2}) is required to redeem — current balance is {balance}.",
                    program.min_redeem_balance,
                    program.currency_name,
                    program.min_redeem_balance as f64 / UNITS_PER_DOLLAR
                )));
            }
            let lifetime: i32 = sqlx::query_scalar(
                "SELECT COALESCE(lifetime_points, 0) FROM loyalty_members WHERE id = $1",
            )
            .bind(member_id)
            .fetch_one(&state.db)
            .await?;
            if program.min_lifetime_floor > 0 && lifetime < program.min_lifetime_floor {
                return Err(AppError::BadRequest(format!(
                    "At least {} {} must be earned before redeeming — lifetime earned is {lifetime}.",
                    program.min_lifetime_floor,
                    program.currency_name
                )));
            }
            if let Some(bill) = body.transaction_amount.filter(|b| *b > 0.0) {
                let cap_units = (bill * program.redemption_cap_pct as f64 / 100.0
                    * UNITS_PER_DOLLAR)
                    .floor() as i32;
                if program.redemption_cap_pct < 100 && points > cap_units {
                    return Err(AppError::BadRequest(format!(
                        "This bill allows at most {cap_units} {} ({}% of US${bill:.2})",
                        program.currency_name, program.redemption_cap_pct
                    )));
                }
            }
            let mut tx = state.db.begin().await?;
            let new_balance: i32 = sqlx::query_scalar(
                "UPDATE loyalty_members SET points_balance = points_balance - $1,
                        last_activity_date = NOW()
                  WHERE id = $2 RETURNING points_balance",
            )
            .bind(points)
            .bind(member_id)
            .fetch_one(&mut *tx)
            .await?;
            sqlx::query(
                "INSERT INTO loyalty_activity (id, member_id, activity_type, description, points_earned)
                 VALUES ($1, $2, 'redemption', $3, $4)",
            )
            .bind(Uuid::new_v4())
            .bind(member_id)
            .bind(format!(
                "Redeemed {points} {} at {business_name}",
                program.currency_name
            ))
            .bind(-i64::from(points))
            .execute(&mut *tx)
            .await?;
            // The scan-ledger row for this redemption, written in the SAME transaction as the
            // debit so the record and the balance can never disagree.
            sqlx::query(
                r#"INSERT INTO loyalty_scans (id, member_id, program_id, business_id, business_name,
                                              scan_type, points_awarded, points_balance, transaction_amount,
                                              transaction_id, business_category, notes)
                   VALUES ($1, $2, $3, $4, $5, 'redemption', $6, $7, $8, $9, $10, $11)"#,
            )
            .bind(Uuid::new_v4())
            .bind(member_id)
            .bind(program_id)
            .bind(business_id)
            .bind(&business_name)
            .bind(-points)
            .bind(new_balance)
            .bind(body.transaction_amount.map(|v| Decimal::new((v * 100.0).round() as i64, 2)))
            .bind(txn)
            .bind(scan_category)
            .bind(scan_notes)
            .execute(&mut *tx)
            .await?;
            tx.commit().await?;
            json!({
                "status": "redeemed",
                "points_awarded": -points,
                "points_redeemed": points,
                "points_balance": new_balance,
                "member_name": member_name,
                "currency_name": program.currency_name,
                "currency_icon": program.currency_icon,
                "message": format!("{points} {} redeemed", program.currency_name)
            })
        }
        _ => {
            let today_count: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM loyalty_checkins WHERE member_id = $1 AND checked_in_at::date = CURRENT_DATE",
            )
            .bind(member_id)
            .fetch_one(&state.db)
            .await?;
            if today_count >= program.max_checkins_per_day as i64 {
                return Err(AppError::Validation("Daily check-in limit reached".into()));
            }
            record_checkin(
                &state.db,
                &program_id,
                &member_id,
                program.points_per_checkin,
                "counter_scan",
            )
            .await?;
            let milestone_units =
                award_qualified_milestones(&state.db, &program, &member_id).await?;
            let awarded = program
                .points_per_checkin
                .saturating_add(i32::try_from(milestone_units).unwrap_or(0));
            let balance: i32 = sqlx::query_scalar(
                "SELECT COALESCE(points_balance, 0) FROM loyalty_members WHERE id = $1",
            )
            .bind(member_id)
            .fetch_one(&state.db)
            .await?;
            // Record the check-in scan in the ledger (see `record_scan`).
            record_scan(
                &state.db,
                &member_id,
                &program_id,
                &business_id,
                &business_name,
                "checkin",
                awarded,
                balance,
                None,
                txn,
                scan_category,
                scan_notes,
            )
            .await?;
            json!({
                "status": "checked_in",
                "points_awarded": awarded,
                "points_balance": balance,
                "member_name": member_name,
                "currency_name": program.currency_name,
                "currency_icon": program.currency_icon,
                "message": format!("Checked in — +{} {}", program.points_per_checkin, program.currency_name)
            })
        }
    };

    // Tell the caller the member's REAL tier after this transaction — the earn above set it.
    // When the member holds none the fields are simply absent, so the scanner shows a plain
    // "Member" badge: it must never invent a level (it used to default to "Silver" for every
    // customer, whatever the programme's tiers actually said).
    if let Some((name, color, _multiplier)) = member_tier(&state.db, &member_id).await? {
        resp["member_tier"] = json!(name);
        resp["member_tier_color"] = json!(color);
    }
    // Echo the receipt back so the scanner's own transaction id can be confirmed/stored.
    if let Some(t) = txn {
        resp["transaction_id"] = json!(t);
    }
    Ok(Json(resp))
}

// ─────────────────────────────────────────────────────────────────────────────
// Tiers, rewards, milestones (native — directory-scoped)
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct LoyaltyTier {
    pub id: Uuid,
    pub loyalty_program_id: Uuid,
    pub name: String,
    pub min_points: i64,
    pub color: String,
    pub perks: Option<Value>,
    pub multiplier: f64,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct LoyaltyRewardTier {
    pub id: Uuid,
    pub program_id: Uuid,
    pub name: String,
    pub points_required: i32,
    pub requires_approval: bool,
    #[sqlx(rename = "reward_tag")]
    pub reward_tag: String,
    pub marketing_boost: Option<Value>,
    pub sort_order: i32,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct LoyaltyMilestone {
    pub id: Uuid,
    pub loyalty_program_id: Uuid,
    pub name: String,
    pub trigger_type: String,
    pub trigger_value: i64,
    pub bonus_points: i64,
    pub bonus_reward_id: Option<Uuid>,
    pub once_per_member: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Deserialize)]
pub struct TierInput {
    pub name: String,
    pub min_points: Option<i64>,
    pub color: Option<String>,
    pub perks: Option<Value>,
    pub multiplier: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct RewardTierInput {
    pub name: String,
    pub points_required: i32,
    pub requires_approval: Option<bool>,
    pub reward_tag: String,
    pub marketing_boost: Option<Value>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct RewardEarnInput {
    pub member_id: Uuid,
    pub tier_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct RewardApproveInput {
    pub approved: bool,
}

#[derive(Debug, Deserialize)]
pub struct MilestoneInput {
    pub name: String,
    pub trigger_type: String,
    pub trigger_value: i64,
    pub bonus_points: i64,
    pub bonus_reward_id: Option<Uuid>,
    pub once_per_member: Option<bool>,
}

async fn owned_program_id(pool: &PgPool, slug: &str, program_id: &Uuid) -> Result<Uuid, AppError> {
    assert_program_in_scope(pool, slug, program_id).await
}

// ── Tiers ──

pub async fn list_tiers(
    State(state): State<AppState>,
    Path((slug, program_id)): Path<(String, Uuid)>,
) -> Result<Json<Value>, AppError> {
    owned_program_id(&state.db, &slug, &program_id).await?;
    let tiers: Vec<LoyaltyTier> = sqlx::query_as(
        "SELECT id, loyalty_program_id, name, min_points, color, perks, multiplier::float8 AS multiplier, created_at
         FROM loyalty_tiers WHERE loyalty_program_id = $1 ORDER BY min_points ASC",
    )
    .bind(program_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(json!({ "tiers": tiers })))
}

pub async fn create_tier(
    State(state): State<AppState>,
    Path((slug, program_id)): Path<(String, Uuid)>,
    Json(body): Json<TierInput>,
) -> Result<Json<Value>, AppError> {
    owned_program_id(&state.db, &slug, &program_id).await?;
    if body.name.trim().is_empty() {
        return Err(AppError::Validation("Tier name is required".into()));
    }
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO loyalty_tiers (id, loyalty_program_id, name, min_points, color, perks, multiplier)
         VALUES ($1,$2,$3,$4,$5,$6,$7)",
    )
    .bind(id)
    .bind(program_id)
    .bind(&body.name)
    .bind(body.min_points.unwrap_or(0))
    .bind(body.color.as_deref().unwrap_or("#6B7280"))
    .bind(body.perks.unwrap_or_else(|| json!([])))
    .bind(body.multiplier.unwrap_or(1.0))
    .execute(&state.db)
    .await?;

    let tier: LoyaltyTier = sqlx::query_as(
        "SELECT id, loyalty_program_id, name, min_points, color, perks, multiplier::float8 AS multiplier, created_at
         FROM loyalty_tiers WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(json!({ "tier": tier })))
}

/// PUT /directories/:slug/loyalty/programs/:program_id/tiers/:tier_id — edit a membership level.
/// Only `name` is required; every other field is optional and an omitted one keeps its stored value
/// (COALESCE), so a level can be re-thresholded or recoloured without deleting and re-creating it —
/// which would orphan the `tier_id` every member sitting on that level already carries.
pub async fn update_tier(
    State(state): State<AppState>,
    Path((slug, program_id, tier_id)): Path<(String, Uuid, Uuid)>,
    Json(body): Json<TierInput>,
) -> Result<Json<Value>, AppError> {
    owned_program_id(&state.db, &slug, &program_id).await?;
    if body.name.trim().is_empty() {
        return Err(AppError::Validation("Tier name is required".into()));
    }
    let res = sqlx::query(
        "UPDATE loyalty_tiers SET
            name = $3,
            min_points = COALESCE($4, min_points),
            color = COALESCE($5, color),
            perks = COALESCE($6, perks),
            multiplier = COALESCE($7::numeric, multiplier)
         WHERE id = $1 AND loyalty_program_id = $2",
    )
    .bind(tier_id)
    .bind(program_id)
    .bind(&body.name)
    .bind(body.min_points)
    .bind(body.color.as_deref())
    .bind(body.perks)
    .bind(body.multiplier)
    .execute(&state.db)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Tier not found".into()));
    }

    let tier: LoyaltyTier = sqlx::query_as(
        "SELECT id, loyalty_program_id, name, min_points, color, perks, multiplier::float8 AS multiplier, created_at
         FROM loyalty_tiers WHERE id = $1",
    )
    .bind(tier_id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(json!({ "tier": tier })))
}

pub async fn delete_tier(
    State(state): State<AppState>,
    Path((slug, program_id, tier_id)): Path<(String, Uuid, Uuid)>,
) -> Result<Json<Value>, AppError> {
    owned_program_id(&state.db, &slug, &program_id).await?;
    let res = sqlx::query("DELETE FROM loyalty_tiers WHERE id = $1 AND loyalty_program_id = $2")
        .bind(tier_id)
        .bind(program_id)
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "deleted": res.rows_affected() > 0 })))
}

// ── Rewards ──

pub async fn list_rewards(
    State(state): State<AppState>,
    Path((slug, program_id)): Path<(String, Uuid)>,
) -> Result<Json<Value>, AppError> {
    owned_program_id(&state.db, &slug, &program_id).await?;
    let rewards: Vec<LoyaltyRewardTier> = sqlx::query_as(
        "SELECT id, program_id, name, points_required, requires_approval, reward_tag, marketing_boost, sort_order
         FROM loyalty_reward_tiers WHERE program_id = $1 ORDER BY sort_order ASC, points_required ASC",
    )
    .bind(program_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(json!({ "rewards": rewards })))
}

pub async fn create_reward(
    State(state): State<AppState>,
    Path((slug, program_id)): Path<(String, Uuid)>,
    Json(body): Json<RewardTierInput>,
) -> Result<Json<Value>, AppError> {
    owned_program_id(&state.db, &slug, &program_id).await?;
    if body.name.trim().is_empty() || body.reward_tag.trim().is_empty() {
        return Err(AppError::Validation(
            "Reward name and tag are required".into(),
        ));
    }
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO loyalty_reward_tiers (id, program_id, name, points_required, requires_approval, reward_tag, marketing_boost, sort_order)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8)",
    )
    .bind(id)
    .bind(program_id)
    .bind(&body.name)
    .bind(body.points_required)
    .bind(body.requires_approval.unwrap_or(false))
    .bind(&body.reward_tag)
    .bind(body.marketing_boost)
    .bind(body.sort_order.unwrap_or(0))
    .execute(&state.db)
    .await?;

    let reward: LoyaltyRewardTier = sqlx::query_as(
        "SELECT id, program_id, name, points_required, requires_approval, reward_tag, marketing_boost, sort_order
         FROM loyalty_reward_tiers WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(json!({ "reward": reward })))
}

pub async fn delete_reward(
    State(state): State<AppState>,
    Path((slug, program_id, reward_id)): Path<(String, Uuid, Uuid)>,
) -> Result<Json<Value>, AppError> {
    owned_program_id(&state.db, &slug, &program_id).await?;
    let res = sqlx::query("DELETE FROM loyalty_reward_tiers WHERE id = $1 AND program_id = $2")
        .bind(reward_id)
        .bind(program_id)
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "deleted": res.rows_affected() > 0 })))
}

/// Member claims a reward (spends points). Creates an earned record; auto-approves if not requires_approval.
pub async fn earn_reward(
    State(state): State<AppState>,
    Path((slug, program_id)): Path<(String, Uuid)>,
    Json(body): Json<RewardEarnInput>,
) -> Result<Json<Value>, AppError> {
    owned_program_id(&state.db, &slug, &program_id).await?;

    let reward: LoyaltyRewardTier = sqlx::query_as(
        "SELECT id, program_id, name, points_required, requires_approval, reward_tag, marketing_boost, sort_order
         FROM loyalty_reward_tiers WHERE id = $1 AND program_id = $2",
    )
    .bind(body.tier_id)
    .bind(program_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Reward not found in this program".into()))?;

    // Verify member belongs to this program + has enough points
    let member_bal: Option<(Uuid, i32)> = sqlx::query_as(
        "SELECT id, points_balance FROM loyalty_members WHERE id = $1 AND program_id = $2",
    )
    .bind(body.member_id)
    .bind(program_id)
    .fetch_optional(&state.db)
    .await?;
    let (member_id, balance) =
        member_bal.ok_or_else(|| AppError::NotFound("Member not found in this program".into()))?;

    if balance < reward.points_required {
        return Err(AppError::Validation("Insufficient points".into()));
    }

    // Deduct points + record earned
    sqlx::query("UPDATE loyalty_members SET points_balance = points_balance - $1 WHERE id = $2")
        .bind(reward.points_required)
        .bind(member_id)
        .execute(&state.db)
        .await?;

    let earned_id = Uuid::new_v4();
    let status = if reward.requires_approval {
        "pending"
    } else {
        "approved"
    };
    sqlx::query(
        "INSERT INTO loyalty_rewards_earned (id, member_id, tier_id, status) VALUES ($1,$2,$3,$4)",
    )
    .bind(earned_id)
    .bind(member_id)
    .bind(reward.id)
    .bind(status)
    .execute(&state.db)
    .await?;

    Ok(Json(
        json!({ "earned": { "id": earned_id, "reward": reward.name, "status": status, "points_spent": reward.points_required } }),
    ))
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct EarnedRewardView {
    pub id: Uuid,
    pub member_id: Uuid,
    pub tier_id: Option<Uuid>,
    pub status: String,
    pub earned_at: chrono::DateTime<chrono::Utc>,
    pub reward_name: Option<String>,
}

pub async fn list_earned(
    State(state): State<AppState>,
    Path((slug, member_id)): Path<(String, Uuid)>,
) -> Result<Json<Value>, AppError> {
    resolve_directory_id(&state.db, &slug).await?;
    let earned: Vec<EarnedRewardView> = sqlx::query_as(
        "SELECT e.id, e.member_id, e.tier_id, e.status, e.earned_at, r.name AS reward_name
         FROM loyalty_rewards_earned e
         LEFT JOIN loyalty_reward_tiers r ON r.id = e.tier_id
         WHERE e.member_id = $1 ORDER BY e.earned_at DESC",
    )
    .bind(member_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(json!({ "earned": earned })))
}

pub async fn approve_reward(
    State(state): State<AppState>,
    Path((slug, earned_id)): Path<(String, Uuid)>,
    Json(body): Json<RewardApproveInput>,
) -> Result<Json<Value>, AppError> {
    resolve_directory_id(&state.db, &slug).await?;
    let status = if body.approved {
        "approved"
    } else {
        "rejected"
    };
    sqlx::query(
        "UPDATE loyalty_rewards_earned SET status = $1, approved_by = NULL, fulfilled_at = CASE WHEN $1 = 'approved' THEN now() ELSE fulfilled_at END WHERE id = $2",
    )
    .bind(status)
    .bind(earned_id)
    .execute(&state.db)
    .await?;
    Ok(Json(json!({ "status": status })))
}

// ── Milestones ──

pub async fn list_milestones(
    State(state): State<AppState>,
    Path((slug, program_id)): Path<(String, Uuid)>,
) -> Result<Json<Value>, AppError> {
    owned_program_id(&state.db, &slug, &program_id).await?;
    let milestones: Vec<LoyaltyMilestone> = sqlx::query_as(
        "SELECT id, loyalty_program_id, name, trigger_type, trigger_value, bonus_points, bonus_reward_id, once_per_member, created_at
         FROM loyalty_milestones WHERE loyalty_program_id = $1 ORDER BY trigger_value ASC",
    )
    .bind(program_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(json!({ "milestones": milestones })))
}

pub async fn create_milestone(
    State(state): State<AppState>,
    Path((slug, program_id)): Path<(String, Uuid)>,
    Json(body): Json<MilestoneInput>,
) -> Result<Json<Value>, AppError> {
    owned_program_id(&state.db, &slug, &program_id).await?;
    if body.name.trim().is_empty() || body.trigger_type.trim().is_empty() {
        return Err(AppError::Validation(
            "Milestone name and trigger_type are required".into(),
        ));
    }
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO loyalty_milestones (id, loyalty_program_id, name, trigger_type, trigger_value, bonus_points, bonus_reward_id, once_per_member)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8)",
    )
    .bind(id)
    .bind(program_id)
    .bind(&body.name)
    .bind(&body.trigger_type)
    .bind(body.trigger_value)
    .bind(body.bonus_points)
    .bind(body.bonus_reward_id)
    .bind(body.once_per_member.unwrap_or(true))
    .execute(&state.db)
    .await?;

    let milestone: LoyaltyMilestone = sqlx::query_as(
        "SELECT id, loyalty_program_id, name, trigger_type, trigger_value, bonus_points, bonus_reward_id, once_per_member, created_at
         FROM loyalty_milestones WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(json!({ "milestone": milestone })))
}

/// DELETE /api/v1/directories/:slug/loyalty/programs/:program_id/milestones/:milestone_id
///
/// Removing a milestone cannot un-earn a bonus a member already collected (the completion rows
/// cascade away with it, but the currency stays), so the caller confirms first.
pub async fn delete_milestone(
    State(state): State<AppState>,
    Path((slug, program_id, milestone_id)): Path<(String, Uuid, Uuid)>,
) -> Result<Json<Value>, AppError> {
    owned_program_id(&state.db, &slug, &program_id).await?;
    let res =
        sqlx::query("DELETE FROM loyalty_milestones WHERE id = $1 AND loyalty_program_id = $2")
            .bind(milestone_id)
            .bind(program_id)
            .execute(&state.db)
            .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("milestone not found".into()));
    }
    Ok(Json(json!({ "deleted": true })))
}

// ─────────────────────────────────────────────────────────────────────────────
// Signup reward settings (card B49) — operator-guarded admin half
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct SignupRewardSettingsQuery {
    pub directory_id: Option<Uuid>,
}

/// GET /api/v1/admin/signup-reward-settings?directory_id= — the per-directory signup awards.
pub async fn get_signup_reward_settings(
    State(s): State<AppState>,
    Query(q): Query<SignupRewardSettingsQuery>,
) -> Result<Json<Value>, AppError> {
    let rewards = signup_reward_amounts(&s.db, q.directory_id).await;
    Ok(Json(json!({
        "directory_id": q.directory_id,
        "defaults": default_signup_rewards(),
        "rewards": rewards,
    })))
}

#[derive(Debug, Deserialize)]
pub struct SaveSignupRewardsRequest {
    pub directory_id: Uuid,
    /// Currency units credited when a CUSTOMER registers. 0 = off.
    pub visitor: Option<i64>,
    /// Currency units credited when a SUPPLIER registers (POST /b2b/register). 0 = off.
    pub supplier: Option<i64>,
    /// Currency units credited when a BUSINESS OWNER claims a listing and the login is minted. 0 = off.
    pub business: Option<i64>,
}

/// PUT /api/v1/admin/signup-reward-settings — per-directory signup award amounts.
/// Zero (or an omitted field) means that signup path awards nothing. Nothing here is
/// hardcoded: the admin sets the rule and every signup path fires it.
pub async fn put_signup_reward_settings(
    State(s): State<AppState>,
    Json(b): Json<SaveSignupRewardsRequest>,
) -> Result<Json<Value>, AppError> {
    let mut rewards = signup_reward_amounts(&s.db, Some(b.directory_id)).await;
    if let Some(obj) = rewards.as_object_mut() {
        let mut set = |k: &str, v: Option<i64>| {
            if let Some(n) = v {
                obj.insert(k.to_string(), json!(n.max(0)));
            }
        };
        set("visitor", b.visitor);
        set("supplier", b.supplier);
        set("business", b.business);
    }

    sqlx::query(
        "UPDATE directories SET zaarhub_config = \
         COALESCE(zaarhub_config, '{}'::jsonb) || \
         jsonb_build_object('signup_rewards', $2::jsonb) WHERE id = $1",
    )
    .bind(b.directory_id)
    .bind(rewards.to_string())
    .execute(&s.db)
    .await?;

    Ok(Json(json!({
        "saved": true,
        "directory_id": b.directory_id,
        "rewards": rewards,
    })))
}
