//! Guard: a `super_admin` password_hash must carry THIS app's argon2 parameters.
//!
//! The platform's own super_admin credential is fleet-managed: signin-watch checks it against
//! /root/.swift_admin_pw. `Argon2::default()` in this app emits argon2id v=19 m=19456,t=2,p=1.
//! A row whose hash carries any OTHER parameter set was written by an out-of-tree hasher — Node
//! `argon2` / Python `argon2-cffi` defaults are m=65536,t=3,p=4, the exact signature of the
//! 2026-12-11 23:01:45Z overwrite that locked the console out. The app's own door
//! (`create-admin --operator --force`) can never produce a foreign set, so the parameters are a
//! reliable discriminator between "this app wrote it" and "a script / psql wrote it directly".
//!
//! The check runs twice:
//!   * at boot — a boot gate that REFUSES to serve, and
//!   * every 30 s in the background — an ALERT (an error log the existing monitor pages) for a
//!     write that lands while the process is already serving.

use argon2::PasswordHash;
use sqlx::PgPool;
use std::collections::BTreeMap;
use std::time::Duration;

/// `Argon2::default()` in this app (argon2 0.5): argon2id, PHC v=19, m=19456 (19 MiB), t=2, p=1.
const ALGORITHM: &str = "argon2id";
const VERSION: u32 = 19;
const M_COST: u32 = 19456;
const T_COST: u32 = 2;
const P_COST: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub email: String,
    pub detail: String,
}

/// Does `hash` carry exactly the app's own argon2 parameters? `Err(detail)` otherwise. The detail
/// names the offending field, never the hash itself.
pub fn params_are_ours(hash: &str) -> Result<(), String> {
    let parsed = PasswordHash::new(hash).map_err(|e| format!("unparseable ({e})"))?;
    if parsed.algorithm.as_str() != ALGORITHM {
        return Err(format!("algorithm '{}'", parsed.algorithm.as_str()));
    }
    if parsed.version != Some(VERSION) {
        return Err(format!("version {:?}", parsed.version));
    }
    for (name, expected) in [("m", M_COST), ("t", T_COST), ("p", P_COST)] {
        match parsed.params.get_decimal(name) {
            Some(v) if v == expected => {}
            other => return Err(format!("param {name}={other:?}")),
        }
    }
    Ok(())
}

/// Every `super_admin` hash whose parameters are NOT the app's own. Runs on a SERVICE-scope pool
/// (`app.service='on'`), which reads every row regardless of tenant.
pub async fn violations(pool: &PgPool) -> Result<Vec<Violation>, String> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT email, password_hash FROM users WHERE role = 'super_admin' ORDER BY email",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(rows
        .into_iter()
        .filter_map(|(email, hash)| {
            params_are_ours(&hash)
                .err()
                .map(|detail| Violation { email, detail })
        })
        .collect())
}

/// Boot gate: `Err(reason)` if any super_admin hash carries foreign argon2 parameters.
pub async fn verify(pool: &PgPool) -> Result<(), String> {
    let found = violations(pool).await?;
    if found.is_empty() {
        Ok(())
    } else {
        Err(format_violations(&found))
    }
}

fn format_violations(found: &[Violation]) -> String {
    let list = found
        .iter()
        .map(|v| format!("{} ({})", v.email, v.detail))
        .collect::<Vec<_>>()
        .join("; ");
    format!(
        "{} super_admin hash(es) carry foreign argon2 parameters: {list}",
        found.len()
    )
}

/// Runtime guard: snapshot the super_admin rows' `updated_at` at boot, then re-check every 30 s.
/// A foreign parameter set logs at `error` (the existing monitor pages it). An `updated_at` that
/// moved without any in-process write logs at `warn` — the app's own process never touches a
/// super_admin row (the only in-process door, `change_password`, refuses super_admin), so any
/// movement is either an intentional `create-admin --operator` (out-of-process) or a direct
/// UPDATE / external hasher.
pub fn start(pool: PgPool) {
    tokio::spawn(async move {
        let mut known: BTreeMap<String, String> = match snapshot_updated_at(&pool).await {
            Ok(m) => m,
            Err(e) => {
                tracing::error!(
                    error = %e,
                    "SUPER_ADMIN HASH GUARD: cannot snapshot at boot — the guard is DOWN"
                );
                BTreeMap::new()
            }
        };

        let mut tick = tokio::time::interval(Duration::from_secs(30));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        // The interval's first tick fires immediately; consume it so the first real comparison is
        // 30 s after the boot snapshot, not a no-op re-read.
        tick.tick().await;

        loop {
            tick.tick().await;

            match violations(&pool).await {
                Ok(found) if !found.is_empty() => {
                    tracing::error!(
                        count = found.len(),
                        reason = %format_violations(&found),
                        "SUPER_ADMIN HASH GUARD: foreign argon2 parameters detected"
                    );
                }
                Ok(_) => {}
                Err(e) => {
                    tracing::error!(
                        error = %e,
                        "SUPER_ADMIN HASH GUARD: parameter check failed"
                    );
                }
            }

            match snapshot_updated_at(&pool).await {
                Ok(cur) => {
                    for (email, at) in &cur {
                        match known.get(email) {
                            Some(prev) if prev != at => {
                                let who = latest_audit(&pool, email).await;
                                tracing::error!(
                                    email = %email,
                                    previous = %prev,
                                    current = %at,
                                    audit_db_user = %who.as_ref().map(|w| w.0.as_str()).unwrap_or("?"),
                                    audit_app = %who.as_ref().map(|w| w.1.as_str()).unwrap_or("?"),
                                    audit_reason = %who.as_ref().map(|w| w.2.as_str()).unwrap_or("?"),
                                    "SUPER_ADMIN HASH GUARD: password_hash/updated_at changed — see \
                                     password_change_audit for who and why"
                                );
                            }
                            None => {
                                tracing::error!(
                                    email = %email,
                                    "SUPER_ADMIN HASH GUARD: a new super_admin row appeared"
                                );
                            }
                            _ => {}
                        }
                    }
                    known = cur;
                }
                Err(e) => {
                    tracing::error!(error = %e, "SUPER_ADMIN HASH GUARD: drift snapshot failed");
                }
            }
        }
    });
}

async fn snapshot_updated_at(pool: &PgPool) -> Result<BTreeMap<String, String>, String> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT email, updated_at::text FROM users WHERE role = 'super_admin' ORDER BY email",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(rows.into_iter().collect())
}

/// The latest `password_change_audit` row for a super_admin as
/// (db_user, app_name, reason, changed_at). `None` when the audit table has no row (e.g. the row
/// predates migration 225). Values are COALESCE'd so a NULL column still decodes.
async fn latest_audit(pool: &PgPool, email: &str) -> Option<(String, String, String, String)> {
    sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT coalesce(db_user, ''), coalesce(app_name, ''), coalesce(reason, ''), \
                changed_at::text \
           FROM password_change_audit WHERE email = $1 ORDER BY id DESC LIMIT 1",
    )
    .bind(email)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use argon2::password_hash::{rand_core::OsRng, SaltString};
    use argon2::PasswordHasher;

    fn ours() -> String {
        let salt = SaltString::generate(&mut OsRng);
        argon2::Argon2::default()
            .hash_password(b"FleetPass123!", &salt)
            .unwrap()
            .to_string()
    }

    #[test]
    fn accepts_the_apps_own_hash() {
        assert_eq!(params_are_ours(&ours()), Ok(()));
    }

    #[test]
    fn rejects_the_node_argon2_default_signature() {
        // m=65536,t=3,p=4 — the exact foreign set measured 2026-12-11 23:01:45Z.
        let foreign = "$argon2id$v=19$m=65536,t=3,p=4$c29tZXNhbHRzYWx0c2FsdA$MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY";
        let err = params_are_ours(foreign).unwrap_err();
        assert!(err.contains("param m=Some(65536)"), "got: {err}");
    }

    #[test]
    fn rejects_a_non_argon2id_algorithm() {
        let foreign = "$argon2i$v=19$m=19456,t=2,p=1$c29tZXNhbHRzYWx0c2FsdA$MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY";
        let err = params_are_ours(foreign).unwrap_err();
        assert!(err.contains("algorithm"), "got: {err}");
    }

    #[test]
    fn rejects_an_unparseable_hash() {
        assert!(params_are_ours("probe-not-a-real-hash").is_err());
        assert!(params_are_ours("").is_err());
    }
}
