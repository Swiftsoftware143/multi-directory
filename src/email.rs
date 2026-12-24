//! System email — password reset and other transactional mail.
//!
//! Round 5 (T1): the app no longer talks to a third-party email API through
//! server-wide env vars (`EMAIL_API_URL` / `EMAIL_API_KEY` are gone). Every
//! system message goes to the in-house email service on 127.0.0.1:3456, which
//! reads the transport + credentials for the directory from the database at send
//! time. The admin picks the transport in the panel; nothing is hardwired here.
//!
//! Fails gracefully: a down service or an unconfigured directory yields an Err
//! string that the caller logs — it never panics and never blocks the request.

use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

/// Base URL of the in-house email service (loopback only).
fn service_url() -> String {
    std::env::var("EMAIL_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3456".to_string())
}

/// Send a password reset email — tries the DB template first, falls back to inline.
pub async fn send_reset_email(db: &PgPool, to: &str, token: &str) -> Result<(), String> {
    // Try to load a DB template for password_reset
    let (subject, html_body, text_body) = match crate::handlers::email::resolve_system_template(
        db,
        "password_reset",
        None,
    )
    .await
    {
        Some((subj, html_src, text_src)) => {
            // B119: render through the SHARED merge-field engine so every field the save guard
            // allows ({{directory_name}}, {{contact_email}}, …) actually resolves at send time,
            // and an unresolved token is DROPPED — never mailed to the recipient as raw braces.
            let mut ctx = crate::merge_fields::MergeContext::for_network(db).await;
            ctx.set("token", token);
            ctx.set("code", token);
            ctx.set("year", chrono::Utc::now().format("%Y").to_string());
            let base = ctx
                .get("site_url")
                .unwrap_or("https://zaarhub.com")
                .to_string();
            ctx.set(
                "reset_link",
                format!("{}/reset?token={}", base.trim_end_matches('/'), token),
            );

            let r_subject = crate::merge_fields::render(&subj, &ctx);
            let r_html = crate::merge_fields::render(&html_src, &ctx);
            let r_text = text_src.map(|t| crate::merge_fields::render(&t, &ctx).text);

            // Anything the field set could not bind is drift, and a half-substituted email is
            // a defect, not a silent default: NAME it, loudly (t_ba93aea4).
            let mut missing: Vec<String> = Vec::new();
            for name in r_subject.missing.iter().chain(r_html.missing.iter()) {
                if !missing.contains(name) {
                    missing.push(name.clone());
                }
            }
            if !missing.is_empty() {
                tracing::warn!(
                    placeholders = %missing.join(", "),
                    "password_reset email template placeholder(s) had no value and were omitted — \
                     fix the row in the admin panel so a customer never sees a raw field name",
                );
            }

            (r_subject.text, r_html.text, r_text)
        }
        None => {
            // Fallback to inline template
            let subject = "Password Reset Request — Multi-Directory".to_string();
            let html = format!(
                r#"<!DOCTYPE html>
<html><head><meta charset="utf-8"></head>
<body style="font-family:Arial,sans-serif;max-width:480px;margin:40px auto;padding:20px;">
<div style="background:#f8f9fa;border-radius:12px;padding:32px;text-align:center;">
  <h1 style="color:#1e293b;margin:0 0 8px;">Password Reset</h1>
  <p style="color:#64748b;font-size:14px;margin-bottom:24px;">Use the code below to reset your password. It expires in 1 hour.</p>
  <div style="background:#fff;border:2px dashed #6366f1;border-radius:8px;padding:16px 24px;margin:0 auto 24px;display:inline-block;">
    <code style="font-size:24px;font-weight:700;letter-spacing:4px;color:#6366f1;">{}</code>
  </div>
  <p style="color:#94a3b8;font-size:12px;">If you didn't request this, you can safely ignore this email.</p>
</div>
<p style="text-align:center;color:#94a3b8;font-size:11px;margin-top:16px;">Multi-Directory — Powered by SwiftSoftware</p>
</body></html>"#,
                token
            );
            let text = format!(
                "Password Reset\n\nYour reset code is: {}\n\nThis code expires in 1 hour.\nIf you didn't request this, ignore this email.\n\n- Multi-Directory",
                token
            );
            (subject, html, Some(text))
        }
    };

    send_rendered_email(to, &subject, &html_body, text_body.as_deref()).await
}

/// The single-use "set your password" link a signup/join emails (David's sign-up rule, 2026-12-14).
///
/// `token` is the value from `mint_set_password_token`; the link targets the served
/// `set-password` page. Uses the DB template `set_password` when the admin has configured one,
/// otherwise an inline fallback. Fails gracefully — the caller logs an Err and the token stays
/// valid for a retry.
pub async fn send_set_password_email(
    db: &PgPool,
    directory_id: Option<Uuid>,
    to: &str,
    name: Option<&str>,
    token: &str,
) -> Result<(), String> {
    let (subject, html, text) = match crate::handlers::email::resolve_system_template(
        db,
        "set_password",
        None,
    )
    .await
    {
        Some((subj, html_src, text_src)) => {
            let mut ctx = crate::merge_fields::MergeContext::for_network(db).await;
            ctx.set("token", token);
            ctx.set("code", token);
            ctx.set("email", to);
            ctx.set_opt("name", name.map(str::to_string));
            let base = ctx
                .get("site_url")
                .unwrap_or("https://zaarhub.com")
                .to_string();
            ctx.set(
                "set_password_link",
                format!(
                    "{}/set-password.html?token={}",
                    base.trim_end_matches('/'),
                    token
                ),
            );
            let r_subject = crate::merge_fields::render(&subj, &ctx);
            let r_html = crate::merge_fields::render(&html_src, &ctx);
            let r_text = text_src.map(|t| crate::merge_fields::render(&t, &ctx).text);
            (r_subject.text, r_html.text, r_text)
        }
        None => {
            let base = crate::merge_fields::MergeContext::for_network(db)
                .await
                .get("site_url")
                .unwrap_or("https://zaarhub.com")
                .to_string();
            let link = format!(
                "{}/set-password.html?token={}",
                base.trim_end_matches('/'),
                token
            );
            let greeting = match name.map(str::trim) {
                Some(n) if !n.is_empty() => format!("Hi {},", n),
                _ => "Hi,".to_string(),
            };
            let subject = "Set your password".to_string();
            let html = format!(
                r#"<!DOCTYPE html><html><head><meta charset="utf-8"></head>
<body style="font-family:Arial,sans-serif;max-width:480px;margin:40px auto;padding:20px;">
<div style="background:#f8f9fa;border-radius:12px;padding:32px;text-align:center;">
  <h1 style="color:#1e293b;margin:0 0 8px;">Set your password</h1>
  <p style="color:#64748b;font-size:14px;margin:0 0 16px;">{greeting} Your account is ready. Choose a password with the button below — this link works once and expires in 24 hours.</p>
  <p style="margin:24px 0;"><a href="{link}" style="background:#6366f1;color:#fff;text-decoration:none;padding:12px 24px;border-radius:8px;font-weight:600;">Set your password</a></p>
  <p style="color:#94a3b8;font-size:12px;word-break:break-all;">{link}</p>
</div>
<p style="text-align:center;color:#94a3b8;font-size:11px;margin-top:16px;">Multi-Directory — Powered by SwiftSoftware</p>
</body></html>"#
            );
            let text = format!(
                "Set your password\n\n{greeting} Your account is ready. Choose a password here:\n{link}\n\nThis link works once and expires in 24 hours.\n\n- Multi-Directory"
            );
            (subject, html, Some(text))
        }
    };

    send_rendered_email_for_directory(db, directory_id, to, &subject, &html, text.as_deref()).await
}

/// Could a SYSTEM message leave right now? Configuration only — no mail is sent.
///
/// Mirrors the in-house email service's SYSTEM-default rule (its `resolve_default_settings` plus
/// the guards at the top of its `send()`): the network's mail identity — the primary city's
/// Email/SMTP row, else the most recently saved row — must exist, name a supported transport,
/// carry a from address, and hold the piece that transport needs (a SMTP host, or an active
/// provider key).
///
/// This exists so a mail-dependent flow can refuse HONESTLY instead of promising a message that
/// can never arrive (t_forgot_honest). It is deliberately config-only and permissive: a provider
/// outage is not a configuration problem, so it is never reported here, and a check that is not
/// certain must not block the caller. `Err` carries the operator-facing reason (logged, never
/// shown to an end user as-is).
pub async fn mail_transport_ready(db: &PgPool) -> Result<(), String> {
    use sqlx::Row;

    let row = sqlx::query(
        "SELECT des.transport, des.from_email, des.smtp_host \
         FROM directory_email_settings des \
         JOIN directories d ON d.id = des.directory_id \
         ORDER BY d.is_primary DESC NULLS LAST, des.updated_at DESC \
         LIMIT 1",
    )
    .fetch_optional(db)
    .await
    .map_err(|e| format!("could not read the saved email settings: {e}"))?;

    let Some(row) = row else {
        return Err("no Email/SMTP settings have been saved yet".to_string());
    };

    let transport = row
        .try_get::<String, _>("transport")
        .map_err(|e| format!("transport column unreadable: {e}"))?
        .trim()
        .to_lowercase();
    let from_email = row
        .try_get::<String, _>("from_email")
        .map_err(|e| format!("from_email column unreadable: {e}"))?;
    let smtp_host = row
        .try_get::<String, _>("smtp_host")
        .map_err(|e| format!("smtp_host column unreadable: {e}"))?;

    if !matches!(
        transport.as_str(),
        "smtp" | "mailgun" | "sendgrid" | "sendiio"
    ) {
        return Err(format!(
            "the saved transport '{transport}' is not one of smtp/mailgun/sendgrid/sendiio"
        ));
    }
    if from_email.trim().is_empty() {
        return Err("the saved from-address is empty".to_string());
    }
    if transport == "smtp" {
        return if smtp_host.trim().is_empty() {
            Err("the saved SMTP host is empty".to_string())
        } else {
            Ok(())
        };
    }

    // An API transport needs an active key with credentials stored (plaintext or sealed).
    let keys: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM provider_keys \
         WHERE provider = $1 AND is_active = true \
           AND (TRIM(api_key) <> '' OR COALESCE(octet_length(api_key_encrypted), 0) > 0)",
    )
    .bind(&transport)
    .fetch_one(db)
    .await
    .map_err(|e| format!("could not read provider keys: {e}"))?;

    if keys == 0 {
        return Err(format!("no active '{transport}' key is saved"));
    }
    Ok(())
}

/// Card B76 — the two-step claim verification mail.
///
/// `link` is the absolute confirm URL; when the claim was AUTO-accepted, `temp_password` carries
/// the dashboard credentials so the same mail both proves ownership and hands over the login.
/// Uses the DB template `claim_verification` when the admin has configured one; otherwise an
/// inline fallback. Fails gracefully (an unconfigured transport is an Err the caller logs — the
/// claim row is already saved and the token stays valid).
pub async fn send_claim_verification_email(
    db: &PgPool,
    directory_id: Option<Uuid>,
    to: &str,
    business_name: &str,
    link: &str,
    temp_password: Option<&str>,
) -> Result<(), String> {
    let (subject, html, text) = match crate::handlers::email::resolve_system_template(
        db,
        "claim_verification",
        None,
    )
    .await
    {
        Some((subj, html_src, text_src)) => {
            let mut ctx = crate::merge_fields::MergeContext::for_network(db).await;
            ctx.set("business_name", business_name);
            ctx.set("verify_link", link);
            ctx.set("link", link);
            ctx.set("email", to);
            ctx.set_opt("temp_password", temp_password.map(str::to_string));
            let r_subject = crate::merge_fields::render(&subj, &ctx);
            let r_html = crate::merge_fields::render(&html_src, &ctx);
            let r_text = text_src.map(|t| crate::merge_fields::render(&t, &ctx).text);
            (r_subject.text, r_html.text, r_text)
        }
        None => {
            let creds_block = match temp_password {
                Some(p) => format!(
                    "<p style=\"color:#1e293b;font-size:14px;\">Your account is ready. Sign in with this temporary password and change it after your first login:</p>\
                     <div style=\"background:#fff;border:2px dashed #6366f1;border-radius:8px;padding:12px 20px;display:inline-block;margin:8px 0 16px;\"><code style=\"font-size:20px;font-weight:700;color:#6366f1;\">{p}</code></div>"
                ),
                None => "<p style=\"color:#1e293b;font-size:14px;\">We could not match your email domain to the listing automatically. Confirm you own this business by clicking below.</p>".to_string(),
            };
            let subject = format!("Confirm your listing: {business_name}");
            let html = format!(
                r#"<!DOCTYPE html><html><head><meta charset="utf-8"></head>
<body style="font-family:Arial,sans-serif;max-width:480px;margin:40px auto;padding:20px;">
<div style="background:#f8f9fa;border-radius:12px;padding:32px;text-align:center;">
  <h1 style="color:#1e293b;margin:0 0 8px;">Confirm your listing</h1>
  <p style="color:#64748b;font-size:14px;margin:0 0 16px;">{business_name}</p>
  {creds_block}
  <p style="margin:24px 0;"><a href="{link}" style="background:#6366f1;color:#fff;text-decoration:none;padding:12px 24px;border-radius:8px;font-weight:600;">Confirm ownership</a></p>
  <p style="color:#94a3b8;font-size:12px;word-break:break-all;">{link}</p>
</div>
<p style="text-align:center;color:#94a3b8;font-size:11px;margin-top:16px;">Multi-Directory — Powered by SwiftSoftware</p>
</body></html>"#
            );
            let text = match temp_password {
                Some(p) => format!(
                    "Confirm your listing: {business_name}\n\nTemporary password: {p}\n\nConfirm ownership: {link}\n\n- Multi-Directory"
                ),
                None => format!(
                    "Confirm your listing: {business_name}\n\nConfirm you own this business: {link}\n\n- Multi-Directory"
                ),
            };
            (subject, html, Some(text))
        }
    };

    send_rendered_email_for_directory(db, directory_id, to, &subject, &html, text.as_deref()).await
}

/// Card B76 — tell the platform admin a claim is waiting for MANUAL review (the domain did not
/// match, so it was not auto-accepted). Best-effort: an unconfigured transport logs and moves on.
///
/// Returns `Ok(true)` when the notice was handed to the carrier, `Ok(false)` when it was
/// deliberately skipped because the claim belongs to a test/proof record — the caller must not
/// report "sent" for a skip (the console and the log have to tell the truth).
pub async fn send_claim_review_notice(
    admin_email: &str,
    business_name: &str,
    claimant_email: &str,
    link: &str,
) -> Result<bool, String> {
    // Test/proof records must NEVER email the admin (David, 2026-11-05).
    // The verification harness creates "Proof Cafe"/"ZZ …" businesses claimed from
    // @example.test addresses; each run was firing a real claim email. Skip them.
    let bn = business_name.to_ascii_lowercase();
    let ce = claimant_email.to_ascii_lowercase();
    let test_business = bn.starts_with("zz") || bn.contains("impbase") || bn.contains("proof cafe");
    let test_email = ce.ends_with("@example.test")
        || ce.ends_with("@example.com")
        || ce.ends_with(".invalid")
        || ce.ends_with(".dev")
        || ce.starts_with("zz-")
        || ce.starts_with("scan-proof-");
    if test_business || test_email {
        tracing::info!("[claim] manual-review notice skipped: test/proof record ({business_name})");
        return Ok(false);
    }
    let subject = format!("Claim needs review: {business_name}");
    let html = format!(
        r#"<!DOCTYPE html><html><head><meta charset="utf-8"></head>
<body style="font-family:Arial,sans-serif;max-width:520px;margin:40px auto;padding:20px;">
<div style="background:#e6f7f4;border:1px solid #fdba74;border-radius:12px;padding:24px;">
  <h2 style="color:#9a3412;margin:0 0 8px;">A claim needs manual review</h2>
  <p style="color:#334155;font-size:14px;"><strong>{business_name}</strong> was claimed by <strong>{claimant_email}</strong>.</p>
  <p style="color:#334155;font-size:14px;">The email domain did not match the listing, so it was not auto-accepted. Review it in the admin panel.</p>
  <p style="margin:20px 0;"><a href="{link}" style="background:#6366f1;color:#fff;text-decoration:none;padding:10px 20px;border-radius:8px;font-weight:600;">Open the admin panel</a></p>
</div>
</body></html>"#
    );
    let text = format!(
        "Claim needs manual review\n\n{business_name} was claimed by {claimant_email}.\nReview: {link}\n"
    );
    send_rendered_email(admin_email, &subject, &html, Some(&text))
        .await
        .map(|_| true)
}

/// Is `email` an address that can never receive mail? `ADMIN_EMAIL` ships with the placeholder
/// default `admin@example.com`; the reserved `example.*` / `.invalid` domains have no MX record at
/// all, so mailing one is a guaranteed hard bounce (measured 2026-10-16: every "Claim needs review"
/// notice answered "No MX for example.com, domain accepts no mail", so the notice was lost AND the
/// shared sending domain collected the failure).
fn is_unreachable_placeholder(email: &str) -> bool {
    let domain = match email.rsplit_once('@') {
        Some((_, d)) => d.trim().trim_end_matches('.').to_ascii_lowercase(),
        None => return true,
    };
    domain.is_empty()
        || domain == "example.com"
        || domain == "example.org"
        || domain == "example.net"
        || domain.ends_with(".example.com")
        || domain.ends_with(".example.org")
        || domain.ends_with(".example.net")
        || domain.ends_with(".invalid")
        || domain.ends_with(".test")
}

/// The address the platform operator's own notices go to.
///
/// `ADMIN_EMAIL` is the configured value, but its shipped default is a placeholder that can never
/// receive mail, so an unreachable value falls back to the platform operator's own login (the
/// earliest active `super_admin` account, which the admin panel manages). `Ok(None)` means no
/// reachable address exists — the caller must log and SKIP rather than mail a domain that cannot
/// accept, which is what "fail gracefully when unconfigured" means here.
pub async fn platform_notice_email(
    db: &PgPool,
    configured: &str,
) -> Result<Option<String>, sqlx::Error> {
    let configured = configured.trim();
    if !configured.is_empty() && !is_unreachable_placeholder(configured) {
        return Ok(Some(configured.to_string()));
    }
    sqlx::query_scalar::<_, String>(
        "SELECT email FROM users \
         WHERE role = 'super_admin' AND is_active \
         ORDER BY created_at, email LIMIT 1",
    )
    .fetch_optional(db)
    .await
}

/// Send an already-rendered message through the in-house email service. Returns Err with the
/// service's own words on failure; a "skipped" (unconfigured transport) is an Err because the
/// caller asked for mail and it was not delivered — it must never look like a success.
pub async fn send_rendered_email(
    to: &str,
    subject: &str,
    html: &str,
    text: Option<&str>,
) -> Result<(), String> {
    let payload = json!({
        "to": to,
        "subject": subject,
        "html": html,
        "text": text,
    });

    let client = reqwest::Client::new();
    let resp = client
        .post(format!("{}/send", service_url()))
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("Email service unreachable on {}: {}", service_url(), e))?;

    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("Email service returned {}: {}", status, body));
    }
    // The service answers 200 with {"status":"sent"|"skipped"|"error"} — a skip is
    // not an error: the reset code is still valid, the admin just has not finished
    // configuring the transport.
    if body.contains("\"status\":\"sent\"") || body.contains("\"status\": \"sent\"") {
        Ok(())
    } else {
        tracing::warn!("[email] system mail not delivered: {}", body);
        Err(format!("Email service did not deliver: {}", body))
    }
}

/// Directory-scoped system send (B91). Appends the directory's configured email signature (when
/// one is set) to the rendered message, then delivers it through the in-house service.
///
/// Every system mail that knows its directory goes through here so the admin's signature is
/// applied automatically — the behaviour this module documents — instead of only the reminder
/// path. A `None` directory (e.g. a platform login mail) is delivered unchanged.
pub async fn send_rendered_email_for_directory(
    db: &PgPool,
    directory_id: Option<Uuid>,
    to: &str,
    subject: &str,
    html: &str,
    text: Option<&str>,
) -> Result<(), String> {
    let (html, text) = match directory_id {
        Some(dir_id) => {
            let sig = crate::handlers::email::get_directory_signature(db, dir_id).await;
            crate::handlers::email::append_signature(html, text, &sig)
        }
        None => (html.to_string(), text.map(str::to_string)),
    };
    send_rendered_email(to, subject, &html, text.as_deref()).await
}
