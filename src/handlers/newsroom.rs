//! ZaarHub PR newsroom — server-rendered draft preview (phase 1, build only).
//!
//! Faithful port of the SwiftImpact spec packet
//! (`/opt/swift/docs/xride-newsroom-clicksites-handoff-20261225/reference/`):
//! the same canonical-text + sha256 approval unit, the same DB gate contract, and
//! the same UNAPPROVED draft rendering (red banner, `robots: noindex, nofollow`,
//! `creativeWorkStatus: Draft`, no `datePublished`, no sitemap entry, no nav link).
//!
//! Phase 1 renders ONLY. There is no approval row and no distribution row — the
//! release below renders as a draft preview and nothing is published or sent.
//! The approval-before-publish gates live IN THE DATABASE (migration
//! `244_newsroom.sql` triggers), not in this renderer.

use crate::AppState;
use axum::{
    extract::{Path, State},
    response::{Html, IntoResponse},
};
use sqlx::Row;
use std::collections::HashMap;

/// ZaarHub brand image (same asset the live site serves as its favicon).
const OG_IMAGE: &str = "https://zaarhub.com/favicon.svg";
/// The one newsroom this multi-directory app owns (the network itself).
const NEWSROOM_SLUG: &str = "zaarhub";

/// HTML-escape for text/attribute interpolation (mirrors `html.escape(quote=True)`).
fn h(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// The approval unit: `canonical_text(release)` is the EXACT text David approves,
/// and `final_text_sha256` pins it. This is a byte-for-byte port of the reference
/// `canonical_text` — the two trailing-space lines (`QUOTE: `, `QUOTE ATTRIBUTION: `)
/// are deliberate and part of the hash.
fn canonical_text(r: &Release) -> String {
    let quote = r.quote_text.trim();
    let quote_line = if quote.is_empty() {
        String::new()
    } else {
        format!("\"{}\"", quote)
    };
    vec![
        format!("HEADLINE: {}", r.headline.trim()),
        format!("SUBHEADLINE: {}", r.subheadline.trim()),
        format!("DATELINE: {}", r.dateline.trim()),
        "BODY:".to_string(),
        r.body_md.trim().to_string(),
        format!("QUOTE: {}", quote_line),
        format!("QUOTE ATTRIBUTION: {}", r.quote_attribution.trim()),
        "BOILERPLATE:".to_string(),
        r.boilerplate.trim().to_string(),
        "ABOUT:".to_string(),
        r.about_text.trim().to_string(),
        "CONTACT:".to_string(),
        r.contact_block.trim().to_string(),
    ]
    .join("\n")
}

fn sha256_hex(text: &str) -> String {
    let d = ring::digest::digest(&ring::digest::SHA256, text.as_bytes());
    hex::encode(d.as_ref())
}

struct Newsroom {
    id: i64,
    business_name: String,
    base_url: String,
    newsroom_path: String,
    press_contact_name: String,
    press_contact_email: String,
    press_contact_url: Option<String>,
    press_contact_note: Option<String>,
}

struct Release {
    id: i64,
    slug: String,
    version: i32,
    status: String,
    headline: String,
    subheadline: String,
    dateline: String,
    body_md: String,
    quote_text: String,
    quote_attribution: String,
    boilerplate: String,
    about_text: String,
    contact_block: String,
    final_text_sha256: String,
    approved_at: Option<String>,
    published_at: Option<String>,
    updated_at: String,
}

struct Approval {
    release_id: i64,
    release_version: i32,
    final_text_sha256: String,
    approved_at: String,
    approved_by: String,
    recorded_by: String,
}

/// Gate state for one release — mirrors the reference `release_gate_state`.
struct Gate {
    recomputed: String,
    hash_ok: bool,
    approval: Option<Approval>,
    published_ok: bool,
}

fn release_gate_state(rel: &Release, approvals: &HashMap<(i64, i32, String), Approval>) -> Gate {
    let recomputed = sha256_hex(&canonical_text(rel));
    let hash_ok = recomputed == rel.final_text_sha256;
    let approval = approvals
        .get(&(rel.id, rel.version, rel.final_text_sha256.clone()))
        .map(|a| Approval {
            release_id: a.release_id,
            release_version: a.release_version,
            final_text_sha256: a.final_text_sha256.clone(),
            approved_at: a.approved_at.clone(),
            approved_by: a.approved_by.clone(),
            recorded_by: a.recorded_by.clone(),
        });
    let published_ok =
        approval.is_some() && hash_ok && (rel.status == "approved" || rel.status == "published");
    Gate {
        recomputed,
        hash_ok,
        approval,
        published_ok,
    }
}

async fn load_newsroom(pool: &sqlx::PgPool) -> Option<Newsroom> {
    let row = sqlx::query(
        "SELECT id, business_name, base_url, newsroom_path, press_contact_name, \
                press_contact_email, press_contact_url, press_contact_note \
         FROM newsroom WHERE slug = $1 AND is_active = true LIMIT 1",
    )
    .bind(NEWSROOM_SLUG)
    .fetch_optional(pool)
    .await
    .map_err(|e| eprintln!("newsroom: load failed: {e}"))
    .ok()??;
    Some(Newsroom {
        id: row.try_get("id").unwrap_or_default(),
        business_name: row.try_get("business_name").unwrap_or_default(),
        base_url: row.try_get("base_url").unwrap_or_default(),
        newsroom_path: row.try_get("newsroom_path").unwrap_or_default(),
        press_contact_name: row.try_get("press_contact_name").unwrap_or_default(),
        press_contact_email: row.try_get("press_contact_email").unwrap_or_default(),
        press_contact_url: row.try_get("press_contact_url").unwrap_or(None),
        press_contact_note: row.try_get("press_contact_note").unwrap_or(None),
    })
}

async fn load_releases(pool: &sqlx::PgPool, newsroom_id: i64) -> Vec<Release> {
    let rows = sqlx::query(
        "SELECT id, slug, version, status, headline, subheadline, dateline, body_md, \
                quote_text, quote_attribution, boilerplate, about_text, contact_block, \
                final_text_sha256, approved_at, published_at, updated_at \
         FROM \"release\" WHERE newsroom_id = $1 \
         ORDER BY COALESCE(published_at, updated_at) DESC, id DESC",
    )
    .bind(newsroom_id)
    .fetch_all(pool)
    .await
    .map_err(|e| eprintln!("newsroom: releases load failed: {e}"))
    .unwrap_or_default();

    rows.iter()
        .map(|r| Release {
            id: r.try_get("id").unwrap_or_default(),
            slug: r.try_get("slug").unwrap_or_default(),
            version: r.try_get("version").unwrap_or_default(),
            status: r.try_get("status").unwrap_or_default(),
            headline: r.try_get("headline").unwrap_or_default(),
            subheadline: r.try_get("subheadline").unwrap_or_default(),
            dateline: r.try_get("dateline").unwrap_or_default(),
            body_md: r.try_get("body_md").unwrap_or_default(),
            quote_text: r.try_get("quote_text").unwrap_or_default(),
            quote_attribution: r.try_get("quote_attribution").unwrap_or_default(),
            boilerplate: r.try_get("boilerplate").unwrap_or_default(),
            about_text: r.try_get("about_text").unwrap_or_default(),
            contact_block: r.try_get("contact_block").unwrap_or_default(),
            final_text_sha256: r.try_get("final_text_sha256").unwrap_or_default(),
            approved_at: r.try_get("approved_at").unwrap_or(None),
            published_at: r.try_get("published_at").unwrap_or(None),
            updated_at: r.try_get("updated_at").unwrap_or_default(),
        })
        .collect()
}

async fn load_approvals(pool: &sqlx::PgPool) -> HashMap<(i64, i32, String), Approval> {
    let rows = sqlx::query(
        "SELECT release_id, release_version, final_text_sha256, approved_at, \
                approved_by, recorded_by FROM release_approval",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| eprintln!("newsroom: approvals load failed: {e}"))
    .unwrap_or_default();

    let mut map = HashMap::new();
    for r in &rows {
        let rel_id: i64 = r.try_get("release_id").unwrap_or_default();
        let ver: i32 = r.try_get("release_version").unwrap_or_default();
        let sha: String = r.try_get("final_text_sha256").unwrap_or_default();
        map.insert(
            (rel_id, ver, sha.clone()),
            Approval {
                release_id: rel_id,
                release_version: ver,
                final_text_sha256: sha,
                approved_at: r.try_get("approved_at").unwrap_or_default(),
                approved_by: r.try_get("approved_by").unwrap_or_default(),
                recorded_by: r.try_get("recorded_by").unwrap_or_default(),
            },
        );
    }
    map
}

fn newsroom_rel(nr: &Newsroom) -> String {
    format!("/{}/", nr.newsroom_path.trim_matches('/'))
}

fn release_rel(nr: &Newsroom, slug: &str) -> String {
    format!("{}{}/", newsroom_rel(nr), slug)
}

fn newsroom_url(nr: &Newsroom) -> String {
    format!(
        "{}/{}/",
        nr.base_url.trim_end_matches('/'),
        nr.newsroom_path.trim_matches('/')
    )
}

fn release_url(nr: &Newsroom, slug: &str) -> String {
    format!("{}{}/", newsroom_url(nr), slug)
}

fn paragraphs(body_md: &str) -> String {
    body_md
        .split("\n\n")
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .map(|p| format!("      <p>{}</p>", h(p)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn press_contact_block(nr: &Newsroom) -> String {
    let mut out = String::new();
    out.push_str("    <section class=\"nr-block nr-press\">\n");
    out.push_str("      <h2>Press contact</h2>\n");
    out.push_str(&format!(
        "      <p><strong>{}</strong><br>{}</p>\n",
        h(&nr.business_name),
        h(&nr.press_contact_name)
    ));
    out.push_str(&format!(
        "      <p><a href=\"mailto:{}\">{}</a></p>\n",
        h(&nr.press_contact_email),
        h(&nr.press_contact_email)
    ));
    if let Some(url) = &nr.press_contact_url {
        if !url.trim().is_empty() {
            out.push_str(&format!(
                "      <p><a href=\"{}\">{}</a></p>\n",
                h(url),
                h(nr.press_contact_note
                    .as_deref()
                    .unwrap_or("Contact ZaarHub"))
            ));
        }
    }
    out.push_str("    </section>\n");
    out
}

fn jsonld_script(obj: &serde_json::Value) -> String {
    let raw = serde_json::to_string(obj)
        .unwrap_or_else(|_| "{}".to_string())
        .replace("</", "<\\/");
    format!("<script type=\"application/ld+json\">\n{}\n</script>", raw)
}

fn release_jsonld(nr: &Newsroom, rel: &Release, gate: &Gate) -> serde_json::Value {
    let url = release_url(nr, &rel.slug);
    let desc = if !rel.subheadline.is_empty() {
        rel.subheadline.clone()
    } else {
        rel.headline.clone()
    };
    let mut obj = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "NewsArticle",
        "headline": rel.headline,
        "description": desc,
        "url": url,
        "mainEntityOfPage": {"@type": "WebPage", "@id": url},
        "articleSection": "Press Release",
        "inLanguage": "en-US",
        "author": {"@type": "Organization", "name": nr.business_name, "url": format!("{}/", nr.base_url.trim_end_matches('/'))},
        "publisher": {"@type": "Organization", "name": nr.business_name,
                      "logo": {"@type": "ImageObject", "url": OG_IMAGE}},
        "isAccessibleForFree": true,
    });
    if gate.published_ok {
        obj["datePublished"] = serde_json::Value::String(
            rel.published_at
                .clone()
                .or_else(|| rel.approved_at.clone())
                .unwrap_or_default(),
        );
        obj["dateModified"] = serde_json::Value::String(rel.updated_at.clone());
        obj["creativeWorkStatus"] = serde_json::Value::String("Published".to_string());
    } else {
        obj["dateCreated"] = serde_json::Value::String(rel.updated_at.clone());
        obj["dateModified"] = serde_json::Value::String(rel.updated_at.clone());
        obj["creativeWorkStatus"] = serde_json::Value::String("Draft".to_string());
        obj["isBasedOn"] = serde_json::json!({
            "@type": "CreativeWork",
            "name": "UNAPPROVED SAMPLE — not for publication"
        });
    }
    obj
}

fn release_body(nr: &Newsroom, rel: &Release, gate: &Gate) -> String {
    let unapproved = !gate.published_ok;
    let mut out = String::new();
    if unapproved {
        out.push_str("  <div class=\"nr-banner\"><strong>Unapproved draft preview</strong> &mdash; sample text for layout review only. Not for publication, not for distribution, not indexed (robots: noindex).</div>\n");
    }
    out.push_str("  <section class=\"nr-section\">\n");
    out.push_str("    <div class=\"container nr-article\">\n");
    out.push_str(&format!(
        "      <p class=\"nr-crumbs\"><a href=\"{}\">Newsroom</a> / {}</p>\n",
        newsroom_rel(nr),
        h(&rel.slug)
    ));
    if unapproved {
        out.push_str(&format!(
            "      <p class=\"nr-item-foot\"><span class=\"nr-pill nr-pill-unapproved\">Unapproved</span> version {} &middot; no approval row</p>\n",
            rel.version
        ));
    }
    out.push_str("      <p class=\"nr-kicker\">Press release</p>\n");
    out.push_str(&format!("      <h1>{}</h1>\n", h(&rel.headline)));
    if !rel.subheadline.is_empty() {
        out.push_str(&format!(
            "      <p class=\"nr-sub\">{}</p>\n",
            h(&rel.subheadline)
        ));
    }
    if !rel.dateline.is_empty() {
        out.push_str(&format!(
            "      <p class=\"nr-dateline\">{}</p>\n",
            h(&rel.dateline)
        ));
    }
    out.push_str(&paragraphs(&rel.body_md));
    out.push('\n');
    if !rel.quote_text.trim().is_empty() {
        out.push_str("      <figure class=\"nr-quote\">\n");
        out.push_str(&format!(
            "        <blockquote>{}</blockquote>\n",
            h(rel.quote_text.trim())
        ));
        if !rel.quote_attribution.trim().is_empty() {
            out.push_str(&format!(
                "        <figcaption>&mdash; {}</figcaption>\n",
                h(rel.quote_attribution.trim())
            ));
        }
        out.push_str("      </figure>\n");
    }
    out.push_str("    <section class=\"nr-block\">\n");
    out.push_str(&format!("      <h2>About {}</h2>\n", h(&nr.business_name)));
    for block in [&rel.boilerplate, &rel.about_text] {
        for p in block
            .split("\n\n")
            .map(|x| x.trim())
            .filter(|x| !x.is_empty())
        {
            out.push_str(&format!("      <p>{}</p>\n", h(p)));
        }
    }
    out.push_str("    </section>\n");
    if !rel.contact_block.trim().is_empty() {
        out.push_str("    <section class=\"nr-block\">\n");
        out.push_str("      <h2>Media contact</h2>\n");
        for p in rel
            .contact_block
            .split("\n\n")
            .map(|x| x.trim())
            .filter(|x| !x.is_empty())
        {
            out.push_str(&format!("      <p>{}</p>\n", h(p)));
        }
        out.push_str("    </section>\n");
    }
    out.push_str(&press_contact_block(nr));
    // Approval status block — visible proof of the gate.
    out.push_str("    <section class=\"nr-block nr-approval\">\n");
    out.push_str("      <h2>Release status</h2>\n");
    out.push_str("      <dl>\n");
    out.push_str(&format!(
        "        <dt>Status</dt><dd>{}</dd>\n",
        h(&rel.status)
    ));
    out.push_str(&format!(
        "        <dt>Version</dt><dd>{}</dd>\n",
        rel.version
    ));
    out.push_str(&format!(
        "        <dt>Text hash (sha256)</dt><dd class=\"nr-hash\">{}</dd>\n",
        h(&rel.final_text_sha256)
    ));
    match &gate.approval {
        Some(a) => {
            out.push_str(&format!(
                "        <dt>Approved</dt><dd>{} by {} &middot; recorded by {}</dd>\n",
                h(&a.approved_at),
                h(&a.approved_by),
                h(&a.recorded_by)
            ));
        }
        None => {
            out.push_str("        <dt>Approved</dt><dd>NO &mdash; no approval row. David has not approved this text; it may not be published or distributed.</dd>\n");
        }
    }
    out.push_str("      </dl>\n");
    out.push_str("    </section>\n");
    out.push_str("    </div>\n");
    out.push_str("  </section>\n");
    out
}

fn release_card(nr: &Newsroom, rel: &Release, gate: &Gate) -> String {
    let approved = gate.published_ok;
    let pill = if approved {
        "<span class=\"nr-pill nr-pill-approved\">Approved</span>"
    } else {
        "<span class=\"nr-pill nr-pill-unapproved\">Unapproved</span>"
    };
    let date = rel
        .published_at
        .clone()
        .or_else(|| rel.approved_at.clone())
        .unwrap_or_else(|| rel.updated_at.clone());
    let date = date.chars().take(10).collect::<String>();
    let lede = if !rel.subheadline.is_empty() {
        rel.subheadline.clone()
    } else {
        rel.body_md
            .split("\n\n")
            .next()
            .unwrap_or("")
            .chars()
            .take(200)
            .collect()
    };
    let mut foot = format!(
        "{} version {} &middot; sha256 <span class=\"nr-hash\">{}&hellip;</span>",
        pill,
        rel.version,
        h(&rel.final_text_sha256.chars().take(16).collect::<String>())
    );
    if !date.is_empty() {
        foot = format!("{} &middot; {}", h(&date), foot);
    }
    format!(
        "    <li class=\"nr-item\">\n      <h3><a href=\"{}\">{}</a></h3>\n      <p>{}</p>\n      <p class=\"nr-item-foot\">{}</p>\n    </li>\n",
        release_rel(nr, &rel.slug),
        h(&rel.headline),
        h(&lede),
        foot
    )
}

fn index_body(nr: &Newsroom, releases: &[&Release], gates: &HashMap<i64, Gate>) -> String {
    let approved: Vec<&Release> = releases
        .iter()
        .copied()
        .filter(|r| gates.get(&r.id).map(|g| g.published_ok).unwrap_or(false))
        .collect();
    let drafts: Vec<&Release> = releases
        .iter()
        .copied()
        .filter(|r| !gates.get(&r.id).map(|g| g.published_ok).unwrap_or(false))
        .collect();

    let mut out = String::new();
    if !drafts.is_empty() {
        out.push_str("  <div class=\"nr-banner\"><strong>Draft previews only</strong> &mdash; nothing on this page is approved for publication or distribution. Drafts are noindex.</div>\n");
    }
    out.push_str("  <section class=\"nr-hero\">\n");
    out.push_str("    <div class=\"container nr-hero-inner\">\n");
    out.push_str(&format!(
        "      <h1>{} Newsroom</h1>\n",
        h(&nr.business_name)
    ));
    out.push_str(&format!(
        "      <p class=\"nr-hero-sub\">Announcements, launches and company updates from {}.</p>\n",
        h(&nr.business_name)
    ));
    out.push_str("    </div>\n  </section>\n");

    out.push_str("  <section class=\"nr-section\">\n    <div class=\"container\">\n");
    out.push_str("      <h2>Releases</h2>\n");
    if approved.is_empty() {
        out.push_str("      <p class=\"nr-lede\">No approved releases yet. A release appears here only after David approves its exact final text (approval row + sha256-pinned version).</p>\n");
    } else {
        out.push_str("      <ul class=\"nr-list\">\n");
        for r in &approved {
            out.push_str(&release_card(nr, r, &gates[&r.id]));
        }
        out.push_str("      </ul>\n");
    }
    out.push_str("    </div>\n  </section>\n");

    if !drafts.is_empty() {
        out.push_str(
            "  <section class=\"nr-section nr-section-alt\">\n    <div class=\"container\">\n",
        );
        out.push_str("      <h2>Draft previews &mdash; UNAPPROVED</h2>\n");
        out.push_str("      <p class=\"nr-lede\">Working drafts for layout review. Not published, not distributed, not indexed. Each one shows its text hash and version; it moves to <em>Releases</em> only after an approval row exists.</p>\n");
        out.push_str("      <ul class=\"nr-list\">\n");
        for r in &drafts {
            out.push_str(&release_card(nr, r, &gates[&r.id]));
        }
        out.push_str("      </ul>\n");
        out.push_str("    </div>\n  </section>\n");
    }

    out.push_str("  <section class=\"nr-section\">\n    <div class=\"container\">\n");
    out.push_str("      <h2>Press contact</h2>\n");
    out.push_str("      <div class=\"nr-block nr-press\" style=\"margin-top:0\">\n");
    out.push_str(&format!(
        "        <p><strong>{}</strong><br>{}</p>\n",
        h(&nr.business_name),
        h(&nr.press_contact_name)
    ));
    out.push_str(&format!(
        "        <p><a href=\"mailto:{}\">{}</a></p>\n",
        h(&nr.press_contact_email),
        h(&nr.press_contact_email)
    ));
    if let Some(url) = &nr.press_contact_url {
        if !url.trim().is_empty() {
            out.push_str(&format!(
                "        <p><a href=\"{}\">{}</a></p>\n",
                h(url),
                h(nr.press_contact_note
                    .as_deref()
                    .unwrap_or("Contact ZaarHub"))
            ));
        }
    }
    if let Some(note) = &nr.press_contact_note {
        if !note.trim().is_empty() {
            out.push_str(&format!("        <p>{}</p>\n", h(note)));
        }
    }
    out.push_str("      </div>\n    </div>\n  </section>\n");
    out
}

fn page(
    title: &str,
    description: &str,
    canonical: &str,
    og_type: &str,
    og_title: &str,
    og_description: &str,
    og_url: &str,
    robots: &str,
    jsonld: &str,
    body: &str,
    shell: &str,
    footer: &str,
) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<link rel="canonical" href="{canonical}">
{robots}
<meta property="og:type" content="{og_type}">
<meta property="og:site_name" content="ZaarHub">
<meta property="og:title" content="{og_title}">
<meta property="og:description" content="{og_description}">
<meta property="og:url" content="{og_url}">
<meta property="og:image" content="{og_image}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="{og_title}">
<meta name="twitter:description" content="{og_description}">
{jsonld}
{newsroom_css}
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
{agent_hub}
</head>
<body>
{shell}
<main id="main">
{body}
</main>
{footer}
{cookie_banner}
{ada}
</body>
</html>"#,
        title = title,
        description = description,
        canonical = canonical,
        robots = robots,
        og_type = og_type,
        og_title = og_title,
        og_description = og_description,
        og_url = og_url,
        og_image = OG_IMAGE,
        jsonld = jsonld,
        newsroom_css = NEWSROOM_CSS,
        agent_hub = crate::handlers::zaarhub_ssr::AGENT_HUB_EMBED,
        shell = shell,
        body = body,
        footer = footer,
        cookie_banner = crate::handlers::zaarhub_ssr::COOKIE_BANNER,
        ada = crate::handlers::zaarhub_ssr::ADA_LOADER,
    )
}

/// GET /newsroom (index) — renders the ZaarHub newsroom landing page.
pub async fn render_newsroom_index(State(state): State<AppState>) -> axum::response::Response {
    let nr = match load_newsroom(&state.db).await {
        Some(nr) => nr,
        None => {
            return (axum::http::StatusCode::NOT_FOUND, "newsroom not found").into_response();
        }
    };

    let releases = load_releases(&state.db, nr.id).await;
    let approvals = load_approvals(&state.db).await;

    // Latest version per slug wins the permalink; older versions never render.
    let mut latest: HashMap<String, &Release> = HashMap::new();
    for r in &releases {
        match latest.get(&r.slug) {
            Some(cur) if cur.version >= r.version => {}
            _ => {
                latest.insert(r.slug.clone(), r);
            }
        }
    }
    let visible: Vec<&Release> = releases
        .iter()
        .filter(|r| latest.get(&r.slug).map(|l| l.id == r.id).unwrap_or(false))
        .collect();

    let mut gates: HashMap<i64, Gate> = HashMap::new();
    for r in &visible {
        gates.insert(r.id, release_gate_state(r, &approvals));
    }

    let any_approved = visible
        .iter()
        .any(|r| gates.get(&r.id).map(|g| g.published_ok).unwrap_or(false));

    let url = newsroom_url(&nr);
    let title = format!("Newsroom | {}", nr.business_name);
    let description = format!(
        "Press releases and company announcements from {}.",
        nr.business_name
    );
    let jsonld = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "CollectionPage",
        "name": format!("{} Newsroom", nr.business_name),
        "url": url,
        "description": format!("Press releases and company announcements from {}.", nr.business_name),
        "publisher": {"@type": "Organization", "name": nr.business_name,
                      "url": format!("{}/", nr.base_url.trim_end_matches('/')),
                      "logo": {"@type": "ImageObject", "url": OG_IMAGE}},
    });

    let robots = if any_approved {
        "<meta name=\"robots\" content=\"index, follow\">"
    } else {
        "<meta name=\"robots\" content=\"noindex, nofollow\">"
    };

    let shell = crate::handlers::zaarhub_ssr::shell_chrome(None, "");
    let footer = crate::handlers::zaarhub_ssr::footer_html(&state.db).await;
    let html = page(
        &h(&title),
        &h(&description),
        &h(&url),
        "website",
        &h(&format!("{} Newsroom", nr.business_name)),
        &h(&description),
        &h(&url),
        robots,
        &jsonld_script(&jsonld),
        &index_body(&nr, &visible, &gates),
        &shell,
        &footer,
    );
    Html(html).into_response()
}

/// GET /newsroom/{slug} — renders a single release permalink (draft preview).
pub async fn render_newsroom_release(
    Path(mut slug): Path<String>,
    State(state): State<AppState>,
) -> axum::response::Response {
    // The `.html` twin (`/newsroom/<slug>.html`) arrives as `<slug>.html` in the
    // single-segment param; strip it back to the bare slug before lookup.
    if let Some(stripped) = slug.strip_suffix(".html") {
        slug = stripped.to_string();
    }

    let nr = match load_newsroom(&state.db).await {
        Some(nr) => nr,
        None => {
            return (axum::http::StatusCode::NOT_FOUND, "newsroom not found").into_response();
        }
    };

    let releases = load_releases(&state.db, nr.id).await;
    let approvals = load_approvals(&state.db).await;

    // Latest version of this slug wins the permalink.
    let rel = releases
        .iter()
        .filter(|r| r.slug == slug)
        .max_by_key(|r| r.version);

    let rel = match rel {
        Some(rel) => rel,
        None => {
            return (axum::http::StatusCode::NOT_FOUND, "release not found").into_response();
        }
    };

    let gate = release_gate_state(rel, &approvals);
    if !gate.hash_ok {
        eprintln!(
            "newsroom: release {} final_text_sha256 does not match canonical_text (recomputed {}) — refusing to render",
            rel.id, gate.recomputed
        );
        return (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            "release hash mismatch",
        )
            .into_response();
    }

    let url = release_url(&nr, &rel.slug);
    let title = format!("{} | {} Newsroom", rel.headline, nr.business_name);
    let desc = if !rel.subheadline.is_empty() {
        rel.subheadline.clone()
    } else {
        rel.headline.clone()
    }
    .chars()
    .take(300)
    .collect::<String>();
    let unapproved = !gate.published_ok;
    let robots = if unapproved {
        "<meta name=\"robots\" content=\"noindex, nofollow\">"
    } else {
        "<meta name=\"robots\" content=\"index, follow\">"
    };

    let shell = crate::handlers::zaarhub_ssr::shell_chrome(None, "");
    let footer = crate::handlers::zaarhub_ssr::footer_html(&state.db).await;
    let html = page(
        &h(&title),
        &h(&desc),
        &h(&url),
        "article",
        &h(&title),
        &h(&desc),
        &h(&url),
        robots,
        &jsonld_script(&release_jsonld(&nr, rel, &gate)),
        &release_body(&nr, rel, &gate),
        &shell,
        &footer,
    );
    Html(html).into_response()
}

/// ZaarHub-branded newsroom styles (adapted from the spec packet's shell CSS to
/// the ZaarHub teal/dark brand tokens).
const NEWSROOM_CSS: &str = r#"<style>
:root{--zh-ink:#1a1a2e;--zh-teal:#157D97;--zh-dark:#0F172A;--zh-muted:#6b7280;--zh-line:#e5e7eb;--zh-surface:#f8f9fc;--zh-red:#B3261E;--zh-white:#fff}
.nr-banner{background:var(--zh-red);color:#fff;text-align:center;padding:10px 16px;font-size:.82rem;line-height:1.4;letter-spacing:.02em}
.nr-banner strong{font-weight:700}
.container{max-width:1120px;margin:0 auto;padding:0 22px}
.nr-hero{background:linear-gradient(135deg,var(--zh-dark),var(--zh-teal));color:#fff;padding:54px 0 50px}
.nr-hero-inner h1{margin:0 0 10px;font-size:clamp(1.9rem,4vw,2.8rem);line-height:1.12;letter-spacing:-.01em}
.nr-hero-sub{margin:0;font-size:1.02rem;color:rgba(255,255,255,.92);max-width:62ch}
.nr-section{padding:40px 0}
.nr-section-alt{background:var(--zh-surface);border-top:1px solid var(--zh-line);border-bottom:1px solid var(--zh-line)}
.nr-section h2{font-size:1.45rem;margin:0 0 14px;color:var(--zh-ink);letter-spacing:-.01em}
.nr-lede{color:var(--zh-muted);max-width:72ch;margin:0 0 20px}
.nr-crumbs{font-size:.85rem;color:var(--zh-muted);margin:0 0 18px}
.nr-crumbs a{color:var(--zh-muted);text-decoration:none;border-bottom:1px solid var(--zh-line)}
.nr-crumbs a:hover{color:var(--zh-teal);border-bottom-color:var(--zh-teal)}
.nr-list{list-style:none;margin:0;padding:0;display:grid;gap:18px}
.nr-item{background:var(--zh-white);border:1px solid var(--zh-line);border-left:4px solid var(--zh-teal);border-radius:14px;padding:22px 22px 20px}
.nr-item h3{margin:0 0 8px;font-size:1.2rem;line-height:1.3}
.nr-item h3 a{text-decoration:none;color:var(--zh-ink)}
.nr-item h3 a:hover{color:var(--zh-teal)}
.nr-item p{margin:0 0 10px;color:var(--zh-muted);font-size:.95rem}
.nr-item .nr-item-foot{margin:0;font-size:.82rem;color:var(--zh-muted)}
.nr-pill{display:inline-block;text-transform:uppercase;letter-spacing:.05em;font-size:.68rem;font-weight:700;padding:3px 9px;border-radius:999px;border:1px solid var(--zh-line);color:var(--zh-ink);background:var(--zh-surface);margin-right:8px;vertical-align:middle}
.nr-pill-unapproved{background:var(--zh-red);border-color:var(--zh-red);color:#fff}
.nr-pill-approved{border-color:var(--zh-teal);color:var(--zh-teal);background:#e6f7f4}
.nr-hash{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:.78rem;color:var(--zh-muted);word-break:break-all}
.nr-article{max-width:74ch}
.nr-article .nr-kicker{text-transform:uppercase;letter-spacing:.08em;font-size:.78rem;font-weight:700;color:var(--zh-teal);margin:0 0 10px}
.nr-article h1{margin:0 0 12px;font-size:clamp(1.7rem,3.6vw,2.4rem);line-height:1.16;letter-spacing:-.01em}
.nr-article .nr-sub{font-size:1.1rem;color:var(--zh-muted);margin:0 0 22px}
.nr-article .nr-dateline{font-size:.88rem;font-weight:700;color:var(--zh-ink);text-transform:uppercase;letter-spacing:.05em;margin:0 0 16px}
.nr-article p{color:var(--zh-muted);line-height:1.68;margin:0 0 16px}
.nr-quote{margin:26px 0;padding:20px 22px;border-left:4px solid var(--zh-teal);background:var(--zh-surface);border-radius:12px}
.nr-quote blockquote{margin:0 0 10px;font-size:1.05rem;line-height:1.55;color:var(--zh-ink)}
.nr-quote figcaption{font-size:.88rem;color:var(--zh-muted)}
.nr-block{margin:26px 0 0;padding:20px 22px;border:1px solid var(--zh-line);border-radius:12px;background:var(--zh-surface)}
.nr-block h2{margin:0 0 10px;font-size:1rem}
.nr-block p{margin:0 0 10px;font-size:.93rem;color:var(--zh-muted)}
.nr-block p:last-child{margin-bottom:0}
.nr-press a{color:var(--zh-teal)}
.nr-approval{font-size:.85rem;color:var(--zh-muted)}
.nr-approval dl{display:grid;grid-template-columns:max-content 1fr;gap:6px 14px;margin:0}
.nr-approval dt{text-transform:uppercase;letter-spacing:.04em;font-size:.72rem;font-weight:700;color:var(--zh-ink)}
.nr-approval dd{margin:0}
@media (max-width:760px){.nr-approval dl{grid-template-columns:1fr}}
</style>"#;
