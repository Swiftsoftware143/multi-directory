-- 256_business_search_tags.sql — hidden, search-only tags on businesses.
--
-- The search only matched name + description, so a query like "tacos" returned nothing even though
-- Mexican restaurants exist. Add a `tags text[]` column (invisible to the public UI — it is only
-- ever read by the search's tsvector) and backfill auto-tags from each business's category.
ALTER TABLE businesses ADD COLUMN IF NOT EXISTS tags text[] NOT NULL DEFAULT '{}';

-- Auto-tags from the category name (one keyword family per category). Owner-added tags are merged
-- on top later; this backfill only adds, never removes.
UPDATE businesses b SET tags = (
  SELECT ARRAY(
    SELECT DISTINCT x.k
    FROM unnest(CASE
      WHEN dc.name = 'Mexican'            THEN ARRAY['mexican','tacos','burrito','quesadilla','enchilada','margarita','nachos']
      WHEN dc.name = 'Pizza'              THEN ARRAY['pizza','slices','calzone','italian food']
      WHEN dc.name = 'Italian'            THEN ARRAY['italian','pasta','spaghetti','pizza','lasagna']
      WHEN dc.name = 'Seafood'            THEN ARRAY['seafood','fish','shrimp','lobster','oysters','crab']
      WHEN dc.name = 'American'           THEN ARRAY['american','burgers','wings','steak','bbq','fried chicken']
      WHEN dc.name = 'Coffee Shop'        THEN ARRAY['coffee','espresso','latte','cappuccino','cafe','breakfast']
      WHEN dc.name = 'Breakfast'          THEN ARRAY['breakfast','brunch','pancakes','waffles','eggs','omelet']
      WHEN dc.name = 'Bars & Breweries'   THEN ARRAY['bar','brewery','beer','cocktails','happy hour','wine']
      WHEN dc.name = 'Bakeries & Dessert Shops' THEN ARRAY['bakery','dessert','cake','cupcakes','pastries','cookies']
      WHEN dc.name = 'Catering'           THEN ARRAY['catering','events','weddings','party']
      WHEN dc.name = 'Food & Drink'       THEN ARRAY['food','restaurant','drinks','dining']
      WHEN dc.name = 'Plumber'            THEN ARRAY['plumber','plumbing','drain','water heater','leak','pipe']
      WHEN dc.name = 'HVAC'               THEN ARRAY['hvac','air conditioning','ac repair','heating','cooling','furnace']
      WHEN dc.name = 'Electrician'        THEN ARRAY['electrician','electrical','wiring','panel']
      WHEN dc.name = 'Roofing'            THEN ARRAY['roofing','roofer','roof repair','shingles']
      WHEN dc.name = 'Auto Repair'        THEN ARRAY['auto repair','mechanic','car repair','oil change','brakes']
      WHEN dc.name = 'Landscaping'        THEN ARRAY['landscaping','lawn care','lawn','sod','irrigation']
      WHEN dc.name = 'Tree Service'       THEN ARRAY['tree service','tree removal','tree trimming','arborist']
      WHEN dc.name = 'Pool Service'       THEN ARRAY['pool service','pool cleaning','pool repair']
      WHEN dc.name = 'Dentist'            THEN ARRAY['dentist','dental','teeth','teeth whitening','braces']
      WHEN dc.name = 'Chiropractor'       THEN ARRAY['chiropractor','back pain','adjustment','spine']
      WHEN dc.name = 'Hair Salon'         THEN ARRAY['hair salon','haircut','stylist','barber','hair color']
      WHEN dc.name = 'Day Spa'            THEN ARRAY['spa','massage','facial','skincare','relaxation']
      WHEN dc.name = 'Medical Spa'        THEN ARRAY['med spa','botox','filler','skincare','facial']
      WHEN dc.name = 'Fitness Studio'     THEN ARRAY['gym','fitness','personal training','yoga','workout','pilates']
      WHEN dc.name = 'Pet Groomer'        THEN ARRAY['pet grooming','dog grooming','cat grooming']
      WHEN dc.name = 'Veterinarian'       THEN ARRAY['vet','veterinarian','animal hospital','pet care']
      WHEN dc.name = 'Accountant'         THEN ARRAY['accountant','cpa','tax','tax preparation','bookkeeping']
      WHEN dc.name = 'Personal Injury Lawyer' THEN ARRAY['lawyer','attorney','personal injury','legal','car accident']
      WHEN dc.name = 'Real Estate Agent'  THEN ARRAY['realtor','real estate','homes for sale','buy a home','property']
      WHEN dc.name = 'Physical Therapy'   THEN ARRAY['physical therapy','physiotherapy','rehab','injury recovery']
      WHEN dc.name = 'Property Management' THEN ARRAY['property management','landlord','rental','tenant']
      WHEN dc.name = 'Child Care & Education' THEN ARRAY['daycare','child care','preschool','after school']
      WHEN dc.name = 'Local Attractions & Tours' THEN ARRAY['tour','attractions','things to do','sightseeing']
      ELSE '{}'
    END) x(k)
  ) FROM directory_categories dc WHERE dc.id = b.category_id
)
WHERE b.category_id IS NOT NULL;
