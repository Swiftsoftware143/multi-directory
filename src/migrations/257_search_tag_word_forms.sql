-- 257_search_tag_word_forms.sql — add the common word-form variations ("groomers" vs "grooming")
-- so a natural phrase like "dog groomers" matches the category's keyword tags. The ILIKE search is a
-- whole-phrase substring match, so the exact phrase people type must appear among the tags.
UPDATE businesses b SET tags = (
  SELECT ARRAY(SELECT DISTINCT x.k FROM unnest(b.tags || CASE
    WHEN dc.name = 'Pet Groomer'   THEN ARRAY['groomer','groomers','grooming','dog groomer','dog groomers','dog grooming','pet groomer','pet groomers','pet grooming']
    WHEN dc.name = 'Veterinarian'  THEN ARRAY['vets','animal clinic','pet doctor','dog vet','cat vet']
    WHEN dc.name = 'Plumber'       THEN ARRAY['plumbers','plumbing service','plumber near me','drain cleaning','water heater repair','leak repair']
    WHEN dc.name = 'HVAC'          THEN ARRAY['air conditioner','air conditioning repair','ac company','heating repair','cooling']
    WHEN dc.name = 'Electrician'   THEN ARRAY['electricians','electrical services','electrical repair','wiring','circuit breaker']
    WHEN dc.name = 'Roofing'       THEN ARRAY['roofers','roof repair','roof replacement','shingle repair','roof leak']
    WHEN dc.name = 'Auto Repair'   THEN ARRAY['mechanic','auto mechanic','car repair','car service','brake repair','oil change','tire repair']
    WHEN dc.name = 'Landscaping'   THEN ARRAY['lawn service','lawn maintenance','landscaper','grass cutting','yard work','sprinkler']
    WHEN dc.name = 'Tree Service'  THEN ARRAY['tree removal','tree trimming','tree cutting','stump grinding','arborist']
    WHEN dc.name = 'Pool Service'  THEN ARRAY['pool cleaning','pool maintenance','pool repair','pool company','pool leak']
    WHEN dc.name = 'Dentist'       THEN ARRAY['dentists','dental office','tooth','teeth cleaning','root canal','cavity']
    WHEN dc.name = 'Chiropractor'  THEN ARRAY['chiropractors','back pain relief','spine adjustment','chiropractic']
    WHEN dc.name = 'Hair Salon'    THEN ARRAY['barbershop','haircut near me','hair stylist','hair coloring','salon near me','men haircut']
    WHEN dc.name = 'Day Spa'       THEN ARRAY['massage therapy','facials','spa near me','deep tissue massage','manicure','pedicure']
    WHEN dc.name = 'Medical Spa'   THEN ARRAY['botox near me','fillers','laser hair removal','med spa']
    WHEN dc.name = 'Fitness Studio' THEN ARRAY['personal trainer','yoga studio','pilates','crossfit','gym near me','workout classes']
    WHEN dc.name = 'Accountant'    THEN ARRAY['accountants','cpa near me','tax filing','tax services','bookkeeping']
    WHEN dc.name = 'Physical Therapy' THEN ARRAY['physiotherapy','physical therapist','sports injury','rehabilitation']
    WHEN dc.name = 'Property Management' THEN ARRAY['property manager','rental management','landlord services','hoa management']
    WHEN dc.name = 'Child Care & Education' THEN ARRAY['daycare near me','preschool','child care','after school program','tutoring']
    WHEN dc.name = 'Mexican'       THEN ARRAY['taco','taco shop','mexican restaurant','taqueria','fajitas','guacamole']
    WHEN dc.name = 'Pizza'         THEN ARRAY['pizza near me','pizza delivery','pizza place','slice']
    WHEN dc.name = 'Seafood'       THEN ARRAY['seafood restaurant','fish','fish market','crab legs','sushi','oysters']
    WHEN dc.name = 'American'      THEN ARRAY['burger','hamburger','cheeseburger','chicken wings','steakhouse','diner']
    WHEN dc.name = 'Coffee Shop'   THEN ARRAY['coffee near me','coffee shop','espresso','latte','breakfast','cafe']
    ELSE '{}'
  END) x(k)) FROM directory_categories dc WHERE dc.id = b.category_id
)
WHERE b.category_id IS NOT NULL;
