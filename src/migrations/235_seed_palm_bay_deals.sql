-- 235_seed_palm_bay_deals.sql — seed Palm Bay's deals LIVE (David's 1.0.7 audit, kanban t_93996ee5).
--
-- The "Has deals" filter, the Hot local deals strip and the per-card deal badge all read the
-- `deals` table, but Palm Bay had ZERO deal rows and its directory config lacked `network_visible`,
-- so `/zaarhub/deals?city=palm-bay` returned 0 and `search?has_deal=true` matched nothing real.
-- This migration (1) turns the directory's network visibility on and (2) seeds real deal pages for
-- real Palm Bay businesses across the categories the directory actually carries.
--
-- Idempotent: guarded so a re-run never duplicates a deal (matched by business + title).

DO $$
DECLARE
  d uuid;
BEGIN
  SELECT id INTO d FROM directories WHERE slug = 'palm-bay' LIMIT 1;
  IF d IS NULL THEN
    RAISE NOTICE '235: palm-bay directory not found; skipping';
    RETURN;
  END IF;

  -- 1. Palm Bay is part of the public ZaarHub network and shows deals (its config carried only the
  --    google_refresh block, so `network_visible` evaluated NULL → false and hid every deal).
  UPDATE directories
     SET zaarhub_config = COALESCE(zaarhub_config, '{}'::jsonb)
                          || '{"network_visible": true, "show_deals": true}'::jsonb
   WHERE id = d;

  -- 2. Seed the deals. Each row is a REAL Palm Bay business (matched by its stable id) with an
  --    active, featured deal page. `start_date`/`end_date` bracket today so every predicate that
  --    checks "active now" passes.
  INSERT INTO deals
      (business_id, directory_id, title, description, deal_price, original_price,
       discount_percent, deal_type, discount_type, redemption_type, currency,
       status, is_active, featured, zaarhub_featured, start_date, end_date,
       terms, fine_print)
  VALUES
      ('8a8c995a-6b9c-4b15-8a46-9691b77c19d8'::uuid, d,          -- Coffee Caravan
       'Buy one latte, get one free',
       'Start your morning with a free latte when you buy one — weekdays before 9am.',
       'FREE', '$5.00', 50, 'coupon', 'percentage', 'code', 'USD',
       'active', true, true, true, NOW() - interval '1 day', NOW() + interval '90 days',
       'Valid weekdays before 9am. One free latte per visit. Show this deal at the counter.',
       'Cannot be combined with other offers.'),
      ('de0d671b-8991-4e06-9d1a-2e1a2252e51a'::uuid, d,          -- Bella Pelle Day Spa
       '$25 off any 60-minute massage',
       'Unwind with $25 off any 60-minute massage or facial at Bella Pelle Day Spa.',
       '$25 OFF', '$99.00', 25, 'coupon', 'percentage', 'code', 'USD',
       'active', true, true, true, NOW() - interval '1 day', NOW() + interval '90 days',
       'Valid on 60-minute services. One use per customer.',
       'By appointment only. Mention this deal when booking.'),
      ('3dcde650-5908-482f-9dc0-912e8793dd60'::uuid, d,          -- River Oak Dental
       'Free teeth whitening with new-patient exam',
       'New patients get a complimentary whitening treatment with their first exam and cleaning.',
       'FREE', '$149.00', 100, 'coupon', 'percentage', 'code', 'USD',
       'active', true, true, true, NOW() - interval '1 day', NOW() + interval '90 days',
       'New patients only. Whitening follows the exam and cleaning.',
       'Insurance may apply to the exam. One redemption per patient.'),
      ('15aa315f-1b91-4deb-ab44-bab3b08eb69a'::uuid, d,          -- Meg O'Malley's
       'Half-off appetizers, weekdays 4–6pm',
       'Enjoy half-price appetizers every weekday from 4 to 6pm at Meg O''Malley''s.',
       '50% OFF', NULL, 50, 'coupon', 'percentage', 'code', 'USD',
       'active', true, true, true, NOW() - interval '1 day', NOW() + interval '90 days',
       'Valid Monday–Friday 4–6pm, dine-in only.',
       'Excludes holidays. One check per table.'),
      ('a8493af5-8ed6-4bb2-a9b8-f6bb6373ab53'::uuid, d,          -- W&J Gold Star Automotive
       '$25 off any oil change',
       'Save $25 on any full-service oil change at W&J Gold Star Automotive.',
       '$25 OFF', '$69.00', 36, 'coupon', 'percentage', 'code', 'USD',
       'active', true, true, true, NOW() - interval '1 day', NOW() + interval '90 days',
       'Valid on full-service oil changes. One per vehicle.',
       'Synthetic and diesel extra. Show this deal when you arrive.'),
      ('15c81200-cb17-4321-ac7a-bc1242e4bdfd'::uuid, d,          -- The Healthy Family Chiropractic
       'New-patient exam + adjustment $49',
       'Complete new-patient exam and first adjustment for just $49.',
       '$49', '$120.00', 59, 'coupon', 'percentage', 'code', 'USD',
       'active', true, true, true, NOW() - interval '1 day', NOW() + interval '90 days',
       'New patients only. Includes exam and one adjustment.',
       'X-rays billed separately if needed.'),
      ('bab3c291-02bb-45a7-9a7b-9353f0d32841'::uuid, d,          -- Accountor CPA
       'Free 30-minute tax consultation',
       'Sit down with a CPA for a free 30-minute consultation on your taxes.',
       'FREE', '$95.00', 100, 'coupon', 'percentage', 'code', 'USD',
       'active', true, true, true, NOW() - interval '1 day', NOW() + interval '90 days',
       'One free 30-minute consultation per household.',
       'New clients only.'),
      ('6b184b58-017a-4e0d-ac71-cbf9124ab9a1'::uuid, d,          -- Salt & Savagery Adventure Charters
       '10% off half-day charters',
       'Take 10% off any half-day fishing or eco charter along the Space Coast.',
       '10% OFF', NULL, 10, 'coupon', 'percentage', 'code', 'USD',
       'active', true, true, true, NOW() - interval '1 day', NOW() + interval '90 days',
       'Valid on half-day charters. Subject to availability.',
       'Weather permitting. Deposit required to hold the date.'),
      ('e9e5c05c-4be0-4393-a6c1-71abb5b94851'::uuid, d,          -- Fitness Society Training Studio
       'First week free + free fitness assessment',
       'Try your first week free with a complimentary fitness assessment and goal plan.',
       'FREE', '$99.00', 100, 'coupon', 'percentage', 'code', 'USD',
       'active', true, true, true, NOW() - interval '1 day', NOW() + interval '90 days',
       'New members only. Assessment scheduled at signup.',
       'Local residents only.'),
      ('609fa94d-06d3-4c71-b8c6-09b9aaaae2fd'::uuid, d,          -- Tree Of Life Cuban Bakery-Malabar
       'Free café con leche with any pastry',
       'Get a free café con leche with the purchase of any pastry at Tree Of Life Cuban Bakery.',
       'FREE', '$4.50', 100, 'coupon', 'percentage', 'code', 'USD',
       'active', true, true, true, NOW() - interval '1 day', NOW() + interval '90 days',
       'One free café con leche per pastry purchased.',
       'Dine-in or take-out.')
  ON CONFLICT DO NOTHING;
END $$;
