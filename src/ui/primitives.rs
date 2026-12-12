use dioxus::prelude::*;

use crate::domain::{CardStamp, CardVariant, FinishType, FoilPattern};
use crate::ui::icons::{Icon, IconKind};

pub fn format_currency(amount: Option<f64>, currency: &str) -> String {
    let Some(value) = amount else {
        return "—".to_string();
    };
    if !value.is_finite() {
        return "—".to_string();
    }

    let formatted = format!("{:.2}", value.abs());
    let (whole_raw, frac) = formatted.split_once('.').unwrap_or((formatted.as_str(), "00"));
    let is_zero = whole_raw == "0" && frac == "00";
    let sign = if value.is_sign_negative() && !is_zero {
        "-"
    } else {
        ""
    };

    let symbol = if currency.eq_ignore_ascii_case("EUR") {
        "€"
    } else {
        "$"
    };

    let mut with_commas = String::with_capacity(whole_raw.len() + whole_raw.len() / 3);
    let len = whole_raw.len();
    for (idx, ch) in whole_raw.chars().enumerate() {
        if idx > 0 && (len - idx) % 3 == 0 {
            with_commas.push(',');
        }
        with_commas.push(ch);
    }

    format!("{sign}{symbol}{with_commas}.{frac}")
}

pub fn slugify_title(title: &str) -> String {
    let mut slug = String::with_capacity(title.len());
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let trimmed = slug.trim_end_matches('-');
    if trimmed.is_empty() {
        "binder".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn get_foil_class_name(finish: FinishType, foil_pattern: FoilPattern) -> &'static str {
    if finish == FinishType::Normal {
        return "foil-normal";
    }
    match foil_pattern {
        FoilPattern::Pokeball => "foil-pokeball",
        FoilPattern::Masterball => "foil-masterball",
        FoilPattern::Cosmos | FoilPattern::Galaxy => "foil-cosmos",
        FoilPattern::Gold => "foil-gold",
        FoilPattern::Rainbow => "foil-rainbow",
        _ => {
            if finish == FinishType::Reverse {
                "foil-reverse"
            } else {
                "foil-holo"
            }
        }
    }
}

pub fn get_short_variant_badge(
    finish: FinishType,
    foil_pattern: FoilPattern,
    stamps: &[CardStamp],
) -> Option<&'static str> {
    if stamps.contains(&CardStamp::FirstEdition) {
        return Some("1st Ed");
    }
    if stamps.contains(&CardStamp::PokemonCenter) {
        return Some("PC Stamp");
    }
    if stamps.contains(&CardStamp::Staff) {
        return Some("Staff");
    }
    match foil_pattern {
        FoilPattern::Masterball => return Some("Master Ball"),
        FoilPattern::Pokeball => return Some("Poké Ball"),
        FoilPattern::Gold => return Some("Gold"),
        FoilPattern::Rainbow => return Some("SIR / Alt"),
        _ => {}
    }
    match finish {
        FinishType::Reverse => Some("Reverse"),
        FinishType::Holo => Some("Holo"),
        FinishType::Normal => None,
    }
}

pub fn get_slot_badge_class(
    finish: FinishType,
    foil_pattern: FoilPattern,
    stamps: &[CardStamp],
) -> &'static str {
    let _ = finish;
    match foil_pattern {
        FoilPattern::Masterball => "slot-badge-masterball",
        FoilPattern::Pokeball => "slot-badge-pokeball",
        FoilPattern::Gold => "slot-badge-gold",
        _ if !stamps.is_empty() => "slot-badge-stamped",
        _ => "slot-badge-dark",
    }
}

pub fn get_compact_variant_pill_label(variant: &CardVariant) -> &'static str {
    if variant.stamps.contains(&CardStamp::FirstEdition) {
        return "1st Ed";
    }
    if variant.stamps.contains(&CardStamp::Shadowless) {
        return "Shadowless";
    }
    if variant.stamps.contains(&CardStamp::PokemonCenter) {
        return "PC Stamp";
    }
    if variant.stamps.contains(&CardStamp::Staff) {
        return "Staff";
    }
    if variant.stamps.contains(&CardStamp::PreRelease) {
        return "Prerelease";
    }
    match variant.foil_pattern {
        FoilPattern::Masterball => return "Master Ball",
        FoilPattern::Pokeball => return "Poké Ball",
        FoilPattern::Cosmos | FoilPattern::Galaxy => return "Cosmos",
        FoilPattern::Gold => return "Gold",
        FoilPattern::Rainbow => return "SIR",
        _ => {}
    }
    match variant.finish {
        FinishType::Reverse => "Reverse",
        FinishType::Holo => "Holo",
        FinishType::Normal => "Normal",
    }
}

#[component]
pub fn CardImage(
    src: String,
    alt: String,
    #[props(default)] set_code: Option<String>,
    #[props(default)] collector_number: Option<String>,
    #[props(default)] class: String,
    #[props(default = false)] eager: bool,
) -> Element {
    let mut last_src = use_signal(|| src.clone());
    let mut loaded = use_signal(|| false);
    let mut failed = use_signal(|| false);

    if *last_src.read() != src {
        last_src.set(src.clone());
        loaded.set(false);
        failed.set(false);
    }

    if src.is_empty() || failed() {
        let fallback_class = if class.is_empty() {
            "card-image-fallback".to_string()
        } else {
            format!("card-image-fallback {class}")
        };
        let code_line = match (
            set_code.as_deref().filter(|s| !s.is_empty()),
            collector_number.as_deref().filter(|s| !s.is_empty()),
        ) {
            (Some(sc), Some(cn)) => Some(format!("{sc} #{cn}")),
            (Some(sc), None) => Some(sc.to_string()),
            (None, Some(cn)) => Some(format!("#{cn}")),
            (None, None) => None,
        };

        return rsx! {
            div { class: "{fallback_class}",
                Icon { kind: IconKind::Sparkles, size: 18 }
                span { class: "card-image-fallback-title", "{alt}" }
                if let Some(code) = code_line {
                    span { class: "card-image-fallback-code", "{code}" }
                }
            }
        };
    }

    let wrap_class = if class.is_empty() {
        "card-image-wrap".to_string()
    } else {
        format!("card-image-wrap {class}")
    };
    let img_class = if loaded() {
        "card-image-el is-loaded"
    } else {
        "card-image-el"
    };

    rsx! {
        div { class: "{wrap_class}",
            div { class: "card-image-skeleton animate-pulse" }
            img {
                src: "{src}",
                alt: "{alt}",
                loading: if eager { "eager" } else { "lazy" },
                decoding: "async",
                draggable: false,
                class: "{img_class}",
                onload: move |_| loaded.set(true),
                onerror: move |_| failed.set(true),
            }
        }
    }
}

#[component]
pub fn Kbd(label: String) -> Element {
    rsx! {
        span { class: "kbd", "{label}" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::VariantPriceSnapshot;

    fn sample_variant(
        finish: FinishType,
        foil_pattern: FoilPattern,
        stamps: Vec<CardStamp>,
    ) -> CardVariant {
        CardVariant {
            id: "v1".to_string(),
            finish,
            foil_pattern,
            stamps,
            label: "Test".to_string(),
            tcgplayer_product_id: None,
            tcgplayer_sub_type: None,
            cardmarket_product_id: None,
            pricing: VariantPriceSnapshot {
                tcgplayer_market_usd: None,
                tcgplayer_low_usd: None,
                cardmarket_trend_eur: None,
                updated_at: String::new(),
            },
        }
    }

    #[test]
    fn test_format_currency() {
        assert_eq!(format_currency(None, "USD"), "—");
        assert_eq!(format_currency(Some(f64::NAN), "USD"), "—");
        assert_eq!(format_currency(Some(f64::INFINITY), "USD"), "—");
        assert_eq!(format_currency(Some(0.0), "USD"), "$0.00");
        assert_eq!(format_currency(Some(-0.001), "USD"), "$0.00");
        assert_eq!(format_currency(Some(12.5), "USD"), "$12.50");
        assert_eq!(format_currency(Some(1234.5), "USD"), "$1,234.50");
        assert_eq!(format_currency(Some(1234567.89), "USD"), "$1,234,567.89");
        assert_eq!(format_currency(Some(-1234.5), "USD"), "-$1,234.50");
        assert_eq!(format_currency(Some(1234.5), "EUR"), "€1,234.50");
        assert_eq!(format_currency(Some(-42.1), "EUR"), "-€42.10");
    }

    #[test]
    fn test_slugify_title() {
        assert_eq!(slugify_title("SV 151 Master Set"), "sv-151-master-set");
        assert_eq!(
            slugify_title("  Charizard & Pikachu's Vault!!  "),
            "charizard-pikachu-s-vault"
        );
        assert_eq!(slugify_title("---!!!---"), "binder");
        assert_eq!(slugify_title(""), "binder");
    }

    #[test]
    fn test_get_foil_class_name() {
        assert_eq!(
            get_foil_class_name(FinishType::Normal, FoilPattern::Masterball),
            "foil-normal"
        );
        assert_eq!(
            get_foil_class_name(FinishType::Reverse, FoilPattern::Pokeball),
            "foil-pokeball"
        );
        assert_eq!(
            get_foil_class_name(FinishType::Reverse, FoilPattern::Masterball),
            "foil-masterball"
        );
        assert_eq!(
            get_foil_class_name(FinishType::Holo, FoilPattern::Cosmos),
            "foil-cosmos"
        );
        assert_eq!(
            get_foil_class_name(FinishType::Holo, FoilPattern::Galaxy),
            "foil-cosmos"
        );
        assert_eq!(
            get_foil_class_name(FinishType::Holo, FoilPattern::Gold),
            "foil-gold"
        );
        assert_eq!(
            get_foil_class_name(FinishType::Holo, FoilPattern::Rainbow),
            "foil-rainbow"
        );
        assert_eq!(
            get_foil_class_name(FinishType::Reverse, FoilPattern::Standard),
            "foil-reverse"
        );
        assert_eq!(
            get_foil_class_name(FinishType::Holo, FoilPattern::Standard),
            "foil-holo"
        );
    }

    #[test]
    fn test_get_short_variant_badge_precedence() {
        assert_eq!(
            get_short_variant_badge(
                FinishType::Holo,
                FoilPattern::Masterball,
                &[CardStamp::FirstEdition, CardStamp::PokemonCenter]
            ),
            Some("1st Ed")
        );
        assert_eq!(
            get_short_variant_badge(
                FinishType::Holo,
                FoilPattern::Gold,
                &[CardStamp::PokemonCenter, CardStamp::Staff]
            ),
            Some("PC Stamp")
        );
        assert_eq!(
            get_short_variant_badge(
                FinishType::Holo,
                FoilPattern::Rainbow,
                &[CardStamp::Staff]
            ),
            Some("Staff")
        );
        assert_eq!(
            get_short_variant_badge(FinishType::Reverse, FoilPattern::Masterball, &[]),
            Some("Master Ball")
        );
        assert_eq!(
            get_short_variant_badge(FinishType::Reverse, FoilPattern::Pokeball, &[]),
            Some("Poké Ball")
        );
        assert_eq!(
            get_short_variant_badge(FinishType::Holo, FoilPattern::Gold, &[]),
            Some("Gold")
        );
        assert_eq!(
            get_short_variant_badge(FinishType::Holo, FoilPattern::Rainbow, &[]),
            Some("SIR / Alt")
        );
        assert_eq!(
            get_short_variant_badge(FinishType::Reverse, FoilPattern::Standard, &[]),
            Some("Reverse")
        );
        assert_eq!(
            get_short_variant_badge(FinishType::Holo, FoilPattern::Standard, &[]),
            Some("Holo")
        );
        assert_eq!(
            get_short_variant_badge(FinishType::Normal, FoilPattern::Standard, &[]),
            None
        );
    }

    #[test]
    fn test_get_slot_badge_class_and_compact_pill() {
        assert_eq!(
            get_slot_badge_class(FinishType::Reverse, FoilPattern::Masterball, &[]),
            "slot-badge-masterball"
        );
        assert_eq!(
            get_slot_badge_class(FinishType::Reverse, FoilPattern::Pokeball, &[]),
            "slot-badge-pokeball"
        );
        assert_eq!(
            get_slot_badge_class(FinishType::Holo, FoilPattern::Gold, &[]),
            "slot-badge-gold"
        );
        assert_eq!(
            get_slot_badge_class(FinishType::Holo, FoilPattern::Standard, &[CardStamp::Staff]),
            "slot-badge-stamped"
        );
        assert_eq!(
            get_slot_badge_class(FinishType::Holo, FoilPattern::Standard, &[]),
            "slot-badge-dark"
        );

        let v = sample_variant(
            FinishType::Holo,
            FoilPattern::Galaxy,
            vec![CardStamp::Shadowless],
        );
        assert_eq!(get_compact_variant_pill_label(&v), "Shadowless");

        let v2 = sample_variant(FinishType::Holo, FoilPattern::Rainbow, vec![]);
        assert_eq!(get_compact_variant_pill_label(&v2), "SIR");

        let v3 = sample_variant(FinishType::Normal, FoilPattern::Standard, vec![]);
        assert_eq!(get_compact_variant_pill_label(&v3), "Normal");
    }
}
