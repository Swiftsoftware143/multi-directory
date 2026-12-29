-- 254 — point the "Chat with Zara" CTA at the chat custom domain (chat.zaarhub.com).
-- Migration 248 moved the link off NewOaks onto the Swift Agent Hub's old host
-- (agents.mcontrol.fyi/c/zara-35617). The hub now serves its own domain, so re-point
-- the seeded contact legal page. Idempotent: a re-run finds no agents.mcontrol.fyi link
-- and no-ops.

UPDATE zaarhub_legal_pages
SET content = replace(
    content,
    'https://agents.mcontrol.fyi/c/zara-35617',
    'https://chat.zaarhub.com/c/zara-35617'
)
WHERE tenant_id = '00000000-0000-0000-0000-000000000001'::uuid
  AND content ILIKE '%agents.mcontrol.fyi/c/zara-35617%';
