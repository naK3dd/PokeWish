use super::types::{Binder, BinderGridPreset, BinderSlot};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SlotCoord {
    pub page_index: usize,
    pub slot_index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BinderSpread {
    pub spread_index: usize,
    pub left_page: Option<usize>,
    pub right_page: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NextEmptySlot {
    pub page_index: usize,
    pub slot_index: usize,
    pub needs_new_page: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShiftResult {
    pub slots: BTreeMap<String, BinderSlot>,
    pub page_count: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeletePageResult {
    pub slots: BTreeMap<String, BinderSlot>,
    pub page_count: usize,
    pub removed_slots: Vec<BinderSlot>,
}

pub fn make_slot_key(page_index: usize, slot_index: usize) -> String {
    format!("{page_index}:{slot_index}")
}

pub fn parse_slot_key(key: &str) -> Option<SlotCoord> {
    let mut parts = key.split(':');
    let page_part = parts.next()?;
    let slot_part = parts.next()?;
    if parts.next().is_some() {
        return None;
    }

    let page_index = page_part.parse::<usize>().ok()?;
    let slot_index = slot_part.parse::<usize>().ok()?;
    Some(SlotCoord {
        page_index,
        slot_index,
    })
}

pub fn get_grid_dimensions(preset: BinderGridPreset) -> (usize, usize) {
    match preset {
        BinderGridPreset::Grid2x2 => (2, 2),
        BinderGridPreset::Grid3x3 => (3, 3),
        BinderGridPreset::Grid4x3 => (4, 3),
        BinderGridPreset::Grid4x4 => (4, 4),
    }
}

pub fn get_grid_preset(cols: usize, rows: usize) -> BinderGridPreset {
    match (cols, rows) {
        (2, 2) => BinderGridPreset::Grid2x2,
        (4, 3) => BinderGridPreset::Grid4x3,
        (4, 4) => BinderGridPreset::Grid4x4,
        _ => BinderGridPreset::Grid3x3,
    }
}

/// Generates physical double-page spreads.
/// When `first_page_single` is true (standard Vault X / Ultra PRO binder):
///   Spread 0 -> `[None, Some(0)]` (inside front cover + page 1)
///   Spread 1 -> `[Some(1), Some(2)]`
///   Spread 2 -> `[Some(3), Some(4)]`
pub fn build_spreads(page_count: usize, first_page_single: bool) -> Vec<BinderSpread> {
    let mut spreads = Vec::new();
    if page_count == 0 {
        return spreads;
    }

    if first_page_single {
        spreads.push(BinderSpread {
            spread_index: 0,
            left_page: None,
            right_page: Some(0),
        });
        let mut spread_index = 1;
        let mut p = 1;
        while p < page_count {
            spreads.push(BinderSpread {
                spread_index,
                left_page: Some(p),
                right_page: if p + 1 < page_count {
                    Some(p + 1)
                } else {
                    None
                },
            });
            spread_index += 1;
            p += 2;
        }
    } else {
        let mut spread_index = 0;
        let mut p = 0;
        while p < page_count {
            spreads.push(BinderSpread {
                spread_index,
                left_page: Some(p),
                right_page: if p + 1 < page_count {
                    Some(p + 1)
                } else {
                    None
                },
            });
            spread_index += 1;
            p += 2;
        }
    }

    spreads
}

pub fn get_spread_index_for_page(page_index: usize, first_page_single: bool) -> usize {
    if page_index == 0 {
        return 0;
    }
    if first_page_single {
        page_index.div_ceil(2)
    } else {
        page_index / 2
    }
}

/// Pure 2D slot swap: moves source into target, and if target is occupied, moves target into source.
pub fn swap_binder_slots(
    slots: &BTreeMap<String, BinderSlot>,
    source_page: usize,
    source_slot: usize,
    target_page: usize,
    target_slot: usize,
) -> BTreeMap<String, BinderSlot> {
    let src_key = make_slot_key(source_page, source_slot);
    let dst_key = make_slot_key(target_page, target_slot);
    if src_key == dst_key {
        return slots.clone();
    }

    let Some(src_item) = slots.get(&src_key) else {
        return slots.clone();
    };

    let dst_item = slots.get(&dst_key).cloned();
    let mut next = slots.clone();

    let mut moved_src = src_item.clone();
    moved_src.page_index = target_page;
    moved_src.slot_index = target_slot;
    next.insert(dst_key, moved_src);

    if let Some(mut moved_dst) = dst_item {
        moved_dst.page_index = source_page;
        moved_dst.slot_index = source_slot;
        next.insert(src_key, moved_dst);
    } else {
        next.remove(&src_key);
    }

    next
}

/// Pure Shift-Insert Ripple:
/// Places `incoming` at `(target_page, target_slot)`. If that pocket is occupied, ripples
/// contiguous occupied pockets forward by +1 slot until the first empty pocket is absorbed.
/// Automatically returns an updated `page_count` if the ripple spills onto a new page.
pub fn shift_insert_slot(
    slots: &BTreeMap<String, BinderSlot>,
    slots_per_page: usize,
    page_count: usize,
    target_page: usize,
    target_slot: usize,
    incoming: BinderSlot,
    remove_source_key: Option<&str>,
) -> ShiftResult {
    if slots_per_page == 0 {
        return ShiftResult {
            slots: slots.clone(),
            page_count,
        };
    }

    let mut next = slots.clone();
    if let Some(source_key) = remove_source_key {
        next.remove(source_key);
    }

    let mut cursor_linear = target_page * slots_per_page + target_slot;
    let mut carrying = Some(BinderSlot {
        page_index: target_page,
        slot_index: target_slot,
        ..incoming
    });

    let mut max_page = page_count;

    while let Some(mut slot_to_place) = carrying {
        let p = cursor_linear / slots_per_page;
        let s = cursor_linear % slots_per_page;
        if p + 1 > max_page {
            max_page = p + 1;
        }

        let key = make_slot_key(p, s);
        slot_to_place.page_index = p;
        slot_to_place.slot_index = s;
        let displaced = next.insert(key, slot_to_place);

        carrying = displaced;
        cursor_linear += 1;
    }

    ShiftResult {
        slots: next,
        page_count: max_page,
    }
}

/// Finds the first empty pocket starting from `preferred_page` (wraps or creates a new page if full).
pub fn find_next_empty_slot(binder: &Binder, preferred_page: usize) -> NextEmptySlot {
    let slots_per_page = binder.cols * binder.rows;
    let start_page = preferred_page.min(binder.page_count);

    for p in start_page..binder.page_count {
        for s in 0..slots_per_page {
            if !binder.slots.contains_key(&make_slot_key(p, s)) {
                return NextEmptySlot {
                    page_index: p,
                    slot_index: s,
                    needs_new_page: false,
                };
            }
        }
    }

    for p in 0..start_page {
        for s in 0..slots_per_page {
            if !binder.slots.contains_key(&make_slot_key(p, s)) {
                return NextEmptySlot {
                    page_index: p,
                    slot_index: s,
                    needs_new_page: false,
                };
            }
        }
    }

    NextEmptySlot {
        page_index: binder.page_count,
        slot_index: 0,
        needs_new_page: true,
    }
}

/// Inserts a blank page at `insert_at_page`, shifting all slots at or after `insert_at_page` forward by 1 page.
pub fn insert_blank_page(
    slots: &BTreeMap<String, BinderSlot>,
    page_count: usize,
    insert_at_page: usize,
) -> ShiftResult {
    let mut next = BTreeMap::new();
    for slot in slots.values() {
        let new_page = if slot.page_index >= insert_at_page {
            slot.page_index + 1
        } else {
            slot.page_index
        };
        let mut updated = slot.clone();
        updated.page_index = new_page;
        next.insert(make_slot_key(new_page, updated.slot_index), updated);
    }

    ShiftResult {
        slots: next,
        page_count: page_count + 1,
    }
}

/// Deletes a page and shifts subsequent pages back by 1. Returns removed slots so caller can optionally park them in the Staging Tray.
pub fn delete_binder_page(
    slots: &BTreeMap<String, BinderSlot>,
    page_count: usize,
    delete_page_index: usize,
) -> DeletePageResult {
    if page_count <= 1 {
        return DeletePageResult {
            slots: slots.clone(),
            page_count,
            removed_slots: Vec::new(),
        };
    }

    let mut next = BTreeMap::new();
    let mut removed_slots = Vec::new();

    for slot in slots.values() {
        if slot.page_index == delete_page_index {
            removed_slots.push(slot.clone());
        } else {
            let new_page = if slot.page_index > delete_page_index {
                slot.page_index - 1
            } else {
                slot.page_index
            };
            let mut updated = slot.clone();
            updated.page_index = new_page;
            next.insert(make_slot_key(new_page, updated.slot_index), updated);
        }
    }

    removed_slots.sort_by_key(|s| (s.page_index, s.slot_index));

    DeletePageResult {
        slots: next,
        page_count: (page_count - 1).max(1),
        removed_slots,
    }
}

/// Reflows cards cleanly when the user changes grid geometry (e.g., 3x3 -> 4x3 or 4x3 -> 3x3)
/// while preserving relative reading order and page grouping as cleanly as possible.
pub fn reflow_binder_grid(
    slots: &BTreeMap<String, BinderSlot>,
    old_cols: usize,
    old_rows: usize,
    new_cols: usize,
    new_rows: usize,
    current_page_count: usize,
) -> ShiftResult {
    let old_per_page = old_cols * old_rows;
    let new_per_page = new_cols * new_rows;

    // If expanding slots per page, keep every card on its existing page & slot index.
    if new_per_page >= old_per_page || new_per_page == 0 {
        return ShiftResult {
            slots: slots.clone(),
            page_count: current_page_count,
        };
    }

    // If shrinking slots per page, preserve exact linear order without dropping any cards.
    let mut ordered: Vec<&BinderSlot> = slots.values().collect();
    ordered.sort_by_key(|s| (s.page_index, s.slot_index));

    let mut next: BTreeMap<String, BinderSlot> = BTreeMap::new();
    let mut max_page = current_page_count;

    for slot in ordered {
        let mut target_page = slot.page_index;
        let mut target_slot = slot.slot_index;

        if target_slot >= new_per_page {
            // Spill to next available pocket
            let mut cursor = target_page * new_per_page + new_per_page;
            while next.contains_key(&make_slot_key(cursor / new_per_page, cursor % new_per_page)) {
                cursor += 1;
            }
            target_page = cursor / new_per_page;
            target_slot = cursor % new_per_page;
        } else if next.contains_key(&make_slot_key(target_page, target_slot)) {
            let mut cursor = target_page * new_per_page + target_slot + 1;
            while next.contains_key(&make_slot_key(cursor / new_per_page, cursor % new_per_page)) {
                cursor += 1;
            }
            target_page = cursor / new_per_page;
            target_slot = cursor % new_per_page;
        }

        if target_page + 1 > max_page {
            max_page = target_page + 1;
        }

        let mut updated = slot.clone();
        updated.page_index = target_page;
        updated.slot_index = target_slot;
        next.insert(make_slot_key(target_page, target_slot), updated);
    }

    ShiftResult {
        slots: next,
        page_count: max_page,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::{
        BinderThemeId, CardCondition, CardLanguage, FinishType, FoilPattern, PlacedCardSnapshot,
        TCGGame,
    };

    fn make_card(id: &str) -> PlacedCardSnapshot {
        PlacedCardSnapshot {
            card_id: id.to_string(),
            variant_id: format!("{id}::holo::standard"),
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
            tcgplayer_product_id: None,
            tcgplayer_sub_type: None,
            cardmarket_product_id: None,
            market_price_usd: Some(10.0),
            cardmarket_eur: Some(9.0),
            dominant_color: None,
            available_variants: None,
        }
    }

    fn make_slot(id: &str, page_index: usize, slot_index: usize) -> BinderSlot {
        BinderSlot {
            id: format!("slot-{id}"),
            page_index,
            slot_index,
            card: make_card(id),
            owned: false,
            condition: CardCondition::NM,
            note: None,
            added_at: "2026-01-01T00:00:00.000Z".to_string(),
        }
    }

    fn make_slots_map(list: Vec<BinderSlot>) -> BTreeMap<String, BinderSlot> {
        let mut map = BTreeMap::new();
        for slot in list {
            map.insert(make_slot_key(slot.page_index, slot.slot_index), slot);
        }
        map
    }

    #[test]
    fn creates_and_parses_valid_slot_keys() {
        assert_eq!(make_slot_key(2, 7), "2:7");
        assert_eq!(
            parse_slot_key("2:7"),
            Some(SlotCoord {
                page_index: 2,
                slot_index: 7
            })
        );
        assert_eq!(
            parse_slot_key("0:0"),
            Some(SlotCoord {
                page_index: 0,
                slot_index: 0
            })
        );
    }

    #[test]
    fn returns_none_for_malformed_slot_keys() {
        assert_eq!(parse_slot_key("invalid"), None);
        assert_eq!(parse_slot_key("1:2:3"), None);
        assert_eq!(parse_slot_key("1.5:0"), None);
        assert_eq!(parse_slot_key("a:b"), None);
        assert_eq!(parse_slot_key("-1:0"), None);
        assert_eq!(parse_slot_key(":0"), None);
    }

    #[test]
    fn maps_grid_presets_and_dimensions_bidirectionally() {
        assert_eq!(get_grid_dimensions(BinderGridPreset::Grid2x2), (2, 2));
        assert_eq!(get_grid_dimensions(BinderGridPreset::Grid3x3), (3, 3));
        assert_eq!(get_grid_dimensions(BinderGridPreset::Grid4x3), (4, 3));
        assert_eq!(get_grid_dimensions(BinderGridPreset::Grid4x4), (4, 4));

        assert_eq!(get_grid_preset(2, 2), BinderGridPreset::Grid2x2);
        assert_eq!(get_grid_preset(3, 3), BinderGridPreset::Grid3x3);
        assert_eq!(get_grid_preset(4, 3), BinderGridPreset::Grid4x3);
        assert_eq!(get_grid_preset(4, 4), BinderGridPreset::Grid4x4);
        assert_eq!(get_grid_preset(5, 5), BinderGridPreset::Grid3x3);
    }

    #[test]
    fn build_spreads_returns_empty_when_page_count_zero() {
        assert!(build_spreads(0, true).is_empty());
        assert!(build_spreads(0, false).is_empty());
    }

    #[test]
    fn build_spreads_first_page_single_true() {
        assert_eq!(
            build_spreads(5, true),
            vec![
                BinderSpread {
                    spread_index: 0,
                    left_page: None,
                    right_page: Some(0)
                },
                BinderSpread {
                    spread_index: 1,
                    left_page: Some(1),
                    right_page: Some(2)
                },
                BinderSpread {
                    spread_index: 2,
                    left_page: Some(3),
                    right_page: Some(4)
                },
            ]
        );

        assert_eq!(
            build_spreads(4, true),
            vec![
                BinderSpread {
                    spread_index: 0,
                    left_page: None,
                    right_page: Some(0)
                },
                BinderSpread {
                    spread_index: 1,
                    left_page: Some(1),
                    right_page: Some(2)
                },
                BinderSpread {
                    spread_index: 2,
                    left_page: Some(3),
                    right_page: None
                },
            ]
        );

        assert_eq!(
            build_spreads(1, true),
            vec![BinderSpread {
                spread_index: 0,
                left_page: None,
                right_page: Some(0)
            }]
        );

        assert_eq!(get_spread_index_for_page(0, true), 0);
        assert_eq!(get_spread_index_for_page(1, true), 1);
        assert_eq!(get_spread_index_for_page(2, true), 1);
        assert_eq!(get_spread_index_for_page(3, true), 2);
        assert_eq!(get_spread_index_for_page(4, true), 2);
    }

    #[test]
    fn build_spreads_first_page_single_false() {
        assert_eq!(
            build_spreads(4, false),
            vec![
                BinderSpread {
                    spread_index: 0,
                    left_page: Some(0),
                    right_page: Some(1)
                },
                BinderSpread {
                    spread_index: 1,
                    left_page: Some(2),
                    right_page: Some(3)
                },
            ]
        );

        assert_eq!(
            build_spreads(5, false),
            vec![
                BinderSpread {
                    spread_index: 0,
                    left_page: Some(0),
                    right_page: Some(1)
                },
                BinderSpread {
                    spread_index: 1,
                    left_page: Some(2),
                    right_page: Some(3)
                },
                BinderSpread {
                    spread_index: 2,
                    left_page: Some(4),
                    right_page: None
                },
            ]
        );

        assert_eq!(get_spread_index_for_page(0, false), 0);
        assert_eq!(get_spread_index_for_page(1, false), 0);
        assert_eq!(get_spread_index_for_page(2, false), 1);
        assert_eq!(get_spread_index_for_page(3, false), 1);
        assert_eq!(get_spread_index_for_page(4, false), 2);
    }

    #[test]
    fn swap_two_occupied_slots_without_mutating_input() {
        let slot_a = make_slot("A", 0, 1);
        let slot_b = make_slot("B", 2, 4);
        let original = make_slots_map(vec![slot_a.clone(), slot_b.clone()]);

        let next = swap_binder_slots(&original, 0, 1, 2, 4);

        let at_0_1 = next.get("0:1").unwrap();
        assert_eq!(at_0_1.id, "slot-B");
        assert_eq!(at_0_1.page_index, 0);
        assert_eq!(at_0_1.slot_index, 1);

        let at_2_4 = next.get("2:4").unwrap();
        assert_eq!(at_2_4.id, "slot-A");
        assert_eq!(at_2_4.page_index, 2);
        assert_eq!(at_2_4.slot_index, 4);

        // Original map remains unchanged
        assert_eq!(original.get("0:1").unwrap(), &slot_a);
        assert_eq!(original.get("2:4").unwrap(), &slot_b);
    }

    #[test]
    fn swap_into_empty_pocket_deletes_old_key() {
        let original = make_slots_map(vec![make_slot("A", 0, 0)]);

        let next = swap_binder_slots(&original, 0, 0, 1, 5);

        assert!(!next.contains_key("0:0"));
        let moved = next.get("1:5").unwrap();
        assert_eq!(moved.id, "slot-A");
        assert_eq!(moved.page_index, 1);
        assert_eq!(moved.slot_index, 5);
        assert_eq!(next.len(), 1);
    }

    #[test]
    fn swap_self_and_empty_source_are_noops() {
        let original = make_slots_map(vec![make_slot("A", 0, 3)]);

        let same = swap_binder_slots(&original, 0, 3, 0, 3);
        assert_eq!(same, original);

        let empty_src = swap_binder_slots(&original, 0, 0, 0, 3);
        assert_eq!(empty_src, original);
    }

    #[test]
    fn shift_insert_ripples_until_first_gap() {
        let initial = make_slots_map(vec![
            make_slot("A", 0, 0),
            make_slot("B", 0, 1),
            make_slot("C", 0, 2),
            make_slot("Z", 0, 4),
        ]);
        let incoming = make_slot("NEW", 0, 0);

        let result = shift_insert_slot(&initial, 9, 2, 0, 1, incoming, None);

        assert_eq!(result.page_count, 2);
        assert_eq!(result.slots["0:0"].card.card_id, "A");
        assert_eq!(result.slots["0:1"].id, "slot-NEW");
        assert_eq!(result.slots["0:1"].slot_index, 1);
        assert_eq!(result.slots["0:2"].id, "slot-B");
        assert_eq!(result.slots["0:2"].slot_index, 2);
        assert_eq!(result.slots["0:3"].id, "slot-C");
        assert_eq!(result.slots["0:3"].slot_index, 3);
        // Card after the gap stays untouched
        assert_eq!(result.slots["0:4"].id, "slot-Z");
        assert_eq!(result.slots["0:4"].slot_index, 4);
    }

    #[test]
    fn shift_insert_spills_onto_new_page_and_increments_page_count() {
        let initial = make_slots_map(vec![
            make_slot("C0", 0, 0),
            make_slot("C1", 0, 1),
            make_slot("C2", 0, 2),
            make_slot("C3", 0, 3),
        ]);
        let incoming = make_slot("INSERTED", 0, 0);

        let result = shift_insert_slot(&initial, 4, 1, 0, 0, incoming, None);

        assert_eq!(result.page_count, 2);
        assert_eq!(result.slots["0:0"].id, "slot-INSERTED");
        assert_eq!(result.slots["0:1"].id, "slot-C0");
        assert_eq!(result.slots["0:2"].id, "slot-C1");
        assert_eq!(result.slots["0:3"].id, "slot-C2");
        assert_eq!(result.slots["1:0"].id, "slot-C3");
        assert_eq!(result.slots["1:0"].page_index, 1);
        assert_eq!(result.slots["1:0"].slot_index, 0);
    }

    #[test]
    fn shift_insert_removes_source_key_before_rippling() {
        let slot_a = make_slot("A", 0, 0);
        let slot_b = make_slot("B", 0, 1);
        let slot_c = make_slot("C", 0, 2);
        let initial = make_slots_map(vec![slot_a, slot_b, slot_c.clone()]);

        let result = shift_insert_slot(&initial, 9, 1, 0, 0, slot_c, Some("0:2"));

        assert_eq!(result.page_count, 1);
        assert_eq!(result.slots["0:0"].card.card_id, "C");
        assert_eq!(result.slots["0:1"].card.card_id, "A");
        assert_eq!(result.slots["0:2"].card.card_id, "B");
        assert!(!result.slots.contains_key("0:3"));
    }

    #[test]
    fn find_next_empty_slot_wraps_and_requests_new_page_when_full() {
        let base_binder = Binder {
            id: "b1".to_string(),
            title: "Test".to_string(),
            description: String::new(),
            game: TCGGame::Pokemon,
            cols: 2,
            rows: 2,
            page_count: 2,
            first_page_single: true,
            theme: BinderThemeId::VaultObsidian,
            slots: make_slots_map(vec![
                make_slot("0", 0, 0),
                make_slot("1", 0, 1),
                make_slot("2", 1, 0),
                make_slot("3", 1, 1),
                make_slot("4", 1, 2),
                make_slot("5", 1, 3),
            ]),
            created_at: "2026-01-01T00:00:00.000Z".to_string(),
            updated_at: "2026-01-01T00:00:00.000Z".to_string(),
        };

        // Page 1 is full, so preferred_page = 1 wraps to page 0 slot 2
        assert_eq!(
            find_next_empty_slot(&base_binder, 1),
            NextEmptySlot {
                page_index: 0,
                slot_index: 2,
                needs_new_page: false,
            }
        );

        // Full binder signals needs_new_page = true at page_index == page_count
        let mut full_binder = base_binder;
        full_binder
            .slots
            .insert("0:2".to_string(), make_slot("6", 0, 2));
        full_binder
            .slots
            .insert("0:3".to_string(), make_slot("7", 0, 3));

        assert_eq!(
            find_next_empty_slot(&full_binder, 0),
            NextEmptySlot {
                page_index: 2,
                slot_index: 0,
                needs_new_page: true,
            }
        );
    }

    #[test]
    fn insert_blank_page_shifts_subsequent_pages() {
        let initial = make_slots_map(vec![
            make_slot("P0", 0, 2),
            make_slot("P1", 1, 4),
            make_slot("P2", 2, 0),
        ]);

        let result = insert_blank_page(&initial, 3, 1);

        assert_eq!(result.page_count, 4);
        assert_eq!(result.slots["0:2"].id, "slot-P0");
        assert_eq!(result.slots["0:2"].page_index, 0);
        assert!(!result.slots.contains_key("1:4"));
        assert_eq!(result.slots["2:4"].id, "slot-P1");
        assert_eq!(result.slots["2:4"].page_index, 2);
        assert_eq!(result.slots["3:0"].id, "slot-P2");
        assert_eq!(result.slots["3:0"].page_index, 3);
        assert_eq!(result.slots.len(), 3);
    }

    #[test]
    fn delete_binder_page_shifts_subsequent_pages_and_returns_removed_slots() {
        let initial = make_slots_map(vec![
            make_slot("P0", 0, 0),
            make_slot("P1A", 1, 0),
            make_slot("P1B", 1, 5),
            make_slot("P2", 2, 3),
            make_slot("P3", 3, 1),
        ]);

        let result = delete_binder_page(&initial, 4, 1);

        assert_eq!(result.page_count, 3);
        let mut removed_ids: Vec<&str> = result
            .removed_slots
            .iter()
            .map(|s| s.id.as_str())
            .collect();
        removed_ids.sort();
        assert_eq!(removed_ids, vec!["slot-P1A", "slot-P1B"]);
        assert_eq!(result.slots["0:0"].id, "slot-P0");
        assert_eq!(result.slots["1:3"].id, "slot-P2");
        assert_eq!(result.slots["1:3"].page_index, 1);
        assert_eq!(result.slots["2:1"].id, "slot-P3");
        assert_eq!(result.slots["2:1"].page_index, 2);
        assert_eq!(result.slots.len(), 3);
    }

    #[test]
    fn delete_binder_page_does_not_delete_last_remaining_page() {
        let initial = make_slots_map(vec![make_slot("ONLY", 0, 0)]);

        let result = delete_binder_page(&initial, 1, 0);

        assert_eq!(result.page_count, 1);
        assert!(result.removed_slots.is_empty());
        assert_eq!(result.slots, initial);
    }

    #[test]
    fn reflow_binder_grid_preserves_positions_when_expanding() {
        let initial = make_slots_map(vec![
            make_slot("A", 0, 0),
            make_slot("B", 0, 8),
            make_slot("C", 1, 4),
        ]);

        let result = reflow_binder_grid(&initial, 3, 3, 4, 3, 2);

        assert_eq!(result.page_count, 2);
        assert_eq!(result.slots, initial);
    }

    #[test]
    fn reflow_binder_grid_preserves_all_cards_when_shrinking() {
        let mut list = Vec::new();
        for s in 0..12 {
            list.push(make_slot(&format!("P0-{s}"), 0, s));
        }
        list.push(make_slot("P1-0", 1, 0));
        list.push(make_slot("P1-11", 1, 11));
        let initial = make_slots_map(list.clone());

        let result = reflow_binder_grid(&initial, 4, 3, 3, 3, 2);

        assert_eq!(result.slots.len(), 14);

        let mut original_ids: Vec<String> = list.iter().map(|s| s.card.card_id.clone()).collect();
        original_ids.sort();
        let mut reflowed_ids: Vec<String> = result
            .slots
            .values()
            .map(|s| s.card.card_id.clone())
            .collect();
        reflowed_ids.sort();
        assert_eq!(reflowed_ids, original_ids);

        for (key, slot) in &result.slots {
            assert_eq!(key, &make_slot_key(slot.page_index, slot.slot_index));
            assert!(slot.slot_index < 9);
            assert!(slot.page_index < result.page_count);
        }

        assert_eq!(result.slots["0:0"].card.card_id, "P0-0");
        assert_eq!(result.slots["0:8"].card.card_id, "P0-8");
        assert_eq!(result.slots["1:0"].card.card_id, "P0-9");
        assert_eq!(result.slots["1:1"].card.card_id, "P0-10");
        assert_eq!(result.slots["1:2"].card.card_id, "P0-11");
        assert_eq!(result.slots["1:3"].card.card_id, "P1-0");
        assert_eq!(result.slots["2:0"].card.card_id, "P1-11");
        assert_eq!(result.page_count, 3);
    }
}
