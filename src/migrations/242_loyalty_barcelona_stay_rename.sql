-- 242_loyalty_barcelona_stay_rename.sql — the Spain reward-bank stay is Barcelona, Spain
-- (kanban t_bab7a7ae; David via Muse 2026-12-25, bus seq 9539).
--
-- The live "Complimentary Stay — Spain" bank item IS the Barcelona destination: external_ref 27,
-- banner "Barcelona: a city of wonders.", and the official inventory is 5 days / 4 nights (the
-- 4 days / 3 nights figure is Las Vegas id 41 and Nashville id 5355). So every customer-facing
-- label, note and guide must read "Barcelona, Spain" — not generic "Spain".
--
-- Data rename only (no DDL), so the baseline from-zero / live-noop schema proofs are unaffected.
-- Every statement is guarded on the OLD value, so it is idempotent and never overwrites a later
-- admin edit. It runs AFTER 226/230/240 in filename order, so a from-zero install also lands on
-- "Barcelona, Spain" without editing the already-applied seed files.
UPDATE public.loy_bank_items
   SET name = 'Complimentary Stay — Barcelona, Spain'
 WHERE provider_id = 'redeem_vacations'
   AND name = 'Complimentary Stay — Spain';

UPDATE public.loy_rewards
   SET name = 'Complimentary Stay — Barcelona, Spain'
 WHERE name = 'Complimentary Stay — Spain';

UPDATE public.loy_providers
   SET note = 'Complimentary stays: Las Vegas and Nashville 4 days / 3 nights; Barcelona, Spain 5 days / 4 nights; the customer pays taxes & fees.'
 WHERE id = 'redeem_vacations'
   AND note = 'Complimentary stays (4 days / 3 nights); the customer pays taxes & fees.';
