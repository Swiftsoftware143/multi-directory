-- 253_city_question_dropdown.sql — the onboarding "city" question becomes a dropdown.
--
-- The city tag on a community member is the directory they signed up under (David, 2026-12-28),
-- so the "city" question must only ever yield a real directory city — never free text. Convert it
-- from `short_text` to `dropdown`, seeded with the network's city names (label = value = city).
-- Only surveys that actually contain a `city` question are touched; the question order is preserved.
UPDATE directory_surveys s
SET questions = (
    SELECT jsonb_agg(new_q ORDER BY ord)
    FROM (
        SELECT ord,
               CASE WHEN q->>'id' = 'city' THEN
                   jsonb_set(
                       jsonb_set(q, '{type}', '"dropdown"'),
                       '{options}',
                       COALESCE(city_opts, '[]'::jsonb)
                   )
               ELSE q END AS new_q
        FROM jsonb_array_elements(s.questions) WITH ORDINALITY AS elems(q, ord)
        CROSS JOIN LATERAL (
            SELECT jsonb_agg(jsonb_build_object('label', d.city, 'value', d.city)) AS city_opts
            FROM directories d
            WHERE d.network_id = s.network_id
              AND d.city IS NOT NULL AND d.city <> ''
        ) opts
    ) sub
)
WHERE s.questions::text LIKE '%"id": "city"%';
