-- 240_loyalty_reward_bank_official_inventory.sql — official Redeem Vacations destination ids
-- and the Spain nights correction (David 2026-12-25, kanban t_e46b735d).
--
-- The 226 seed left the three resort stays with an empty external_ref and stamped Spain with the
-- same "4 days / 3 nights" as the two domestic stays. The LIVE Marketing Boost inventory
-- (GET /api/all-destination-list/3822-4706, pulled 2026-12-25) says:
--   Las Vegas, NV id 41    = 4 Days / 3 Nights
--   Nashville, TN id 5355  = 4 Days / 3 Nights
--   Spain (5 cities)       = ALL "5 Days / 4 Nights"  (Barcelona id 27 chosen as the bank row's
--                            destination; David to confirm Barcelona vs Benidorm/Madrid/Majorca/
--                            Tenerife — see card)
--
-- external_ref is the certificate id the delivery API expects; the stays are delivery='api', so a
-- non-empty external_ref is what lets the operator mark them live. Idempotent + guarded so a later
-- admin edit is never overwritten.
UPDATE public.loy_bank_items
   SET external_ref = '41'
 WHERE provider_id = 'redeem_vacations'
   AND name = 'Complimentary Stay — Las Vegas'
   AND (external_ref IS NULL OR external_ref = '');

UPDATE public.loy_bank_items
   SET external_ref = '5355'
 WHERE provider_id = 'redeem_vacations'
   AND name = 'Complimentary Stay — Nashville'
   AND (external_ref IS NULL OR external_ref = '');

UPDATE public.loy_bank_items
   SET external_ref = '27'
 WHERE provider_id = 'redeem_vacations'
   AND name = 'Complimentary Stay — Spain'
   AND (external_ref IS NULL OR external_ref = '');

-- Spain is 5 days / 4 nights per the official inventory — correct the 226 seed's 4/3.
UPDATE public.loy_bank_items
   SET value_label = '5 days / 4 nights complimentary stay'
 WHERE provider_id = 'redeem_vacations'
   AND name = 'Complimentary Stay — Spain'
   AND value_label = '4 days / 3 nights complimentary stay';
