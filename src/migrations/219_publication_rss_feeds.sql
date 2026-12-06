-- 219_publication_rss_feeds.sql
--
-- Two caches behind GET https://zaarhub.com/feeds/<slug>.xml (kanban t_f199b266):
-- a public RSS 2.0 feed per ZaarHub publication, built from that publication's
-- own /articles.xml sitemap + article og: tags.
--
--   rss_feed_cache     — the LAST GOOD rendered feed per slug, plus when it was last
--                        refreshed. Postly polls at most every 15 minutes; a cold
--                        Letterman origin must degrade to the previous copy, never a 5xx.
--   rss_article_meta   — per-article og:title / og:description / og:image, so a refresh
--                        fetches only the handful of NEW article pages instead of all 25.
--
-- Additive and re-runnable: CREATE TABLE IF NOT EXISTS only.

CREATE TABLE IF NOT EXISTS rss_feed_cache (
    slug             text PRIMARY KEY,
    xml              text NOT NULL,
    item_count       integer NOT NULL DEFAULT 0,
    newest_pub_date  timestamptz,
    refreshed_at     timestamptz NOT NULL DEFAULT now(),
    last_good_at     timestamptz NOT NULL DEFAULT now(),
    source_ok        boolean NOT NULL DEFAULT true
);

CREATE TABLE IF NOT EXISTS rss_article_meta (
    url           text PRIMARY KEY,
    title         text NOT NULL,
    description   text NOT NULL DEFAULT '',
    image_url     text,
    published_at  timestamptz,
    fetched_at    timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS rss_article_meta_fetched_at_idx
    ON rss_article_meta (fetched_at);
