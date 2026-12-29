-- 258_nail_salon_category.sql — add "Nail Salon" as a Personal Care subcategory (David's request).
INSERT INTO directory_categories (id, name, slug, icon, group_name, directory_id, parent_id, sort_order)
SELECT gen_random_uuid(), 'Nail Salon', 'nail-salon', '💅', 'Personal Care', NULL, id, 0
FROM directory_categories WHERE slug = 'personal-care'
ON CONFLICT (slug) DO NOTHING;

-- Hidden search tags for nail salons, so "nail salon"/"manicure"/"pedicure" match once businesses are
-- imported under this category.
UPDATE businesses b SET tags = array(
  SELECT DISTINCT unnest(b.tags || ARRAY['nail salon','nails','manicure','pedicure','nail artist','acrylic nails','gel nails','nail tech'])
)
WHERE b.category_id IN (SELECT id FROM directory_categories WHERE slug = 'nail-salon');
