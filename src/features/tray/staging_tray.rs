use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

use crate::domain::StagedCard;
use crate::features::dnd::{use_drag_context, DragSourcePayload};
use crate::store::use_studio_store;
use crate::ui::{
    format_currency, get_short_variant_badge, get_slot_badge_class, CardImage, Icon, IconKind,
};

#[component]
pub fn StagingTray() -> Element {
    let mut store = use_studio_store();
    let drag = use_drag_context();

    let (staged_items, is_open) = {
        let state = store.state.read();
        (state.staging_tray.clone(), state.staging_tray_open)
    };

    let is_over = *drag.over_staging_tray.read();
    let count = staged_items.len();
    let count_label = if count == 1 {
        "1 card".to_string()
    } else {
        format!("{count} cards")
    };

    rsx! {
        section {
            class: if is_over { "staging-tray is-drop-over" } else { "staging-tray" },
            "data-drop-tray": "true",

            button {
                r#type: "button",
                class: "staging-header",
                "aria-expanded": if is_open { "true" } else { "false" },
                onclick: move |_| store.set_staging_tray_open(!is_open),

                div { class: "staging-header-left",
                    div { class: "staging-icon-box",
                        Icon { kind: IconKind::Inbox, size: 13 }
                    }
                    span {
                        style: "font-size: 12.5px; font-weight: 600; color: var(--foreground);",
                        "Desk / Staging Tray"
                    }
                    span { class: "badge badge-mono tabular", "{count_label}" }
                    if is_over {
                        span { class: "badge badge-emerald", "Release to park card" }
                    }
                }

                div { class: "staging-header-right",
                    span {
                        style: "font-size: 11.5px; color: var(--muted-foreground);",
                        if is_over {
                            "Dropping moves card safely off the binder page"
                        } else {
                            "Park cards off-page while rearranging spreads"
                        }
                    }
                    span {
                        class: if is_open { "staging-chevron is-open" } else { "staging-chevron" },
                        Icon {
                            kind: IconKind::ChevronDown,
                            size: 15,
                        }
                    }
                }
            }

            if is_open {
                div { class: "staging-body",
                    if staged_items.is_empty() {
                        div { class: "staging-empty",
                            "Drag cards here from your binder or the catalog drawer to park them off-page while reorganizing spreads."
                        }
                    } else {
                        div { class: "staging-strip",
                            for item in staged_items {
                                {
                                    let item_key = item.id.clone();
                                    rsx! {
                                        StagedMiniCard {
                                            key: "{item_key}",
                                            item,
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn StagedMiniCard(item: StagedCard) -> Element {
    let mut store = use_studio_store();
    let mut drag = use_drag_context();

    let is_dragging = matches!(
        &*drag.active_drag.read(),
        Some(DragSourcePayload::StagingCard { staged_id, .. }) if staged_id == &item.id
    );

    let image_src = if !item.card.image_thumb.is_empty() {
        item.card.image_thumb.clone()
    } else {
        item.card.image_large.clone()
    };

    let short_badge =
        get_short_variant_badge(item.card.finish, item.card.foil_pattern, &item.card.stamps);
    let badge_class =
        get_slot_badge_class(item.card.finish, item.card.foil_pattern, &item.card.stamps);
    let price_label = item
        .card
        .market_price_usd
        .map(|price| format_currency(Some(price), "USD"));

    let drag_id = item.id.clone();
    let drag_card = item.card.clone();
    let drag_owned = item.owned;

    let place_id = item.id.clone();
    let place_card = item.card.clone();
    let place_owned = item.owned;

    let remove_id = item.id.clone();

    rsx! {
        div {
            class: if is_dragging { "staged-card is-dragging" } else { "staged-card" },

            div {
                class: "staged-card-art tcg-card-aspect tcg-card-radius",
                title: "Drag onto any binder pocket",
                onpointerdown: move |evt| {
                    if evt.data().trigger_button() == Some(MouseButton::Primary) {
                        evt.prevent_default();
                        let coords = evt.data().client_coordinates();
                        drag.begin_pointer_drag(
                            DragSourcePayload::StagingCard {
                                staged_id: drag_id.clone(),
                                card: drag_card.clone(),
                                owned: drag_owned,
                            },
                            coords.x,
                            coords.y,
                        );
                    }
                },

                CardImage {
                    src: image_src,
                    alt: item.card.name.clone(),
                    set_code: Some(item.card.set_code.clone()),
                    collector_number: Some(item.card.collector_number.clone()),
                }

                span {
                    class: if item.owned { "staged-status-dot owned" } else { "staged-status-dot missing" },
                    title: if item.owned { "Owned" } else { "Wishlist / Missing" },
                }

                div {
                    class: "tile-grip-pill",
                    Icon { kind: IconKind::GripVertical, size: 12 }
                }

                if let Some(label) = short_badge {
                    div { class: "slot-bottom-bar",
                        span { class: "slot-mini-badge {badge_class}", "{label}" }
                    }
                }
            }

            div { class: "tile-meta",
                div { class: "tile-name", title: "{item.card.name}", "{item.card.name}" }
                div { class: "tile-subrow",
                    span { "{item.card.set_code} #{item.card.collector_number}" }
                    if let Some(price_str) = price_label {
                        span { class: "tile-price tabular", "{price_str}" }
                    }
                }
            }

            div { class: "staged-actions",
                button {
                    r#type: "button",
                    class: "tile-action-btn",
                    title: "Place into next empty binder pocket",
                    onclick: move |_| {
                        store.quick_add_card_to_binder(place_card.clone(), place_owned);
                        store.remove_from_staging(&place_id);
                    },
                    Icon { kind: IconKind::ArrowUpRight, size: 11 }
                    span { "Place" }
                }
                button {
                    r#type: "button",
                    class: "tile-action-btn",
                    title: "Remove from Staging Tray",
                    aria_label: "Remove from Staging Tray",
                    onclick: move |_| {
                        store.remove_from_staging(&remove_id);
                    },
                    Icon { kind: IconKind::X, size: 11 }
                }
            }
        }
    }
}
