//! Precise Google Places `types` → curated category slug mapping.
//!
//! The importer's `map_category` (discovery_queue.rs) matches Google types against the directory's
//! category NAMES via loose substring hints. That works for the obvious trades (dentist, plumber,
//! roofing…) but it is BLIND to the cuisine-specific types Google returns — `mexican_restaurant`,
//! `italian_restaurant`, `chinese_restaurant`, `steak_house`, `fine_dining_restaurant`, … — because
//! their cleaned form ("mexican restaurant") is not a substring of any category name and they carry
//! no hint. Result (David's 1.0.7 audit): restaurants fell into the generic `american` / `food-drink`
//! buckets, so `search?category=mexican` (and 20+ other curated slugs) returned 0 businesses even
//! though the data for them was sitting in `google_places_cache.types`.
//!
//! This map is the SINGLE source of truth for exact type→slug decisions. It is used by:
//!   * `map_category` (discovery_queue.rs) as a first pass on every import, and
//!   * the `map-google-types` backfill (category_backfill.rs) to re-file already-imported rows.
//!
//! It maps only types whose meaning is unambiguous. A type with no entry here is left to the
//! existing hint/name logic — an honest blank is better than a wrong trade (the truth rule).

/// Map an exact Google Places `types` token to a curated category slug, when the mapping is
/// unambiguous. Returns `None` for the generic buckets (`restaurant`, `store`, `food`, …) and for
/// anything not listed, so callers fall through to the existing hint/name logic.
pub fn google_type_to_slug(t: &str) -> Option<&'static str> {
    // Normalise: Google types are snake_case, but a caller may pass a display name ("Mexican").
    let tl = t.to_ascii_lowercase();
    let tl = tl.trim();
    Some(match tl {
        // ── Cuisines (the 1.0.7 gap) ─────────────────────────────────────────
        "mexican_restaurant" | "taco_restaurant" | "burrito_restaurant" => "mexican",
        "italian_restaurant" => "italian",
        "pizza_restaurant" | "pizza_delivery" | "pizza" => "pizza",
        "chinese_restaurant" | "asian_restaurant" | "asian_fusion_restaurant" => "chinese",
        "japanese_restaurant" | "sushi_restaurant" => "japanese",
        "indian_restaurant" | "north_indian_restaurant" => "indian",
        "french_restaurant" => "french",
        "mediterranean_restaurant"
        | "greek_restaurant"
        | "middle_eastern_restaurant"
        | "turkish_restaurant"
        | "israeli_restaurant"
        | "falafel_restaurant"
        | "halal_restaurant"
        | "shawarma_restaurant"
        | "gyro_restaurant" => "mediterranean",
        "steak_house" | "steakhouse" => "steakhouse",
        "seafood_restaurant" | "oyster_bar_restaurant" => "seafood",
        "fine_dining_restaurant" => "fine-dining",
        "american_restaurant"
        | "hamburger_restaurant"
        | "chicken_restaurant"
        | "chicken_wings_restaurant"
        | "soul_food_restaurant"
        | "barbecue_restaurant"
        | "family_restaurant"
        | "diner"
        | "fast_food_restaurant"
        | "fish_and_chips_restaurant"
        | "sandwich_shop"
        | "buffet_restaurant"
        | "cafeteria"
        | "food_court" => "american",
        "breakfast_restaurant" | "brunch_restaurant" => "breakfast",
        "bakery" | "cake_shop" | "dessert_shop" | "donut_shop" | "bagel_shop" | "pastry_shop"
        | "dessert_restaurant" | "confectionery" | "ice_cream_shop" => "bakeries-dessert",
        "coffee_shop" | "cafe" | "coffee_roastery" | "coffee_stand" | "tea_store" | "tea_house"
        | "juice_shop" | "acai_shop" => "coffee-shop",
        "food_truck" => "food-trucks",
        "catering_service" | "catering" => "catering",
        "bar" | "pub" | "brewery" | "beer_garden" | "cocktail_bar" | "bar_and_grill"
        | "sports_bar" | "gastropub" | "wine_bar" | "lounge_bar" | "irish_pub" | "hookah_bar"
        | "night_club" => "bars-breweries",
        "farmers_market" => "farmers-market",
        "supermarket" | "grocery_store" | "convenience_store" | "health_food_store"
        | "food_store" | "deli" => "specialty-grocery-gourmet",

        // ── Retail / niche ──────────────────────────────────────────────────
        "home_goods_store" | "furniture_store" => "home-decor",
        "hardware_store"
        | "home_improvement_store"
        | "building_materials_store"
        | "garden_center"
        | "garden" => "home-outdoor",
        "florist" => "florists-garden-shops",
        "book_store" => "books-music-hobby",
        "electronics_store" => "electronics-repair-resale",
        "clothing_store" | "boutique" | "thrift_store" => "boutiques-thrift",
        "gift_shop" | "jewelry_store" => "gifts-stationery",
        "car_wash" | "car_detailing" | "car_wash_service" => "car-detailing-wash",
        "pet_boarding_service" | "pet_groomer" => "dog-daycare-boarding",
        "pet_store" => "pet-groomer",

        // ── Services already handled by TYPE_HINTS, repeated here so the backfill
        //    and the importer agree on ONE source of truth ─────────────────────
        "dentist" => "dentist",
        "doctor" | "hospital" | "medical_clinic" => "medical-health",
        "pharmacy" => "medical-health",
        "veterinary_care" | "veterinarian" => "veterinarian",
        "lawyer" => "personal-injury-lawyer",
        "accounting" | "accountant" => "accountant",
        "real_estate_agency" | "real_estate_agent" => "real-estate-agent",
        "car_repair" | "auto_repair" => "auto-repair",
        "car_dealer" => "auto-repair",
        "plumber" => "plumber",
        "electrician" => "electrician",
        "roofing_contractor" | "roofer" => "roofing",
        "general_contractor" => "maintenance-handyman",
        "painter" | "painting" => "maintenance-handyman",
        "locksmith" | "locksmith_service" => "maintenance-handyman",
        "moving_company" => "maintenance-handyman",
        "gym" | "gym_and_fitness" | "fitness_center" => "fitness-studio",
        "beauty_salon" | "hair_salon" | "barber_shop" => "hair-salon",
        "nail_salon" => "hair-salon",
        "spa" | "massage_spa" | "public_bath" => "day-spa",
        "physiotherapist" => "physical-therapy",
        "chiropractor" => "chiropractor",
        "tattoo" => "tattoo-parlor",
        "child_care_agency" | "day_care" => "child-care-education",
        "school" => "child-care-education",
        "cleaning" | "cleaning_service" => "cleaning-services",
        "travel_agency" => "local-attractions-tours",
        "storage" => "maintenance-handyman",
        "laundry" => "cleaning-services",

        _ => return None,
    })
}

/// The curated slugs that are generic catch-alls. A business filed under one of these may be
/// re-filed to a more specific slug by the `map-google-types` backfill without contradicting a
/// deliberate decision (an admin who picked "American" for a diner is not contradicted — the
/// backfill only moves OUT of these buckets, never into or between them).
pub fn is_generic_slug(slug: &str) -> bool {
    matches!(slug, "american" | "food-drink" | "other")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_the_cuisines_david_found_empty() {
        assert_eq!(google_type_to_slug("mexican_restaurant"), Some("mexican"));
        assert_eq!(google_type_to_slug("italian_restaurant"), Some("italian"));
        assert_eq!(google_type_to_slug("chinese_restaurant"), Some("chinese"));
        assert_eq!(
            google_type_to_slug("fine_dining_restaurant"),
            Some("fine-dining")
        );
        assert_eq!(google_type_to_slug("steak_house"), Some("steakhouse"));
        assert_eq!(google_type_to_slug("seafood_restaurant"), Some("seafood"));
        assert_eq!(
            google_type_to_slug("farmers_market"),
            Some("farmers-market")
        );
        assert_eq!(google_type_to_slug("home_goods_store"), Some("home-decor"));
        assert_eq!(
            google_type_to_slug("clothing_store"),
            Some("boutiques-thrift")
        );
    }

    #[test]
    fn leaves_generic_types_unmapped() {
        assert_eq!(google_type_to_slug("restaurant"), None);
        assert_eq!(google_type_to_slug("store"), None);
        assert_eq!(google_type_to_slug("food"), None);
        assert_eq!(google_type_to_slug("point_of_interest"), None);
        assert_eq!(google_type_to_slug("establishment"), None);
    }

    #[test]
    fn generic_buckets_are_the_catch_alls() {
        assert!(is_generic_slug("american"));
        assert!(is_generic_slug("food-drink"));
        assert!(is_generic_slug("other"));
        assert!(!is_generic_slug("mexican"));
        assert!(!is_generic_slug("real-estate-agent"));
    }
}
