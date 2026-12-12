use super::types::BinderBackupPayload;

/// Parses and validates a PokéWish JSON backup file, preserving exact
/// schema v1 compatibility with legacy TCG Binder exports.
pub fn parse_and_validate_backup(json_text: &str) -> Result<BinderBackupPayload, String> {
    let raw: serde_json::Value =
        serde_json::from_str(json_text).map_err(|_| "Could not parse JSON file.".to_string())?;

    let payload: BinderBackupPayload = serde_json::from_value(raw)
        .map_err(|_| "Invalid PokéWish backup file format.".to_string())?;

    if payload.schema_version != 1 {
        return Err("Invalid PokéWish backup file format.".to_string());
    }

    if payload.binders.is_empty() {
        return Err("Backup contains no binders.".to_string());
    }

    for binder in &payload.binders {
        let title_len = binder.title.chars().count();
        let desc_len = binder.description.chars().count();

        if !(1..=120).contains(&title_len)
            || desc_len > 500
            || !(1..=6).contains(&binder.cols)
            || !(1..=6).contains(&binder.rows)
            || !(1..=100).contains(&binder.page_count)
        {
            return Err("Invalid PokéWish backup file format.".to_string());
        }
    }

    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::{
        Binder, BinderSlot, BinderThemeId, CardCondition, CardLanguage, CardStamp, CardVariant,
        FinishType, FoilPattern, PlacedCardSnapshot, TCGGame, VariantPriceSnapshot,
    };
    use std::collections::BTreeMap;

    fn sample_payload() -> BinderBackupPayload {
        let mut slots = BTreeMap::new();
        slots.insert(
            "0:0".to_string(),
            BinderSlot {
                id: "slot-1".to_string(),
                page_index: 0,
                slot_index: 0,
                card: PlacedCardSnapshot {
                    card_id: "sv3pt5-199".to_string(),
                    variant_id: "sv3pt5-199::holo::standard".to_string(),
                    game: TCGGame::Pokemon,
                    language: CardLanguage::En,
                    name: "Charizard ex".to_string(),
                    set_name: "151".to_string(),
                    set_code: "MEW".to_string(),
                    collector_number: "199".to_string(),
                    rarity: "Special Illustration Rare".to_string(),
                    illustrator: Some("miki kudo".to_string()),
                    image_thumb: "https://example.com/thumb.png".to_string(),
                    image_large: "https://example.com/large.png".to_string(),
                    finish: FinishType::Holo,
                    foil_pattern: FoilPattern::Standard,
                    stamps: vec![CardStamp::PokemonCenter],
                    variant_label: "Holo".to_string(),
                    tcgplayer_product_id: Some(517045),
                    tcgplayer_sub_type: Some("Holofoil".to_string()),
                    cardmarket_product_id: Some(733000),
                    market_price_usd: Some(185.5),
                    cardmarket_eur: Some(170.0),
                    dominant_color: Some("#c2410c".to_string()),
                    available_variants: Some(vec![CardVariant {
                        id: "sv3pt5-199::holo::standard".to_string(),
                        finish: FinishType::Holo,
                        foil_pattern: FoilPattern::Standard,
                        stamps: vec![],
                        label: "Holo".to_string(),
                        tcgplayer_product_id: Some(517045),
                        tcgplayer_sub_type: Some("Holofoil".to_string()),
                        cardmarket_product_id: Some(733000),
                        pricing: VariantPriceSnapshot {
                            tcgplayer_market_usd: Some(185.5),
                            tcgplayer_low_usd: Some(172.0),
                            cardmarket_trend_eur: Some(170.0),
                            updated_at: "2026-01-01T00:00:00.000Z".to_string(),
                        },
                    }]),
                },
                owned: true,
                condition: CardCondition::NM,
                note: Some("Pack fresh".to_string()),
                added_at: "2026-01-01T00:00:00.000Z".to_string(),
            },
        );

        BinderBackupPayload {
            schema_version: 1,
            exported_at: "2026-01-02T12:00:00.000Z".to_string(),
            binders: vec![Binder {
                id: "binder-1".to_string(),
                title: "Scarlet & Violet 151".to_string(),
                description: "Master set tracker".to_string(),
                game: TCGGame::Pokemon,
                cols: 3,
                rows: 3,
                page_count: 10,
                first_page_single: true,
                theme: BinderThemeId::VaultObsidian,
                slots,
                created_at: "2026-01-01T00:00:00.000Z".to_string(),
                updated_at: "2026-01-02T00:00:00.000Z".to_string(),
            }],
        }
    }

    #[test]
    fn roundtrips_valid_backup_payload() {
        let payload = sample_payload();
        let json = serde_json::to_string_pretty(&payload).expect("serialize payload");
        let parsed = parse_and_validate_backup(&json).expect("valid backup should parse");
        assert_eq!(parsed, payload);
    }

    #[test]
    fn parses_original_ts_camelcase_json_backup() {
        let ts_json = r#"{
            "schemaVersion": 1,
            "exportedAt": "2026-03-15T10:30:00.000Z",
            "binders": [
                {
                    "id": "b-ts-1",
                    "title": "JP 151 Masterball",
                    "description": "",
                    "game": "pokemon",
                    "cols": 4,
                    "rows": 3,
                    "pageCount": 12,
                    "firstPageSingle": true,
                    "theme": "indigo-folio",
                    "slots": {
                        "0:2": {
                            "id": "slot-ts-1",
                            "pageIndex": 0,
                            "slotIndex": 2,
                            "card": {
                                "cardId": "sv2a-094",
                                "variantId": "sv2a-094::reverse::masterball",
                                "game": "pokemon",
                                "language": "ja",
                                "name": "Gengar",
                                "setName": "Pokemon Card 151",
                                "setCode": "SV2A",
                                "collectorNumber": "094",
                                "rarity": "Rare",
                                "imageThumb": "https://example.com/gengar-sm.png",
                                "imageLarge": "https://example.com/gengar-lg.png",
                                "finish": "reverse",
                                "foilPattern": "masterball",
                                "stamps": ["1st-edition"],
                                "variantLabel": "Master Ball Reverse",
                                "marketPriceUsd": null,
                                "cardmarketEur": 84.25
                            },
                            "owned": false,
                            "condition": "LP",
                            "addedAt": "2026-03-10T00:00:00.000Z"
                        }
                    },
                    "createdAt": "2026-03-01T00:00:00.000Z",
                    "updatedAt": "2026-03-15T00:00:00.000Z"
                }
            ]
        }"#;

        let parsed = parse_and_validate_backup(ts_json).expect("TS backup JSON should validate");
        assert_eq!(parsed.schema_version, 1);
        assert_eq!(parsed.binders.len(), 1);
        let binder = &parsed.binders[0];
        assert_eq!(binder.title, "JP 151 Masterball");
        assert_eq!(binder.cols, 4);
        assert_eq!(binder.rows, 3);
        assert_eq!(binder.page_count, 12);
        assert_eq!(binder.theme, BinderThemeId::IndigoFolio);
        let slot = binder.slots.get("0:2").expect("slot 0:2 present");
        assert_eq!(slot.card.language, CardLanguage::Ja);
        assert_eq!(slot.card.foil_pattern, FoilPattern::Masterball);
        assert_eq!(slot.card.stamps, vec![CardStamp::FirstEdition]);
        assert_eq!(slot.card.market_price_usd, None);
        assert_eq!(slot.card.cardmarket_eur, Some(84.25));
        assert_eq!(slot.condition, CardCondition::LP);
    }

    #[test]
    fn rejects_invalid_json_syntax() {
        let err = parse_and_validate_backup("{ not valid json").unwrap_err();
        assert_eq!(err, "Could not parse JSON file.");
    }

    #[test]
    fn rejects_wrong_schema_version() {
        let mut payload = sample_payload();
        payload.schema_version = 2;
        let json = serde_json::to_string(&payload).unwrap();
        let err = parse_and_validate_backup(&json).unwrap_err();
        assert_eq!(err, "Invalid PokéWish backup file format.");
    }

    #[test]
    fn rejects_empty_binders() {
        let mut payload = sample_payload();
        payload.binders.clear();
        let json = serde_json::to_string(&payload).unwrap();
        let err = parse_and_validate_backup(&json).unwrap_err();
        assert_eq!(err, "Backup contains no binders.");
    }

    #[test]
    fn rejects_invalid_title_and_description_lengths() {
        // Empty title
        let mut payload = sample_payload();
        payload.binders[0].title = String::new();
        let err = parse_and_validate_backup(&serde_json::to_string(&payload).unwrap()).unwrap_err();
        assert_eq!(err, "Invalid PokéWish backup file format.");

        // Title > 120 chars
        payload.binders[0].title = "a".repeat(121);
        let err = parse_and_validate_backup(&serde_json::to_string(&payload).unwrap()).unwrap_err();
        assert_eq!(err, "Invalid PokéWish backup file format.");

        // Title == 120 chars passes
        payload.binders[0].title = "a".repeat(120);
        assert!(parse_and_validate_backup(&serde_json::to_string(&payload).unwrap()).is_ok());

        // Description > 500 chars
        payload.binders[0].description = "b".repeat(501);
        let err = parse_and_validate_backup(&serde_json::to_string(&payload).unwrap()).unwrap_err();
        assert_eq!(err, "Invalid PokéWish backup file format.");

        // Description == 500 chars passes
        payload.binders[0].description = "b".repeat(500);
        assert!(parse_and_validate_backup(&serde_json::to_string(&payload).unwrap()).is_ok());
    }

    #[test]
    fn rejects_out_of_range_cols_rows_and_page_count() {
        for invalid_cols in [0, 7] {
            let mut payload = sample_payload();
            payload.binders[0].cols = invalid_cols;
            let err =
                parse_and_validate_backup(&serde_json::to_string(&payload).unwrap()).unwrap_err();
            assert_eq!(err, "Invalid PokéWish backup file format.");
        }

        for invalid_rows in [0, 7] {
            let mut payload = sample_payload();
            payload.binders[0].rows = invalid_rows;
            let err =
                parse_and_validate_backup(&serde_json::to_string(&payload).unwrap()).unwrap_err();
            assert_eq!(err, "Invalid PokéWish backup file format.");
        }

        for invalid_pages in [0, 101] {
            let mut payload = sample_payload();
            payload.binders[0].page_count = invalid_pages;
            let err =
                parse_and_validate_backup(&serde_json::to_string(&payload).unwrap()).unwrap_err();
            assert_eq!(err, "Invalid PokéWish backup file format.");
        }

        // Exact lower and upper bounds should succeed
        let mut min_payload = sample_payload();
        min_payload.binders[0].cols = 1;
        min_payload.binders[0].rows = 1;
        min_payload.binders[0].page_count = 1;
        assert!(parse_and_validate_backup(&serde_json::to_string(&min_payload).unwrap()).is_ok());

        let mut max_payload = sample_payload();
        max_payload.binders[0].cols = 6;
        max_payload.binders[0].rows = 6;
        max_payload.binders[0].page_count = 100;
        assert!(parse_and_validate_backup(&serde_json::to_string(&max_payload).unwrap()).is_ok());
    }

    #[test]
    fn rejects_valid_json_with_wrong_structure() {
        let err = parse_and_validate_backup(r#"{"hello": "world"}"#).unwrap_err();
        assert_eq!(err, "Invalid PokéWish backup file format.");
    }
}
