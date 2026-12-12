pub mod fallback_catalog;
pub mod tcgdex;

pub use fallback_catalog::fallback_pokemon_catalog;
pub use tcgdex::*;

use crate::domain::types::{
    CardVariant, CatalogCard, FinishType, FoilPattern, PlacedCardSnapshot, VariantPriceSnapshot,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogSetSummary {
    pub id: String,
    pub name: String,
    pub set_code: String,
    pub card_count: u32,
    pub logo: Option<String>,
    pub symbol: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogSource {
    LiveApi,
    Cache,
    OfflineFallback,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CatalogSearchResult {
    pub cards: Vec<CatalogCard>,
    pub total_matched: usize,
    pub source: CatalogSource,
    /// Set when an English Pokémon name query was automatically mapped to National Dex ID(s)
    /// to search within a non-English language catalog.
    pub resolved_dex_ids: Vec<u32>,
}

/// Converts a `CatalogCard` + optional selected `CardVariant` into a self-contained
/// `PlacedCardSnapshot` stored inside binder pockets & staging tray.
/// Gracefully synthesizes a default Normal variant if `card.variants` is empty.
pub fn create_placed_card_snapshot(
    card: &CatalogCard,
    variant: Option<&CardVariant>,
) -> PlacedCardSnapshot {
    let fallback_variant;
    let chosen: &CardVariant = match variant.or_else(|| card.variants.first()) {
        Some(v) => v,
        None => {
            fallback_variant = CardVariant {
                id: format!("{}::normal::standard", card.id),
                finish: FinishType::Normal,
                foil_pattern: FoilPattern::Standard,
                stamps: Vec::new(),
                label: "Normal".to_string(),
                tcgplayer_product_id: None,
                tcgplayer_sub_type: Some("Normal".to_string()),
                cardmarket_product_id: None,
                pricing: VariantPriceSnapshot {
                    tcgplayer_market_usd: None,
                    tcgplayer_low_usd: None,
                    cardmarket_trend_eur: None,
                    updated_at: String::new(),
                },
            };
            &fallback_variant
        }
    };

    PlacedCardSnapshot {
        card_id: card.id.clone(),
        variant_id: chosen.id.clone(),
        game: card.game,
        language: card.language,
        name: card.name.clone(),
        set_name: card.set_name.clone(),
        set_code: card.set_code.clone(),
        collector_number: card.collector_number.clone(),
        rarity: card.rarity.clone(),
        illustrator: card.illustrator.clone(),
        image_thumb: card.image_thumb.clone(),
        image_large: card.image_large.clone(),
        finish: chosen.finish,
        foil_pattern: chosen.foil_pattern,
        stamps: chosen.stamps.clone(),
        variant_label: chosen.label.clone(),
        tcgplayer_product_id: chosen.tcgplayer_product_id,
        tcgplayer_sub_type: chosen.tcgplayer_sub_type.clone(),
        cardmarket_product_id: chosen.cardmarket_product_id,
        market_price_usd: chosen.pricing.tcgplayer_market_usd,
        cardmarket_eur: chosen.pricing.cardmarket_trend_eur,
        dominant_color: card.dominant_color.clone(),
        available_variants: Some(card.variants.clone()),
    }
}
