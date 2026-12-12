use crate::domain::diff_engine::MissingCardLineItem;
use crate::domain::types::{FoilPattern, TCGGame};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcgplayerMassEntryToken {
    pub url_token: String,
    pub text_line: String,
    pub used_exact_id: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TcgplayerExportBatch {
    pub batch_index: usize,
    pub game: TCGGame,
    pub product_line: String,
    pub item_count: usize,
    pub total_quantity: usize,
    pub estimated_usd: f64,
    pub mass_entry_url: String,
    pub affiliate_url: String,
    pub plain_text_lines: Vec<String>,
    pub exact_id_count: usize,
    pub text_fallback_count: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TcgplayerExportOptions {
    /// Max unique lines per Mass Entry URL to keep well beneath ~2,048-char browser/proxy URL limits
    pub batch_size: Option<usize>,
    /// Optional Impact.com partner tracking base URL, e.g. "https://partner.tcgplayer.com/c/12345/1830156/21018"
    pub impact_affiliate_base_url: Option<String>,
}

pub fn product_line_for_game(game: TCGGame) -> &'static str {
    match game {
        TCGGame::Pokemon => "Pokemon",
        TCGGame::Mtg => "Magic",
        TCGGame::Yugioh => "YuGiOh",
        TCGGame::Lorcana => "Disney Lorcana",
        TCGGame::Onepiece => "One Piece Card Game",
    }
}

/// Formats a single missing card line for TCGplayer Mass Entry:
/// - Prefers exact `Quantity-ProductID` (e.g., `1-517045`) for zero parsing ambiguity
/// - Falls back to `Quantity Card Name [SetCode] CollectorNumber` when productId is absent
pub fn format_tcgplayer_mass_entry_token(item: &MissingCardLineItem) -> TcgplayerMassEntryToken {
    let clean_name = item.card.name.replace("||", "");
    let clean_name = clean_name.trim();
    let text_line = format!(
        "{} {} [{}] {}",
        item.quantity, clean_name, item.card.set_code, item.card.collector_number
    );

    if let Some(product_id) = item.card.tcgplayer_product_id
        && product_id > 0
    {
        return TcgplayerMassEntryToken {
            url_token: format!("{}-{}", item.quantity, product_id),
            text_line,
            used_exact_id: true,
        };
    }

    TcgplayerMassEntryToken {
        url_token: text_line.clone(),
        text_line,
        used_exact_id: false,
    }
}

pub fn wrap_with_impact_affiliate(
    destination_url: &str,
    impact_affiliate_base_url: Option<&str>,
) -> String {
    let Some(base) = impact_affiliate_base_url.filter(|s| !s.is_empty()) else {
        return destination_url.to_string();
    };
    let separator = if base.contains('?') { '&' } else { '?' };
    format!(
        "{base}{separator}u={}",
        urlencoding::encode(destination_url)
    )
}

/// Builds batched, game-grouped TCGplayer Mass Entry URLs ready for direct checkout handoff.
pub fn build_tcgplayer_mass_entry_batches(
    items: &[MissingCardLineItem],
    options: &TcgplayerExportOptions,
) -> Vec<TcgplayerExportBatch> {
    let batch_size = options.batch_size.unwrap_or(90).clamp(10, 120);

    // TCGplayer Mass Entry strictly requires a single productline per URL.
    // Preserve first-seen game order.
    let mut by_game: Vec<(TCGGame, Vec<&MissingCardLineItem>)> = Vec::new();
    for item in items {
        if let Some((_, list)) = by_game.iter_mut().find(|(g, _)| *g == item.card.game) {
            list.push(item);
        } else {
            by_game.push((item.card.game, vec![item]));
        }
    }

    let mut batches = Vec::new();
    let mut global_batch_index = 0usize;

    for (game, game_items) in by_game {
        let product_line = product_line_for_game(game);

        for slice in game_items.chunks(batch_size) {
            let mut url_tokens = Vec::with_capacity(slice.len());
            let mut plain_text_lines = Vec::with_capacity(slice.len());
            let mut exact_id_count = 0usize;
            let mut text_fallback_count = 0usize;
            let mut total_quantity = 0usize;
            let mut estimated_usd = 0.0f64;

            for item in slice {
                let formatted = format_tcgplayer_mass_entry_token(item);
                url_tokens.push(formatted.url_token);
                plain_text_lines.push(formatted.text_line);
                if formatted.used_exact_id {
                    exact_id_count += 1;
                } else {
                    text_fallback_count += 1;
                }
                total_quantity += item.quantity;
                if let Some(usd) = item.estimated_total_usd {
                    estimated_usd += usd;
                }
            }

            let joined_tokens = url_tokens.join("||");
            let encoded_payload = urlencoding::encode(&joined_tokens);
            let mass_entry_url = format!(
                "https://www.tcgplayer.com/massentry?productline={}&c={}",
                urlencoding::encode(product_line),
                encoded_payload
            );
            let affiliate_url = wrap_with_impact_affiliate(
                &mass_entry_url,
                options.impact_affiliate_base_url.as_deref(),
            );

            batches.push(TcgplayerExportBatch {
                batch_index: global_batch_index,
                game,
                product_line: product_line.to_string(),
                item_count: slice.len(),
                total_quantity,
                estimated_usd,
                mass_entry_url,
                affiliate_url,
                plain_text_lines,
                exact_id_count,
                text_fallback_count,
            });

            global_batch_index += 1;
        }
    }

    batches
}

/// Formats missing cards for Cardmarket's "Add Deck List" Want List importer:
/// `[Quantity] [Card Name] ([Set Code] [Collector Number])`
pub fn build_cardmarket_wants_text(items: &[MissingCardLineItem]) -> String {
    items
        .iter()
        .map(|item| {
            format!(
                "{} {} ({} {})",
                item.quantity, item.card.name, item.card.set_code, item.card.collector_number
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn tcgplayer_search_slug(game: TCGGame) -> &'static str {
    match game {
        TCGGame::Pokemon => "pokemon",
        TCGGame::Mtg => "magic",
        TCGGame::Yugioh => "yugioh",
        TCGGame::Lorcana => "lorcana-tcg",
        TCGGame::Onepiece => "one-piece-card-game",
    }
}

/// Builds a direct single-card purchase URL on TCGplayer:
/// - Exact product page (`https://www.tcgplayer.com/product/{id}`) when `tcgplayer_product_id > 0`
/// - Direct product search URL when no exact product ID is mapped
///
/// Optionally wrapped with an Impact.com affiliate tracking prefix.
pub fn build_tcgplayer_single_card_url(
    item: &MissingCardLineItem,
    impact_affiliate_base_url: Option<&str>,
) -> String {
    let destination = if let Some(product_id) = item.card.tcgplayer_product_id
        && product_id > 0
    {
        format!("https://www.tcgplayer.com/product/{product_id}")
    } else {
        let clean_name = item.card.name.replace("||", "").trim().to_string();
        let query = [
            clean_name.as_str(),
            item.card.set_code.as_str(),
            item.card.collector_number.as_str(),
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
        let slug = tcgplayer_search_slug(item.card.game);
        format!(
            "https://www.tcgplayer.com/search/{slug}/product?productLineName={slug}&q={}&view=grid",
            urlencoding::encode(&query)
        )
    };

    wrap_with_impact_affiliate(&destination, impact_affiliate_base_url)
}

/// Builds an eBay deep-search URL for Japanese, Master Ball, or vintage/graded variants
/// that often have stronger liquidity on eBay than TCGplayer.
pub fn build_ebay_search_url(item: &MissingCardLineItem) -> String {
    let foil_token = match item.card.foil_pattern {
        FoilPattern::Masterball => "Master Ball",
        FoilPattern::Pokeball => "Poke Ball",
        _ => "",
    };
    let language_token = item.card.language.ebay_qualifier().unwrap_or("");

    let tokens = [
        "Pokemon",
        item.card.name.as_str(),
        item.card.collector_number.as_str(),
        item.card.set_name.as_str(),
        foil_token,
        language_token,
    ]
    .into_iter()
    .filter(|token| !token.is_empty())
    .collect::<Vec<_>>()
    .join(" ");

    format!(
        "https://www.ebay.com/sch/i.html?_nkw={}&_sacat=183454",
        urlencoding::encode(&tokens)
    )
}

/// Builds an eBay active Buy-It-Now URL sorted by Lowest Price + Shipping (`LH_BIN=1&_sop=15`).
pub fn build_ebay_buy_it_now_url(item: &MissingCardLineItem) -> String {
    format!("{}&LH_BIN=1&_sop=15", build_ebay_search_url(item))
}

/// Builds an eBay Completed & Sold comps URL (`LH_Complete=1&LH_Sold=1`) for price verification.
pub fn build_ebay_sold_comps_url(item: &MissingCardLineItem) -> String {
    format!("{}&LH_Complete=1&LH_Sold=1", build_ebay_search_url(item))
}

fn escape_csv(val: &str) -> String {
    if val.contains(',') || val.contains('"') || val.contains('\n') {
        format!("\"{}\"", val.replace('"', "\"\""))
    } else {
        val.to_string()
    }
}

/// Generates RFC-4180 compliant CSV export for spreadsheets or external tools.
pub fn build_missing_cards_csv(items: &[MissingCardLineItem]) -> String {
    let header = [
        "Quantity",
        "Card Name",
        "Set Name",
        "Set Code",
        "Number",
        "Language",
        "Variant",
        "TCGplayer Product ID",
        "Est. Unit USD",
        "Est. Total USD",
        "Binder Pages",
    ];

    let mut lines = Vec::with_capacity(items.len() + 1);
    lines.push(
        header
            .iter()
            .map(|col| escape_csv(col))
            .collect::<Vec<_>>()
            .join(","),
    );

    for item in items {
        let product_id = item
            .card
            .tcgplayer_product_id
            .map(|id| id.to_string())
            .unwrap_or_default();
        let unit_usd = item
            .estimated_unit_usd
            .map(|v| format!("{v:.2}"))
            .unwrap_or_default();
        let total_usd = item
            .estimated_total_usd
            .map(|v| format!("{v:.2}"))
            .unwrap_or_default();
        let locations = item
            .locations
            .iter()
            .map(|l| format!("P{}#{}", l.page_index + 1, l.slot_index + 1))
            .collect::<Vec<_>>()
            .join("; ");

        let cols = [
            item.quantity.to_string(),
            item.card.name.clone(),
            item.card.set_name.clone(),
            item.card.set_code.clone(),
            item.card.collector_number.clone(),
            item.card.language.as_upper().to_string(),
            item.card.variant_label.clone(),
            product_id,
            unit_usd,
            total_usd,
            locations,
        ];

        lines.push(
            cols.iter()
                .map(|col| escape_csv(col))
                .collect::<Vec<_>>()
                .join(","),
        );
    }

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::diff_engine::SlotLocation;
    use crate::domain::types::{CardLanguage, FinishType, PlacedCardSnapshot};

    fn make_missing_item(index: usize) -> MissingCardLineItem {
        let card = PlacedCardSnapshot {
            card_id: format!("sv3pt5-{index}"),
            variant_id: format!("sv3pt5-{index}::holo::standard"),
            game: TCGGame::Pokemon,
            language: CardLanguage::En,
            name: format!("Pokemon {index}"),
            set_name: "Scarlet & Violet 151".to_string(),
            set_code: "MEW".to_string(),
            collector_number: format!("{index}/165"),
            rarity: "Illustration Rare".to_string(),
            illustrator: None,
            image_thumb: format!("https://example.com/{index}-thumb.png"),
            image_large: format!("https://example.com/{index}-large.png"),
            finish: FinishType::Holo,
            foil_pattern: FoilPattern::Standard,
            stamps: Vec::new(),
            variant_label: "Holo".to_string(),
            tcgplayer_product_id: Some(500_000 + index as u64),
            tcgplayer_sub_type: None,
            cardmarket_product_id: None,
            market_price_usd: Some(2.5),
            cardmarket_eur: Some(2.0),
            dominant_color: None,
            available_variants: None,
        };

        let variant_id = card.variant_id.clone();
        let has_exact_tcgplayer_id = card.tcgplayer_product_id.is_some();

        MissingCardLineItem {
            variant_id,
            card,
            quantity: 1,
            estimated_unit_usd: Some(2.5),
            estimated_total_usd: Some(2.5),
            estimated_unit_eur: Some(2.0),
            estimated_total_eur: Some(2.0),
            locations: vec![SlotLocation {
                page_index: 0,
                slot_index: index % 9,
            }],
            has_exact_tcgplayer_id,
        }
    }

    #[test]
    fn format_token_prefers_quantity_product_id_when_present() {
        let mut item = make_missing_item(199);
        item.card.name = "Charizard ex".to_string();
        item.card.set_code = "MEW".to_string();
        item.card.collector_number = "199/165".to_string();
        item.card.tcgplayer_product_id = Some(517_045);
        item.quantity = 3;

        assert_eq!(
            format_tcgplayer_mass_entry_token(&item),
            TcgplayerMassEntryToken {
                url_token: "3-517045".to_string(),
                text_line: "3 Charizard ex [MEW] 199/165".to_string(),
                used_exact_id: true,
            }
        );
    }

    #[test]
    fn format_token_falls_back_when_product_id_missing_or_zero() {
        let mut missing_id_item = make_missing_item(94);
        missing_id_item.card.name = "Gengar || Reverse".to_string();
        missing_id_item.card.set_code = "SV2A".to_string();
        missing_id_item.card.collector_number = "094/165".to_string();
        missing_id_item.card.tcgplayer_product_id = None;
        missing_id_item.quantity = 2;

        assert_eq!(
            format_tcgplayer_mass_entry_token(&missing_id_item),
            TcgplayerMassEntryToken {
                url_token: "2 Gengar  Reverse [SV2A] 094/165".to_string(),
                text_line: "2 Gengar  Reverse [SV2A] 094/165".to_string(),
                used_exact_id: false,
            }
        );

        let mut zero_id_item = make_missing_item(1);
        zero_id_item.card.name = "Bulbasaur".to_string();
        zero_id_item.card.set_code = "MEW".to_string();
        zero_id_item.card.collector_number = "001/165".to_string();
        zero_id_item.card.tcgplayer_product_id = Some(0);
        zero_id_item.quantity = 1;

        assert_eq!(
            format_tcgplayer_mass_entry_token(&zero_id_item),
            TcgplayerMassEntryToken {
                url_token: "1 Bulbasaur [MEW] 001/165".to_string(),
                text_line: "1 Bulbasaur [MEW] 001/165".to_string(),
                used_exact_id: false,
            }
        );
    }

    #[test]
    fn wrap_with_impact_affiliate_handles_absent_and_query_variants() {
        let dest = "https://www.tcgplayer.com/massentry?productline=Pokemon&c=1-517045";
        assert_eq!(wrap_with_impact_affiliate(dest, None), dest);
        assert_eq!(wrap_with_impact_affiliate(dest, Some("")), dest);

        let base_no_query = "https://partner.tcgplayer.com/c/12345/1830156/21018";
        let base_with_query = "https://partner.tcgplayer.com/c/12345/1830156/21018?subId1=binder";

        assert_eq!(
            wrap_with_impact_affiliate(dest, Some(base_no_query)),
            format!("{base_no_query}?u={}", urlencoding::encode(dest))
        );
        assert_eq!(
            wrap_with_impact_affiliate(dest, Some(base_with_query)),
            format!("{base_with_query}&u={}", urlencoding::encode(dest))
        );
    }

    #[test]
    fn build_batches_splits_205_items_into_90_90_25_and_wraps_affiliate() {
        let items: Vec<MissingCardLineItem> = (0..205)
            .map(|idx| {
                let mut item = make_missing_item(idx + 1);
                item.card.tcgplayer_product_id = if idx % 5 == 0 {
                    None
                } else {
                    Some(600_000 + idx as u64)
                };
                item.card.market_price_usd = Some(2.0);
                item.quantity = 2;
                item.estimated_unit_usd = Some(2.0);
                item.estimated_total_usd = Some(4.0);
                item.has_exact_tcgplayer_id = item.card.tcgplayer_product_id.is_some();
                item
            })
            .collect();

        let affiliate_base = "https://partner.tcgplayer.com/c/99999/1830156/21018";
        let batches = build_tcgplayer_mass_entry_batches(
            &items,
            &TcgplayerExportOptions {
                batch_size: None,
                impact_affiliate_base_url: Some(affiliate_base.to_string()),
            },
        );

        assert_eq!(batches.len(), 3);
        assert_eq!(
            batches.iter().map(|b| b.item_count).collect::<Vec<_>>(),
            vec![90, 90, 25]
        );
        assert_eq!(
            batches.iter().map(|b| b.batch_index).collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
        assert_eq!(
            batches.iter().map(|b| b.total_quantity).collect::<Vec<_>>(),
            vec![180, 180, 50]
        );
        assert_eq!(
            batches.iter().map(|b| b.estimated_usd).collect::<Vec<_>>(),
            vec![360.0, 360.0, 100.0]
        );

        // Batch 0: indices 0..89 -> 18 multiples of 5 without ID, 72 with exact ID
        assert_eq!(batches[0].exact_id_count, 72);
        assert_eq!(batches[0].text_fallback_count, 18);
        assert_eq!(batches[0].plain_text_lines.len(), 90);

        for batch in &batches {
            assert_eq!(batch.game, TCGGame::Pokemon);
            assert_eq!(batch.product_line, "Pokemon");
            assert!(batch
                .mass_entry_url
                .starts_with("https://www.tcgplayer.com/massentry?productline=Pokemon&c="));
            assert_eq!(
                batch.affiliate_url,
                wrap_with_impact_affiliate(&batch.mass_entry_url, Some(affiliate_base))
            );
        }
    }

    #[test]
    fn build_batches_separates_games_in_first_seen_order() {
        let mut p1 = make_missing_item(1);
        p1.card.game = TCGGame::Pokemon;
        p1.card.name = "Pikachu".to_string();
        p1.card.tcgplayer_product_id = Some(101);

        let mut m1 = make_missing_item(2);
        m1.card.game = TCGGame::Mtg;
        m1.card.name = "Black Lotus".to_string();
        m1.card.set_code = "LEA".to_string();
        m1.card.tcgplayer_product_id = Some(202);

        let mut p2 = make_missing_item(3);
        p2.card.game = TCGGame::Pokemon;
        p2.card.name = "Mew".to_string();
        p2.card.tcgplayer_product_id = Some(103);

        let mut op1 = make_missing_item(4);
        op1.card.game = TCGGame::Onepiece;
        op1.card.name = "Monkey.D.Luffy".to_string();
        op1.card.set_code = "OP01".to_string();
        op1.card.tcgplayer_product_id = Some(304);

        let mut l1 = make_missing_item(5);
        l1.card.game = TCGGame::Lorcana;
        l1.card.name = "Elsa".to_string();
        l1.card.set_code = "TFC".to_string();
        l1.card.tcgplayer_product_id = Some(405);

        let mut y1 = make_missing_item(6);
        y1.card.game = TCGGame::Yugioh;
        y1.card.name = "Blue-Eyes White Dragon".to_string();
        y1.card.set_code = "LOB".to_string();
        y1.card.tcgplayer_product_id = Some(506);

        let batches = build_tcgplayer_mass_entry_batches(
            &[p1, m1, p2, op1, l1, y1],
            &TcgplayerExportOptions::default(),
        );

        assert_eq!(batches.len(), 5);
        let summary: Vec<(TCGGame, &str, usize)> = batches
            .iter()
            .map(|b| (b.game, b.product_line.as_str(), b.item_count))
            .collect();
        assert_eq!(
            summary,
            vec![
                (TCGGame::Pokemon, "Pokemon", 2),
                (TCGGame::Mtg, "Magic", 1),
                (TCGGame::Onepiece, "One Piece Card Game", 1),
                (TCGGame::Lorcana, "Disney Lorcana", 1),
                (TCGGame::Yugioh, "YuGiOh", 1),
            ]
        );

        assert_eq!(
            batches[0].mass_entry_url,
            format!(
                "https://www.tcgplayer.com/massentry?productline=Pokemon&c={}",
                urlencoding::encode("1-101||1-103")
            )
        );
        assert!(batches[2]
            .mass_entry_url
            .contains("productline=One%20Piece%20Card%20Game&c="));
        assert!(batches[3]
            .mass_entry_url
            .contains("productline=Disney%20Lorcana&c="));
    }

    #[test]
    fn build_batches_clamps_batch_size_between_10_and_120() {
        let items: Vec<MissingCardLineItem> = (1..=130).map(make_missing_item).collect();

        let min_clamped = build_tcgplayer_mass_entry_batches(
            &items[..15],
            &TcgplayerExportOptions {
                batch_size: Some(3),
                impact_affiliate_base_url: None,
            },
        );
        assert_eq!(
            min_clamped.iter().map(|b| b.item_count).collect::<Vec<_>>(),
            vec![10, 5]
        );

        let max_clamped = build_tcgplayer_mass_entry_batches(
            &items,
            &TcgplayerExportOptions {
                batch_size: Some(500),
                impact_affiliate_base_url: None,
            },
        );
        assert_eq!(
            max_clamped.iter().map(|b| b.item_count).collect::<Vec<_>>(),
            vec![120, 10]
        );
    }

    #[test]
    fn build_cardmarket_wants_text_formats_lines_and_handles_empty() {
        let mut charizard = make_missing_item(199);
        charizard.card.name = "Charizard ex".to_string();
        charizard.card.set_code = "MEW".to_string();
        charizard.card.collector_number = "199/165".to_string();
        charizard.quantity = 2;

        let mut pikachu = make_missing_item(173);
        pikachu.card.name = "Pikachu".to_string();
        pikachu.card.set_code = "MEW".to_string();
        pikachu.card.collector_number = "173/165".to_string();
        pikachu.quantity = 1;

        assert_eq!(
            build_cardmarket_wants_text(&[charizard, pikachu]),
            "2 Charizard ex (MEW 199/165)\n1 Pikachu (MEW 173/165)"
        );
        assert_eq!(build_cardmarket_wants_text(&[]), "");
    }

    #[test]
    fn build_ebay_search_url_includes_foil_and_language_qualifiers() {
        let mut jp_masterball = make_missing_item(94);
        jp_masterball.card.name = "Gengar".to_string();
        jp_masterball.card.collector_number = "094/165".to_string();
        jp_masterball.card.set_name = "Pokemon 151".to_string();
        jp_masterball.card.foil_pattern = FoilPattern::Masterball;
        jp_masterball.card.language = CardLanguage::Ja;

        assert_eq!(
            build_ebay_search_url(&jp_masterball),
            format!(
                "https://www.ebay.com/sch/i.html?_nkw={}&_sacat=183454",
                urlencoding::encode("Pokemon Gengar 094/165 Pokemon 151 Master Ball Japanese")
            )
        );

        let mut en_pokeball = make_missing_item(25);
        en_pokeball.card.name = "Pikachu".to_string();
        en_pokeball.card.collector_number = "025/165".to_string();
        en_pokeball.card.set_name = "Prismatic Evolutions".to_string();
        en_pokeball.card.foil_pattern = FoilPattern::Pokeball;
        en_pokeball.card.language = CardLanguage::En;

        assert_eq!(
            build_ebay_search_url(&en_pokeball),
            format!(
                "https://www.ebay.com/sch/i.html?_nkw={}&_sacat=183454",
                urlencoding::encode("Pokemon Pikachu 025/165 Prismatic Evolutions Poke Ball")
            )
        );

        let mut en_standard = make_missing_item(1);
        en_standard.card.name = "Bulbasaur".to_string();
        en_standard.card.collector_number = "001/165".to_string();
        en_standard.card.set_name = "151".to_string();
        en_standard.card.foil_pattern = FoilPattern::Standard;
        en_standard.card.language = CardLanguage::En;

        assert_eq!(
            build_ebay_search_url(&en_standard),
            format!(
                "https://www.ebay.com/sch/i.html?_nkw={}&_sacat=183454",
                urlencoding::encode("Pokemon Bulbasaur 001/165 151")
            )
        );
    }

    #[test]
    fn build_missing_cards_csv_escapes_rfc_4180_fields() {
        let mut item1 = make_missing_item(1);
        item1.card.name = "Charizard, \"Shining\" Legend".to_string();
        item1.card.set_name = "Neo Destiny\nSpecial".to_string();
        item1.card.set_code = "N4".to_string();
        item1.card.collector_number = "107/105".to_string();
        item1.card.language = CardLanguage::En;
        item1.card.variant_label = "1st Edition, Holo".to_string();
        item1.card.tcgplayer_product_id = Some(89_163);
        item1.card.market_price_usd = Some(1234.5);
        item1.quantity = 2;
        item1.estimated_unit_usd = Some(1234.5);
        item1.estimated_total_usd = Some(2469.0);
        item1.locations = vec![
            SlotLocation {
                page_index: 0,
                slot_index: 0,
            },
            SlotLocation {
                page_index: 2,
                slot_index: 8,
            },
        ];

        let mut item2 = make_missing_item(2);
        item2.card.name = "Pikachu".to_string();
        item2.card.set_name = "151".to_string();
        item2.card.set_code = "MEW".to_string();
        item2.card.collector_number = "173/165".to_string();
        item2.card.language = CardLanguage::Ja;
        item2.card.variant_label = "Master Ball".to_string();
        item2.card.tcgplayer_product_id = None;
        item2.card.market_price_usd = None;
        item2.quantity = 1;
        item2.estimated_unit_usd = None;
        item2.estimated_total_usd = None;
        item2.locations = vec![SlotLocation {
            page_index: 1,
            slot_index: 3,
        }];

        let csv = build_missing_cards_csv(&[item1, item2]);
        let expected = [
            "Quantity,Card Name,Set Name,Set Code,Number,Language,Variant,TCGplayer Product ID,Est. Unit USD,Est. Total USD,Binder Pages",
            "2,\"Charizard, \"\"Shining\"\" Legend\",\"Neo Destiny\nSpecial\",N4,107/105,EN,\"1st Edition, Holo\",89163,1234.50,2469.00,P1#1; P3#9",
            "1,Pikachu,151,MEW,173/165,JA,Master Ball,,,,P2#4",
        ]
        .join("\n");

        assert_eq!(csv, expected);
    }

    #[test]
    fn build_tcgplayer_single_card_url_prefers_product_page_and_falls_back_to_search() {
        let mut with_id = make_missing_item(1);
        with_id.card.tcgplayer_product_id = Some(517045);
        assert_eq!(
            build_tcgplayer_single_card_url(&with_id, None),
            "https://www.tcgplayer.com/product/517045"
        );
        assert_eq!(
            build_tcgplayer_single_card_url(
                &with_id,
                Some("https://partner.tcgplayer.com/c/1/2/3")
            ),
            "https://partner.tcgplayer.com/c/1/2/3?u=https%3A%2F%2Fwww.tcgplayer.com%2Fproduct%2F517045"
        );

        let mut no_id = make_missing_item(2);
        no_id.card.tcgplayer_product_id = None;
        no_id.card.name = "Charizard ex".to_string();
        no_id.card.set_code = "MEW".to_string();
        no_id.card.collector_number = "199/165".to_string();
        assert_eq!(
            build_tcgplayer_single_card_url(&no_id, None),
            "https://www.tcgplayer.com/search/pokemon/product?productLineName=pokemon&q=Charizard%20ex%20MEW%20199%2F165&view=grid"
        );
    }

    #[test]
    fn build_ebay_buy_it_now_and_sold_comps_append_filter_params() {
        let mut item = make_missing_item(1);
        item.card.name = "Meowth".to_string();
        item.card.collector_number = "011".to_string();
        item.card.set_name = "SV3".to_string();
        item.card.language = CardLanguage::Ja;

        let bin = build_ebay_buy_it_now_url(&item);
        assert!(bin.ends_with("&_sacat=183454&LH_BIN=1&_sop=15"));
        assert!(bin.contains("Japanese"));

        let sold = build_ebay_sold_comps_url(&item);
        assert!(sold.ends_with("&_sacat=183454&LH_Complete=1&LH_Sold=1"));
        assert!(sold.contains("Japanese"));
    }
}
