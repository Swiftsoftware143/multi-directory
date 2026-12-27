-- 248 — swap the NewOaks "chat with Zara" link for the Swift Agent Hub direct URL
-- (David 2026-12-27, Agent Hub migration). The seeded contact legal page pointed at
-- newoaks.ai/share/4a7eec…; Zara now lives on the Swift Agent Hub, so the "Chat with Zara"
-- CTA must resolve to her hosted fallback. Idempotent: a re-run finds no newoaks link and
-- no-ops. NewOaks is kept as backup — nothing in the NewOaks account is deleted.

UPDATE zaarhub_legal_pages
SET content = replace(
    content,
    'https://www.newoaks.ai/share/4a7eec943e374dc685b8674b39030b2d',
    'https://agents.mcontrol.fyi/c/zara-35617'
)
WHERE tenant_id = '00000000-0000-0000-0000-000000000001'::uuid
  AND content ILIKE '%newoaks.ai/share/%';
