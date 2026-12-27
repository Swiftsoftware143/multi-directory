//! Daily puzzles (ZaarHub mobile app add-on) — server side.
//!
//! Seven routes under `/api/v1/games/*`, behind the visitor auth the app already uses. A signed-in
//! neighbor is a `visitor_accounts` bearer token; an anonymous neighbor carries a `guest_id` (a
//! random UUID the phone keeps, acting as the password for their streak — body only, never a URL
//! or a log).
//!
//! Points go into the existing ZaarCash ledger (`loy_ledger` / `loy_wallets`); the game tables
//! (`game_points` etc.) enforce one-scored-try-per-day, idempotent event keys and the daily/monthly
//! cap. The point/streak/hint/answer rules live in `crate::games_rules` (ported from the add-on
//! pack's `server/rust/src/lib.rs`, tested against the app's shared vectors).

use crate::error::{ApiResult, AppError};
use crate::games_rules::{
    bonus_open, fastest, grant, hint as rule_hint, is_solved, rank_time, Grant, Streak,
    HINT_SECONDS, MAX_FREEZES, RATES, STREAK_BADGES,
};
use crate::handlers::tenant_scope::{
    assert_directory_admin_by_slug, claims_from_headers, directory_id_by_slug, wallet_directory_key,
};
use crate::handlers::visitors::{extract_visitor_id_for_play, extract_visitor_id_optional};
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Utc};
use chrono_tz::America::New_York;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

// ── Launch control ────────────────────────────────────────────────────────────
// The daily games a directory runs are admin-controlled (per-directory, from the
// console "Games" panel — table `game_directory_config`). The `bonus` game is NOT
// a toggle: it is always appended by the handler and locked unless the 7-day
// streak opens it. The canonical display order of the DAILY games is fixed here;
// an admin choosing "all three" gets causeway, palms, blocks in that order.
const DAILY_GAMES: &[&str] = &["causeway", "palms", "blocks"];
const MAX_HINTS: i32 = 60;

/// The daily games enabled for a directory, in canonical order. An empty/absent config row
/// falls back to the launch default (causeway only), matching David's launch decision.
async fn enabled_daily_games(db: &PgPool, directory_id: Uuid) -> Result<Vec<String>, AppError> {
    let stored: Option<Vec<String>> = sqlx::query_scalar(
        "SELECT enabled_games FROM game_directory_config WHERE directory_id = $1",
    )
    .bind(directory_id)
    .fetch_optional(db)
    .await?;

    let list = stored.unwrap_or_else(|| vec!["causeway".to_string()]);
    // Only known daily game ids, in the canonical order, deduped. Never empty.
    let mut out: Vec<String> = DAILY_GAMES
        .iter()
        .filter(|g| list.iter().any(|s| s == **g))
        .map(|s| s.to_string())
        .collect();
    if out.is_empty() {
        out.push("causeway".to_string());
    }
    Ok(out)
}

// ── Time (days roll at midnight America/New_York) ─────────────────────────────

fn now_ny() -> DateTime<chrono_tz::Tz> {
    Utc::now().with_timezone(&New_York)
}

/// (today's Florida date, its day number since 1970-01-01).
fn today_ny() -> (NaiveDate, i64) {
    let date = now_ny().date_naive();
    (date, day_number(date))
}

fn day_number(date: NaiveDate) -> i64 {
    (date - NaiveDate::from_ymd_opt(1970, 1, 1).expect("epoch")).num_days()
}

fn date_from_day(day: i64) -> NaiveDate {
    NaiveDate::from_ymd_opt(1970, 1, 1).expect("epoch") + Duration::days(day)
}

/// The next midnight in Florida, as an ISO 8601 UTC instant (the app's `next_at`).
fn next_midnight_utc(date: NaiveDate) -> String {
    let tomorrow = date + Duration::days(1);
    let local = New_York
        .with_ymd_and_hms(tomorrow.year(), tomorrow.month(), tomorrow.day(), 0, 0, 0)
        .single()
        .expect("valid midnight");
    local.with_timezone(&Utc).to_rfc3339()
}

// ── Player ────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, sqlx::FromRow)]
struct Player {
    id: Uuid,
    visitor_id: Option<Uuid>,
    streak_days: i32,
    streak_best: i32,
    streak_last: Option<NaiveDate>,
    freezes: i32,
    welcomed: bool,
    on_board: bool,
}

impl Player {
    fn as_streak(&self) -> Streak {
        Streak {
            days: self.streak_days as u32,
            best: self.streak_best as u32,
            last: self.streak_last.map(day_number),
            freezes: self.freezes as u32,
        }
    }
    fn is_guest(&self) -> bool {
        self.visitor_id.is_none()
    }
}

const PLAYER_COLS: &str =
    "id, visitor_id, guest_id, streak_days, streak_best, streak_last, freezes, welcomed, on_board";

async fn fetch_player(
    db: &PgPool,
    visitor_id: Option<Uuid>,
    guest_id: Option<Uuid>,
) -> Result<Option<Player>, AppError> {
    let row = if let Some(v) = visitor_id {
        sqlx::query_as::<_, Player>(&format!(
            "SELECT {PLAYER_COLS} FROM game_players WHERE visitor_id = $1"
        ))
        .bind(v)
        .fetch_optional(db)
        .await?
    } else if let Some(g) = guest_id {
        sqlx::query_as::<_, Player>(&format!(
            "SELECT {PLAYER_COLS} FROM game_players WHERE guest_id = $1"
        ))
        .bind(g)
        .fetch_optional(db)
        .await?
    } else {
        return Ok(None);
    };
    Ok(row)
}

/// Find-or-create, handling the concurrent-create race with the unique visitor_id/guest_id.
async fn find_or_create_player(
    db: &PgPool,
    visitor_id: Option<Uuid>,
    guest_id: Option<Uuid>,
) -> Result<Player, AppError> {
    if let Some(p) = fetch_player(db, visitor_id, guest_id).await? {
        return Ok(p);
    }
    let created = if visitor_id.is_some() {
        sqlx::query_as::<_, Player>(&format!(
            "INSERT INTO game_players (visitor_id, guest_id) VALUES ($1, NULL) \
             ON CONFLICT (visitor_id) DO NOTHING RETURNING {PLAYER_COLS}"
        ))
        .bind(visitor_id)
        .fetch_optional(db)
        .await?
    } else {
        sqlx::query_as::<_, Player>(&format!(
            "INSERT INTO game_players (visitor_id, guest_id) VALUES (NULL, $1) \
             ON CONFLICT (guest_id) DO NOTHING RETURNING {PLAYER_COLS}"
        ))
        .bind(guest_id)
        .fetch_optional(db)
        .await?
    };
    match created {
        Some(p) => Ok(p),
        None => fetch_player(db, visitor_id, guest_id)
            .await?
            .ok_or_else(|| AppError::Internal("could not create game player".into())),
    }
}

fn guest_id_of(raw: &Option<String>) -> Result<Option<Uuid>, AppError> {
    match raw.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(s) => Uuid::parse_str(s)
            .map(Some)
            .map_err(|_| AppError::BadRequest("guest_id is not a valid id".into())),
    }
}

fn identity(visitor_id: Option<Uuid>, guest_id: Option<Uuid>) -> Result<(), AppError> {
    if visitor_id.is_none() && guest_id.is_none() {
        return Err(AppError::BadRequest(
            "guest_id is required when you are not signed in".into(),
        ));
    }
    Ok(())
}

async fn lock_player(conn: &mut sqlx::PgConnection, id: Uuid) -> Result<Player, AppError> {
    sqlx::query_as::<_, Player>(&format!(
        "SELECT {PLAYER_COLS} FROM game_players WHERE id = $1 FOR UPDATE"
    ))
    .bind(id)
    .fetch_one(&mut *conn)
    .await
    .map_err(AppError::Database)
}

// ── ZaarCash ledger (points go into the existing ledger) ─────────────────────

async fn write_ledger(
    conn: &mut sqlx::PgConnection,
    visitor_account_id: Uuid,
    directory_id: Uuid,
    event_key: &str,
    amount: i32,
) -> Result<Uuid, AppError> {
    // The wallet key follows the network's balance scope: network-wide (directory_id NULL) or
    // per-directory (directory_id = this city). The ledger row still carries directory_id so
    // per-city reporting works in either mode (t_4e5a4558 + t_4e5a4558/scope).
    let wkey = wallet_directory_key(&mut *conn, directory_id).await?;
    sqlx::query(
        "INSERT INTO loy_wallets (user_id, pool, directory_id) VALUES ($1, 'network', $2) ON CONFLICT DO NOTHING",
    )
    .bind(visitor_account_id)
    .bind(wkey)
    .execute(&mut *conn)
    .await?;
    let ledger_id: Uuid = sqlx::query_scalar(
        "INSERT INTO loy_ledger (directory_id, user_id, pool, kind, points, ref, note) \
         VALUES ($1, $2, 'network', 'bonus', $3, $4, 'daily puzzle') RETURNING id",
    )
    .bind(directory_id)
    .bind(visitor_account_id)
    .bind(amount)
    .bind(event_key)
    .fetch_one(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE loy_wallets SET balance = balance + $2, last_activity = now() \
         WHERE user_id = $1 AND pool = 'network' AND directory_id IS NOT DISTINCT FROM $3",
    )
    .bind(visitor_account_id)
    .bind(amount)
    .bind(wkey)
    .execute(&mut *conn)
    .await?;
    Ok(ledger_id)
}

/// Record one paid event (idempotent by `(player_id, event_key)`). Signed-in players get a real
/// ledger row + wallet credit; a guest's points wait (`ledger_id` stays NULL).
#[allow(clippy::too_many_arguments)]
async fn pay_event(
    conn: &mut sqlx::PgConnection,
    player_id: Uuid,
    visitor_account_id: Option<Uuid>,
    directory_id: Option<Uuid>,
    event_key: &str,
    day: NaiveDate,
    amount: u32,
    is_bonus: bool,
) -> Result<(), AppError> {
    if amount == 0 {
        return Ok(());
    }
    let inserted = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO game_points (player_id, event_key, day, amount, is_bonus, ledger_id) \
         VALUES ($1, $2, $3, $4, $5, NULL) \
         ON CONFLICT (player_id, event_key) DO NOTHING RETURNING player_id",
    )
    .bind(player_id)
    .bind(event_key)
    .bind(day)
    .bind(amount as i32)
    .bind(is_bonus)
    .fetch_optional(&mut *conn)
    .await?;
    if inserted.is_none() {
        return Ok(()); // already paid
    }
    if let (Some(vid), Some(did)) = (visitor_account_id, directory_id) {
        let ledger_id = write_ledger(conn, vid, did, event_key, amount as i32).await?;
        sqlx::query(
            "UPDATE game_points SET ledger_id = $3 WHERE player_id = $1 AND event_key = $2",
        )
        .bind(player_id)
        .bind(event_key)
        .bind(ledger_id.to_string())
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

async fn day_total(db: &PgPool, player_id: Uuid, day: NaiveDate) -> Result<u32, AppError> {
    let n: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount),0) FROM game_points WHERE player_id = $1 AND day = $2 AND is_bonus = false",
    )
    .bind(player_id)
    .bind(day)
    .fetch_one(db)
    .await?;
    Ok(n as u32)
}

async fn day_total_tx(
    conn: &mut sqlx::PgConnection,
    player_id: Uuid,
    day: NaiveDate,
) -> Result<u32, AppError> {
    let n: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount),0) FROM game_points WHERE player_id = $1 AND day = $2 AND is_bonus = false",
    )
    .bind(player_id)
    .bind(day)
    .fetch_one(&mut *conn)
    .await?;
    Ok(n as u32)
}

fn month_bounds(day: NaiveDate) -> (NaiveDate, NaiveDate) {
    let start = NaiveDate::from_ymd_opt(day.year(), day.month(), 1).expect("month start");
    let (ny, nm) = if day.month() == 12 {
        (day.year() + 1, 1)
    } else {
        (day.year(), day.month() + 1)
    };
    let end = NaiveDate::from_ymd_opt(ny, nm, 1).expect("next month start");
    (start, end)
}

async fn month_total(db: &PgPool, player_id: Uuid, day: NaiveDate) -> Result<u32, AppError> {
    let (start, end) = month_bounds(day);
    let n: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount),0) FROM game_points WHERE player_id = $1 AND day >= $2 AND day < $3",
    )
    .bind(player_id)
    .bind(start)
    .bind(end)
    .fetch_one(db)
    .await?;
    Ok(n as u32)
}

async fn month_total_tx(
    conn: &mut sqlx::PgConnection,
    player_id: Uuid,
    day: NaiveDate,
) -> Result<u32, AppError> {
    let (start, end) = month_bounds(day);
    let n: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount),0) FROM game_points WHERE player_id = $1 AND day >= $2 AND day < $3",
    )
    .bind(player_id)
    .bind(start)
    .bind(end)
    .fetch_one(&mut *conn)
    .await?;
    Ok(n as u32)
}

async fn played_on(db: &PgPool, player_id: Uuid, day: NaiveDate) -> Result<bool, AppError> {
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM game_attempts WHERE player_id = $1 AND puzzle_date = $2 AND finished_at IS NOT NULL",
    )
    .bind(player_id)
    .bind(day)
    .fetch_one(db)
    .await?;
    Ok(n > 0)
}

async fn wallet_balance_tx(
    conn: &mut sqlx::PgConnection,
    visitor_account_id: Uuid,
    directory_id: Uuid,
) -> Result<i32, AppError> {
    let wkey = wallet_directory_key(&mut *conn, directory_id).await?;
    let n: i32 = sqlx::query_scalar(
        "SELECT COALESCE((SELECT balance FROM loy_wallets WHERE user_id = $1 AND pool = 'network' AND directory_id IS NOT DISTINCT FROM $2), 0)",
    )
    .bind(visitor_account_id)
    .bind(wkey)
    .fetch_one(&mut *conn)
    .await?;
    Ok(n)
}

// ── Streak / week view ────────────────────────────────────────────────────────

async fn week_marks(
    db: &PgPool,
    player_id: Uuid,
    today: NaiveDate,
) -> Result<Vec<Value>, AppError> {
    let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    let sunday = monday + Duration::days(6);

    let played: Vec<NaiveDate> = sqlx::query_scalar(
        "SELECT puzzle_date FROM game_attempts WHERE player_id = $1 AND puzzle_date BETWEEN $2 AND $3 AND finished_at IS NOT NULL",
    )
    .bind(player_id)
    .bind(monday)
    .bind(sunday)
    .fetch_all(db)
    .await?;
    let frozen: Vec<NaiveDate> = sqlx::query_scalar(
        "SELECT day FROM game_frozen_days WHERE player_id = $1 AND day BETWEEN $2 AND $3",
    )
    .bind(player_id)
    .bind(monday)
    .bind(sunday)
    .fetch_all(db)
    .await?;

    let mut out = Vec::with_capacity(7);
    for i in 0..7 {
        let d = monday + Duration::days(i);
        let mark = if d > today {
            "ahead"
        } else if d == today {
            if played.contains(&d) {
                "played"
            } else {
                "today"
            }
        } else if played.contains(&d) {
            "played"
        } else if frozen.contains(&d) {
            "frozen"
        } else {
            "missed"
        };
        out.push(json!({ "date": d.to_string(), "mark": mark }));
    }
    Ok(out)
}

fn display_name(name: Option<&str>) -> String {
    let name = name.map(str::trim).unwrap_or("");
    if name.is_empty() {
        return "A neighbor".to_string();
    }
    let parts: Vec<&str> = name.split_whitespace().collect();
    if parts.len() < 2 {
        return name.to_string();
    }
    let last = parts[parts.len() - 1];
    let initial = last.chars().next().unwrap_or('?');
    format!("{} {initial}.", parts[0])
}

fn clock(seconds: i64) -> String {
    let s = seconds.max(0);
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let tail = s % 60;
    if h > 0 {
        format!("{h}:{m:02}:{tail:02}")
    } else {
        format!("{m}:{tail:02}")
    }
}

// ── Sponsor ───────────────────────────────────────────────────────────────────

async fn sponsor(
    db: &PgPool,
    directory_id: Uuid,
    slug: &str,
    today: NaiveDate,
) -> Result<Option<Value>, AppError> {
    let row = sqlx::query_as::<_, (String, String, String, Option<String>)>(
        "SELECT b.name, b.slug, gs.directory_slug, gs.line \
         FROM game_sponsors gs \
         JOIN businesses b ON b.slug = gs.business_slug AND b.directory_id = $1 \
         WHERE gs.directory_slug = $2 AND gs.starts_on <= $3 AND gs.ends_on >= $3 \
         ORDER BY gs.starts_on DESC LIMIT 1",
    )
    .bind(directory_id)
    .bind(slug)
    .bind(today)
    .fetch_optional(db)
    .await?;
    Ok(row.map(|(name, slug, directory_slug, line)| {
        json!({ "name": name, "slug": slug, "directory_slug": directory_slug, "line": line })
    }))
}

// ── 1. POST /games/visit ──────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct VisitBody {
    directory_slug: String,
    guest_id: Option<String>,
}

pub async fn visit(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<VisitBody>,
) -> ApiResult<Json<Value>> {
    let visitor_id = extract_visitor_id_for_play(&headers, &s.config.jwt_secret)?;
    let guest_id = guest_id_of(&body.guest_id)?;
    identity(visitor_id, guest_id)?;
    let directory_id = directory_id_by_slug(&s.db, &body.directory_slug).await?;
    let (today, today_day) = today_ny();

    let player = find_or_create_player(&s.db, visitor_id, guest_id).await?;

    // Link a signed-in account with a guest_id HERE and only here.
    if let (Some(_v), Some(_g)) = (visitor_id, guest_id) {
        link_guest(&s.db, &player, guest_id, directory_id).await?;
    }

    // Pay the visit (idempotent by `visit:<date>`).
    let mut tx = s.db.begin().await?;
    let player = lock_player(&mut tx, player.id).await?;
    let day = day_total_tx(&mut tx, player.id, today).await?;
    let month = month_total_tx(&mut tx, player.id, today).await?;
    let amount = grant(Grant::Visit, day, month, &RATES);
    pay_event(
        &mut tx,
        player.id,
        player.visitor_id,
        Some(directory_id),
        &format!("visit:{today}"),
        today,
        amount,
        false,
    )
    .await?;
    tx.commit().await?;

    let out = build_visit(
        &s.db,
        &player,
        directory_id,
        &body.directory_slug,
        today,
        today_day,
    )
    .await?;
    Ok(Json(out))
}

async fn build_visit(
    db: &PgPool,
    player: &Player,
    directory_id: Uuid,
    directory_slug: &str,
    today: NaiveDate,
    today_day: i64,
) -> Result<Value, AppError> {
    let streak = player.as_streak();
    let live_days = streak.live_days(today_day);
    let live_freezes = streak.live_freezes(today_day);
    let played_today = played_on(db, player.id, today).await?;

    let attempts: Vec<(String, Option<DateTime<Utc>>, Option<i32>, i32)> = sqlx::query_as(
        "SELECT game, finished_at, seconds, hints FROM game_attempts WHERE player_id = $1 AND puzzle_date = $2",
    )
    .bind(player.id)
    .bind(today)
    .fetch_all(db)
    .await?;

    let mut games = Vec::new();
    let mut daily = enabled_daily_games(db, directory_id).await?;
    daily.push("bonus".to_string()); // bonus is always offered, locked unless the 7-day streak opens it
    for game in &daily {
        let found = attempts.iter().find(|(g, _, _, _)| g == game);
        let (status, seconds, hints) = if game == "bonus" && !bonus_open(live_days, played_today) {
            ("locked", None, 0)
        } else if let Some((_, fin, sec, h)) = found {
            if fin.is_some() {
                ("done", *sec, *h)
            } else {
                ("started", None, *h)
            }
        } else {
            ("new", None, 0)
        };
        games.push(json!({ "id": game, "status": status, "seconds": seconds, "hints": hints }));
    }

    let points_today = day_total(db, player.id, today).await?;
    let points_month = month_total(db, player.id, today).await?;
    let waiting = player.is_guest() && points_today > 0;

    let badge_days: Vec<i32> =
        sqlx::query_scalar("SELECT days FROM game_badges WHERE player_id = $1")
            .bind(player.id)
            .fetch_all(db)
            .await?;
    let badges: Vec<Value> = STREAK_BADGES
        .iter()
        .map(|d| json!({ "days": d, "earned": badge_days.contains(&(*d as i32)) }))
        .collect();

    Ok(json!({
        "date": today.to_string(),
        "next_at": next_midnight_utc(today),
        "games": games,
        "streak": {
            "days": live_days,
            "best": streak.best,
            "freezes": live_freezes,
            "played_today": played_today,
            "week": week_marks(db, player.id, today).await?,
        },
        "points": { "today": points_today, "month": points_month, "waiting": waiting },
        "rates": {
            "visit": RATES.visit, "first_puzzle": RATES.first_puzzle, "extra_puzzle": RATES.extra_puzzle,
            "day_max": RATES.day_max, "week_streak": RATES.week_streak,
            "month_streak": RATES.month_streak, "month_max": RATES.month_max,
        },
        "badges": badges,
        "sponsor": sponsor(db, directory_id, directory_slug, today).await?,
        "on_board": player.on_board,
    }))
}

// ── Linking a guest into a signed-in account ──────────────────────────────────

async fn link_guest(
    db: &PgPool,
    account: &Player,
    guest_id: Option<Uuid>,
    directory_id: Uuid,
) -> Result<(), AppError> {
    let Some(gid) = guest_id else { return Ok(()) };
    let mut tx = db.begin().await?;
    let account = lock_player(&mut tx, account.id).await?;

    let guest: Option<Player> = sqlx::query_as::<_, Player>(&format!(
        "SELECT {PLAYER_COLS} FROM game_players WHERE guest_id = $1 FOR UPDATE"
    ))
    .bind(gid)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(guest) = guest else {
        tx.commit().await?;
        return Ok(());
    };
    if guest.id == account.id {
        tx.commit().await?;
        return Ok(());
    }

    let (_, today_day) = today_ny();
    let merged = account.as_streak().merge(guest.as_streak(), today_day);
    let welcomed = account.welcomed || guest.welcomed;
    let merged = if welcomed {
        merged
    } else {
        merged.welcome_freeze()
    };

    // Move attempts, keeping the account's own where both played.
    sqlx::query(
        "UPDATE game_attempts SET player_id = $1 WHERE player_id = $2 \
         AND NOT EXISTS (SELECT 1 FROM game_attempts a2 \
                         WHERE a2.player_id = $1 AND a2.puzzle_date = game_attempts.puzzle_date \
                         AND a2.game = game_attempts.game)",
    )
    .bind(account.id)
    .bind(guest.id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM game_attempts WHERE player_id = $1")
        .bind(guest.id)
        .execute(&mut *tx)
        .await?;

    // Move points, keeping the account's own on conflict.
    sqlx::query(
        "INSERT INTO game_points (player_id, event_key, day, amount, is_bonus, ledger_id) \
         SELECT $1, event_key, day, amount, is_bonus, ledger_id FROM game_points WHERE player_id = $2 \
         ON CONFLICT (player_id, event_key) DO NOTHING",
    )
    .bind(account.id)
    .bind(guest.id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM game_points WHERE player_id = $1")
        .bind(guest.id)
        .execute(&mut *tx)
        .await?;

    // Frozen days and badges.
    sqlx::query(
        "INSERT INTO game_frozen_days (player_id, day) SELECT $1, day FROM game_frozen_days WHERE player_id = $2 ON CONFLICT DO NOTHING",
    )
    .bind(account.id)
    .bind(guest.id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM game_frozen_days WHERE player_id = $1")
        .bind(guest.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO game_badges (player_id, days) SELECT $1, days FROM game_badges WHERE player_id = $2 ON CONFLICT DO NOTHING",
    )
    .bind(account.id)
    .bind(guest.id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM game_badges WHERE player_id = $1")
        .bind(guest.id)
        .execute(&mut *tx)
        .await?;

    sqlx::query("DELETE FROM game_players WHERE id = $1")
        .bind(guest.id)
        .execute(&mut *tx)
        .await?;

    sqlx::query(
        "UPDATE game_players SET streak_days = $2, streak_best = $3, streak_last = $4, freezes = $5, welcomed = $6 WHERE id = $1",
    )
    .bind(account.id)
    .bind(merged.days as i32)
    .bind(merged.best as i32)
    .bind(merged.last.map(date_from_day))
    .bind(merged.freezes as i32)
    .bind(welcomed)
    .execute(&mut *tx)
    .await?;

    // Pay every waiting point the guest earned before signing in (not just today's).
    // The app promises "don't lose your points", so a guest who played across several
    // days must see all of them land in the wallet when the account is created.
    pay_waiting_points(&mut tx, account.id, account.visitor_id, directory_id).await?;

    tx.commit().await?;
    Ok(())
}

async fn pay_waiting_points(
    conn: &mut sqlx::PgConnection,
    player_id: Uuid,
    visitor_account_id: Option<Uuid>,
    directory_id: Uuid,
) -> Result<(), AppError> {
    let rows: Vec<(String, i32)> = sqlx::query_as(
        "SELECT event_key, amount FROM game_points WHERE player_id = $1 AND ledger_id IS NULL AND amount > 0",
    )
    .bind(player_id)
    .fetch_all(&mut *conn)
    .await?;
    for (event_key, amount) in rows {
        if let Some(vid) = visitor_account_id {
            let ledger_id = write_ledger(conn, vid, directory_id, &event_key, amount).await?;
            sqlx::query(
                "UPDATE game_points SET ledger_id = $3 WHERE player_id = $1 AND event_key = $2",
            )
            .bind(player_id)
            .bind(&event_key)
            .bind(ledger_id.to_string())
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(())
}

// ── 2. POST /games/start ──────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct StartBody {
    game: String,
    directory_slug: String,
    guest_id: Option<String>,
}

pub async fn start(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<StartBody>,
) -> ApiResult<Json<Value>> {
    let directory_id = directory_id_by_slug(&s.db, &body.directory_slug).await?;
    let mut allowed = enabled_daily_games(&s.db, directory_id).await?;
    allowed.push("bonus".to_string());
    if !allowed.contains(&body.game) {
        return Err(AppError::Forbidden("This game isn't ready yet".into()));
    }
    let visitor_id = extract_visitor_id_for_play(&headers, &s.config.jwt_secret)?;
    let guest_id = guest_id_of(&body.guest_id)?;
    identity(visitor_id, guest_id)?;
    let (today, today_day) = today_ny();

    let player = find_or_create_player(&s.db, visitor_id, guest_id).await?;
    let streak = player.as_streak();
    let played_today = played_on(&s.db, player.id, today).await?;

    if body.game == "bonus" && !bonus_open(streak.live_days(today_day), played_today) {
        return Err(AppError::Forbidden(
            "The bonus puzzle opens on every 7th day of your streak.".into(),
        ));
    }

    let puzzle: Value =
        sqlx::query_scalar("SELECT puzzle FROM game_puzzles WHERE puzzle_date = $1 AND game = $2")
            .bind(today)
            .bind(&body.game)
            .fetch_optional(&s.db)
            .await?
            .ok_or_else(|| {
                AppError::ServiceUnavailable("Today's puzzles aren't ready yet.".into())
            })?;

    let existing: Option<(Uuid, DateTime<Utc>, Option<DateTime<Utc>>, i32)> = sqlx::query_as(
        "SELECT id, started_at, finished_at, hints FROM game_attempts WHERE player_id = $1 AND puzzle_date = $2 AND game = $3",
    )
    .bind(player.id)
    .bind(today)
    .bind(&body.game)
    .fetch_optional(&s.db)
    .await?;

    if let Some((id, started_at, finished_at, hints)) = existing {
        if finished_at.is_some() {
            return Err(AppError::Conflict(
                "You already finished today's puzzle.".into(),
            ));
        }
        let elapsed = (Utc::now() - started_at).num_seconds().max(0);
        return Ok(Json(json!({
            "attempt_id": id.to_string(), "game": body.game, "date": today.to_string(),
            "elapsed_seconds": elapsed, "hints": hints, "puzzle": puzzle,
        })));
    }

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO game_attempts (player_id, puzzle_date, game, directory_slug) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(player.id)
    .bind(today)
    .bind(&body.game)
    .bind(&body.directory_slug)
    .fetch_one(&s.db)
    .await?;

    Ok(Json(json!({
        "attempt_id": id.to_string(), "game": body.game, "date": today.to_string(),
        "elapsed_seconds": 0, "hints": 0, "puzzle": puzzle,
    })))
}

// ── 3. POST /games/attempts/:id/hint ─────────────────────────────────────────

#[derive(Deserialize)]
pub struct HintBody {
    guest_id: Option<String>,
    state: String,
}

pub async fn hint(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(attempt_id): Path<Uuid>,
    Json(body): Json<HintBody>,
) -> ApiResult<Json<Value>> {
    let visitor_id = extract_visitor_id_for_play(&headers, &s.config.jwt_secret)?;
    let guest_id = guest_id_of(&body.guest_id)?;
    identity(visitor_id, guest_id)?;
    let player = find_or_create_player(&s.db, visitor_id, guest_id).await?;

    let attempt: Option<(Uuid, Option<DateTime<Utc>>, NaiveDate, String, i32)> = sqlx::query_as(
        "SELECT player_id, finished_at, puzzle_date, game, hints FROM game_attempts WHERE id = $1",
    )
    .bind(attempt_id)
    .fetch_optional(&s.db)
    .await?;
    let Some((owner, finished_at, puzzle_date, game, hints)) = attempt else {
        return Err(AppError::NotFound("Puzzle not found".into()));
    };
    if owner != player.id {
        return Err(AppError::NotFound("Puzzle not found".into()));
    }
    if finished_at.is_some() {
        return Err(AppError::Conflict(
            "You already finished this puzzle.".into(),
        ));
    }
    if hints >= MAX_HINTS {
        return Err(AppError::Conflict("No more hints for this puzzle.".into()));
    }

    let (kind, solution): (Value, String) = sqlx::query_as(
        "SELECT puzzle -> 'kind', solution FROM game_puzzles WHERE puzzle_date = $1 AND game = $2",
    )
    .bind(puzzle_date)
    .bind(game)
    .fetch_optional(&s.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Puzzle not found".into()))?;

    let kind_str = kind.as_str().unwrap_or_default();
    let Some(h) = rule_hint(kind_str, &solution, &body.state) else {
        return Err(AppError::Validation("Nothing left to hint.".into()));
    };

    sqlx::query("UPDATE game_attempts SET hints = hints + 1 WHERE id = $1")
        .bind(attempt_id)
        .execute(&s.db)
        .await?;

    Ok(Json(
        json!({ "cell": h.cell, "value": h.value, "hints": hints + 1 }),
    ))
}

// ── 4. POST /games/attempts/:id/finish ───────────────────────────────────────

#[derive(Deserialize)]
pub struct FinishBody {
    guest_id: Option<String>,
    solution: String,
}

pub async fn finish(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(attempt_id): Path<Uuid>,
    Json(body): Json<FinishBody>,
) -> ApiResult<Json<Value>> {
    let visitor_id = extract_visitor_id_for_play(&headers, &s.config.jwt_secret)?;
    let guest_id = guest_id_of(&body.guest_id)?;
    identity(visitor_id, guest_id)?;
    let player = find_or_create_player(&s.db, visitor_id, guest_id).await?;

    // Resolve the attempt's directory before the locked transaction.
    let pre: Option<(Uuid, String)> =
        sqlx::query_as("SELECT player_id, directory_slug FROM game_attempts WHERE id = $1")
            .bind(attempt_id)
            .fetch_optional(&s.db)
            .await?;
    let Some((owner, directory_slug)) = pre else {
        return Err(AppError::NotFound("Puzzle not found".into()));
    };
    if owner != player.id {
        return Err(AppError::NotFound("Puzzle not found".into()));
    }
    let directory_id = directory_id_by_slug(&s.db, &directory_slug).await?;

    let mut tx = s.db.begin().await?;
    let player = lock_player(&mut tx, player.id).await?;

    let attempt: Option<(Uuid, NaiveDate, String, DateTime<Utc>, Option<DateTime<Utc>>, i32)> =
        sqlx::query_as(
            "SELECT player_id, puzzle_date, game, started_at, finished_at, hints FROM game_attempts WHERE id = $1",
        )
        .bind(attempt_id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some((owner, puzzle_date, game, started_at, finished_at, hints)) = attempt else {
        return Err(AppError::NotFound("Puzzle not found".into()));
    };
    if owner != player.id {
        return Err(AppError::NotFound("Puzzle not found".into()));
    }
    if finished_at.is_some() {
        return Err(AppError::Conflict(
            "You already finished today's puzzle.".into(),
        ));
    }

    let solution: String = sqlx::query_scalar(
        "SELECT solution FROM game_puzzles WHERE puzzle_date = $1 AND game = $2",
    )
    .bind(puzzle_date)
    .bind(&game)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Puzzle not found".into()))?;

    if !is_solved(&solution, &body.solution) {
        return Err(AppError::Validation(
            "That isn't solved yet — keep going.".into(),
        ));
    }

    // Still that puzzle's day, or within 10 minutes after midnight.
    let (today, _today_day) = today_ny();
    let in_window = if puzzle_date == today {
        true
    } else if puzzle_date == today - Duration::days(1) {
        let midnight = New_York
            .with_ymd_and_hms(today.year(), today.month(), today.day(), 0, 0, 0)
            .single()
            .expect("midnight");
        (now_ny() - midnight).num_seconds() < 600
    } else {
        false
    };
    if !in_window {
        return Err(AppError::Gone("This puzzle's day is over.".into()));
    }

    let seconds = (Utc::now() - started_at).num_seconds().max(0) as i32;
    let puzzle_day = day_number(puzzle_date);

    let before = player.as_streak();
    let after = before.play(puzzle_day);
    let changed = after != before;

    // First finish that day -> record the frozen gap days.
    if changed && after.days > 1 {
        if let Some(last) = player.streak_last {
            let from = day_number(last) + 1;
            for d in from..puzzle_day {
                sqlx::query("INSERT INTO game_frozen_days (player_id, day) VALUES ($1, $2) ON CONFLICT DO NOTHING")
                    .bind(player.id)
                    .bind(date_from_day(d))
                    .execute(&mut *tx)
                    .await?;
            }
        }
    }

    // New badges.
    let have_badges: Vec<i32> =
        sqlx::query_scalar("SELECT days FROM game_badges WHERE player_id = $1")
            .bind(player.id)
            .fetch_all(&mut *tx)
            .await?;
    let mut new_badges: Vec<u32> = Vec::new();
    for d in STREAK_BADGES {
        if after.days >= d && !have_badges.contains(&(d as i32)) {
            sqlx::query(
                "INSERT INTO game_badges (player_id, days) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            )
            .bind(player.id)
            .bind(d as i32)
            .execute(&mut *tx)
            .await?;
            new_badges.push(d);
        }
    }

    // Points, in the demo's order, against running day/month totals.
    let mut running_day = day_total_tx(&mut tx, player.id, puzzle_date).await?;
    let mut running_month = month_total_tx(&mut tx, player.id, puzzle_date).await?;
    let first_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM game_points WHERE player_id = $1 AND day = $2 AND event_key LIKE 'puzzle:%'",
    )
    .bind(player.id)
    .bind(puzzle_date)
    .fetch_one(&mut *tx)
    .await?;

    let mut points_out: Vec<Value> = Vec::new();

    let (puzzle_kind, puzzle_label) = if first_today == 0 {
        (Grant::FirstPuzzle, "First puzzle today")
    } else {
        (Grant::ExtraPuzzle, "Extra puzzle")
    };
    let amt = grant(puzzle_kind, running_day, running_month, &RATES);
    if amt > 0 {
        pay_event(
            &mut tx,
            player.id,
            player.visitor_id,
            Some(directory_id),
            &format!("puzzle:{puzzle_date}:{game}"),
            puzzle_date,
            amt,
            false,
        )
        .await?;
        points_out.push(json!({ "label": puzzle_label, "amount": amt }));
        running_day += amt;
        running_month += amt;
    }

    if changed && after.days.is_multiple_of(7) {
        let amt = grant(Grant::WeekStreak, running_day, running_month, &RATES);
        if amt > 0 {
            pay_event(
                &mut tx,
                player.id,
                player.visitor_id,
                Some(directory_id),
                &format!("week:{puzzle_date}"),
                puzzle_date,
                amt,
                true,
            )
            .await?;
            points_out
                .push(json!({ "label": format!("{}-day streak", after.days), "amount": amt }));
            running_month += amt;
        }
    }
    if changed && after.days >= 31 {
        let amt = grant(Grant::MonthStreak, running_day, running_month, &RATES);
        if amt > 0 {
            pay_event(
                &mut tx,
                player.id,
                player.visitor_id,
                Some(directory_id),
                "month",
                puzzle_date,
                amt,
                true,
            )
            .await?;
            points_out.push(json!({ "label": "31-day streak", "amount": amt }));
        }
    }

    sqlx::query("UPDATE game_attempts SET finished_at = now(), seconds = $2 WHERE id = $1")
        .bind(attempt_id)
        .bind(seconds)
        .execute(&mut *tx)
        .await?;

    sqlx::query(
        "UPDATE game_players SET streak_days = $2, streak_best = $3, streak_last = $4, freezes = $5 WHERE id = $1",
    )
    .bind(player.id)
    .bind(after.days as i32)
    .bind(after.best as i32)
    .bind(after.last.map(date_from_day))
    .bind(after.freezes as i32)
    .execute(&mut *tx)
    .await?;

    let balance = if let Some(vid) = player.visitor_id {
        Some(wallet_balance_tx(&mut tx, vid, directory_id).await?)
    } else {
        None
    };

    // rank / players (only signed-in, on-board, and not faster than `fastest(game)`).
    let my_rank_time = rank_time(seconds as u32, hints as u32);
    let (rank, players) = if player.visitor_id.is_some()
        && player.on_board
        && my_rank_time >= fastest(&game)
    {
        let players: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM game_attempts a JOIN game_players p ON p.id = a.player_id \
             WHERE a.directory_slug = $1 AND a.game = $2 AND a.puzzle_date = $3 AND a.finished_at IS NOT NULL AND p.on_board",
        )
        .bind(&directory_slug)
        .bind(&game)
        .bind(puzzle_date)
        .fetch_one(&mut *tx)
        .await?;
        let faster: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM game_attempts a JOIN game_players p ON p.id = a.player_id \
             WHERE a.directory_slug = $1 AND a.game = $2 AND a.puzzle_date = $3 AND a.finished_at IS NOT NULL AND p.on_board \
             AND ( (a.seconds + a.hints * $4) < $5 OR ((a.seconds + a.hints * $4) = $5 AND a.finished_at < $6) )",
        )
        .bind(&directory_slug)
        .bind(&game)
        .bind(puzzle_date)
        .bind(HINT_SECONDS as i32)
        .bind(my_rank_time as i32)
        .bind(Utc::now())
        .fetch_one(&mut *tx)
        .await?;
        (Some(faster + 1), Some(players))
    } else {
        (None, None)
    };

    tx.commit().await?;

    let freeze_earned = changed && after.days.is_multiple_of(7) && before.freezes < MAX_FREEZES;
    let bonus_opened = changed && after.days.is_multiple_of(7);
    let week = week_marks(&s.db, player.id, today).await?;
    let sponsor = sponsor(&s.db, directory_id, &directory_slug, today).await?;

    Ok(Json(json!({
        "game": game, "date": puzzle_date.to_string(), "seconds": seconds, "hints": hints,
        "points": points_out,
        "waiting": player.is_guest(),
        "balance": balance,
        "streak": {
            "days": after.live_days(day_number(today)),
            "best": after.best,
            "freezes": after.live_freezes(day_number(today)),
            "played_today": true,
            "week": week,
        },
        "new_badges": new_badges,
        "freeze_earned": freeze_earned,
        "bonus_opened": bonus_opened,
        "rank": rank,
        "players": players,
        "sponsor": sponsor,
    })))
}

// ── 5. GET /games/leaderboard ─────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct BoardQuery {
    directory_slug: String,
    game: String,
    range: String,
}

/// The directory a leaderboard is scoped to. A signed-in member's board is their HOME city
/// (the onboarding city on their visitor account), which follows them no matter which city they
/// happen to be toggled to. A guest (no account, no home city) falls back to the slug the app sent.
async fn board_scope_dir(
    pool: &PgPool,
    caller: Option<Uuid>,
    slug: &str,
) -> Result<Uuid, AppError> {
    if let Some(visitor_id) = caller {
        let home: Option<Uuid> =
            sqlx::query_scalar("SELECT directory_id FROM visitor_accounts WHERE id = $1")
                .bind(visitor_id)
                .fetch_optional(pool)
                .await?
                .flatten();
        if let Some(dir) = home {
            return Ok(dir);
        }
    }
    directory_id_by_slug(pool, slug).await
}

pub async fn leaderboard(
    State(s): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<BoardQuery>,
) -> ApiResult<Json<Value>> {
    let caller = extract_visitor_id_optional(&headers, &s.config.jwt_secret);
    let (today, _) = today_ny();

    // The board follows the caller's HOME city (their onboarding city), not the city they toggled
    // to. Events/businesses change with the toggle; the leaderboard stays put with their home city.
    let scope_dir = board_scope_dir(&s.db, caller, &q.directory_slug).await?;

    if q.range == "week" {
        return week_board(&s.db, scope_dir, caller).await;
    }

    let rows: Vec<(Option<Uuid>, Option<String>, i32, i32)> = sqlx::query_as(
        "SELECT p.visitor_id, va.name, a.seconds, a.hints \
         FROM game_attempts a \
         JOIN game_players p ON p.id = a.player_id \
         LEFT JOIN visitor_accounts va ON va.id = p.visitor_id \
         WHERE va.directory_id = $1 AND a.game = $2 AND a.puzzle_date = $3 \
           AND a.finished_at IS NOT NULL AND p.on_board \
           AND (a.seconds + a.hints * $4) >= $5 \
         ORDER BY (a.seconds + a.hints * $4) ASC, a.finished_at ASC LIMIT 50",
    )
    .bind(scope_dir)
    .bind(&q.game)
    .bind(today)
    .bind(HINT_SECONDS as i32)
    .bind(fastest(&q.game) as i32)
    .fetch_all(&s.db)
    .await?;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM game_attempts a JOIN game_players p ON p.id = a.player_id \
         LEFT JOIN visitor_accounts va ON va.id = p.visitor_id \
         WHERE va.directory_id = $1 AND a.game = $2 AND a.puzzle_date = $3 AND a.finished_at IS NOT NULL AND p.on_board",
    )
    .bind(scope_dir)
    .bind(&q.game)
    .bind(today)
    .fetch_one(&s.db)
    .await?;

    let mut out_rows = Vec::new();
    let mut me = None;
    let mut caller_in_top = false;
    for (i, (vid, name, seconds, hints)) in rows.iter().enumerate() {
        let is_me = caller == *vid;
        if is_me {
            caller_in_top = true;
        }
        let value = clock((*seconds as i64) + (*hints as i64) * HINT_SECONDS as i64);
        out_rows.push(json!({ "rank": i + 1, "name": display_name(name.as_deref()), "value": value, "me": is_me }));
    }

    if !caller_in_top {
        if let Some(cid) = caller {
            let my: Option<(i32, i32)> = sqlx::query_as(
                "SELECT a.seconds, a.hints FROM game_attempts a JOIN game_players p ON p.id = a.player_id \
                 LEFT JOIN visitor_accounts va ON va.id = p.visitor_id \
                 WHERE va.directory_id = $1 AND a.game = $2 AND a.puzzle_date = $3 AND a.finished_at IS NOT NULL AND p.on_board AND p.visitor_id = $4",
            )
            .bind(scope_dir)
            .bind(&q.game)
            .bind(today)
            .bind(cid)
            .fetch_optional(&s.db)
            .await?;
            if let Some((secs, hts)) = my {
                let rt = secs as i64 + hts as i64 * HINT_SECONDS as i64;
                if rt >= fastest(&q.game) as i64 {
                    let faster: i64 = sqlx::query_scalar(
                        "SELECT COUNT(*) FROM game_attempts a JOIN game_players p ON p.id = a.player_id \
                         LEFT JOIN visitor_accounts va ON va.id = p.visitor_id \
                         WHERE va.directory_id = $1 AND a.game = $2 AND a.puzzle_date = $3 AND a.finished_at IS NOT NULL AND p.on_board \
                         AND (a.seconds + a.hints * $4) < $5",
                    )
                    .bind(scope_dir)
                    .bind(&q.game)
                    .bind(today)
                    .bind(HINT_SECONDS as i32)
                    .bind(rt as i32)
                    .fetch_one(&s.db)
                    .await?;
                    let name: Option<String> = sqlx::query_scalar(
                        "SELECT va.name FROM game_players p LEFT JOIN visitor_accounts va ON va.id = p.visitor_id WHERE p.visitor_id = $1",
                    )
                    .bind(cid)
                    .fetch_optional(&s.db)
                    .await?
                    .flatten();
                    me = Some(
                        json!({ "rank": faster + 1, "name": display_name(name.as_deref()), "value": clock(rt) }),
                    );
                }
            }
        }
    }

    Ok(Json(
        json!({ "rows": out_rows, "me": me, "players": total }),
    ))
}

async fn week_board(db: &PgPool, scope_dir: Uuid, caller: Option<Uuid>) -> ApiResult<Json<Value>> {
    let (today, _) = today_ny();
    let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);

    let rows: Vec<(Option<Uuid>, Option<String>, i64)> = sqlx::query_as(
        "SELECT p.visitor_id, va.name, COUNT(*) AS puzzles \
         FROM game_attempts a \
         JOIN game_players p ON p.id = a.player_id \
         LEFT JOIN visitor_accounts va ON va.id = p.visitor_id \
         WHERE va.directory_id = $1 AND a.puzzle_date >= $2 AND a.finished_at IS NOT NULL AND p.on_board \
         GROUP BY p.visitor_id, va.name ORDER BY puzzles DESC, MAX(a.finished_at) ASC LIMIT 50",
    )
    .bind(scope_dir)
    .bind(monday)
    .fetch_all(db)
    .await?;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT p.visitor_id) FROM game_attempts a JOIN game_players p ON p.id = a.player_id \
         LEFT JOIN visitor_accounts va ON va.id = p.visitor_id \
         WHERE va.directory_id = $1 AND a.puzzle_date >= $2 AND a.finished_at IS NOT NULL AND p.on_board",
    )
    .bind(scope_dir)
    .bind(monday)
    .fetch_one(db)
    .await?;

    let mut out_rows = Vec::new();
    let mut me = None;
    let mut caller_in_top = false;
    for (i, (vid, name, count)) in rows.iter().enumerate() {
        let is_me = caller == *vid;
        if is_me {
            caller_in_top = true;
        }
        let value = format!("{count} puzzle{}", if *count == 1 { "" } else { "s" });
        out_rows.push(json!({ "rank": i + 1, "name": display_name(name.as_deref()), "value": value, "me": is_me }));
    }

    if !caller_in_top {
        if let Some(cid) = caller {
            let mine: Option<(Option<String>, i64)> = sqlx::query_as(
                "SELECT va.name, COUNT(*) AS puzzles FROM game_attempts a \
                 JOIN game_players p ON p.id = a.player_id \
                 LEFT JOIN visitor_accounts va ON va.id = p.visitor_id \
                 WHERE va.directory_id = $1 AND a.puzzle_date >= $2 AND a.finished_at IS NOT NULL AND p.on_board AND p.visitor_id = $3 \
                 GROUP BY va.name",
            )
            .bind(scope_dir)
            .bind(monday)
            .bind(cid)
            .fetch_optional(db)
            .await?;
            if let Some((name, count)) = mine {
                let faster: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM (SELECT a.player_id, COUNT(*) AS puzzles FROM game_attempts a \
                     JOIN game_players p ON p.id = a.player_id \
                     LEFT JOIN visitor_accounts va ON va.id = p.visitor_id \
                     WHERE va.directory_id = $1 AND a.puzzle_date >= $2 AND a.finished_at IS NOT NULL AND p.on_board \
                     GROUP BY a.player_id) x WHERE x.puzzles > $3",
                )
                .bind(scope_dir)
                .bind(monday)
                .bind(count)
                .fetch_one(db)
                .await?;
                let value = format!("{count} puzzle{}", if count == 1 { "" } else { "s" });
                me = Some(
                    json!({ "rank": faster + 1, "name": display_name(name.as_deref()), "value": value }),
                );
            }
        }
    }

    Ok(Json(
        json!({ "rows": out_rows, "me": me, "players": total }),
    ))
}

// ── 6. PUT /games/leaderboard/me ─────────────────────────────────────────────

#[derive(Deserialize)]
pub struct JoinBody {
    on: bool,
}

pub async fn join_board(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<JoinBody>,
) -> ApiResult<Json<Value>> {
    let visitor_id = match extract_visitor_id_for_play(&headers, &s.config.jwt_secret)? {
        Some(id) => id,
        None => return Err(AppError::Unauthorized),
    };
    let player = find_or_create_player(&s.db, Some(visitor_id), None).await?;
    sqlx::query("UPDATE game_players SET on_board = $2 WHERE id = $1")
        .bind(player.id)
        .bind(body.on)
        .execute(&s.db)
        .await?;
    Ok(Json(json!({ "on_board": body.on })))
}

// ── 7. POST /games/save-streak ───────────────────────────────────────────────

#[derive(Deserialize)]
pub struct SaveStreakBody {
    guest_id: Option<String>,
    directory_slug: String,
    name: String,
    email: String,
    newsletter: bool,
}

pub async fn save_streak(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SaveStreakBody>,
) -> ApiResult<Json<Value>> {
    let email =
        crate::security::email_addr::normalize(&body.email).map_err(AppError::Validation)?;
    let _guest_id = guest_id_of(&body.guest_id)?;
    let directory_id = directory_id_by_slug(&s.db, &body.directory_slug).await?;

    // Do what /visitor/register does: create the account if new, then send the set-password link.
    let existing: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM visitor_accounts WHERE lower(email) = $1 ORDER BY created_at LIMIT 1",
    )
    .bind(&email)
    .fetch_optional(&s.db)
    .await?;

    let visitor_id = match existing {
        Some(id) => id,
        None => {
            let name = if body.name.trim().is_empty() {
                None
            } else {
                Some(body.name.trim().to_string())
            };
            let id: Uuid = sqlx::query_scalar(
                "INSERT INTO visitor_accounts (email, password_hash, name, directory_id) VALUES ($1, $2, $3, $4) RETURNING id",
            )
            .bind(&email)
            .bind(crate::auth::PENDING_PASSWORD_HASH)
            .bind(&name)
            .bind(directory_id)
            .fetch_one(&s.db)
            .await?;
            let db = s.service_db.clone();
            tokio::spawn(async move {
                crate::handlers::loyalty_native::enroll_visitor_in_network_loyalty(&db, &id).await;
            });
            id
        }
    };

    // One-time set-password link, whether the email was known or not (same answer either way).
    let token = crate::auth::mint_set_password_token(&s.db, &email, Some(visitor_id), None).await?;
    if let Err(e) = crate::email::send_set_password_email(
        &s.db,
        Some(directory_id),
        &email,
        Some(body.name.trim()),
        &token,
    )
    .await
    {
        tracing::warn!("[games] save-streak set-password email not delivered to {email}: {e}");
    }

    // Create/update one CoreSwift contact matched by email, with a player tag and the city.
    let city = body.directory_slug.replace('-', " ");
    let mut tags = vec!["Player".to_string(), city.clone()];
    let (list_type, city_list) = if body.newsletter {
        tags.push("Newsletter".to_string());
        (
            Some("subscribers".to_string()),
            Some(format!("{city} - Subscribers")),
        )
    } else {
        (None, Some(city))
    };
    crate::handlers::tag_sync::fire_tag_sync(
        &s.service_db,
        email.clone(),
        Some(body.name.trim().to_string()),
        None,
        None,
        tags,
        city_list,
        list_type,
        Some(body.directory_slug.clone()),
        Some("game_save_streak".to_string()),
        None,
        None,
        crate::probe_harness::from_headers(&headers),
    );

    Ok(Json(json!({ "saved": true })))
}

// ── Admin: per-directory game enablement (David 2026-12-23) ────────────────────
// Each directory's console has a "Games" panel: the admin turns daily games on/off
// (causeway / palms / blocks). `bonus` is never stored — the handler appends it.
// The shared config row is scoped to the directory the admin controls.

#[derive(Deserialize)]
pub struct SetGamesBody {
    /// Ordered daily-game ids to enable, e.g. ["causeway"] or ["causeway","palms","blocks"].
    enabled_games: Vec<String>,
}

/// GET /directories/:slug/games/config — the daily games this directory runs.
pub async fn get_game_config(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> ApiResult<Json<Value>> {
    let claims = claims_from_headers(&headers, &s.config.jwt_secret)?;
    let directory_id = assert_directory_admin_by_slug(&s.db, &claims, &slug).await?;
    let games = enabled_daily_games(&s.db, directory_id).await?;
    Ok(Json(json!({
        "directory_slug": slug,
        "enabled_games": games,
        "available": DAILY_GAMES,
        "bonus": "always offered; locked unless the 7-day streak opens it",
    })))
}

/// PUT /directories/:slug/games/config — set the daily games this directory runs.
pub async fn set_game_config(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Json(body): Json<SetGamesBody>,
) -> ApiResult<Json<Value>> {
    let claims = claims_from_headers(&headers, &s.config.jwt_secret)?;
    let directory_id = assert_directory_admin_by_slug(&s.db, &claims, &slug).await?;
    let updated_by = Uuid::parse_str(&claims.sub).ok();

    // Canonicalise: only known daily-game ids, in the fixed display order, deduped.
    let ordered: Vec<String> = DAILY_GAMES
        .iter()
        .filter(|g| body.enabled_games.iter().any(|s| s == **g))
        .map(|s| s.to_string())
        .collect();
    if ordered.is_empty() {
        return Err(AppError::Validation(
            "Pick at least one daily game (causeway, palms or blocks).".into(),
        ));
    }

    sqlx::query(
        "INSERT INTO game_directory_config (directory_id, enabled_games, updated_by, updated_at)
         VALUES ($1, $2, $3, now())
         ON CONFLICT (directory_id) DO UPDATE SET enabled_games = EXCLUDED.enabled_games,
           updated_by = EXCLUDED.updated_by, updated_at = now()",
    )
    .bind(directory_id)
    .bind(&ordered)
    .bind(updated_by)
    .execute(&s.db)
    .await?;

    Ok(Json(json!({
        "directory_slug": slug,
        "enabled_games": ordered,
    })))
}

/// POST /directories/:slug/games/sponsors — sell/activate a game sponsor for a business.
///
/// The `game_sponsors` table is slug-keyed (`directory_slug` + `business_slug`) and had no write
/// path at all (only `sponsor()` read it), so a game sponsor could never be sold through the panel
/// and never reached CoreSwift. This is the point of sale/activation (kanban t_11e521b5): insert
/// the sponsor window and push the approved family tag `ZaarHub - Game Sponsor` plus the city
/// `<XX> - Sponsor` tag and a purchase record.
#[derive(Debug, Deserialize)]
pub struct CreateGameSponsorBody {
    pub business_slug: String,
    pub line: Option<String>,
    pub starts_on: String,
    pub ends_on: String,
}

pub async fn create_game_sponsor(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Json(body): Json<CreateGameSponsorBody>,
) -> ApiResult<Json<Value>> {
    let claims = claims_from_headers(&headers, &s.config.jwt_secret)?;
    let directory_id = assert_directory_admin_by_slug(&s.db, &claims, &slug).await?;

    // Resolve the business UUID (the push needs it; game_sponsors stores the slug).
    let business_id: Uuid =
        sqlx::query_scalar("SELECT id FROM businesses WHERE slug = $1 AND directory_id = $2")
            .bind(&body.business_slug)
            .bind(directory_id)
            .fetch_optional(&s.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Business not found in this directory".into()))?;

    let starts_on = NaiveDate::parse_from_str(&body.starts_on, "%Y-%m-%d")
        .map_err(|_| AppError::Validation("Invalid starts_on (use YYYY-MM-DD)".into()))?;
    let ends_on = NaiveDate::parse_from_str(&body.ends_on, "%Y-%m-%d")
        .map_err(|_| AppError::Validation("Invalid ends_on (use YYYY-MM-DD)".into()))?;

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO game_sponsors (directory_slug, business_slug, line, starts_on, ends_on)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(&slug)
    .bind(&body.business_slug)
    .bind(body.line.as_deref())
    .bind(starts_on)
    .bind(ends_on)
    .fetch_one(&s.db)
    .await?;

    // CoreSwift (kanban t_11e521b5 + t_07dbd043): a game sponsor is a sponsorship — family tag +
    // city sponsor, plus a purchase record (sku `game_sponsor`). No amount column exists on
    // game_sponsors, so none is sent.
    crate::coreswift::spawn_monetization_push(
        s.service_db.clone(),
        business_id,
        "ZaarHub - Game Sponsor".to_string(),
        true,
        vec![],
        format!("md-game-{}", id),
        crate::coreswift::sku::GAME_SPONSOR.to_string(),
        crate::coreswift::purchase_interval::ONE_OFF.to_string(),
        None,
    );

    Ok(Json(json!({ "id": id, "status": "sponsored" })))
}
