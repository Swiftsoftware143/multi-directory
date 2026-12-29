-- 259_search_tag_common_keywords.sql — broaden the hidden tags with the natural search phrases people
-- actually type (David: "common search keywords ... helps us predict people's habits"). Pure data change:
-- appends the extra keywords to the existing tags, keyed on category.
UPDATE businesses b SET tags = (
  SELECT ARRAY(
    SELECT DISTINCT x.k FROM unnest(b.tags || CASE
    -- Pet / animal (David: "animal", "groomer", "grooming" should all be in here)
    WHEN dc.name = 'Pet Groomer'   THEN ARRAY['animal','animal grooming','dog wash','puppy grooming','mobile grooming','pet salon','cat grooming','dog daycare','pet boarding','pet sitting']
    WHEN dc.name = 'Veterinarian'  THEN ARRAY['animal','animal hospital','animal clinic','emergency vet','pet clinic','dog vet','cat vet','pet emergency','pet surgery','pet vaccination']
    -- Food & drink
    WHEN dc.name = 'Mexican'       THEN ARRAY['mexican food','taco tuesday','margaritas','fajitas','taqueria','burrito','quesadilla','enchilada','nachos','guacamole','taco shop','mexican restaurant']
    WHEN dc.name = 'Pizza'         THEN ARRAY['pizza delivery','pizza near me','slice','calzone','italian food','pepperoni','takeout']
    WHEN dc.name = 'Seafood'       THEN ARRAY['seafood restaurant','fish market','crab legs','lobster','shrimp','oysters','sushi','fish and chips']
    WHEN dc.name = 'American'      THEN ARRAY['burger','hamburger','cheeseburger','chicken wings','steakhouse','diner','fried chicken','bbq','brunch','comfort food']
    WHEN dc.name = 'Italian'       THEN ARRAY['italian restaurant','pasta','spaghetti','lasagna','pizza','wine']
    WHEN dc.name = 'Coffee Shop'   THEN ARRAY['coffee near me','espresso','latte','cappuccino','cold brew','breakfast','cafe','brunch']
    WHEN dc.name = 'Breakfast'     THEN ARRAY['breakfast near me','brunch','pancakes','waffles','eggs benedict','omelet','coffee']
    WHEN dc.name = 'Bars & Breweries' THEN ARRAY['happy hour','cocktails','craft beer','brewery','sports bar','wine bar','nightlife','draft beer']
    WHEN dc.name = 'Bakeries & Dessert Shops' THEN ARRAY['cake','cupcakes','pastries','cookies','donuts','birthday cake','wedding cake','ice cream']
    WHEN dc.name = 'Catering'      THEN ARRAY['catering near me','wedding catering','event catering','party food','corporate catering']
    -- Home services
    WHEN dc.name = 'Plumber'       THEN ARRAY['plumber near me','emergency plumber','drain cleaning','water heater repair','leak repair','toilet repair','pipe repair','sink installation']
    WHEN dc.name = 'HVAC'          THEN ARRAY['ac repair','air conditioning repair','heating repair','furnace repair','ac installation','hvac near me','duct cleaning','thermostat']
    WHEN dc.name = 'Electrician'   THEN ARRAY['electrician near me','electrical repair','wiring','circuit breaker','light installation','panel upgrade','outlet repair']
    WHEN dc.name = 'Roofing'       THEN ARRAY['roofer near me','roof repair','roof replacement','shingle repair','roof leak','roof inspection','gutters']
    WHEN dc.name = 'Auto Repair'   THEN ARRAY['mechanic near me','auto mechanic','car repair','oil change','brake repair','tire repair','transmission','car inspection','body shop']
    WHEN dc.name = 'Landscaping'   THEN ARRAY['lawn care','lawn service','landscaper near me','grass cutting','yard work','sprinkler repair','mulch','hedge trimming']
    WHEN dc.name = 'Tree Service'  THEN ARRAY['tree removal','tree trimming','tree cutting','stump grinding','arborist','emergency tree removal']
    WHEN dc.name = 'Pool Service'  THEN ARRAY['pool cleaning','pool maintenance','pool repair','pool company','pool leak','pool opening','pool closing']
    -- Health & beauty
    WHEN dc.name = 'Dentist'       THEN ARRAY['dentist near me','dental office','teeth cleaning','root canal','cavity','emergency dentist','cosmetic dentistry','teeth whitening','braces']
    WHEN dc.name = 'Chiropractor'  THEN ARRAY['chiropractor near me','back pain relief','spine adjustment','chiropractic','neck pain','sciatica']
    WHEN dc.name = 'Hair Salon'    THEN ARRAY['barbershop near me','haircut near me','hair stylist','hair coloring','salon near me','men haircut','balayage','extensions']
    WHEN dc.name = 'Day Spa'       THEN ARRAY['massage near me','facials','spa near me','deep tissue massage','manicure','pedicure','couples massage','facial treatment']
    WHEN dc.name = 'Medical Spa'   THEN ARRAY['botox near me','fillers','laser hair removal','med spa','chemical peel','microneedling']
    WHEN dc.name = 'Fitness Studio' THEN ARRAY['gym near me','personal trainer','yoga studio','pilates','crossfit','workout classes','spin class','zumba']
    WHEN dc.name = 'Nail Salon'    THEN ARRAY['nail salon near me','manicure near me','pedicure near me','acrylic nails','gel nails','dip powder','nail art','nail tech']
    -- Professional & misc
    WHEN dc.name = 'Accountant'    THEN ARRAY['accountant near me','cpa near me','tax filing','tax services','bookkeeping','tax preparation']
    WHEN dc.name = 'Physical Therapy' THEN ARRAY['physical therapy near me','physiotherapy','physical therapist','sports injury','rehabilitation','back pain']
    WHEN dc.name = 'Property Management' THEN ARRAY['property manager near me','rental management','landlord services','hoa management','property maintenance']
    WHEN dc.name = 'Child Care & Education' THEN ARRAY['daycare near me','preschool near me','child care','after school program','tutoring','summer camp']
    WHEN dc.name = 'Local Attractions & Tours' THEN ARRAY['things to do','tour','attractions','sightseeing','family fun','weekend activities']
    ELSE '{}'
  END) x(k)
  ) FROM directory_categories dc WHERE dc.id = b.category_id
)
WHERE b.category_id IS NOT NULL;
