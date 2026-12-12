use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TCGGame {
    Pokemon,
    Mtg,
    Onepiece,
    Lorcana,
    Yugioh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CardLanguage {
    #[serde(rename = "en")]
    En,
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "it")]
    It,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "es-mx")]
    EsMx,
    #[serde(rename = "pt", alias = "pt-br")]
    Pt,
    #[serde(rename = "ko")]
    Ko,
    #[serde(rename = "zh-tw", alias = "zh")]
    ZhTw,
    #[serde(rename = "zh-cn")]
    ZhCn,
    #[serde(rename = "id")]
    Id,
    #[serde(rename = "th")]
    Th,
    #[serde(rename = "nl")]
    Nl,
    #[serde(rename = "pl")]
    Pl,
    #[serde(rename = "ru")]
    Ru,
}

impl CardLanguage {
    pub const ACTIVE: [Self; 13] = [
        Self::En,
        Self::Ja,
        Self::Fr,
        Self::De,
        Self::It,
        Self::Es,
        Self::EsMx,
        Self::Pt,
        Self::Ko,
        Self::ZhTw,
        Self::ZhCn,
        Self::Id,
        Self::Th,
    ];

    pub const DISCONTINUED: [Self; 3] = [Self::Nl, Self::Pl, Self::Ru];

    pub const ALL: [Self; 16] = [
        Self::En,
        Self::Ja,
        Self::Fr,
        Self::De,
        Self::It,
        Self::Es,
        Self::EsMx,
        Self::Pt,
        Self::Ko,
        Self::ZhTw,
        Self::ZhCn,
        Self::Id,
        Self::Th,
        Self::Nl,
        Self::Pl,
        Self::Ru,
    ];

    pub fn as_code(&self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ja => "ja",
            Self::Fr => "fr",
            Self::De => "de",
            Self::It => "it",
            Self::Es => "es",
            Self::EsMx => "es-mx",
            Self::Pt => "pt",
            Self::Ko => "ko",
            Self::ZhTw => "zh-tw",
            Self::ZhCn => "zh-cn",
            Self::Id => "id",
            Self::Th => "th",
            Self::Nl => "nl",
            Self::Pl => "pl",
            Self::Ru => "ru",
        }
    }

    pub fn as_upper(&self) -> &'static str {
        match self {
            Self::En => "EN",
            Self::Ja => "JA",
            Self::Fr => "FR",
            Self::De => "DE",
            Self::It => "IT",
            Self::Es => "ES",
            Self::EsMx => "ES-MX",
            Self::Pt => "PT",
            Self::Ko => "KO",
            Self::ZhTw => "ZH-TW",
            Self::ZhCn => "ZH-CN",
            Self::Id => "ID",
            Self::Th => "TH",
            Self::Nl => "NL",
            Self::Pl => "PL",
            Self::Ru => "RU",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Ja => "Japanese",
            Self::Fr => "French",
            Self::De => "German",
            Self::It => "Italian",
            Self::Es => "Spanish",
            Self::EsMx => "Spanish (LatAm)",
            Self::Pt => "Portuguese",
            Self::Ko => "Korean",
            Self::ZhTw => "Chinese (Trad.)",
            Self::ZhCn => "Chinese (Simp.)",
            Self::Id => "Indonesian",
            Self::Th => "Thai",
            Self::Nl => "Dutch",
            Self::Pl => "Polish",
            Self::Ru => "Russian",
        }
    }

    pub fn native_name(&self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Ja => "日本語",
            Self::Fr => "Français",
            Self::De => "Deutsch",
            Self::It => "Italiano",
            Self::Es => "Español",
            Self::EsMx => "Español (LatAm)",
            Self::Pt => "Português",
            Self::Ko => "한국어",
            Self::ZhTw => "繁體中文",
            Self::ZhCn => "简体中文",
            Self::Id => "Bahasa Indonesia",
            Self::Th => "ไทย",
            Self::Nl => "Nederlands",
            Self::Pl => "Polski",
            Self::Ru => "Русский",
        }
    }

    pub fn era_note(&self) -> Option<&'static str> {
        match self {
            Self::Nl => Some("Base–Fossil"),
            Self::Pl => Some("Diamond & Pearl"),
            Self::Ru => Some("XY Era"),
            _ => None,
        }
    }

    pub fn is_discontinued(&self) -> bool {
        matches!(self, Self::Nl | Self::Pl | Self::Ru)
    }

    pub fn is_asian(&self) -> bool {
        matches!(
            self,
            Self::Ja | Self::Ko | Self::ZhTw | Self::ZhCn | Self::Id | Self::Th
        )
    }

    pub fn ebay_qualifier(&self) -> Option<&'static str> {
        match self {
            Self::En => None,
            Self::Ja => Some("Japanese"),
            Self::Fr => Some("French"),
            Self::De => Some("German"),
            Self::It => Some("Italian"),
            Self::Es | Self::EsMx => Some("Spanish"),
            Self::Pt => Some("Portuguese"),
            Self::Ko => Some("Korean"),
            Self::ZhTw | Self::ZhCn => Some("Chinese"),
            Self::Id => Some("Indonesian"),
            Self::Th => Some("Thai"),
            Self::Nl => Some("Dutch"),
            Self::Pl => Some("Polish"),
            Self::Ru => Some("Russian"),
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.to_lowercase().as_str() {
            "en" => Some(Self::En),
            "ja" | "jp" => Some(Self::Ja),
            "fr" => Some(Self::Fr),
            "de" => Some(Self::De),
            "it" => Some(Self::It),
            "es" => Some(Self::Es),
            "es-mx" => Some(Self::EsMx),
            "pt" | "pt-br" => Some(Self::Pt),
            "ko" => Some(Self::Ko),
            "zh-tw" | "zh" => Some(Self::ZhTw),
            "zh-cn" => Some(Self::ZhCn),
            "id" => Some(Self::Id),
            "th" => Some(Self::Th),
            "nl" => Some(Self::Nl),
            "pl" => Some(Self::Pl),
            "ru" => Some(Self::Ru),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FinishType {
    Normal,
    Holo,
    Reverse,
}

impl FinishType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Holo => "holo",
            Self::Reverse => "reverse",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FoilPattern {
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "pokeball")]
    Pokeball,
    #[serde(rename = "masterball")]
    Masterball,
    #[serde(rename = "greatball")]
    Greatball,
    #[serde(rename = "ultraball")]
    Ultraball,
    #[serde(rename = "cosmos")]
    Cosmos,
    #[serde(rename = "galaxy")]
    Galaxy,
    #[serde(rename = "cracked-ice")]
    CrackedIce,
    #[serde(rename = "rainbow")]
    Rainbow,
    #[serde(rename = "gold")]
    Gold,
}

impl FoilPattern {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Pokeball => "pokeball",
            Self::Masterball => "masterball",
            Self::Greatball => "greatball",
            Self::Ultraball => "ultraball",
            Self::Cosmos => "cosmos",
            Self::Galaxy => "galaxy",
            Self::CrackedIce => "cracked-ice",
            Self::Rainbow => "rainbow",
            Self::Gold => "gold",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CardStamp {
    #[serde(rename = "1st-edition")]
    FirstEdition,
    #[serde(rename = "shadowless")]
    Shadowless,
    #[serde(rename = "pre-release")]
    PreRelease,
    #[serde(rename = "pokemon-center")]
    PokemonCenter,
    #[serde(rename = "staff")]
    Staff,
    #[serde(rename = "set-promo")]
    SetPromo,
    #[serde(rename = "gamestop")]
    Gamestop,
    #[serde(rename = "w-promo")]
    WPromo,
    #[serde(rename = "league")]
    League,
}

impl CardStamp {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FirstEdition => "1st-edition",
            Self::Shadowless => "shadowless",
            Self::PreRelease => "pre-release",
            Self::PokemonCenter => "pokemon-center",
            Self::Staff => "staff",
            Self::SetPromo => "set-promo",
            Self::Gamestop => "gamestop",
            Self::WPromo => "w-promo",
            Self::League => "league",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CardCondition {
    NM,
    LP,
    MP,
    HP,
    DMG,
}

impl CardCondition {
    pub const ALL: [Self; 5] = [Self::NM, Self::LP, Self::MP, Self::HP, Self::DMG];

    pub fn code(&self) -> &'static str {
        match self {
            Self::NM => "NM",
            Self::LP => "LP",
            Self::MP => "MP",
            Self::HP => "HP",
            Self::DMG => "DMG",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::NM => "Near Mint",
            Self::LP => "Lightly Played",
            Self::MP => "Moderately Played",
            Self::HP => "Heavily Played",
            Self::DMG => "Damaged",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BinderGridPreset {
    #[serde(rename = "2x2")]
    Grid2x2,
    #[serde(rename = "3x3")]
    Grid3x3,
    #[serde(rename = "4x3")]
    Grid4x3,
    #[serde(rename = "4x4")]
    Grid4x4,
}

impl BinderGridPreset {
    pub const ALL: [Self; 4] = [Self::Grid2x2, Self::Grid3x3, Self::Grid4x3, Self::Grid4x4];

    pub fn label(&self) -> &'static str {
        match self {
            Self::Grid2x2 => "2 × 2",
            Self::Grid3x3 => "3 × 3",
            Self::Grid4x3 => "4 × 3",
            Self::Grid4x4 => "4 × 4",
        }
    }

    pub fn subtitle(&self) -> &'static str {
        match self {
            Self::Grid2x2 => "4-pocket compact",
            Self::Grid3x3 => "9-pocket classic",
            Self::Grid4x3 => "12-pocket Vault X",
            Self::Grid4x4 => "16-pocket master",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BinderThemeId {
    #[serde(rename = "vault-obsidian")]
    VaultObsidian,
    #[serde(rename = "collector-ivory")]
    CollectorIvory,
    #[serde(rename = "indigo-folio")]
    IndigoFolio,
    #[serde(rename = "crimson-velvet")]
    CrimsonVelvet,
    #[serde(rename = "emerald-archive")]
    EmeraldArchive,
}

impl BinderThemeId {
    pub const ALL: [Self; 5] = [
        Self::VaultObsidian,
        Self::CollectorIvory,
        Self::IndigoFolio,
        Self::CrimsonVelvet,
        Self::EmeraldArchive,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DragMode {
    Swap,
    Shift,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SlotOwnershipFilter {
    All,
    Missing,
    Owned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GhostCardStyle {
    #[serde(rename = "dimmed")]
    Dimmed,
    #[serde(rename = "full-color")]
    FullColor,
    #[serde(rename = "spotlight-missing")]
    SpotlightMissing,
}

impl GhostCardStyle {
    pub fn next(&self) -> Self {
        match self {
            Self::Dimmed => Self::FullColor,
            Self::FullColor => Self::SpotlightMissing,
            Self::SpotlightMissing => Self::Dimmed,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Dimmed => "Ghost: Dimmed",
            Self::FullColor => "Ghost: Full Color",
            Self::SpotlightMissing => "Spotlight Missing",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FinishFilter {
    #[default]
    Any,
    Normal,
    Holo,
    Reverse,
    Pokeball,
    Masterball,
    Stamped,
}

impl FinishFilter {
    pub const UI_OPTIONS: [(Self, &'static str); 6] = [
        (Self::Any, "Any"),
        (Self::Holo, "Holo"),
        (Self::Reverse, "Reverse"),
        (Self::Pokeball, "Poké Ball"),
        (Self::Masterball, "Master Ball"),
        (Self::Stamped, "Stamped"),
    ];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantPriceSnapshot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tcgplayer_market_usd: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tcgplayer_low_usd: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cardmarket_trend_eur: Option<f64>,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardVariant {
    pub id: String,
    pub finish: FinishType,
    pub foil_pattern: FoilPattern,
    pub stamps: Vec<CardStamp>,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tcgplayer_product_id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tcgplayer_sub_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cardmarket_product_id: Option<u64>,
    pub pricing: VariantPriceSnapshot,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogCard {
    pub id: String,
    pub game: TCGGame,
    pub language: CardLanguage,
    pub name: String,
    pub set_id: String,
    pub set_name: String,
    pub set_code: String,
    pub collector_number: String,
    pub rarity: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub illustrator: Option<String>,
    pub dex_numbers: Vec<u32>,
    pub types: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hp: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    pub image_thumb: String,
    pub image_large: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dominant_color: Option<String>,
    pub variants: Vec<CardVariant>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlacedCardSnapshot {
    pub card_id: String,
    pub variant_id: String,
    pub game: TCGGame,
    pub language: CardLanguage,
    pub name: String,
    pub set_name: String,
    pub set_code: String,
    pub collector_number: String,
    pub rarity: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub illustrator: Option<String>,
    pub image_thumb: String,
    pub image_large: String,
    pub finish: FinishType,
    pub foil_pattern: FoilPattern,
    pub stamps: Vec<CardStamp>,
    pub variant_label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tcgplayer_product_id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tcgplayer_sub_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cardmarket_product_id: Option<u64>,
    pub market_price_usd: Option<f64>,
    pub cardmarket_eur: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dominant_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_variants: Option<Vec<CardVariant>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BinderSlot {
    pub id: String,
    pub page_index: usize,
    pub slot_index: usize,
    pub card: PlacedCardSnapshot,
    pub owned: bool,
    pub condition: CardCondition,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub added_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Binder {
    pub id: String,
    pub title: String,
    pub description: String,
    pub game: TCGGame,
    pub cols: usize,
    pub rows: usize,
    pub page_count: usize,
    pub first_page_single: bool,
    pub theme: BinderThemeId,
    pub slots: BTreeMap<String, BinderSlot>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StagedCard {
    pub id: String,
    pub card: PlacedCardSnapshot,
    pub owned: bool,
    pub condition: CardCondition,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub staged_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogSearchFilters {
    pub query: String,
    pub language: CardLanguage,
    pub set_id: String,
    pub rarity: String,
    pub illustrator: String,
    pub finish_filter: FinishFilter,
}

impl Default for CatalogSearchFilters {
    fn default() -> Self {
        Self {
            query: String::new(),
            language: CardLanguage::En,
            set_id: String::new(),
            rarity: "all".to_string(),
            illustrator: String::new(),
            finish_filter: FinishFilter::Any,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BinderBackupPayload {
    pub schema_version: u32,
    pub exported_at: String,
    pub binders: Vec<Binder>,
}
