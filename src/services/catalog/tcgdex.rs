use std::collections::{BTreeMap, HashMap};
use std::sync::{OnceLock, RwLock};

use chrono::{SecondsFormat, Utc};
use futures_util::future::join_all;
use serde::Deserialize;

use crate::config::app_env;
use crate::domain::types::{
    CardLanguage, CardStamp, CardVariant, CatalogCard, CatalogSearchFilters, FinishFilter,
    FinishType, FoilPattern, TCGGame, VariantPriceSnapshot,
};

use super::fallback_catalog::fallback_pokemon_catalog;
use super::{CatalogSearchResult, CatalogSetSummary, CatalogSource};

/// Maps TCGdex set IDs to official TCGplayer / Cardmarket set abbreviations (37 entries).
pub const SET_CODE_MAP: &[(&str, &str)] = &[
    ("sv01", "SVI"),
    ("sv02", "PAL"),
    ("sv03", "OBF"),
    ("sv03.5", "MEW"),
    ("sv04", "PAR"),
    ("sv04.5", "PAF"),
    ("sv05", "TEF"),
    ("sv06", "TWM"),
    ("sv06.5", "SFA"),
    ("sv07", "SCR"),
    ("sv08", "SSP"),
    ("sv08.5", "PRE"),
    ("sv09", "JTG"),
    ("sv10", "DRI"),
    ("svp", "PR-SV"),
    ("swsh1", "SSH"),
    ("swsh2", "RCL"),
    ("swsh3", "DAA"),
    ("swsh4", "VIV"),
    ("swsh5", "BST"),
    ("swsh6", "CRE"),
    ("swsh7", "EVS"),
    ("swsh8", "FST"),
    ("swsh9", "BRS"),
    ("swsh10", "ASR"),
    ("swsh11", "LOR"),
    ("swsh12", "SIT"),
    ("swsh12.5", "CRZ"),
    ("base1", "BS"),
    ("base2", "JU"),
    ("base3", "FO"),
    ("base4", "B2"),
    ("base5", "TR"),
    ("neo1", "N1"),
    ("neo2", "N2"),
    ("neo3", "N3"),
    ("neo4", "N4"),
];

pub fn lookup_set_code(set_id: &str) -> Option<&'static str> {
    let key = set_id.to_ascii_lowercase();
    SET_CODE_MAP
        .iter()
        .find(|(id, _)| *id == key.as_str())
        .map(|(_, code)| *code)
}

#[derive(Debug, Clone, Deserialize)]
struct TcgdexBriefCard {
    id: String,
    #[allow(dead_code)]
    #[serde(rename = "localId", default)]
    local_id: String,
    #[allow(dead_code)]
    #[serde(default)]
    name: String,
    image: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct TcgdexVariantDetailed {
    #[serde(rename = "type")]
    variant_type: Option<String>,
    subtype: Option<String>,
    #[allow(dead_code)]
    #[serde(default)]
    size: Option<String>,
    stamp: Option<Vec<String>>,
    foil: Option<String>,
    #[serde(rename = "cardmarketId")]
    cardmarket_id: Option<u64>,
    #[serde(rename = "tcgplayerId")]
    tcgplayer_id: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
struct TcgdexCardmarketPricing {
    trend: Option<f64>,
    avg: Option<f64>,
    low: Option<f64>,
    #[serde(rename = "trend-holo")]
    trend_holo: Option<f64>,
    #[serde(rename = "avg-holo")]
    avg_holo: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
struct TcgdexPricingBlock {
    tcgplayer: Option<BTreeMap<String, serde_json::Value>>,
    cardmarket: Option<TcgdexCardmarketPricing>,
}

#[derive(Debug, Clone, Deserialize)]
struct TcgdexSetAbbreviation {
    official: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct TcgdexCardSet {
    id: String,
    name: Option<String>,
    abbreviation: Option<TcgdexSetAbbreviation>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct TcgdexLegacyVariants {
    #[serde(default)]
    normal: bool,
    #[serde(default)]
    reverse: bool,
    #[serde(default)]
    holo: bool,
    #[serde(rename = "firstEdition", default)]
    first_edition: bool,
    #[allow(dead_code)]
    #[serde(rename = "wPromo", default)]
    w_promo: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct TcgdexFullCard {
    id: String,
    #[serde(rename = "localId", default)]
    local_id: String,
    name: String,
    image: Option<String>,
    category: Option<String>,
    illustrator: Option<String>,
    rarity: Option<String>,
    hp: Option<u32>,
    types: Option<Vec<String>>,
    #[serde(rename = "dexId")]
    dex_id: Option<Vec<u32>>,
    stage: Option<String>,
    set: Option<TcgdexCardSet>,
    variants: Option<TcgdexLegacyVariants>,
    variants_detailed: Option<Vec<TcgdexVariantDetailed>>,
    pricing: Option<TcgdexPricingBlock>,
}

#[derive(Debug, Clone, Deserialize)]
struct TcgdexSetCardCount {
    total: Option<u32>,
    official: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
struct TcgdexSetItem {
    id: String,
    name: String,
    logo: Option<String>,
    symbol: Option<String>,
    #[serde(rename = "cardCount")]
    card_count: Option<TcgdexSetCardCount>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct ResolvedPrice {
    usd: Option<f64>,
    low_usd: Option<f64>,
    eur: Option<f64>,
}

pub fn map_foil_pattern(raw: Option<&str>, rarity: Option<&str>) -> FoilPattern {
    let lower = raw.unwrap_or("").to_lowercase();
    match lower.as_str() {
        "pokeball" => return FoilPattern::Pokeball,
        "masterball" => return FoilPattern::Masterball,
        "greatball" => return FoilPattern::Greatball,
        "ultraball" => return FoilPattern::Ultraball,
        "cosmos" | "galaxy" | "starlight" => return FoilPattern::Cosmos,
        "cracked-ice" => return FoilPattern::CrackedIce,
        "gold" => return FoilPattern::Gold,
        "rainbow" => return FoilPattern::Rainbow,
        _ => {}
    }

    let r = rarity.unwrap_or("").to_lowercase();
    if r.contains("hyper") || r.contains("gold") {
        return FoilPattern::Gold;
    }
    if r.contains("special illustration") || r.contains("rainbow") || r.contains("secret") {
        return FoilPattern::Rainbow;
    }
    FoilPattern::Standard
}

pub fn map_stamps(raw_stamps: Option<&[String]>, subtype: Option<&str>) -> Vec<CardStamp> {
    let mut out: Vec<CardStamp> = Vec::new();
    let mut push_unique = |stamp: CardStamp| {
        if !out.contains(&stamp) {
            out.push(stamp);
        }
    };

    if let Some(stamps) = raw_stamps {
        for s in stamps {
            match s.to_lowercase().as_str() {
                "1st-edition" => push_unique(CardStamp::FirstEdition),
                "pre-release" => push_unique(CardStamp::PreRelease),
                "pokemon-center" => push_unique(CardStamp::PokemonCenter),
                "staff" => push_unique(CardStamp::Staff),
                "set-promo" => push_unique(CardStamp::SetPromo),
                "gamestop" => push_unique(CardStamp::Gamestop),
                "w-promo" => push_unique(CardStamp::WPromo),
                "league" => push_unique(CardStamp::League),
                _ => {}
            }
        }
    }

    if subtype.is_some_and(|st| st.to_lowercase().contains("shadowless")) {
        push_unique(CardStamp::Shadowless);
    }

    out
}

fn extract_tcgplayer_entry(val: &serde_json::Value) -> Option<(Option<f64>, Option<f64>)> {
    let obj = val.as_object()?;
    let market = obj.get("marketPrice").and_then(|v| v.as_f64());
    let mid = obj.get("midPrice").and_then(|v| v.as_f64());
    let low = obj.get("lowPrice").and_then(|v| v.as_f64());
    if market.is_some() || mid.is_some() {
        Some((market.or(mid), low))
    } else {
        None
    }
}

fn resolve_price_for_variant(
    pricing: Option<&TcgdexPricingBlock>,
    finish: FinishType,
    is_first_ed: bool,
) -> ResolvedPrice {
    let tcg = pricing.and_then(|p| p.tcgplayer.as_ref());
    let cm = pricing.and_then(|p| p.cardmarket.as_ref());

    let mut usd: Option<f64> = None;
    let mut low_usd: Option<f64> = None;

    if let Some(tcg_map) = tcg {
        let candidate_keys: &[&str] = match finish {
            FinishType::Reverse => &["reverse-holofoil", "reverseHolofoil", "holofoil", "normal"],
            FinishType::Holo if is_first_ed => &[
                "1st-edition-holofoil",
                "1stEditionHolofoil",
                "holofoil",
                "unlimited-holofoil",
            ],
            FinishType::Holo => &["holofoil", "unlimited-holofoil", "normal"],
            FinishType::Normal if is_first_ed => &["1st-edition", "1stEdition", "normal"],
            FinishType::Normal => &["normal", "holofoil"],
        };

        for key in candidate_keys {
            if let Some(entry) = tcg_map.get(*key)
                && let Some((found_usd, found_low)) = extract_tcgplayer_entry(entry)
            {
                usd = found_usd;
                low_usd = found_low;
                break;
            }
        }

        if usd.is_none() {
            for val in tcg_map.values() {
                if let Some((found_usd, found_low)) = extract_tcgplayer_entry(val) {
                    usd = found_usd;
                    low_usd = found_low;
                    break;
                }
            }
        }
    }

    let eur = cm.and_then(|c| match finish {
        FinishType::Normal => c.trend.or(c.avg).or(c.low),
        FinishType::Holo | FinishType::Reverse => {
            c.trend_holo.or(c.avg_holo).or(c.trend).or(c.avg)
        }
    });

    ResolvedPrice { usd, low_usd, eur }
}

pub fn build_variant_label(
    finish: FinishType,
    foil_pattern: FoilPattern,
    stamps: &[CardStamp],
) -> String {
    let mut parts: Vec<&'static str> = Vec::new();
    if stamps.contains(&CardStamp::FirstEdition) {
        parts.push("1st Ed.");
    }
    if stamps.contains(&CardStamp::Shadowless) {
        parts.push("Shadowless");
    }
    if stamps.contains(&CardStamp::PokemonCenter) {
        parts.push("Pokémon Center");
    }
    if stamps.contains(&CardStamp::Staff) {
        parts.push("Staff");
    }
    if stamps.contains(&CardStamp::PreRelease) {
        parts.push("Prerelease");
    }

    let finish_part = match foil_pattern {
        FoilPattern::Pokeball => "Poké Ball Reverse",
        FoilPattern::Masterball => "Master Ball Reverse",
        FoilPattern::Cosmos => "Cosmos Holo",
        FoilPattern::Gold => "Gold Foil",
        FoilPattern::Rainbow => "SIR / Prismatic Holo",
        _ => match finish {
            FinishType::Reverse => "Reverse Holofoil",
            FinishType::Holo => "Holofoil",
            FinishType::Normal => "Normal",
        },
    };
    parts.push(finish_part);

    parts.join(" ")
}

fn parse_finish(raw: Option<&str>) -> FinishType {
    match raw.map(str::to_ascii_lowercase).as_deref() {
        Some("holo") => FinishType::Holo,
        Some("reverse") => FinishType::Reverse,
        _ => FinishType::Normal,
    }
}

fn finish_sub_type(finish: FinishType) -> String {
    match finish {
        FinishType::Reverse => "Reverse Holofoil".to_string(),
        FinishType::Holo => "Holofoil".to_string(),
        FinishType::Normal => "Normal".to_string(),
    }
}

fn variant_priority(v: &CardVariant) -> u8 {
    match v.foil_pattern {
        FoilPattern::Masterball => 6,
        FoilPattern::Rainbow | FoilPattern::Gold => 5,
        _ => match v.finish {
            FinishType::Holo => 4,
            FinishType::Reverse => 3,
            FinishType::Normal => 1,
        },
    }
}

fn normalize_full_card(raw: TcgdexFullCard, language: CardLanguage) -> CatalogCard {
    let now = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
    let set_id = raw
        .set
        .as_ref()
        .map(|s| s.id.clone())
        .unwrap_or_else(|| "unknown".to_string());
    let set_name = raw
        .set
        .as_ref()
        .and_then(|s| s.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| set_id.to_uppercase());
    let set_code = raw
        .set
        .as_ref()
        .and_then(|s| s.abbreviation.as_ref())
        .and_then(|a| a.official.clone())
        .filter(|c| !c.is_empty())
        .or_else(|| lookup_set_code(&set_id).map(str::to_string))
        .unwrap_or_else(|| set_id.to_uppercase());

    let mut variants: Vec<CardVariant> = Vec::new();

    if let Some(detailed) = raw.variants_detailed.as_ref().filter(|v| !v.is_empty()) {
        for (idx, vd) in detailed.iter().enumerate() {
            let finish = parse_finish(vd.variant_type.as_deref());
            let foil_pattern = map_foil_pattern(vd.foil.as_deref(), raw.rarity.as_deref());
            let stamps = map_stamps(vd.stamp.as_deref(), vd.subtype.as_deref());
            let price = resolve_price_for_variant(
                raw.pricing.as_ref(),
                finish,
                stamps.contains(&CardStamp::FirstEdition),
            );
            let label = build_variant_label(finish, foil_pattern, &stamps);
            let stamp_suffix = if stamps.is_empty() {
                idx.to_string()
            } else {
                stamps
                    .iter()
                    .map(CardStamp::as_str)
                    .collect::<Vec<_>>()
                    .join("_")
            };
            let id = format!(
                "{}::{}::{}::{}",
                raw.id,
                finish.as_str(),
                foil_pattern.as_str(),
                stamp_suffix
            );

            variants.push(CardVariant {
                id,
                finish,
                foil_pattern,
                stamps,
                label,
                tcgplayer_product_id: vd.tcgplayer_id,
                tcgplayer_sub_type: Some(finish_sub_type(finish)),
                cardmarket_product_id: vd.cardmarket_id,
                pricing: VariantPriceSnapshot {
                    tcgplayer_market_usd: price.usd,
                    tcgplayer_low_usd: price.low_usd,
                    cardmarket_trend_eur: price.eur,
                    updated_at: now.clone(),
                },
            });
        }
    } else {
        let flags = raw.variants.clone().unwrap_or_default();
        let make_flag_variant = |finish: FinishType, extra_stamp: Option<CardStamp>| {
            let foil_pattern = if finish == FinishType::Normal {
                FoilPattern::Standard
            } else {
                map_foil_pattern(None, raw.rarity.as_deref())
            };
            let stamps: Vec<CardStamp> = extra_stamp.into_iter().collect();
            let price = resolve_price_for_variant(
                raw.pricing.as_ref(),
                finish,
                extra_stamp == Some(CardStamp::FirstEdition),
            );
            let stamp_part = extra_stamp
                .map(|s| format!("::{}", s.as_str()))
                .unwrap_or_default();
            let id = format!(
                "{}::{}::{}{}",
                raw.id,
                finish.as_str(),
                foil_pattern.as_str(),
                stamp_part
            );
            CardVariant {
                id,
                finish,
                foil_pattern,
                stamps: stamps.clone(),
                label: build_variant_label(finish, foil_pattern, &stamps),
                tcgplayer_product_id: None,
                tcgplayer_sub_type: Some(finish_sub_type(finish)),
                cardmarket_product_id: None,
                pricing: VariantPriceSnapshot {
                    tcgplayer_market_usd: price.usd,
                    tcgplayer_low_usd: price.low_usd,
                    cardmarket_trend_eur: price.eur,
                    updated_at: now.clone(),
                },
            }
        };

        if flags.holo {
            variants.push(make_flag_variant(FinishType::Holo, None));
        }
        if flags.reverse {
            variants.push(make_flag_variant(FinishType::Reverse, None));
        }
        if flags.normal {
            variants.push(make_flag_variant(FinishType::Normal, None));
        }
        if flags.first_edition {
            let finish = if flags.holo {
                FinishType::Holo
            } else {
                FinishType::Normal
            };
            variants.push(make_flag_variant(finish, Some(CardStamp::FirstEdition)));
        }
        if variants.is_empty() {
            variants.push(make_flag_variant(FinishType::Normal, None));
        }
    }

    // Prefer high-value / holo printing first so default drag looks great
    variants.sort_by_key(|a| std::cmp::Reverse(variant_priority(a)));

    let base_img = raw.image.unwrap_or_default();
    let (image_thumb, image_large) = if !base_img.is_empty() {
        (format!("{base_img}/low.webp"), format!("{base_img}/high.webp"))
    } else {
        (String::new(), String::new())
    };

    CatalogCard {
        id: raw.id,
        game: TCGGame::Pokemon,
        language,
        name: raw.name,
        set_id,
        set_name,
        set_code,
        collector_number: raw.local_id,
        rarity: raw.rarity.unwrap_or_else(|| "Standard".to_string()),
        illustrator: raw.illustrator,
        dex_numbers: raw.dex_id.unwrap_or_default(),
        types: raw.types.unwrap_or_default(),
        hp: raw.hp,
        stage: raw.stage,
        category: raw.category,
        image_thumb,
        image_large,
        dominant_color: None,
        variants,
    }
}

fn parse_dex_query(q: &str) -> Option<u32> {
    let rest = q.strip_prefix('#')?;
    if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    rest.parse::<u32>().ok()
}

pub fn apply_local_filters(
    cards: &[CatalogCard],
    filters: &CatalogSearchFilters,
) -> Vec<CatalogCard> {
    apply_local_filters_with_dex(cards, filters, &[])
}

pub fn apply_local_filters_with_dex(
    cards: &[CatalogCard],
    filters: &CatalogSearchFilters,
    resolved_dex_ids: &[u32],
) -> Vec<CatalogCard> {
    let q = filters.query.trim().to_lowercase();
    let dex_query = parse_dex_query(&q);
    let artist = filters.illustrator.trim().to_lowercase();
    let rarity_lower = filters.rarity.to_lowercase();

    cards
        .iter()
        .filter(|card| {
            if !q.is_empty() {
                let matches_explicit_dex =
                    dex_query.is_some_and(|dex| card.dex_numbers.contains(&dex));
                let matches_resolved_dex = !resolved_dex_ids.is_empty()
                    && resolved_dex_ids
                        .iter()
                        .any(|dex| card.dex_numbers.contains(dex));
                let matches_text = card.name.to_lowercase().contains(&q)
                    || card.set_name.to_lowercase().contains(&q)
                    || card.set_code.to_lowercase().contains(&q)
                    || card.collector_number.to_lowercase().contains(&q)
                    || card
                        .illustrator
                        .as_deref()
                        .is_some_and(|i| i.to_lowercase().contains(&q));
                if !matches_explicit_dex && !matches_resolved_dex && !matches_text {
                    return false;
                }
            }

            if !filters.set_id.is_empty() && card.set_id != filters.set_id {
                return false;
            }

            if !artist.is_empty()
                && !card
                    .illustrator
                    .as_deref()
                    .is_some_and(|i| i.to_lowercase().contains(&artist))
            {
                return false;
            }

            if !filters.rarity.is_empty()
                && filters.rarity != "all"
                && !card.rarity.to_lowercase().contains(&rarity_lower)
            {
                return false;
            }

            if filters.finish_filter != FinishFilter::Any {
                let has_match = card.variants.iter().any(|v| match filters.finish_filter {
                    FinishFilter::Any => true,
                    FinishFilter::Normal => v.finish == FinishType::Normal,
                    FinishFilter::Holo => v.finish == FinishType::Holo,
                    FinishFilter::Reverse => v.finish == FinishType::Reverse,
                    FinishFilter::Pokeball => v.foil_pattern == FoilPattern::Pokeball,
                    FinishFilter::Masterball => v.foil_pattern == FoilPattern::Masterball,
                    FinishFilter::Stamped => !v.stamps.is_empty(),
                });
                if !has_match {
                    return false;
                }
            }

            true
        })
        .cloned()
        .collect()
}

fn build_http_client() -> reqwest::Client {
    #[cfg(not(target_arch = "wasm32"))]
    {
        reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(12))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    }
    #[cfg(target_arch = "wasm32")]
    {
        reqwest::Client::new()
    }
}

fn curated_fallback_sets() -> Vec<CatalogSetSummary> {
    vec![
        CatalogSetSummary {
            id: "sv03.5".to_string(),
            name: "Scarlet & Violet — 151".to_string(),
            set_code: "MEW".to_string(),
            card_count: 207,
            logo: None,
            symbol: None,
        },
        CatalogSetSummary {
            id: "sv04.5".to_string(),
            name: "Paldean Fates".to_string(),
            set_code: "PAF".to_string(),
            card_count: 245,
            logo: None,
            symbol: None,
        },
        CatalogSetSummary {
            id: "swsh7".to_string(),
            name: "Evolving Skies".to_string(),
            set_code: "EVS".to_string(),
            card_count: 237,
            logo: None,
            symbol: None,
        },
        CatalogSetSummary {
            id: "svp".to_string(),
            name: "SV Black Star Promos".to_string(),
            set_code: "PR-SV".to_string(),
            card_count: 180,
            logo: None,
            symbol: None,
        },
        CatalogSetSummary {
            id: "base1".to_string(),
            name: "Base Set".to_string(),
            set_code: "BS".to_string(),
            card_count: 102,
            logo: None,
            symbol: None,
        },
    ]
}

fn discontinued_fallback_sets(language: CardLanguage) -> Vec<CatalogSetSummary> {
    let entries: &[(&str, &str, &str, u32)] = match language {
        CardLanguage::Nl => &[
            ("base3", "Fossil (Dutch)", "FO", 62),
            ("base2", "Jungle (Dutch)", "JU", 64),
            ("base1", "Base Set (Dutch)", "BS", 102),
        ],
        CardLanguage::Pl => &[
            ("dp2", "Mysterious Treasures (Polish)", "MT", 124),
            ("dp1", "Diamond & Pearl (Polish)", "DP", 130),
        ],
        CardLanguage::Ru => &[
            ("xy8", "BREAKthrough (Russian)", "BKT", 164),
            ("xy7", "Ancient Origins (Russian)", "AOR", 100),
            ("xy6", "Roaring Skies (Russian)", "ROS", 110),
            ("xy5", "Primal Clash (Russian)", "PRC", 164),
            ("xy4", "Phantom Forces (Russian)", "PHF", 122),
            ("xy3", "Furious Fists (Russian)", "FFI", 113),
            ("xy2", "Flashfire (Russian)", "FLF", 109),
            ("xy1", "XY (Russian)", "XY", 146),
            ("xy0", "Kalos Starter Set (Russian)", "KSS", 39),
        ],
        _ => return curated_fallback_sets(),
    };

    entries
        .iter()
        .map(|(id, name, code, count)| CatalogSetSummary {
            id: (*id).to_string(),
            name: (*name).to_string(),
            set_code: (*code).to_string(),
            card_count: *count,
            logo: None,
            symbol: None,
        })
        .collect()
}

#[derive(Debug, Clone)]
struct EnArtCandidate {
    illustrator: Option<String>,
    hp: Option<u32>,
    image_thumb: String,
    image_large: String,
}

fn rank_en_brief_match(card_name: &str, query_lower: &str) -> u8 {
    let lower = card_name.to_lowercase();
    if lower == query_lower {
        0
    } else if lower.starts_with(&format!("{query_lower} "))
        || lower.starts_with(&format!("{query_lower}-"))
    {
        1
    } else if lower.contains(query_lower) {
        2
    } else {
        3
    }
}

pub struct TcgdexPokemonAdapter {
    client: reqwest::Client,
    base_url: String,
    detail_cache: RwLock<HashMap<String, CatalogCard>>,
    sets_cache: RwLock<HashMap<CardLanguage, Vec<CatalogSetSummary>>>,
    dex_id_cache: RwLock<HashMap<String, Vec<u32>>>,
    en_dex_art_cache: RwLock<HashMap<u32, Vec<EnArtCandidate>>>,
}

impl Default for TcgdexPokemonAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl TcgdexPokemonAdapter {
    pub const GAME: TCGGame = TCGGame::Pokemon;
    pub const PROVIDER_NAME: &'static str = "TCGdex v2";

    pub fn new() -> Self {
        let base_url = app_env()
            .catalog_api_base_url
            .trim_end_matches('/')
            .to_string();
        Self::with_base_url(base_url)
    }

    pub fn with_base_url(base_url: impl Into<String>) -> Self {
        Self {
            client: build_http_client(),
            base_url: base_url.into().trim_end_matches('/').to_string(),
            detail_cache: RwLock::new(HashMap::new()),
            sets_cache: RwLock::new(HashMap::new()),
            dex_id_cache: RwLock::new(HashMap::new()),
            en_dex_art_cache: RwLock::new(HashMap::new()),
        }
    }

    pub fn game(&self) -> TCGGame {
        Self::GAME
    }

    pub fn provider_name(&self) -> &'static str {
        Self::PROVIDER_NAME
    }

    pub async fn list_sets(&self, language: CardLanguage) -> Vec<CatalogSetSummary> {
        {
            let guard = self.sets_cache.read().unwrap_or_else(|e| e.into_inner());
            if let Some(cached) = guard.get(&language) {
                return cached.clone();
            }
        }

        let url = format!("{}/{}/sets", self.base_url, language.as_code());
        let fetched = async {
            let res = self.client.get(&url).send().await?;
            if !res.status().is_success() {
                return Err(res.error_for_status().unwrap_err());
            }
            let data = res.json::<Vec<TcgdexSetItem>>().await?;
            Ok::<Vec<TcgdexSetItem>, reqwest::Error>(data)
        }
        .await;

        match fetched {
            Ok(data) => {
                let is_discontinued = language.is_discontinued();
                let sets: Vec<CatalogSetSummary> = data
                    .into_iter()
                    .filter(|s| {
                        is_discontinued
                            || s.card_count.as_ref().and_then(|c| c.total).unwrap_or(0) > 0
                    })
                    .rev()
                    .map(|s| {
                        let set_code = lookup_set_code(&s.id)
                            .map(str::to_string)
                            .unwrap_or_else(|| s.id.to_uppercase());
                        let card_count = s
                            .card_count
                            .as_ref()
                            .and_then(|c| c.total.or(c.official))
                            .unwrap_or(0);
                        let logo = s
                            .logo
                            .filter(|l| !l.is_empty())
                            .map(|l| format!("{l}.webp"));
                        let symbol = s
                            .symbol
                            .filter(|sym| !sym.is_empty())
                            .map(|sym| format!("{sym}.webp"));
                        CatalogSetSummary {
                            id: s.id,
                            name: s.name,
                            set_code,
                            card_count,
                            logo,
                            symbol,
                        }
                    })
                    .collect();

                let sets = if sets.is_empty() && is_discontinued {
                    discontinued_fallback_sets(language)
                } else {
                    sets
                };

                let mut guard = self.sets_cache.write().unwrap_or_else(|e| e.into_inner());
                guard.insert(language, sets.clone());
                sets
            }
            Err(_) => {
                if language.is_discontinued() {
                    discontinued_fallback_sets(language)
                } else {
                    curated_fallback_sets()
                }
            }
        }
    }

    pub async fn get_card_by_id(&self, id: &str, language: CardLanguage) -> Option<CatalogCard> {
        let cache_key = format!("{}:{id}", language.as_code());
        {
            let guard = self.detail_cache.read().unwrap_or_else(|e| e.into_inner());
            if let Some(cached) = guard.get(&cache_key) {
                return Some(cached.clone());
            }
        }

        let encoded_id = urlencoding::encode(id);
        let url = format!("{}/{}/cards/{encoded_id}", self.base_url, language.as_code());

        match self.client.get(&url).send().await {
            Ok(res) => {
                if !res.status().is_success() {
                    return None;
                }
                match res.json::<TcgdexFullCard>().await {
                    Ok(raw) => {
                        let normalized = normalize_full_card(raw, language);
                        let mut guard =
                            self.detail_cache.write().unwrap_or_else(|e| e.into_inner());
                        guard.insert(cache_key, normalized.clone());
                        Some(normalized)
                    }
                    Err(_) => {
                        if language == CardLanguage::En {
                            fallback_pokemon_catalog()
                                .iter()
                                .find(|c| c.id == id)
                                .cloned()
                        } else {
                            None
                        }
                    }
                }
            }
            Err(_) => {
                if language == CardLanguage::En {
                    fallback_pokemon_catalog()
                        .iter()
                        .find(|c| c.id == id)
                        .cloned()
                } else {
                    None
                }
            }
        }
    }

    async fn fetch_brief_cards(
        &self,
        language: CardLanguage,
        params: &[(&str, String)],
    ) -> Result<Vec<TcgdexBriefCard>, reqwest::Error> {
        let url = format!("{}/{}/cards", self.base_url, language.as_code());
        let res = self.client.get(&url).query(params).send().await?;
        if !res.status().is_success() {
            return Err(res.error_for_status().unwrap_err());
        }
        res.json::<Vec<TcgdexBriefCard>>().await
    }

    /// Resolves an English Pokémon name query (e.g. "meowth", "charizard", "mew") to its
    /// National Pokédex ID(s) via TCGdex's English index so users can type English names
    /// and find localized printings in any other language.
    async fn resolve_english_dex_ids(&self, query: &str) -> Vec<u32> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Vec::new();
        }
        if let Some(dex) = parse_dex_query(trimmed) {
            return vec![dex];
        }
        // Non-ASCII queries (e.g. ニャース, 피카츄, 喵喵) are already native-language queries.
        if !trimmed.is_ascii() {
            return Vec::new();
        }

        let cache_key = trimmed.to_lowercase();
        {
            let guard = self.dex_id_cache.read().unwrap_or_else(|e| e.into_inner());
            if let Some(cached) = guard.get(&cache_key) {
                return cached.clone();
            }
        }

        let params = vec![("name", trimmed.to_string())];
        let mut dex_ids: Vec<u32> = Vec::new();

        match self.fetch_brief_cards(CardLanguage::En, &params).await {
            Ok(mut briefs) if !briefs.is_empty() => {
                // Rank exact / clean species matches first (e.g. "Mew" before "Mewtwo").
                briefs.sort_by_key(|b| rank_en_brief_match(&b.name, &cache_key));
                let has_exact_or_prefix = briefs
                    .first()
                    .is_some_and(|b| rank_en_brief_match(&b.name, &cache_key) <= 1);
                let sample_limit = if has_exact_or_prefix { 2 } else { 4 };
                let sample: Vec<TcgdexBriefCard> = briefs
                    .into_iter()
                    .filter(|b| {
                        !has_exact_or_prefix || rank_en_brief_match(&b.name, &cache_key) <= 1
                    })
                    .take(sample_limit)
                    .collect();

                let hydrated =
                    join_all(sample.iter().map(|b| self.get_card_by_id(&b.id, CardLanguage::En)))
                        .await;
                for card in hydrated.into_iter().flatten() {
                    for dex in card.dex_numbers {
                        if !dex_ids.contains(&dex) {
                            dex_ids.push(dex);
                        }
                    }
                    if dex_ids.len() >= 3 {
                        break;
                    }
                }
            }
            _ => {
                // Offline fallback resolution against curated catalog
                for card in fallback_pokemon_catalog() {
                    if card.name.to_lowercase().contains(&cache_key) {
                        for &dex in &card.dex_numbers {
                            if !dex_ids.contains(&dex) {
                                dex_ids.push(dex);
                            }
                        }
                    }
                }
            }
        }

        let mut guard = self.dex_id_cache.write().unwrap_or_else(|e| e.into_inner());
        guard.insert(cache_key, dex_ids.clone());
        dex_ids
    }

    /// Loads and caches scanned English artwork candidates for a given National Pokédex ID.
    async fn get_en_art_candidates_for_dex(&self, dex_id: u32) -> Vec<EnArtCandidate> {
        {
            let guard = self
                .en_dex_art_cache
                .read()
                .unwrap_or_else(|e| e.into_inner());
            if let Some(cached) = guard.get(&dex_id) {
                return cached.clone();
            }
        }

        let params = vec![("dexId", dex_id.to_string())];
        let mut candidates: Vec<EnArtCandidate> = Vec::new();

        if let Ok(briefs) = self.fetch_brief_cards(CardLanguage::En, &params).await {
            let scanned: Vec<TcgdexBriefCard> = briefs
                .into_iter()
                .filter(|b| b.image.as_deref().is_some_and(|img| !img.is_empty()))
                .rev()
                .take(12)
                .collect();

            let hydrated = join_all(
                scanned
                    .iter()
                    .map(|b| self.get_card_by_id(&b.id, CardLanguage::En)),
            )
            .await;

            for card in hydrated.into_iter().flatten() {
                if !card.image_thumb.is_empty() {
                    candidates.push(EnArtCandidate {
                        illustrator: card.illustrator,
                        hp: card.hp,
                        image_thumb: card.image_thumb,
                        image_large: card.image_large,
                    });
                }
            }
        }

        if candidates.is_empty() {
            for card in fallback_pokemon_catalog() {
                if card.dex_numbers.contains(&dex_id) && !card.image_thumb.is_empty() {
                    candidates.push(EnArtCandidate {
                        illustrator: card.illustrator.clone(),
                        hp: card.hp,
                        image_thumb: card.image_thumb.clone(),
                        image_large: card.image_large.clone(),
                    });
                }
            }
        }

        let mut guard = self
            .en_dex_art_cache
            .write()
            .unwrap_or_else(|e| e.into_inner());
        guard.insert(dex_id, candidates.clone());
        candidates
    }

    /// 3-tier artwork fallback for localized cards whose native TCGdex scan is missing (`image: null`):
    /// 1. Keep native scan if present.
    /// 2. Exact card ID cross-lookup (Asian languages -> `ja` first since Asian sets share JP set IDs
    ///    like `SV4M-001` / `SV7-001`, then `en` for international set IDs).
    /// 3. Species (`dexId`) + Illustrator / HP visual match from cached English scans.
    async fn hydrate_missing_artwork(&self, mut card: CatalogCard) -> CatalogCard {
        if !card.image_thumb.is_empty() {
            return card;
        }

        // Tier 2a: Asian set IDs often match Japanese TCGdex scans 1:1
        if card.language.is_asian() && card.language != CardLanguage::Ja
            && let Some(ja_card) = self.get_card_by_id(&card.id, CardLanguage::Ja).await
            && !ja_card.image_thumb.is_empty()
        {
            card.image_thumb = ja_card.image_thumb;
            card.image_large = ja_card.image_large;
            return card;
        }

        // Tier 2b: Shared international set ID lookup on English TCGdex
        if card.language != CardLanguage::En
            && let Some(en_card) = self.get_card_by_id(&card.id, CardLanguage::En).await
            && !en_card.image_thumb.is_empty()
        {
            card.image_thumb = en_card.image_thumb;
            card.image_large = en_card.image_large;
            return card;
        }

        // Tier 3: Match by National Pokédex ID + Illustrator / HP
        if let Some(&dex_id) = card.dex_numbers.first() {
            let candidates = self.get_en_art_candidates_for_dex(dex_id).await;
            let best = candidates
                .iter()
                .find(|c| {
                    card.illustrator.is_some()
                        && c.illustrator
                            .as_deref()
                            .zip(card.illustrator.as_deref())
                            .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
                        && c.hp == card.hp
                })
                .or_else(|| {
                    candidates.iter().find(|c| {
                        card.illustrator.is_some()
                            && c.illustrator
                                .as_deref()
                                .zip(card.illustrator.as_deref())
                                .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
                    })
                })
                .or_else(|| {
                    candidates
                        .iter()
                        .find(|c| card.hp.is_some() && c.hp == card.hp)
                })
                .or_else(|| candidates.first());

            if let Some(matched) = best {
                card.image_thumb = matched.image_thumb.clone();
                card.image_large = matched.image_large.clone();
            }
        }

        card
    }

    /// Historical bridge for discontinued languages (Dutch, Polish, Russian) where TCGdex
    /// lists the official released sets (`base1..3`, `dp1..2`, `xy0..8`) without individual
    /// translated card records yet.
    async fn search_discontinued_language(
        &self,
        filters: &CatalogSearchFilters,
        resolved_dex_ids: &[u32],
    ) -> CatalogSearchResult {
        let q = filters.query.trim();
        let sets = self.list_sets(filters.language).await;
        let allowed_set_ids: Vec<String> = if !filters.set_id.is_empty() {
            vec![filters.set_id.clone()]
        } else {
            sets.iter().map(|s| s.id.clone()).collect()
        };

        let mut all_briefs: Vec<TcgdexBriefCard> = Vec::new();
        let mut seen_ids: Vec<String> = Vec::new();

        // Query English cards constrained strictly to the official historical sets of this language
        let mut base_params: Vec<(&str, String)> = Vec::new();
        if let Some(dex) = parse_dex_query(q) {
            base_params.push(("dexId", dex.to_string()));
        } else if !resolved_dex_ids.is_empty() {
            base_params.push(("dexId", resolved_dex_ids[0].to_string()));
        } else if !q.is_empty() {
            base_params.push(("name", q.to_string()));
        }
        let artist = filters.illustrator.trim();
        if !artist.is_empty() {
            base_params.push(("illustrator", artist.to_string()));
        }

        if !base_params.is_empty() {
            if let Ok(briefs) = self.fetch_brief_cards(CardLanguage::En, &base_params).await {
                for b in briefs {
                    let in_allowed = allowed_set_ids.iter().any(|sid| {
                        b.id.starts_with(&format!("{sid}-"))
                            || b.id.to_lowercase().starts_with(&format!("{}-", sid.to_lowercase()))
                    });
                    if in_allowed && !seen_ids.contains(&b.id) {
                        seen_ids.push(b.id.clone());
                        all_briefs.push(b);
                    }
                }
            }
        } else if let Some(first_set) = allowed_set_ids.first() {
            let params = vec![("set.id", first_set.clone())];
            if let Ok(briefs) = self.fetch_brief_cards(CardLanguage::En, &params).await {
                for b in briefs {
                    if !seen_ids.contains(&b.id) {
                        seen_ids.push(b.id.clone());
                        all_briefs.push(b);
                    }
                }
            }
        }

        let total_matched = all_briefs.len();
        let with_art: Vec<&TcgdexBriefCard> = all_briefs
            .iter()
            .filter(|b| b.image.as_deref().is_some_and(|img| !img.is_empty()))
            .collect();
        let slice: Vec<&TcgdexBriefCard> = if !with_art.is_empty() {
            with_art.into_iter().take(24).collect()
        } else {
            all_briefs.iter().take(24).collect()
        };

        let hydrated = join_all(
            slice
                .into_iter()
                .map(|b| self.get_card_by_id(&b.id, CardLanguage::En)),
        )
        .await;

        let localized_cards: Vec<CatalogCard> = hydrated
            .into_iter()
            .flatten()
            .map(|mut card| {
                card.language = filters.language;
                card
            })
            .collect();

        let filtered = apply_local_filters_with_dex(&localized_cards, filters, resolved_dex_ids);

        CatalogSearchResult {
            cards: filtered,
            total_matched,
            source: CatalogSource::LiveApi,
            resolved_dex_ids: resolved_dex_ids.to_vec(),
        }
    }

    pub async fn search_cards(&self, filters: &CatalogSearchFilters) -> CatalogSearchResult {
        let q = filters.query.trim();
        let has_live_criteria =
            !q.is_empty() || !filters.set_id.is_empty() || !filters.illustrator.trim().is_empty();

        // When idle with no search filter in English, show instant curated showcase cards
        if !has_live_criteria && filters.language == CardLanguage::En {
            let filtered = apply_local_filters(fallback_pokemon_catalog(), filters);
            let total_matched = filtered.len();
            return CatalogSearchResult {
                cards: filtered,
                total_matched,
                source: CatalogSource::OfflineFallback,
                resolved_dex_ids: Vec::new(),
            };
        }

        // For non-English languages, resolve English Pokémon names (e.g. "meowth") -> National Dex IDs
        let resolved_dex_ids = if filters.language != CardLanguage::En && !q.is_empty() {
            self.resolve_english_dex_ids(q).await
        } else {
            Vec::new()
        };

        // Discontinued languages (NL, PL, RU) have official set lists on TCGdex without card records yet
        if filters.language.is_discontinued() {
            return self
                .search_discontinued_language(filters, &resolved_dex_ids)
                .await;
        }

        let mut base_params: Vec<(&str, String)> = Vec::new();
        if !filters.set_id.is_empty() {
            base_params.push(("set.id", filters.set_id.clone()));
        }
        let artist = filters.illustrator.trim();
        if !artist.is_empty() {
            base_params.push(("illustrator", artist.to_string()));
        }

        // Build query plan: prefer Dex ID lookups for cross-language English Pokémon searches
        let fetch_result: Result<Vec<TcgdexBriefCard>, reqwest::Error> = if !resolved_dex_ids
            .is_empty()
            && parse_dex_query(q).is_none()
        {
            let mut combined: Vec<TcgdexBriefCard> = Vec::new();
            let mut seen: Vec<String> = Vec::new();
            let mut any_ok = false;
            let mut last_err = None;

            for &dex in resolved_dex_ids.iter().take(2) {
                let mut params = base_params.clone();
                params.push(("dexId", dex.to_string()));
                match self.fetch_brief_cards(filters.language, &params).await {
                    Ok(list) => {
                        any_ok = true;
                        for b in list {
                            if !seen.contains(&b.id) {
                                seen.push(b.id.clone());
                                combined.push(b);
                            }
                        }
                    }
                    Err(e) => last_err = Some(e),
                }
            }

            if any_ok {
                Ok(combined)
            } else {
                Err(last_err.unwrap())
            }
        } else {
            let mut params = base_params;
            if !q.is_empty() {
                if let Some(dex) = parse_dex_query(q) {
                    params.push(("dexId", dex.to_string()));
                } else {
                    params.push(("name", q.to_string()));
                }
            }
            self.fetch_brief_cards(filters.language, &params).await
        };

        match fetch_result {
            Ok(brief_list) => {
                let total_matched = brief_list.len();
                // Prioritize cards with native localized artwork (newest first) and hydrate top 24 in parallel
                let with_art: Vec<&TcgdexBriefCard> = brief_list
                    .iter()
                    .filter(|b| b.image.as_deref().is_some_and(|img| !img.is_empty()))
                    .collect();
                let slice: Vec<&TcgdexBriefCard> = if !with_art.is_empty() {
                    with_art.into_iter().rev().take(24).collect()
                } else {
                    brief_list.iter().rev().take(24).collect()
                };

                let hydrated = join_all(
                    slice
                        .into_iter()
                        .map(|b| self.get_card_by_id(&b.id, filters.language)),
                )
                .await;

                let valid_cards: Vec<CatalogCard> = hydrated.into_iter().flatten().collect();

                // Apply 3-tier artwork fallback concurrently for any card whose native scan was null
                let with_resolved_art: Vec<CatalogCard> = join_all(
                    valid_cards
                        .into_iter()
                        .map(|card| self.hydrate_missing_artwork(card)),
                )
                .await;

                let filtered =
                    apply_local_filters_with_dex(&with_resolved_art, filters, &resolved_dex_ids);

                CatalogSearchResult {
                    cards: filtered,
                    total_matched,
                    source: CatalogSource::LiveApi,
                    resolved_dex_ids,
                }
            }
            Err(_) => {
                // Graceful offline fallback
                let local_matches = apply_local_filters_with_dex(
                    fallback_pokemon_catalog(),
                    filters,
                    &resolved_dex_ids,
                );
                let total_matched = local_matches.len();
                CatalogSearchResult {
                    cards: local_matches,
                    total_matched,
                    source: CatalogSource::OfflineFallback,
                    resolved_dex_ids,
                }
            }
        }
    }
}

pub fn pokemon_catalog_adapter() -> &'static TcgdexPokemonAdapter {
    static ADAPTER: OnceLock<TcgdexPokemonAdapter> = OnceLock::new();
    ADAPTER.get_or_init(TcgdexPokemonAdapter::new)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::catalog::create_placed_card_snapshot;

    #[test]
    fn fallback_catalog_has_24_cards_and_32_variants() {
        let catalog = fallback_pokemon_catalog();
        assert_eq!(catalog.len(), 24);
        let variant_count: usize = catalog.iter().map(|c| c.variants.len()).sum();
        assert_eq!(variant_count, 32);
        assert_eq!(SET_CODE_MAP.len(), 37);
    }

    #[test]
    fn apply_local_filters_dex_number() {
        let filters = CatalogSearchFilters {
            query: "#25".to_string(),
            ..Default::default()
        };
        let results = apply_local_filters(fallback_pokemon_catalog(), &filters);
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|c| c.dex_numbers.contains(&25)));
    }

    #[test]
    fn apply_local_filters_illustrator_and_set_id() {
        let by_artist = CatalogSearchFilters {
            illustrator: "arita".to_string(),
            ..Default::default()
        };
        let artist_results = apply_local_filters(fallback_pokemon_catalog(), &by_artist);
        assert_eq!(artist_results.len(), 4);

        let by_artist_and_set = CatalogSearchFilters {
            illustrator: "arita".to_string(),
            set_id: "base1".to_string(),
            ..Default::default()
        };
        let narrowed = apply_local_filters(fallback_pokemon_catalog(), &by_artist_and_set);
        assert_eq!(narrowed.len(), 1);
        assert_eq!(narrowed[0].id, "base1-4");
    }

    #[test]
    fn apply_local_filters_finish_variants() {
        let catalog = fallback_pokemon_catalog();

        let pokeball = apply_local_filters(
            catalog,
            &CatalogSearchFilters {
                finish_filter: FinishFilter::Pokeball,
                ..Default::default()
            },
        );
        assert_eq!(pokeball.len(), 1);
        assert_eq!(pokeball[0].id, "sv03.5-025");

        let masterball = apply_local_filters(
            catalog,
            &CatalogSearchFilters {
                finish_filter: FinishFilter::Masterball,
                ..Default::default()
            },
        );
        assert_eq!(masterball.len(), 2);
        assert!(masterball.iter().any(|c| c.id == "sv03.5-025"));
        assert!(masterball.iter().any(|c| c.id == "sv03.5-094"));

        let stamped = apply_local_filters(
            catalog,
            &CatalogSearchFilters {
                finish_filter: FinishFilter::Stamped,
                ..Default::default()
            },
        );
        assert_eq!(stamped.len(), 2);
        assert!(stamped.iter().any(|c| c.id == "svp-051"));
        assert!(stamped.iter().any(|c| c.id == "base1-4"));

        let reverse = apply_local_filters(
            catalog,
            &CatalogSearchFilters {
                finish_filter: FinishFilter::Reverse,
                ..Default::default()
            },
        );
        assert_eq!(reverse.len(), 2);

        let holo = apply_local_filters(
            catalog,
            &CatalogSearchFilters {
                finish_filter: FinishFilter::Holo,
                ..Default::default()
            },
        );
        assert_eq!(holo.len(), 23);
    }

    #[test]
    fn map_foil_pattern_direct_and_rarity_fallback() {
        assert_eq!(map_foil_pattern(Some("pokeball"), None), FoilPattern::Pokeball);
        assert_eq!(map_foil_pattern(Some("MasterBall"), None), FoilPattern::Masterball);
        assert_eq!(map_foil_pattern(Some("greatball"), None), FoilPattern::Greatball);
        assert_eq!(map_foil_pattern(Some("ultraball"), None), FoilPattern::Ultraball);
        assert_eq!(map_foil_pattern(Some("galaxy"), None), FoilPattern::Cosmos);
        assert_eq!(map_foil_pattern(Some("starlight"), None), FoilPattern::Cosmos);
        assert_eq!(map_foil_pattern(Some("cracked-ice"), None), FoilPattern::CrackedIce);
        assert_eq!(map_foil_pattern(Some("gold"), None), FoilPattern::Gold);
        assert_eq!(map_foil_pattern(Some("rainbow"), None), FoilPattern::Rainbow);
        assert_eq!(
            map_foil_pattern(None, Some("Hyper Rare")),
            FoilPattern::Gold
        );
        assert_eq!(
            map_foil_pattern(None, Some("Special Illustration Rare")),
            FoilPattern::Rainbow
        );
        assert_eq!(
            map_foil_pattern(None, Some("Secret Rare")),
            FoilPattern::Rainbow
        );
        assert_eq!(
            map_foil_pattern(None, Some("Common")),
            FoilPattern::Standard
        );
    }

    #[test]
    fn build_variant_label_combinations() {
        assert_eq!(
            build_variant_label(
                FinishType::Holo,
                FoilPattern::Cosmos,
                &[CardStamp::FirstEdition, CardStamp::Shadowless]
            ),
            "1st Ed. Shadowless Cosmos Holo"
        );
        assert_eq!(
            build_variant_label(
                FinishType::Reverse,
                FoilPattern::Masterball,
                &[]
            ),
            "Master Ball Reverse"
        );
        assert_eq!(
            build_variant_label(
                FinishType::Reverse,
                FoilPattern::Pokeball,
                &[CardStamp::PokemonCenter]
            ),
            "Pokémon Center Poké Ball Reverse"
        );
        assert_eq!(
            build_variant_label(
                FinishType::Holo,
                FoilPattern::Standard,
                &[CardStamp::Staff, CardStamp::PreRelease]
            ),
            "Staff Prerelease Holofoil"
        );
        assert_eq!(
            build_variant_label(FinishType::Normal, FoilPattern::Standard, &[]),
            "Normal"
        );
        assert_eq!(
            build_variant_label(FinishType::Reverse, FoilPattern::Standard, &[]),
            "Reverse Holofoil"
        );
    }

    #[test]
    fn create_placed_card_snapshot_uses_selected_or_default_and_handles_empty_variants() {
        let base_zard = fallback_pokemon_catalog()
            .iter()
            .find(|c| c.id == "base1-4")
            .expect("base1-4 present");

        let default_snap = create_placed_card_snapshot(base_zard, None);
        assert_eq!(default_snap.card_id, "base1-4");
        assert_eq!(default_snap.variant_id, "base1-4::holo::cosmos");
        assert_eq!(default_snap.market_price_usd, Some(345.0));
        assert_eq!(default_snap.cardmarket_eur, Some(295.0));
        assert_eq!(
            default_snap.available_variants.as_ref().map(Vec::len),
            Some(3)
        );

        let first_ed = &base_zard.variants[2];
        let custom_snap = create_placed_card_snapshot(base_zard, Some(first_ed));
        assert_eq!(custom_snap.variant_id, "base1-4::holo::1st-edition");
        assert_eq!(custom_snap.market_price_usd, Some(8900.0));
        assert_eq!(
            custom_snap.stamps,
            vec![CardStamp::FirstEdition, CardStamp::Shadowless]
        );

        let mut empty_card = base_zard.clone();
        empty_card.variants.clear();
        let empty_snap = create_placed_card_snapshot(&empty_card, None);
        assert_eq!(empty_snap.variant_id, "base1-4::normal::standard");
        assert_eq!(empty_snap.finish, FinishType::Normal);
        assert_eq!(empty_snap.foil_pattern, FoilPattern::Standard);
        assert_eq!(empty_snap.variant_label, "Normal");
        assert_eq!(empty_snap.market_price_usd, None);
    }

    #[test]
    fn normalize_full_card_sorts_variants_by_priority_and_resolves_pricing() {
        let raw_json = r#"{
            "id": "sv03.5-025",
            "localId": "025",
            "name": "Pikachu",
            "image": "https://assets.tcgdex.net/en/sv/sv03.5/025",
            "rarity": "Common",
            "illustrator": "Naoyo Kimura",
            "dexId": [25],
            "types": ["Lightning"],
            "hp": 60,
            "stage": "Basic",
            "set": { "id": "sv03.5", "name": "151" },
            "variants_detailed": [
                { "type": "normal" },
                { "type": "reverse", "foil": "masterball", "tcgplayerId": 999 },
                { "type": "holo", "foil": "cosmos" }
            ],
            "pricing": {
                "tcgplayer": {
                    "unit": "USD",
                    "updated": "2026-01-01T00:00:00Z",
                    "normal": { "marketPrice": 0.45, "lowPrice": 0.15 },
                    "reverse-holofoil": { "marketPrice": 1.85, "lowPrice": 1.1 }
                },
                "cardmarket": {
                    "trend": 0.35,
                    "trend-holo": 1.5
                }
            }
        }"#;

        let raw: TcgdexFullCard = serde_json::from_str(raw_json).expect("valid tcgdex json");
        let card = normalize_full_card(raw, CardLanguage::En);
        assert_eq!(card.set_code, "MEW");
        assert_eq!(card.image_thumb, "https://assets.tcgdex.net/en/sv/sv03.5/025/low.webp");
        assert_eq!(card.image_large, "https://assets.tcgdex.net/en/sv/sv03.5/025/high.webp");
        assert_eq!(card.variants.len(), 3);
        assert_eq!(card.variants[0].foil_pattern, FoilPattern::Masterball);
        assert_eq!(card.variants[0].pricing.tcgplayer_market_usd, Some(1.85));
        assert_eq!(card.variants[0].pricing.cardmarket_trend_eur, Some(1.5));
        assert_eq!(card.variants[1].finish, FinishType::Holo);
        assert_eq!(card.variants[2].finish, FinishType::Normal);
        assert_eq!(card.variants[2].pricing.tcgplayer_market_usd, Some(0.45));
        assert_eq!(card.variants[2].pricing.cardmarket_trend_eur, Some(0.35));
    }

    #[test]
    fn normalize_full_card_handles_legacy_variants_and_empty_flags() {
        let legacy_json = r#"{
            "id": "base1-4",
            "localId": "4",
            "name": "Charizard",
            "rarity": "Rare Holo",
            "set": { "id": "base1", "name": "Base Set" },
            "variants": {
                "normal": false,
                "reverse": false,
                "holo": true,
                "firstEdition": true
            }
        }"#;
        let raw: TcgdexFullCard = serde_json::from_str(legacy_json).expect("valid legacy json");
        let card = normalize_full_card(raw, CardLanguage::En);
        assert_eq!(card.set_code, "BS");
        assert_eq!(card.variants.len(), 2);
        assert!(card.variants.iter().any(|v| v.stamps.contains(&CardStamp::FirstEdition)));

        let empty_json = r#"{
            "id": "promo-1",
            "localId": "1",
            "name": "Promo Card",
            "set": { "id": "svp", "name": "SV Promos" }
        }"#;
        let empty_raw: TcgdexFullCard = serde_json::from_str(empty_json).expect("valid empty json");
        let empty_card = normalize_full_card(empty_raw, CardLanguage::En);
        assert_eq!(empty_card.set_code, "PR-SV");
        assert_eq!(empty_card.variants.len(), 1);
        assert_eq!(empty_card.variants[0].finish, FinishType::Normal);
    }

    #[test]
    fn card_language_covers_all_active_and_discontinued_with_legacy_zh_alias() {
        assert_eq!(CardLanguage::ACTIVE.len(), 13);
        assert_eq!(CardLanguage::DISCONTINUED.len(), 3);
        assert_eq!(CardLanguage::ALL.len(), 16);
        assert!(CardLanguage::Nl.is_discontinued());
        assert!(CardLanguage::Pl.is_discontinued());
        assert!(CardLanguage::Ru.is_discontinued());
        assert!(!CardLanguage::Ja.is_discontinued());

        // Legacy "zh" backup string still deserializes cleanly to ZhTw
        let legacy: CardLanguage = serde_json::from_str("\"zh\"").expect("zh alias");
        assert_eq!(legacy, CardLanguage::ZhTw);
        assert_eq!(CardLanguage::from_code("es-mx"), Some(CardLanguage::EsMx));
        assert_eq!(CardLanguage::from_code("zh-cn"), Some(CardLanguage::ZhCn));
        assert_eq!(CardLanguage::from_code("nl"), Some(CardLanguage::Nl));
    }

    #[test]
    fn apply_local_filters_with_resolved_dex_keeps_localized_pokemon_cards() {
        let ja_meowth = CatalogCard {
            id: "SV3-011".to_string(),
            game: TCGGame::Pokemon,
            language: CardLanguage::Ja,
            name: "ニャース".to_string(),
            set_id: "SV3".to_string(),
            set_name: "黒炎の支配者".to_string(),
            set_code: "SV3".to_string(),
            collector_number: "011".to_string(),
            rarity: "Common".to_string(),
            illustrator: Some("Kouki Saitou".to_string()),
            dex_numbers: vec![52],
            types: vec!["Colorless".to_string()],
            hp: Some(70),
            stage: Some("Basic".to_string()),
            category: Some("Pokemon".to_string()),
            image_thumb: "https://assets.tcgdex.net/ja/SV/SV3/011/low.webp".to_string(),
            image_large: "https://assets.tcgdex.net/ja/SV/SV3/011/high.webp".to_string(),
            dominant_color: None,
            variants: Vec::new(),
        };

        let filters = CatalogSearchFilters {
            query: "meowth".to_string(),
            language: CardLanguage::Ja,
            ..Default::default()
        };

        // Without resolved dex ID, English "meowth" would not match "ニャース"
        assert!(apply_local_filters(std::slice::from_ref(&ja_meowth), &filters).is_empty());

        // With resolved dex ID [52], localized Japanese "ニャース" is kept!
        let matched = apply_local_filters_with_dex(&[ja_meowth], &filters, &[52]);
        assert_eq!(matched.len(), 1);
        assert_eq!(matched[0].name, "ニャース");
        assert_eq!(matched[0].language, CardLanguage::Ja);
    }

    #[test]
    fn rank_en_brief_match_prefers_exact_species_over_substring() {
        assert_eq!(rank_en_brief_match("Mew", "mew"), 0);
        assert_eq!(rank_en_brief_match("Mew ex", "mew"), 1);
        assert_eq!(rank_en_brief_match("Mewtwo", "mew"), 2);
        assert!(rank_en_brief_match("Mew", "mew") < rank_en_brief_match("Mewtwo", "mew"));
    }
}
