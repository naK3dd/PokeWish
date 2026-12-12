use std::collections::BTreeMap;

use chrono::Utc;

use crate::domain::{
    make_slot_key, Binder, BinderSlot, BinderThemeId, CardCondition, PlacedCardSnapshot,
    StagedCard, TCGGame,
};
use crate::services::catalog::{create_placed_card_snapshot, fallback_pokemon_catalog};

fn snapshot_by_id(card_id: &str, variant_index: usize) -> Option<PlacedCardSnapshot> {
    let catalog = fallback_pokemon_catalog();
    let found = catalog.iter().find(|c| c.id == card_id)?;
    let variant = found.variants.get(variant_index).or_else(|| found.variants.first());
    Some(create_placed_card_snapshot(found, variant))
}

type SeedSlotEntry<'a> = (usize, usize, &'a str, bool, usize, Option<&'a str>);

fn build_seed_slots(entries: &[SeedSlotEntry<'_>], now: &str) -> BTreeMap<String, BinderSlot> {
    let mut map = BTreeMap::new();
    for &(page_index, slot_index, card_id, owned, variant_index, note) in entries {
        if let Some(card) = snapshot_by_id(card_id, variant_index) {
            let key = make_slot_key(page_index, slot_index);
            map.insert(
                key,
                BinderSlot {
                    id: format!("seed-{page_index}-{slot_index}-{card_id}"),
                    page_index,
                    slot_index,
                    card,
                    owned,
                    condition: CardCondition::NM,
                    note: note.map(|s| s.to_string()),
                    added_at: now.to_string(),
                },
            );
        }
    }
    map
}

pub fn create_starter_binders() -> Vec<Binder> {
    let now = Utc::now().to_rfc3339();

    let kanto_entries: &[SeedSlotEntry<'_>] = &[
        (0, 0, "sv03.5-166", true, 0, None),
        (0, 1, "sv03.5-167", true, 0, None),
        (0, 2, "sv03.5-198", false, 0, Some("Chase SIR — watch TCGplayer lows")),
        (0, 3, "sv03.5-168", true, 0, None),
        (0, 4, "sv03.5-169", true, 0, None),
        (0, 5, "sv03.5-199", false, 0, Some("Centerpiece grail for row 2")),
        (0, 6, "sv03.5-170", true, 0, None),
        (0, 7, "sv03.5-171", false, 0, None),
        (0, 8, "sv03.5-200", false, 0, None),
        (1, 0, "sv03.5-173", true, 0, None),
        (1, 1, "sv03.5-025", false, 2, Some("JP 151 Poké Ball Reverse")),
        (1, 2, "sv03.5-025", false, 3, Some("JP 151 Master Ball Grail")),
        (1, 3, "sv03.5-094", true, 0, None),
        (1, 5, "sv03.5-094", false, 2, Some("Master Ball Gengar upgrade")),
        (1, 6, "sv03.5-174", true, 0, None),
        (1, 7, "sv03.5-176", true, 0, None),
        (1, 8, "sv03.5-181", false, 0, None),
        (2, 0, "sv03.5-151", true, 0, None),
        (2, 1, "sv03.5-205", true, 0, None),
        (2, 2, "sv04.5-232", false, 0, Some("Bubble Mew SIR")),
        (2, 3, "svp-051", true, 0, None),
        (2, 4, "svp-051", false, 1, Some("Pokémon Center Stamp")),
        (2, 5, "sv03.5-202", true, 0, None),
        (2, 6, "sv03.5-201", false, 0, None),
        (2, 8, "base1-4", false, 0, Some("Base Set Unlimited Holo")),
    ];

    let modern_entries: &[SeedSlotEntry<'_>] = &[
        (0, 0, "sv04.5-234", false, 0, Some("Shiny Charizard ex SIR")),
        (0, 1, "sv04.5-232", true, 0, Some("Pulled from ETB!")),
        (0, 4, "swsh7-215", false, 0, Some("Moonbreon center slot")),
    ];

    vec![
        Binder {
            id: "binder-kanto-151".to_string(),
            title: "Kanto 151 & Grail Spreads".to_string(),
            description: "Custom 3×3 collector folio mixing 151 evolution lines, Master Ball reverses, stamped promos, and vintage icons.".to_string(),
            game: TCGGame::Pokemon,
            cols: 3,
            rows: 3,
            page_count: 6,
            first_page_single: true,
            theme: BinderThemeId::VaultObsidian,
            slots: build_seed_slots(kanto_entries, &now),
            created_at: now.clone(),
            updated_at: now.clone(),
        },
        Binder {
            id: "binder-modern-grails".to_string(),
            title: "Modern Alt-Art & Chase Folio".to_string(),
            description: "4×3 high-capacity showcase binder for Special Illustration Rares and Alternate Arts.".to_string(),
            game: TCGGame::Pokemon,
            cols: 4,
            rows: 3,
            page_count: 4,
            first_page_single: false,
            theme: BinderThemeId::IndigoFolio,
            slots: build_seed_slots(modern_entries, &now),
            created_at: now.clone(),
            updated_at: now,
        },
    ]
}

pub fn create_starter_staging_tray() -> Vec<StagedCard> {
    let now = Utc::now().to_rfc3339();
    let mut tray = Vec::new();

    if let Some(card) = snapshot_by_id("swsh7-215", 0) {
        tray.push(StagedCard {
            id: "stage-seed-umbreon".to_string(),
            card,
            owned: false,
            condition: CardCondition::NM,
            note: Some("Drag into an empty pocket when ready".to_string()),
            staged_at: now.clone(),
        });
    }

    if let Some(card) = snapshot_by_id("sv04.5-234", 0) {
        tray.push(StagedCard {
            id: "stage-seed-shiny-zard".to_string(),
            card,
            owned: true,
            condition: CardCondition::NM,
            note: None,
            staged_at: now,
        });
    }

    tray
}
