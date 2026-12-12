use chrono::Utc;
use dioxus::prelude::*;

use crate::config::app_env;
use crate::domain::{
    BinderSlot, CardCondition, CardLanguage, CardVariant, FinishType, FoilPattern,
    MissingCardLineItem, SlotLocation, VariantPriceSnapshot,
};
use crate::services::marketplace::{
    build_ebay_buy_it_now_url, build_ebay_sold_comps_url, build_tcgplayer_single_card_url,
};
use crate::services::storage::{open_external_url, sleep_ms};
use crate::store::{use_studio_store, SlotDetailsPatch};
use crate::ui::{
    format_currency, get_foil_class_name, get_short_variant_badge, CardImage, Icon, IconKind,
};

struct FoilPreset {
    short_label: &'static str,
    full_label: &'static str,
    finish: FinishType,
    foil_pattern: FoilPattern,
}

const FOIL_PRESETS: [FoilPreset; 8] = [
    FoilPreset {
        short_label: "Poké Ball",
        full_label: "Poké Ball Reverse Holo",
        finish: FinishType::Reverse,
        foil_pattern: FoilPattern::Pokeball,
    },
    FoilPreset {
        short_label: "Master Ball",
        full_label: "Master Ball Reverse Holo",
        finish: FinishType::Reverse,
        foil_pattern: FoilPattern::Masterball,
    },
    FoilPreset {
        short_label: "Cosmos",
        full_label: "Cosmos Holofoil",
        finish: FinishType::Holo,
        foil_pattern: FoilPattern::Cosmos,
    },
    FoilPreset {
        short_label: "Gold",
        full_label: "Gold / Hyper Rare",
        finish: FinishType::Holo,
        foil_pattern: FoilPattern::Gold,
    },
    FoilPreset {
        short_label: "SIR / Prism",
        full_label: "Special Illustration Rare",
        finish: FinishType::Holo,
        foil_pattern: FoilPattern::Rainbow,
    },
    FoilPreset {
        short_label: "Reverse",
        full_label: "Reverse Holofoil",
        finish: FinishType::Reverse,
        foil_pattern: FoilPattern::Standard,
    },
    FoilPreset {
        short_label: "Holo",
        full_label: "Holofoil",
        finish: FinishType::Holo,
        foil_pattern: FoilPattern::Standard,
    },
    FoilPreset {
        short_label: "Normal",
        full_label: "Normal",
        finish: FinishType::Normal,
        foil_pattern: FoilPattern::Standard,
    },
];

fn is_preset_active(finish: FinishType, foil_pattern: FoilPattern, preset: &FoilPreset) -> bool {
    if preset.finish == FinishType::Normal {
        return finish == FinishType::Normal;
    }
    if preset.foil_pattern == FoilPattern::Cosmos {
        return finish == preset.finish
            && matches!(foil_pattern, FoilPattern::Cosmos | FoilPattern::Galaxy);
    }
    finish == preset.finish && foil_pattern == preset.foil_pattern
}

fn build_single_card_line_item(slot: &BinderSlot) -> MissingCardLineItem {
    MissingCardLineItem {
        variant_id: slot.card.variant_id.clone(),
        card: slot.card.clone(),
        quantity: 1,
        estimated_unit_usd: slot.card.market_price_usd,
        estimated_total_usd: slot.card.market_price_usd,
        estimated_unit_eur: slot.card.cardmarket_eur,
        estimated_total_eur: slot.card.cardmarket_eur,
        locations: vec![SlotLocation {
            page_index: slot.page_index,
            slot_index: slot.slot_index,
        }],
        has_exact_tcgplayer_id: slot.card.tcgplayer_product_id.is_some_and(|id| id > 0),
    }
}

fn stage_variant_badge_class(slot: &BinderSlot) -> &'static str {
    if !slot.card.stamps.is_empty() {
        return "badge badge-blue";
    }
    match slot.card.foil_pattern {
        FoilPattern::Masterball => "badge badge-violet",
        FoilPattern::Pokeball => "badge badge-rose",
        FoilPattern::Gold => "badge badge-amber",
        _ => "badge",
    }
}

fn commit_inspector_note(
    mut store: crate::store::StudioStore,
    note_draft: Signal<String>,
    mut note_saved: Signal<bool>,
    mut note_save_seq: Signal<u64>,
    key: &str,
) {
    let current_stored = store
        .state
        .read()
        .slot_by_key(key)
        .and_then(|s| s.note.clone())
        .unwrap_or_default();
    let draft = note_draft.read().clone();
    let trimmed = draft.trim();
    if trimmed == current_stored.trim() {
        return;
    }
    let next_note = if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    };
    store.update_slot_details(
        key,
        SlotDetailsPatch {
            note: Some(next_note),
            ..Default::default()
        },
    );
    let next_seq = *note_save_seq.read() + 1;
    note_save_seq.set(next_seq);
    note_saved.set(true);
    spawn(async move {
        sleep_ms(1800).await;
        if *note_save_seq.read() == next_seq {
            note_saved.set(false);
        }
    });
}

#[component]
pub fn CardInspectorModal() -> Element {
    let mut store = use_studio_store();
    let mut note_draft = use_signal(String::new);
    let mut last_slot_key = use_signal(String::new);
    let mut note_saved = use_signal(|| false);
    let note_save_seq = use_signal(|| 0u64);

    let resolved = {
        let state = store.state.read();
        state
            .inspected_slot_key
            .clone()
            .and_then(|key| state.slot_by_key(&key).cloned().map(|slot| (key, slot)))
    };

    let Some((slot_key, slot)) = resolved else {
        if !last_slot_key.read().is_empty() {
            last_slot_key.set(String::new());
            note_draft.set(String::new());
            note_saved.set(false);
        }
        return rsx! {};
    };

    if *last_slot_key.read() != slot_key {
        last_slot_key.set(slot_key.clone());
        note_draft.set(slot.note.clone().unwrap_or_default());
        note_saved.set(false);
    }

    let card = &slot.card;
    let foil_class = get_foil_class_name(card.finish, card.foil_pattern);
    let short_badge = get_short_variant_badge(card.finish, card.foil_pattern, &card.stamps);
    let short_badge_class = stage_variant_badge_class(&slot);
    let holo_enabled = app_env().enable_holo_shaders;
    let image_src = if !card.image_large.is_empty() {
        card.image_large.clone()
    } else {
        card.image_thumb.clone()
    };

    let lang_badge_class = if card.language == CardLanguage::En {
        "badge badge-mono"
    } else {
        "badge badge-mono badge-amber"
    };

    let product_id = card.tcgplayer_product_id.filter(|&id| id > 0);
    let single_item = build_single_card_line_item(&slot);
    let affiliate_raw = app_env().tcgplayer_affiliate_base_url.trim();
    let affiliate_opt = if affiliate_raw.is_empty() {
        None
    } else {
        Some(affiliate_raw)
    };
    let tcgplayer_url = build_tcgplayer_single_card_url(&single_item, affiliate_opt);
    let tcgplayer_btn_label = if product_id.is_some() {
        "Buy on TCGplayer"
    } else {
        "Search TCGplayer"
    };
    let ebay_bin_url = build_ebay_buy_it_now_url(&single_item);
    let ebay_sold_url = build_ebay_sold_comps_url(&single_item);

    let stored_note_trimmed = slot.note.as_deref().unwrap_or("").trim().to_string();
    let note_dirty = note_draft.read().trim() != stored_note_trimmed;

    let available_variants = card.available_variants.clone().unwrap_or_default();
    let is_owned = slot.owned;

    let slot_key_owned = slot_key.clone();
    let slot_key_missing = slot_key.clone();
    let slot_key_note_btn = slot_key.clone();
    let slot_key_note_blur = slot_key.clone();
    let slot_key_stage = slot_key.clone();
    let slot_key_remove = slot_key.clone();

    rsx! {
        div {
            class: "modal-backdrop",
            onclick: move |_| store.set_inspected_slot_key(None),

            div {
                class: "modal-panel modal-lg",
                role: "dialog",
                "aria-modal": "true",
                "aria-label": "Inspect {card.name}",
                onclick: move |evt| evt.stop_propagation(),

                div { class: "inspector-grid",
                    // Left Column: 3D Holo Card Stage
                    div { class: "inspector-stage-col",
                        div {
                            style: "display: flex; align-items: center; justify-content: center; flex-wrap: wrap; gap: 6px;",
                            span { class: "badge badge-mono tabular",
                                "Page {slot.page_index + 1} · Pocket #{slot.slot_index + 1}"
                            }
                            if let Some(badge_label) = short_badge {
                                span { class: "{short_badge_class}", "{badge_label}" }
                            }
                        }

                        div { class: "holo-stage inspector-card-preview",
                            div {
                                class: "holo-card tcg-card-aspect tcg-card-radius {foil_class}",
                                style: "width: 100%; overflow: hidden; box-shadow: 0 24px 52px rgba(0, 0, 0, 0.78), 0 0 0 1px rgba(255, 255, 255, 0.12);",
                                "data-holo-tilt": if holo_enabled { "true" } else { "false" },
                                "data-max-tilt": "18",
                                CardImage {
                                    src: image_src,
                                    alt: card.name.clone(),
                                    set_code: Some(card.set_code.clone()),
                                    collector_number: Some(card.collector_number.clone()),
                                    eager: true,
                                }
                                div { class: "holo-layer" }
                                div { class: "holo-glare" }
                            }
                        }

                        p {
                            style: "margin: 0; font-size: 11.5px; color: var(--subtle-foreground); text-align: center; line-height: 1.4;",
                            "Hover & tilt cursor across card to inspect foil shader"
                        }
                    }

                    // Right Column: Metadata, Controls & Marketplace Actions
                    div { class: "inspector-detail-col",
                        // Modal Header
                        div { class: "modal-header",
                            div { style: "min-width: 0; flex: 1;",
                                div {
                                    style: "display: flex; align-items: center; flex-wrap: wrap; gap: 8px;",
                                    h2 {
                                        class: "modal-title",
                                        style: "margin: 0;",
                                        "{card.name}"
                                    }
                                    span { class: "{lang_badge_class}", "{card.language.as_upper()}" }
                                }
                                div { class: "modal-subtitle",
                                    "{card.set_name} · {card.set_code} #{card.collector_number} · {card.rarity}"
                                }
                                if let Some(illustrator) = card.illustrator.as_deref().filter(|s| !s.trim().is_empty()) {
                                    div {
                                        style: "display: inline-flex; align-items: center; gap: 5px; margin-top: 6px; font-size: 11.5px; color: var(--subtle-foreground);",
                                        Icon { kind: IconKind::Palette, size: 12 }
                                        span { "Illustrated by {illustrator}" }
                                    }
                                }
                            }

                            button {
                                r#type: "button",
                                class: "btn btn-ghost btn-icon-sm",
                                title: "Close inspector (Esc)",
                                "aria-label": "Close inspector",
                                onclick: move |_| store.set_inspected_slot_key(None),
                                Icon { kind: IconKind::X, size: 16 }
                            }
                        }

                        // Scrollable Inspector Body
                        div { class: "inspector-detail-scroll",
                            // 1. 3-Card KPI Row
                            div { class: "kpi-grid-3",
                                div { class: "kpi-card",
                                    div { class: "kpi-label", "TCGplayer Market" }
                                    div { class: "kpi-value tabular",
                                        "{format_currency(card.market_price_usd, \"USD\")}"
                                    }
                                }
                                div { class: "kpi-card",
                                    div { class: "kpi-label", "Cardmarket Trend" }
                                    div { class: "kpi-value tabular",
                                        "{format_currency(card.cardmarket_eur, \"EUR\")}"
                                    }
                                }
                                div { class: "kpi-card",
                                    div { class: "kpi-label", "Product ID" }
                                    div { style: "margin-top: 6px; display: flex; align-items: center;",
                                        if let Some(pid) = product_id {
                                            span { class: "badge badge-mono badge-emerald", "#{pid}" }
                                        } else {
                                            span { class: "badge badge-amber", "Text Match" }
                                        }
                                    }
                                }
                            }

                            // 2. Collection Status
                            div {
                                div { class: "section-label",
                                    span { "Collection Status" }
                                    if is_owned {
                                        span { class: "badge badge-emerald", "Owned" }
                                    } else {
                                        span { class: "badge badge-amber", "Wishlist" }
                                    }
                                }
                                div { class: "option-grid-2",
                                    button {
                                        r#type: "button",
                                        class: if is_owned { "choice-card owned active" } else { "choice-card owned" },
                                        onclick: move |_| {
                                            if !is_owned {
                                                store.update_slot_details(
                                                    &slot_key_owned,
                                                    SlotDetailsPatch {
                                                        owned: Some(true),
                                                        ..Default::default()
                                                    },
                                                );
                                            }
                                        },
                                        div {
                                            style: "display: flex; align-items: center; gap: 6px; font-size: 12.5px; font-weight: 600;",
                                            Icon { kind: IconKind::CheckCircle2, size: 14 }
                                            span { "Owned in Binder" }
                                        }
                                        span {
                                            style: "font-size: 11px; color: var(--muted-foreground);",
                                            "Counted toward completion"
                                        }
                                    }

                                    button {
                                        r#type: "button",
                                        class: if !is_owned { "choice-card missing active" } else { "choice-card missing" },
                                        onclick: move |_| {
                                            if is_owned {
                                                store.update_slot_details(
                                                    &slot_key_missing,
                                                    SlotDetailsPatch {
                                                        owned: Some(false),
                                                        ..Default::default()
                                                    },
                                                );
                                            }
                                        },
                                        div {
                                            style: "display: flex; align-items: center; gap: 6px; font-size: 12.5px; font-weight: 600;",
                                            Icon { kind: IconKind::Tag, size: 14 }
                                            span { "Missing / Wishlist" }
                                        }
                                        span {
                                            style: "font-size: 11px; color: var(--muted-foreground);",
                                            "Included in checkout export"
                                        }
                                    }
                                }
                            }

                            // 3. Catalog Printings
                            if !available_variants.is_empty() {
                                div {
                                    div { class: "section-label",
                                        span { "Catalog Printings" }
                                        span { class: "badge badge-mono tabular",
                                            "{available_variants.len()} printings"
                                        }
                                    }
                                    div {
                                        style: "display: flex; flex-wrap: wrap; gap: 6px;",
                                        for variant in available_variants.iter().cloned() {
                                            {
                                                let is_active = variant.id == card.variant_id;
                                                let price_opt = variant.pricing.tcgplayer_market_usd;
                                                let key_for_variant = slot_key.clone();
                                                let variant_for_click = variant.clone();
                                                rsx! {
                                                    button {
                                                        key: "{variant.id}",
                                                        r#type: "button",
                                                        class: if is_active { "btn btn-primary btn-sm" } else { "btn btn-secondary btn-sm" },
                                                        onclick: move |_| {
                                                            store.update_slot_details(
                                                                &key_for_variant,
                                                                SlotDetailsPatch {
                                                                    variant: Some(variant_for_click.clone()),
                                                                    ..Default::default()
                                                                },
                                                            );
                                                        },
                                                        span { "{variant.label}" }
                                                        if let Some(usd) = price_opt {
                                                            span {
                                                                class: "font-mono tabular",
                                                                style: if is_active {
                                                                    "opacity: 0.78; font-size: 11px;"
                                                                } else {
                                                                    "color: var(--emerald-text); font-size: 11px;"
                                                                },
                                                                "{format_currency(Some(usd), \"USD\")}"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // 4. Finish / Foil Preview & Override
                            div {
                                div { class: "section-label",
                                    span { "Finish / Foil Preview & Override" }
                                    span { class: "badge", "{card.variant_label}" }
                                }
                                div { class: "option-grid-4",
                                    for preset in FOIL_PRESETS.iter() {
                                        {
                                            let active = is_preset_active(card.finish, card.foil_pattern, preset);
                                            let key_for_preset = slot_key.clone();
                                            let card_snapshot = card.clone();
                                            let preset_finish = preset.finish;
                                            let preset_foil = preset.foil_pattern;
                                            let preset_full_label = preset.full_label;
                                            rsx! {
                                                button {
                                                    key: "{preset.short_label}",
                                                    r#type: "button",
                                                    class: if active { "btn btn-primary btn-sm btn-block" } else { "btn btn-secondary btn-sm btn-block" },
                                                    style: "padding: 0 8px;",
                                                    title: "{preset.full_label}",
                                                    onclick: move |_| {
                                                        let matched = card_snapshot
                                                            .available_variants
                                                            .as_ref()
                                                            .and_then(|list| {
                                                                list.iter()
                                                                    .find(|v| {
                                                                        v.finish == preset_finish
                                                                            && (v.foil_pattern == preset_foil
                                                                                || (preset_foil == FoilPattern::Cosmos
                                                                                    && v.foil_pattern == FoilPattern::Galaxy))
                                                                    })
                                                                    .cloned()
                                                            });

                                                        let next_variant = matched.unwrap_or_else(|| CardVariant {
                                                            id: format!(
                                                                "{}::{}::{}::custom",
                                                                card_snapshot.card_id,
                                                                preset_finish.as_str(),
                                                                preset_foil.as_str()
                                                            ),
                                                            finish: preset_finish,
                                                            foil_pattern: preset_foil,
                                                            stamps: card_snapshot.stamps.clone(),
                                                            label: preset_full_label.to_string(),
                                                            tcgplayer_product_id: card_snapshot.tcgplayer_product_id,
                                                            tcgplayer_sub_type: card_snapshot.tcgplayer_sub_type.clone(),
                                                            cardmarket_product_id: card_snapshot.cardmarket_product_id,
                                                            pricing: VariantPriceSnapshot {
                                                                tcgplayer_market_usd: card_snapshot.market_price_usd,
                                                                tcgplayer_low_usd: None,
                                                                cardmarket_trend_eur: card_snapshot.cardmarket_eur,
                                                                updated_at: Utc::now().to_rfc3339(),
                                                            },
                                                        });

                                                        store.update_slot_details(
                                                            &key_for_preset,
                                                            SlotDetailsPatch {
                                                                variant: Some(next_variant),
                                                                ..Default::default()
                                                            },
                                                        );
                                                    },
                                                    "{preset.short_label}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // 5. Condition
                            div {
                                div { class: "section-label",
                                    span { "Condition" }
                                    span {
                                        style: "text-transform: none; letter-spacing: 0; font-weight: 500; color: var(--foreground-soft);",
                                        "{slot.condition.label()}"
                                    }
                                }
                                div { class: "option-grid-5",
                                    for cond in CardCondition::ALL {
                                        {
                                            let is_active = slot.condition == cond;
                                            let key_for_cond = slot_key.clone();
                                            rsx! {
                                                button {
                                                    key: "{cond.code()}",
                                                    r#type: "button",
                                                    class: if is_active { "btn btn-primary btn-sm btn-block font-mono" } else { "btn btn-secondary btn-sm btn-block font-mono" },
                                                    title: "{cond.label()}",
                                                    onclick: move |_| {
                                                        if !is_active {
                                                            store.update_slot_details(
                                                                &key_for_cond,
                                                                SlotDetailsPatch {
                                                                    condition: Some(cond),
                                                                    ..Default::default()
                                                                },
                                                            );
                                                        }
                                                    },
                                                    "{cond.code()}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // 6. Collector Note
                            div {
                                div { class: "section-label",
                                    span { "Collector Note" }
                                    if note_saved() {
                                        span { class: "badge badge-emerald",
                                            Icon { kind: IconKind::Check, size: 11 }
                                            "Saved"
                                        }
                                    } else if note_dirty {
                                        button {
                                            r#type: "button",
                                            class: "btn btn-primary btn-xs",
                                            onclick: move |_| {
                                                commit_inspector_note(
                                                    store,
                                                    note_draft,
                                                    note_saved,
                                                    note_save_seq,
                                                    &slot_key_note_btn,
                                                );
                                            },
                                            "Save Note"
                                        }
                                    }
                                }
                                textarea {
                                    class: "textarea",
                                    rows: 2,
                                    placeholder: "Grading candidate, swirl placement, purchase price, trade source...",
                                    value: "{note_draft}",
                                    oninput: move |evt| {
                                        note_draft.set(evt.value());
                                        note_saved.set(false);
                                    },
                                    onblur: move |_| {
                                        commit_inspector_note(
                                            store,
                                            note_draft,
                                            note_saved,
                                            note_save_seq,
                                            &slot_key_note_blur,
                                        );
                                    },
                                }
                            }

                            // 7. Single-Card Marketplace Purchase Links
                            div {
                                div { class: "section-label",
                                    span { "Buy This Card" }
                                    span {
                                        style: "font-size: 10.5px; font-weight: 400; text-transform: none; letter-spacing: 0;",
                                        "Opens in default browser"
                                    }
                                }
                                div { class: "kpi-grid-3",
                                    button {
                                        r#type: "button",
                                        class: "btn btn-primary btn-sm btn-block",
                                        onclick: move |_| open_external_url(&tcgplayer_url),
                                        Icon { kind: IconKind::ShoppingCart, size: 13 }
                                        span { "{tcgplayer_btn_label}" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: "btn btn-secondary btn-sm btn-block",
                                        onclick: move |_| open_external_url(&ebay_bin_url),
                                        Icon { kind: IconKind::ExternalLink, size: 13 }
                                        span { "eBay Buy It Now" }
                                    }
                                    button {
                                        r#type: "button",
                                        class: "btn btn-outline btn-sm btn-block",
                                        onclick: move |_| open_external_url(&ebay_sold_url),
                                        Icon { kind: IconKind::Search, size: 13 }
                                        span { "eBay Sold Comps" }
                                    }
                                }
                            }
                        }

                        // Modal Footer
                        div { class: "modal-footer",
                            button {
                                r#type: "button",
                                class: "btn btn-secondary",
                                onclick: move |_| {
                                    store.move_slot_to_staging(&slot_key_stage);
                                    store.set_inspected_slot_key(None);
                                },
                                Icon { kind: IconKind::Inbox, size: 14 }
                                span { "Park on Desk Tray" }
                            }

                            button {
                                r#type: "button",
                                class: "btn btn-destructive",
                                onclick: move |_| {
                                    store.remove_slot(&slot_key_remove);
                                },
                                Icon { kind: IconKind::Trash2, size: 14 }
                                span { "Remove from Pocket" }
                            }
                        }
                    }
                }
            }
        }
    }
}
