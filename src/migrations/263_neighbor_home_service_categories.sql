-- 263_neighbor_home_service_categories.sql — add David's five "Neighbor" umbrella home-service
-- categories, each carrying hidden keyword-researched search tags.
--
--   NeighborValet  → Trash Valet        (trash-valet)
--   NeighborWash   → Pressure Washing   (pressure-washing)
--   NeighborHaul   → Junk Removal       (junk-removal)
--   NeighborFlow   → Gutter Cleaning    (gutter-cleaning)
--   NeighborBuild  → Furniture Assembly (furniture-assembly)
--
-- All five are children of the existing "Home & Outdoor" group (slug `home-outdoor`), matching
-- Plumber / HVAC / Roofing / Landscaping etc. The tags are the natural search phrases people
-- actually type (collected via web_search, 2026-11-26), are INVISIBLE on listings (David's rule),
-- and are only ever read by the search — the public city search matches them with
-- `array_to_string(tags,' ') ILIKE '%' || $q || '%'`.

-- ── 1. The categories ─────────────────────────────────────────────────────────
INSERT INTO directory_categories (id, name, slug, icon, group_name, directory_id, parent_id, sort_order)
SELECT gen_random_uuid(), 'Trash Valet', 'trash-valet', '🗑️', 'Home & Outdoor', NULL, id, 0
FROM directory_categories WHERE slug = 'home-outdoor'
ON CONFLICT (slug) DO NOTHING;

INSERT INTO directory_categories (id, name, slug, icon, group_name, directory_id, parent_id, sort_order)
SELECT gen_random_uuid(), 'Pressure Washing', 'pressure-washing', '💦', 'Home & Outdoor', NULL, id, 0
FROM directory_categories WHERE slug = 'home-outdoor'
ON CONFLICT (slug) DO NOTHING;

INSERT INTO directory_categories (id, name, slug, icon, group_name, directory_id, parent_id, sort_order)
SELECT gen_random_uuid(), 'Junk Removal', 'junk-removal', '🚚', 'Home & Outdoor', NULL, id, 0
FROM directory_categories WHERE slug = 'home-outdoor'
ON CONFLICT (slug) DO NOTHING;

INSERT INTO directory_categories (id, name, slug, icon, group_name, directory_id, parent_id, sort_order)
SELECT gen_random_uuid(), 'Gutter Cleaning', 'gutter-cleaning', '🍃', 'Home & Outdoor', NULL, id, 0
FROM directory_categories WHERE slug = 'home-outdoor'
ON CONFLICT (slug) DO NOTHING;

INSERT INTO directory_categories (id, name, slug, icon, group_name, directory_id, parent_id, sort_order)
SELECT gen_random_uuid(), 'Furniture Assembly', 'furniture-assembly', '🪑', 'Home & Outdoor', NULL, id, 0
FROM directory_categories WHERE slug = 'home-outdoor'
ON CONFLICT (slug) DO NOTHING;

-- ── 2. Backfill hidden tags on any business already filed under these slugs ──
-- (None exist yet — the categories are brand new — but this keeps the 258 pattern: a row
-- already sitting under one of these slugs gets its keywords immediately, and it is idempotent:
-- appends + dedupes, never removes owner tags.)
UPDATE businesses b SET tags = (
  SELECT ARRAY(
    SELECT DISTINCT x.k FROM unnest(b.tags || CASE
    WHEN dc.name = 'Trash Valet'        THEN ARRAY['trash valet','valet trash','trash valet service','trash valet service near me','valet trash service','valet trash service near me','valet trash near me','trash valet near me','doorstep trash pickup','apartment trash service','apartment trash valet','trash pickup service']
    WHEN dc.name = 'Pressure Washing'   THEN ARRAY['pressure washing','pressure washing near me','pressure washing service','pressure washing cost','power washing','power washing near me','power washing service','house washing','pressure washing driveway','driveway cleaning','soft wash']
    WHEN dc.name = 'Junk Removal'       THEN ARRAY['junk removal','junk removal near me','junk removal service','junk removal cost','junk haul away','junk pickup','junk hauling','haul away service','furniture removal','couch removal','appliance removal']
    WHEN dc.name = 'Gutter Cleaning'    THEN ARRAY['gutter cleaning','gutter cleaning near me','gutter cleaning service','gutter cleaning cost','downspout cleaning','gutter cleaning company','gutter cleaning service near me','clean gutters','gutter repair']
    WHEN dc.name = 'Furniture Assembly' THEN ARRAY['furniture assembly','furniture assembly near me','furniture assembly service','furniture assembly cost','ikea furniture assembly','ikea assembly','flat pack assembly','flat pack furniture assembly','assemble furniture','wardrobe assembly']
    ELSE '{}'
    END) x(k)
  ) FROM directory_categories dc WHERE dc.id = b.category_id
)
WHERE b.category_id IN (SELECT id FROM directory_categories
                        WHERE slug IN ('trash-valet','pressure-washing','junk-removal','gutter-cleaning','furniture-assembly'));

-- ── 3. Teach the auto-tag trigger the new categories ─────────────────────────
-- `business_auto_tags` (migration 260) is the single source of truth for what keywords a NEW
-- business inherits from its category on import/claim. Without these entries a business filed
-- under one of the new slugs would land tag-less and never match a `q=` search, so the function
-- is re-declared with the five families appended. The trigger is unchanged.
CREATE OR REPLACE FUNCTION business_auto_tags(cat_name text) RETURNS text[] AS $$
  SELECT CASE
    WHEN cat_name = 'Mexican'            THEN ARRAY['mexican','tacos','burrito','quesadilla','enchilada','margarita','nachos','taco','taco shop','mexican restaurant','taqueria','fajitas','guacamole','mexican food','taco tuesday','margaritas']
    WHEN cat_name = 'Pizza'              THEN ARRAY['pizza','slices','calzone','italian food','pizza near me','pizza delivery','pizza place','slice','pepperoni','takeout']
    WHEN cat_name = 'Italian'            THEN ARRAY['italian','pasta','spaghetti','pizza','lasagna','italian restaurant','wine']
    WHEN cat_name = 'Seafood'            THEN ARRAY['seafood','fish','shrimp','lobster','oysters','crab','seafood restaurant','fish market','crab legs','sushi','fish and chips']
    WHEN cat_name = 'American'           THEN ARRAY['american','burgers','wings','steak','bbq','fried chicken','burger','hamburger','cheeseburger','chicken wings','steakhouse','diner','brunch','comfort food']
    WHEN cat_name = 'Coffee Shop'        THEN ARRAY['coffee','espresso','latte','cappuccino','cafe','breakfast','coffee near me','cold brew','brunch']
    WHEN cat_name = 'Breakfast'          THEN ARRAY['breakfast','brunch','pancakes','waffles','eggs','omelet','breakfast near me','eggs benedict','coffee']
    WHEN cat_name = 'Bars & Breweries'   THEN ARRAY['bar','brewery','beer','cocktails','happy hour','wine','happy hour','craft beer','sports bar','wine bar','nightlife','draft beer']
    WHEN cat_name = 'Bakeries & Dessert Shops' THEN ARRAY['bakery','dessert','cake','cupcakes','pastries','cookies','donuts','birthday cake','wedding cake','ice cream']
    WHEN cat_name = 'Catering'           THEN ARRAY['catering','events','weddings','party','catering near me','wedding catering','event catering','party food','corporate catering']
    WHEN cat_name = 'Food & Drink'       THEN ARRAY['food','restaurant','drinks','dining']
    WHEN cat_name = 'Plumber'            THEN ARRAY['plumber','plumbing','drain','water heater','leak','pipe','plumbers','plumbing service','plumber near me','drain cleaning','water heater repair','leak repair','toilet repair','emergency plumber']
    WHEN cat_name = 'HVAC'               THEN ARRAY['hvac','air conditioning','ac repair','heating','cooling','furnace','air conditioner','air conditioning repair','ac company','heating repair','ac installation','hvac near me','duct cleaning','thermostat']
    WHEN cat_name = 'Electrician'        THEN ARRAY['electrician','electrical','wiring','panel','electricians','electrical services','electrical repair','circuit breaker','electrician near me','light installation','panel upgrade','outlet repair']
    WHEN cat_name = 'Roofing'            THEN ARRAY['roofing','roofer','roof repair','shingles','roofers','roof replacement','shingle repair','roof leak','roofer near me','roof inspection','gutters']
    WHEN cat_name = 'Auto Repair'        THEN ARRAY['auto repair','mechanic','car repair','oil change','brakes','auto mechanic','car service','brake repair','tire repair','mechanic near me','transmission','car inspection','body shop']
    WHEN cat_name = 'Landscaping'        THEN ARRAY['landscaping','lawn care','lawn','sod','irrigation','lawn service','lawn maintenance','landscaper','grass cutting','yard work','sprinkler','mulch','hedge trimming','sprinkler repair']
    WHEN cat_name = 'Tree Service'       THEN ARRAY['tree service','tree removal','tree trimming','arborist','tree cutting','stump grinding','emergency tree removal']
    WHEN cat_name = 'Pool Service'       THEN ARRAY['pool service','pool cleaning','pool repair','pool maintenance','pool company','pool leak','pool opening','pool closing']
    WHEN cat_name = 'Dentist'            THEN ARRAY['dentist','dental','teeth','teeth whitening','braces','dentists','dental office','tooth','teeth cleaning','root canal','cavity','dentist near me','emergency dentist','cosmetic dentistry']
    WHEN cat_name = 'Chiropractor'       THEN ARRAY['chiropractor','back pain','adjustment','spine','chiropractors','back pain relief','spine adjustment','chiropractic','neck pain','sciatica','chiropractor near me']
    WHEN cat_name = 'Hair Salon'         THEN ARRAY['hair salon','haircut','stylist','barber','hair color','barbershop','haircut near me','hair stylist','hair coloring','salon near me','men haircut','balayage','extensions']
    WHEN cat_name = 'Day Spa'            THEN ARRAY['spa','massage','facial','skincare','relaxation','massage therapy','facials','spa near me','deep tissue massage','manicure','pedicure','massage near me','couples massage','facial treatment']
    WHEN cat_name = 'Medical Spa'        THEN ARRAY['med spa','botox','filler','skincare','facial','botox near me','fillers','laser hair removal','chemical peel','microneedling']
    WHEN cat_name = 'Fitness Studio'     THEN ARRAY['gym','fitness','personal training','yoga','workout','pilates','personal trainer','yoga studio','crossfit','gym near me','workout classes','spin class','zumba']
    WHEN cat_name = 'Pet Groomer'        THEN ARRAY['pet grooming','dog grooming','cat grooming','groomer','groomers','grooming','dog groomer','dog groomers','pet groomer','pet groomers','animal','animal grooming','dog wash','puppy grooming','mobile grooming','pet salon','dog daycare','pet boarding','pet sitting']
    WHEN cat_name = 'Veterinarian'       THEN ARRAY['vet','veterinarian','animal hospital','pet care','vets','animal clinic','pet doctor','dog vet','cat vet','animal','emergency vet','pet clinic','pet emergency','pet surgery','pet vaccination']
    WHEN cat_name = 'Nail Salon'         THEN ARRAY['nail salon','nails','manicure','pedicure','nail artist','acrylic nails','gel nails','nail tech','nail salon near me','manicure near me','pedicure near me','dip powder','nail art']
    WHEN cat_name = 'Trash Valet'        THEN ARRAY['trash valet','valet trash','trash valet service','trash valet service near me','valet trash service','valet trash service near me','valet trash near me','trash valet near me','doorstep trash pickup','apartment trash service','apartment trash valet','trash pickup service']
    WHEN cat_name = 'Pressure Washing'   THEN ARRAY['pressure washing','pressure washing near me','pressure washing service','pressure washing cost','power washing','power washing near me','power washing service','house washing','pressure washing driveway','driveway cleaning','soft wash']
    WHEN cat_name = 'Junk Removal'       THEN ARRAY['junk removal','junk removal near me','junk removal service','junk removal cost','junk haul away','junk pickup','junk hauling','haul away service','furniture removal','couch removal','appliance removal']
    WHEN cat_name = 'Gutter Cleaning'    THEN ARRAY['gutter cleaning','gutter cleaning near me','gutter cleaning service','gutter cleaning cost','downspout cleaning','gutter cleaning company','gutter cleaning service near me','clean gutters','gutter repair']
    WHEN cat_name = 'Furniture Assembly' THEN ARRAY['furniture assembly','furniture assembly near me','furniture assembly service','furniture assembly cost','ikea furniture assembly','ikea assembly','flat pack assembly','flat pack furniture assembly','assemble furniture','wardrobe assembly']
    WHEN cat_name = 'Accountant'         THEN ARRAY['accountant','cpa','tax','tax preparation','bookkeeping','accountants','cpa near me','tax filing','tax services','accountant near me']
    WHEN cat_name = 'Personal Injury Lawyer' THEN ARRAY['lawyer','attorney','personal injury','legal','car accident']
    WHEN cat_name = 'Real Estate Agent'  THEN ARRAY['realtor','real estate','homes for sale','buy a home','property']
    WHEN cat_name = 'Physical Therapy'   THEN ARRAY['physical therapy','physiotherapy','rehab','injury recovery','physical therapist','sports injury','rehabilitation','back pain','physical therapy near me']
    WHEN cat_name = 'Property Management' THEN ARRAY['property management','landlord','rental','tenant','property manager','rental management','landlord services','hoa management','property maintenance','property manager near me']
    WHEN cat_name = 'Child Care & Education' THEN ARRAY['daycare','child care','preschool','after school','daycare near me','preschool near me','after school program','tutoring','summer camp']
    WHEN cat_name = 'Local Attractions & Tours' THEN ARRAY['tour','attractions','things to do','sightseeing','family fun','weekend activities']
    ELSE '{}'
  END;
$$ LANGUAGE sql IMMUTABLE;
