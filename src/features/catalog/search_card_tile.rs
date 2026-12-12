use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

use crate::domain::{CardLanguage, CatalogCard};
use crate::features::dnd::{use_drag_context, DragSourcePayload};
use crate::services::catalog::create_placed_card_snapshot;
use crate::store::use_studio_store;
use crate::ui::{
    format_currency, get_compact_variant_pill_label, get_short_variant_badge, get_slot_badge_class,
    CardImage, Icon, IconKind,
};

#[component]
pub fn SearchCardTile(card: CatalogCard) -> Element {
    let mut store = use_studio_store();
    let mut drag = use_drag_context();

    let mut selected_variant_id = use_signal(|| {
        card.variants
            .first()
            .map(|v| v.id.clone())
            .unwrap_or_default()
    });

    let current_variant_id = selected_variant_id();
    let selected_variant = card
        .variants
        .iter()
        .find(|v| v.id == current_variant_id)
        .or_else(|| card.variants.first());

    let snapshot = create_placed_card_snapshot(&card, selected_variant);

    let is_dragging = matches!(
        &*drag.active_drag.read(),
        Some(DragSourcePayload::CatalogCard { card: dragged })
            if dragged.card_id == snapshot.card_id && dragged.variant_id == snapshot.variant_id
    );

    let image_src = if !card.image_thumb.is_empty() {
        card.image_thumb.clone()
    } else {
        card.image_large.clone()
    };

    let short_badge =
        get_short_variant_badge(snapshot.finish, snapshot.foil_pattern, &snapshot.stamps);
    let badge_class =
        get_slot_badge_class(snapshot.finish, snapshot.foil_pattern, &snapshot.stamps);
    let price_label = snapshot
        .market_price_usd
        .map(|price| format_currency(Some(price), "USD"));

    let active_variant_id = selected_variant
        .map(|v| v.id.clone())
        .unwrap_or_else(|| snapshot.variant_id.clone());

    let drag_snapshot = snapshot.clone();
    let binder_snapshot = snapshot.clone();
    let owned_snapshot = snapshot.clone();
    let park_snapshot = snapshot.clone();

    rsx! {
        article {
            class: if is_dragging { "catalog-tile is-dragging" } else { "catalog-tile" },

            div {
                class: "catalog-tile-art tcg-card-aspect tcg-card-radius",
                title: "Drag onto any binder pocket or the staging tray",
                onpointerdown: move |evt| {
                    if evt.data().trigger_button() == Some(MouseButton::Primary) {
                        evt.prevent_default();
                        let coords = evt.data().client_coordinates();
                        drag.begin_pointer_drag(
                            DragSourcePayload::CatalogCard {
                                card: drag_snapshot.clone(),
                            },
                            coords.x,
                            coords.y,
                        );
                    }
                },

                CardImage {
                    src: image_src,
                    alt: card.name.clone(),
                    set_code: Some(card.set_code.clone()),
                    collector_number: Some(card.collector_number.clone()),
                }

                div { class: "tile-overlay-top",
                    div { class: "slot-badges-left",
                        if let Some(label) = short_badge {
                            span { class: "slot-mini-badge {badge_class}", "{label}" }
                        }
                        if card.language != CardLanguage::En {
                            span { class: "slot-mini-badge slot-badge-lang", "{card.language.as_upper()}" }
                        }
                    }

                    div { class: "tile-grip-pill",
                        Icon { kind: IconKind::GripVertical, size: 12 }
                    }
                }
            }

            div { class: "tile-meta",
                div { class: "tile-name", title: "{card.name}", "{card.name}" }
                div { class: "tile-subrow",
                    span { "{card.set_code} #{card.collector_number}" }
                    if let Some(price_str) = price_label {
                        span { class: "tile-price tabular", "{price_str}" }
                    }
                }
            }

            if card.variants.len() > 1 {
                div { class: "tile-variants",
                    for variant in card.variants.iter() {
                        {
                            let variant_id = variant.id.clone();
                            let variant_id_click = variant_id.clone();
                            let is_active = variant_id == active_variant_id;
                            let pill_label = get_compact_variant_pill_label(variant);
                            let tooltip = variant.label.clone();
                            rsx! {
                                button {
                                    key: "{variant_id}",
                                    r#type: "button",
                                    class: if is_active { "variant-pill active" } else { "variant-pill" },
                                    title: "{tooltip}",
                                    onclick: move |_| selected_variant_id.set(variant_id_click.clone()),
                                    "{pill_label}"
                                }
                            }
                        }
                    }
                }
            }

            div { class: "tile-actions",
                button {
                    r#type: "button",
                    class: "tile-action-btn",
                    title: "Add to next empty binder pocket (Wishlist)",
                    onclick: move |_| {
                        store.quick_add_card_to_binder(binder_snapshot.clone(), false);
                    },
                    Icon { kind: IconKind::Plus, size: 11 }
                    span { "Binder" }
                }
                button {
                    r#type: "button",
                    class: "tile-action-btn owned",
                    title: "Add to next empty binder pocket as Owned",
                    onclick: move |_| {
                        store.quick_add_card_to_binder(owned_snapshot.clone(), true);
                    },
                    Icon { kind: IconKind::Check, size: 11 }
                    span { "Owned" }
                }
                button {
                    r#type: "button",
                    class: "tile-action-btn",
                    title: "Park card on Desk / Staging Tray",
                    onclick: move |_| {
                        store.add_card_to_staging(park_snapshot.clone(), false);
                    },
                    "Park"
                }
            }
        }
    }
}
