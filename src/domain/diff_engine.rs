use super::grid_math::make_slot_key;
use super::types::{Binder, BinderSlot, PlacedCardSnapshot};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SlotLocation {
    pub page_index: usize,
    pub slot_index: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MissingCardLineItem {
    pub variant_id: String,
    pub card: PlacedCardSnapshot,
    pub quantity: usize,
    pub estimated_unit_usd: Option<f64>,
    pub estimated_total_usd: Option<f64>,
    pub estimated_unit_eur: Option<f64>,
    pub estimated_total_eur: Option<f64>,
    pub locations: Vec<SlotLocation>,
    pub has_exact_tcgplayer_id: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BinderAnalytics {
    pub total_planned_slots: usize,
    pub owned_count: usize,
    pub missing_count: usize,
    pub completion_percent: u32,
    pub total_binder_value_usd: f64,
    pub owned_value_usd: f64,
    pub missing_value_usd: f64,
    pub missing_value_eur: f64,
    pub unpriced_missing_count: usize,
    pub missing_line_items: Vec<MissingCardLineItem>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageStats {
    pub filled: usize,
    pub owned: usize,
    pub missing: usize,
    pub value_usd: f64,
    pub capacity: usize,
}

pub fn compute_binder_analytics(binder: &Binder) -> BinderAnalytics {
    // Sort slots by (page_index, slot_index) so locations and tie-break order are 100% deterministic.
    let mut all_slots: Vec<&BinderSlot> = binder.slots.values().collect();
    all_slots.sort_by_key(|s| (s.page_index, s.slot_index));

    let mut owned_count = 0usize;
    let mut missing_count = 0usize;
    let mut owned_value_usd = 0.0f64;
    let mut missing_value_usd = 0.0f64;
    let mut missing_value_eur = 0.0f64;
    let mut unpriced_missing_count = 0usize;

    let mut missing_line_items: Vec<MissingCardLineItem> = Vec::new();
    let mut variant_index: HashMap<String, usize> = HashMap::new();

    for slot in &all_slots {
        let unit_usd = slot.card.market_price_usd;
        let unit_eur = slot.card.cardmarket_eur;

        if slot.owned {
            owned_count += 1;
            if let Some(price) = unit_usd {
                owned_value_usd += price;
            }
        } else {
            missing_count += 1;
            if let Some(price) = unit_usd {
                missing_value_usd += price;
            } else {
                unpriced_missing_count += 1;
            }
            if let Some(price_eur) = unit_eur {
                missing_value_eur += price_eur;
            }

            if let Some(&idx) = variant_index.get(&slot.card.variant_id) {
                let existing = &mut missing_line_items[idx];
                existing.quantity += 1;
                existing.locations.push(SlotLocation {
                    page_index: slot.page_index,
                    slot_index: slot.slot_index,
                });
                if let Some(unit) = existing.estimated_unit_usd {
                    existing.estimated_total_usd = Some(unit * existing.quantity as f64);
                }
                if let Some(unit) = existing.estimated_unit_eur {
                    existing.estimated_total_eur = Some(unit * existing.quantity as f64);
                }
            } else {
                let idx = missing_line_items.len();
                variant_index.insert(slot.card.variant_id.clone(), idx);
                missing_line_items.push(MissingCardLineItem {
                    variant_id: slot.card.variant_id.clone(),
                    card: slot.card.clone(),
                    quantity: 1,
                    estimated_unit_usd: unit_usd,
                    estimated_total_usd: unit_usd,
                    estimated_unit_eur: unit_eur,
                    estimated_total_eur: unit_eur,
                    locations: vec![SlotLocation {
                        page_index: slot.page_index,
                        slot_index: slot.slot_index,
                    }],
                    has_exact_tcgplayer_id: slot.card.tcgplayer_product_id.is_some(),
                });
            }
        }
    }

    let total_planned_slots = all_slots.len();
    let completion_percent = if total_planned_slots == 0 {
        0
    } else {
        ((owned_count as f64 / total_planned_slots as f64) * 100.0).round() as u32
    };

    // Stable descending sort by estimated_total_usd (unpriced sentinel = -1.0)
    missing_line_items.sort_by(|a, b| {
        let price_a = a.estimated_total_usd.unwrap_or(-1.0);
        let price_b = b.estimated_total_usd.unwrap_or(-1.0);
        price_b.total_cmp(&price_a)
    });

    BinderAnalytics {
        total_planned_slots,
        owned_count,
        missing_count,
        completion_percent,
        total_binder_value_usd: owned_value_usd + missing_value_usd,
        owned_value_usd,
        missing_value_usd,
        missing_value_eur,
        unpriced_missing_count,
        missing_line_items,
    }
}

pub fn compute_page_stats(
    slots: &BTreeMap<String, BinderSlot>,
    page_index: usize,
    slots_per_page: usize,
) -> PageStats {
    let mut filled = 0usize;
    let mut owned = 0usize;
    let mut missing = 0usize;
    let mut value_usd = 0.0f64;

    for s in 0..slots_per_page {
        let key = make_slot_key(page_index, s);
        let Some(slot) = slots.get(&key) else {
            continue;
        };
        filled += 1;
        if slot.owned {
            owned += 1;
        } else {
            missing += 1;
        }
        if let Some(price) = slot.card.market_price_usd {
            value_usd += price;
        }
    }

    PageStats {
        filled,
        owned,
        missing,
        value_usd,
        capacity: slots_per_page,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::{
        BinderThemeId, CardCondition, CardLanguage, FinishType, FoilPattern, TCGGame,
    };

    fn make_card(
        id: &str,
        variant_id: Option<&str>,
        market_price_usd: Option<f64>,
        cardmarket_eur: Option<f64>,
        tcgplayer_product_id: Option<u64>,
    ) -> PlacedCardSnapshot {
        PlacedCardSnapshot {
            card_id: id.to_string(),
            variant_id: variant_id
                .map(|v| v.to_string())
                .unwrap_or_else(|| format!("{id}::holo::standard")),
            game: TCGGame::Pokemon,
            language: CardLanguage::En,
            name: format!("Card {id}"),
            set_name: "151".to_string(),
            set_code: "MEW".to_string(),
            collector_number: id.to_string(),
            rarity: "Illustration Rare".to_string(),
            illustrator: None,
            image_thumb: format!("https://example.com/{id}-thumb.png"),
            image_large: format!("https://example.com/{id}-large.png"),
            finish: FinishType::Holo,
            foil_pattern: FoilPattern::Standard,
            stamps: vec![],
            variant_label: "Holo".to_string(),
            tcgplayer_product_id,
            tcgplayer_sub_type: None,
            cardmarket_product_id: None,
            market_price_usd,
            cardmarket_eur,
            dominant_color: None,
            available_variants: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn make_slot(
        id: &str,
        page_index: usize,
        slot_index: usize,
        owned: bool,
        variant_id: Option<&str>,
        market_price_usd: Option<f64>,
        cardmarket_eur: Option<f64>,
        tcgplayer_product_id: Option<u64>,
    ) -> BinderSlot {
        BinderSlot {
            id: format!("slot-{id}-{page_index}-{slot_index}"),
            page_index,
            slot_index,
            card: make_card(
                id,
                variant_id,
                market_price_usd,
                cardmarket_eur,
                tcgplayer_product_id,
            ),
            owned,
            condition: CardCondition::NM,
            note: None,
            added_at: "2026-01-01T00:00:00.000Z".to_string(),
        }
    }

    fn make_binder(slot_list: Vec<BinderSlot>) -> Binder {
        let mut slots = BTreeMap::new();
        for slot in slot_list {
            slots.insert(make_slot_key(slot.page_index, slot.slot_index), slot);
        }
        Binder {
            id: "binder-1".to_string(),
            title: "Master Set 151".to_string(),
            description: String::new(),
            game: TCGGame::Pokemon,
            cols: 3,
            rows: 3,
            page_count: 3,
            first_page_single: true,
            theme: BinderThemeId::VaultObsidian,
            slots,
            created_at: "2026-01-01T00:00:00.000Z".to_string(),
            updated_at: "2026-01-01T00:00:00.000Z".to_string(),
        }
    }

    #[test]
    fn returns_zeroed_metrics_for_empty_binder() {
        let analytics = compute_binder_analytics(&make_binder(vec![]));

        assert_eq!(
            analytics,
            BinderAnalytics {
                total_planned_slots: 0,
                owned_count: 0,
                missing_count: 0,
                completion_percent: 0,
                total_binder_value_usd: 0.0,
                owned_value_usd: 0.0,
                missing_value_usd: 0.0,
                missing_value_eur: 0.0,
                unpriced_missing_count: 0,
                missing_line_items: vec![],
            }
        );
    }

    #[test]
    fn computes_totals_aggregates_duplicates_counts_unpriced_and_sorts_descending() {
        let binder = make_binder(vec![
            // Owned priced card ($120)
            make_slot(
                "charizard",
                0,
                0,
                true,
                Some("sv3pt5-199::holo::standard"),
                Some(120.0),
                Some(110.0),
                Some(517045),
            ),
            // Owned unpriced card — must NOT increment unpriced_missing_count
            make_slot(
                "promo-owned",
                0,
                1,
                true,
                Some("promo-1::holo::standard"),
                None,
                None,
                None,
            ),
            // Duplicate missing variant placed in 3 pockets (3 x $25 = $75 USD, 3 x €22 = €66 EUR)
            make_slot(
                "pikachu",
                0,
                2,
                false,
                Some("sv3pt5-173::holo::standard"),
                Some(25.0),
                Some(22.0),
                Some(517019),
            ),
            make_slot(
                "pikachu",
                1,
                4,
                false,
                Some("sv3pt5-173::holo::standard"),
                Some(25.0),
                Some(22.0),
                Some(517019),
            ),
            make_slot(
                "pikachu",
                2,
                0,
                false,
                Some("sv3pt5-173::holo::standard"),
                Some(25.0),
                Some(22.0),
                Some(517019),
            ),
            // Single expensive missing card ($60 USD, €55 EUR, no TCGplayer productId)
            make_slot(
                "blastoise",
                0,
                3,
                false,
                Some("sv3pt5-200::holo::standard"),
                Some(60.0),
                Some(55.0),
                None,
            ),
            // Single low-value missing card ($5 USD, no EUR price)
            make_slot(
                "bulbasaur",
                1,
                0,
                false,
                Some("sv3pt5-001::reverse::standard"),
                Some(5.0),
                None,
                Some(516500),
            ),
            // Unpriced missing variant duplicated twice — counts 2 unpriced missing slots
            make_slot(
                "masterball-gengar",
                1,
                1,
                false,
                Some("sv2a-094::reverse::masterball"),
                None,
                Some(80.0),
                None,
            ),
            make_slot(
                "masterball-gengar",
                1,
                2,
                false,
                Some("sv2a-094::reverse::masterball"),
                None,
                Some(80.0),
                None,
            ),
        ]);

        let analytics = compute_binder_analytics(&binder);

        assert_eq!(analytics.total_planned_slots, 9);
        assert_eq!(analytics.owned_count, 2);
        assert_eq!(analytics.missing_count, 7);
        assert_eq!(analytics.completion_percent, 22); // round((2 / 9) * 100)
        assert_eq!(analytics.owned_value_usd, 120.0);
        assert_eq!(analytics.missing_value_usd, 140.0); // 75 + 60 + 5
        assert_eq!(analytics.total_binder_value_usd, 260.0);
        assert_eq!(analytics.missing_value_eur, 281.0); // 66 + 55 + 160
        assert_eq!(analytics.unpriced_missing_count, 2);

        let variant_ids: Vec<&str> = analytics
            .missing_line_items
            .iter()
            .map(|i| i.variant_id.as_str())
            .collect();
        assert_eq!(
            variant_ids,
            vec![
                "sv3pt5-173::holo::standard",    // $75 (3 x $25)
                "sv3pt5-200::holo::standard",    // $60
                "sv3pt5-001::reverse::standard", // $5
                "sv2a-094::reverse::masterball", // None (-1.0 sentinel)
            ]
        );

        let pikachu = &analytics.missing_line_items[0];
        assert_eq!(pikachu.quantity, 3);
        assert_eq!(pikachu.estimated_unit_usd, Some(25.0));
        assert_eq!(pikachu.estimated_total_usd, Some(75.0));
        assert_eq!(pikachu.estimated_unit_eur, Some(22.0));
        assert_eq!(pikachu.estimated_total_eur, Some(66.0));
        assert!(pikachu.has_exact_tcgplayer_id);
        assert_eq!(
            pikachu.locations,
            vec![
                SlotLocation {
                    page_index: 0,
                    slot_index: 2
                },
                SlotLocation {
                    page_index: 1,
                    slot_index: 4
                },
                SlotLocation {
                    page_index: 2,
                    slot_index: 0
                },
            ]
        );

        let blastoise = &analytics.missing_line_items[1];
        assert!(!blastoise.has_exact_tcgplayer_id);

        let gengar = &analytics.missing_line_items[3];
        assert_eq!(gengar.quantity, 2);
        assert_eq!(gengar.estimated_unit_usd, None);
        assert_eq!(gengar.estimated_total_usd, None);
        assert_eq!(gengar.estimated_total_eur, Some(160.0));
        assert_eq!(
            gengar.locations,
            vec![
                SlotLocation {
                    page_index: 1,
                    slot_index: 1
                },
                SlotLocation {
                    page_index: 1,
                    slot_index: 2
                },
            ]
        );
    }

    #[test]
    fn preserves_deterministic_location_order_across_double_digit_pages() {
        let binder = make_binder(vec![
            make_slot(
                "mew",
                10,
                0,
                false,
                Some("mew::holo::standard"),
                Some(12.0),
                None,
                None,
            ),
            make_slot(
                "mew",
                2,
                5,
                false,
                Some("mew::holo::standard"),
                Some(12.0),
                None,
                None,
            ),
            make_slot(
                "mew",
                2,
                1,
                false,
                Some("mew::holo::standard"),
                Some(12.0),
                None,
                None,
            ),
        ]);

        let analytics = compute_binder_analytics(&binder);
        assert_eq!(
            analytics.missing_line_items[0].locations,
            vec![
                SlotLocation {
                    page_index: 2,
                    slot_index: 1
                },
                SlotLocation {
                    page_index: 2,
                    slot_index: 5
                },
                SlotLocation {
                    page_index: 10,
                    slot_index: 0
                },
            ]
        );
    }

    #[test]
    fn compute_page_stats_filters_to_requested_page_and_capacity() {
        let binder = make_binder(vec![
            make_slot("a", 0, 0, true, None, Some(40.0), Some(9.0), None),
            make_slot("b", 0, 4, false, None, Some(15.5), Some(9.0), None),
            make_slot("c", 0, 8, false, None, None, Some(9.0), None),
            // Out-of-range slot index for 3x3 (slots_per_page = 9) should be ignored
            make_slot("overflow", 0, 9, true, None, Some(999.0), Some(9.0), None),
            // Different page should be ignored
            make_slot("other-page", 1, 0, true, None, Some(250.0), Some(9.0), None),
        ]);

        assert_eq!(
            compute_page_stats(&binder.slots, 0, 9),
            PageStats {
                filled: 3,
                owned: 1,
                missing: 2,
                value_usd: 55.5,
                capacity: 9,
            }
        );

        assert_eq!(
            compute_page_stats(&binder.slots, 1, 9),
            PageStats {
                filled: 1,
                owned: 1,
                missing: 0,
                value_usd: 250.0,
                capacity: 9,
            }
        );

        // Empty page
        assert_eq!(
            compute_page_stats(&binder.slots, 2, 9),
            PageStats {
                filled: 0,
                owned: 0,
                missing: 0,
                value_usd: 0.0,
                capacity: 9,
            }
        );
    }
}
