-- 260_business_auto_tag_trigger.sql — auto-tag NEW businesses on import/claim, from their category.
-- A single trigger covers every INSERT path (import, discovery, scraper, submissions, etc.) so any
-- business that lands with a category immediately carries its hidden search keywords. Owner-added
-- tags are preserved (the trigger only appends + dedupes).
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

CREATE OR REPLACE FUNCTION trg_business_auto_tags() RETURNS trigger AS $$
BEGIN
  IF NEW.category_id IS NOT NULL THEN
    NEW.tags := array(
      SELECT DISTINCT unnest(
        COALESCE(NEW.tags, '{}') || business_auto_tags((SELECT name FROM directory_categories WHERE id = NEW.category_id))
      )
    );
  END IF;
  RETURN NEW;
END $$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS business_auto_tags_trigger ON businesses;
CREATE TRIGGER business_auto_tags_trigger
  BEFORE INSERT OR UPDATE OF category_id ON businesses
  FOR EACH ROW EXECUTE FUNCTION trg_business_auto_tags();
