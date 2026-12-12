use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

use crate::config::app_env;
use crate::domain::{
    make_slot_key, BinderSlot, CardLanguage, FoilPattern, GhostCardStyle, SlotOwnershipFilter,
};
use crate::features::dnd::{use_drag_context, DragSourcePayload};
use crate::store::binder_store::use_studio_store;
use crate::ui::icons::{Icon, IconKind};
use crate::ui::primitives::{
    format_currency, get_foil_class_name, get_short_variant_badge, get_slot_badge_class, CardImage,
};

#[component]
pub fn BinderSlotCard(
    page_index: usize,
    slot_index: usize,
    slot: Option<BinderSlot>,
    is_selected: bool,
    ownership_filter: SlotOwnershipFilter,
    ghost_card_style: GhostCardStyle,
    show_prices: bool,
) -> Element {
    let mut store = use_studio_store();
    let mut drag = use_drag_context();

    let slot_key = make_slot_key(page_index, slot_index);
    let is_drop_over = drag.over_slot_key.read().as_deref() == Some(slot_key.as_str());
    let is_dragging = matches!(
        drag.active_drag.read().as_ref(),
        Some(DragSourcePayload::BinderSlot { slot_key: active_key, .. }) if active_key == &slot_key
    );

    let wrapper_class = if is_drop_over {
        "holo-stage tcg-card-aspect slot-wrapper is-drop-over"
    } else {
        "holo-stage tcg-card-aspect slot-wrapper"
    };

    rsx! {
        div {
            class: "{wrapper_class}",
            "data-drop-slot": "{slot_key}",

            if let Some(s) = slot {
                {
                    let holo_enabled = app_env().enable_holo_shaders;
                    let foil_class = get_foil_class_name(s.card.finish, s.card.foil_pattern);

                    let filter_dimmed = match ownership_filter {
                        SlotOwnershipFilter::All => false,
                        SlotOwnershipFilter::Missing => s.owned,
                        SlotOwnershipFilter::Owned => !s.owned,
                    };

                    let spotlight_dimmed = !filter_dimmed
                        && ghost_card_style == GhostCardStyle::SpotlightMissing
                        && s.owned
                        && ownership_filter != SlotOwnershipFilter::Owned;

                    let ghost_dimmed = !s.owned
                        && ghost_card_style == GhostCardStyle::Dimmed
                        && ownership_filter != SlotOwnershipFilter::Missing;

                    let mut card_classes = format!(
                        "holo-card tcg-card-aspect tcg-card-radius slot-card-frame {foil_class}"
                    );
                    if is_selected {
                        card_classes.push_str(" is-selected");
                    }
                    if is_dragging {
                        card_classes.push_str(" is-dragging");
                    }
                    if filter_dimmed {
                        card_classes.push_str(" filter-dimmed");
                    }
                    if spotlight_dimmed {
                        card_classes.push_str(" spotlight-dimmed");
                    }

                    let artwork_class = if ghost_dimmed {
                        "slot-artwork ghost-dimmed"
                    } else {
                        "slot-artwork"
                    };

                    let variant_badge = get_short_variant_badge(
                        s.card.finish,
                        s.card.foil_pattern,
                        &s.card.stamps,
                    );
                    let variant_badge_class = get_slot_badge_class(
                        s.card.finish,
                        s.card.foil_pattern,
                        &s.card.stamps,
                    );
                    let show_sparkles = matches!(
                        s.card.foil_pattern,
                        FoilPattern::Masterball | FoilPattern::Gold | FoilPattern::Rainbow
                    );
                    let non_en_lang = if s.card.language != CardLanguage::En {
                        Some(s.card.language.as_upper())
                    } else {
                        None
                    };

                    let owned_btn_class = if s.owned {
                        "slot-owned-toggle is-owned"
                    } else {
                        "slot-owned-toggle is-missing"
                    };
                    let owned_btn_title = if s.owned {
                        "Owned — click to mark as wishlist"
                    } else {
                        "Wishlist — click to mark as owned"
                    };

                    let price_label = if show_prices {
                        s.card
                            .market_price_usd
                            .map(|p| format_currency(Some(p), "USD"))
                    } else {
                        None
                    };
                    let show_bottom_bar = !filter_dimmed && (!s.owned || price_label.is_some());

                    let drag_key = slot_key.clone();
                    let drag_card = s.card.clone();
                    let drag_owned = s.owned;
                    let click_key = slot_key.clone();
                    let dbl_key = slot_key.clone();
                    let owned_key = slot_key.clone();
                    let inspect_key = slot_key.clone();
                    let park_key = slot_key.clone();

                    rsx! {
                        div {
                            class: "{card_classes}",
                            tabindex: "0",
                            "data-holo-tilt": if holo_enabled && !is_dragging { "true" } else { "false" },
                            "data-max-tilt": "9",
                            title: "{s.card.name} ({s.card.set_code} #{s.card.collector_number})",
                            onpointerdown: move |evt| {
                                if evt.data().trigger_button() == Some(MouseButton::Primary) {
                                    evt.prevent_default();
                                    let coords = evt.data().client_coordinates();
                                    drag.begin_pointer_drag(
                                        DragSourcePayload::BinderSlot {
                                            page_index,
                                            slot_index,
                                            slot_key: drag_key.clone(),
                                            card: drag_card.clone(),
                                            owned: drag_owned,
                                        },
                                        coords.x,
                                        coords.y,
                                    );
                                }
                            },
                            onclick: move |evt| {
                                if drag.consume_suppressed_click() {
                                    return;
                                }
                                let mods = evt.modifiers();
                                let multi = mods.ctrl() || mods.meta() || mods.shift();
                                store.toggle_select_slot(&click_key, multi);
                            },
                            ondoubleclick: move |evt| {
                                evt.stop_propagation();
                                store.set_inspected_slot_key(Some(dbl_key.clone()));
                            },

                            div { class: "slot-top-bar",
                                div { class: "slot-badges-left",
                                    if let Some(badge_text) = variant_badge {
                                        span { class: "slot-mini-badge {variant_badge_class}",
                                            if show_sparkles {
                                                Icon { kind: IconKind::Sparkles, size: 9 }
                                            }
                                            "{badge_text}"
                                        }
                                    }
                                    if let Some(lang_code) = non_en_lang {
                                        span { class: "slot-mini-badge slot-badge-lang", "{lang_code}" }
                                    }
                                }

                                button {
                                    r#type: "button",
                                    class: "{owned_btn_class}",
                                    title: "{owned_btn_title}",
                                    "aria-label": "{owned_btn_title}",
                                    onpointerdown: move |evt| evt.stop_propagation(),
                                    onclick: move |evt| {
                                        evt.stop_propagation();
                                        store.toggle_slot_owned(&owned_key);
                                    },
                                    ondoubleclick: move |evt| {
                                        evt.stop_propagation();
                                    },
                                    Icon { kind: IconKind::Check, size: 11 }
                                }
                            }

                            div { class: "{artwork_class}",
                                CardImage {
                                    src: s.card.image_thumb.clone(),
                                    alt: s.card.name.clone(),
                                    set_code: Some(s.card.set_code.clone()),
                                    collector_number: Some(s.card.collector_number.clone()),
                                }
                                div { class: "holo-layer" }
                                div { class: "holo-glare" }
                                div { class: "sleeve-pocket-sheen" }
                            }

                            div { class: "slot-hover-actions",
                                button {
                                    r#type: "button",
                                    class: "slot-action-pill",
                                    title: "Inspect card details & finish",
                                    onpointerdown: move |evt| evt.stop_propagation(),
                                    onclick: move |evt| {
                                        evt.stop_propagation();
                                        store.set_inspected_slot_key(Some(inspect_key.clone()));
                                    },
                                    ondoubleclick: move |evt| {
                                        evt.stop_propagation();
                                    },
                                    Icon { kind: IconKind::Eye, size: 11 }
                                    "Inspect"
                                }
                                button {
                                    r#type: "button",
                                    class: "slot-action-round",
                                    title: "Park card on Desk Tray",
                                    "aria-label": "Park card on Desk Tray",
                                    onpointerdown: move |evt| evt.stop_propagation(),
                                    onclick: move |evt| {
                                        evt.stop_propagation();
                                        store.move_slot_to_staging(&park_key);
                                    },
                                    ondoubleclick: move |evt| {
                                        evt.stop_propagation();
                                    },
                                    Icon { kind: IconKind::Archive, size: 11 }
                                }
                            }

                            if show_bottom_bar {
                                div { class: "slot-bottom-bar",
                                    if !s.owned {
                                        span { class: "slot-wishlist-pill", "Wishlist" }
                                    }
                                    if let Some(price_str) = price_label {
                                        span { class: "slot-price-pill tabular", "{price_str}" }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                button {
                    r#type: "button",
                    class: "slot-empty tcg-card-aspect",
                    title: "Pocket #{slot_index + 1} — drop a card or open catalog",
                    onclick: move |_| {
                        store.set_search_drawer_open(true);
                    },
                    div { class: "sleeve-pocket-sheen" }
                    span { class: "slot-empty-num", "{slot_index + 1}" }
                    div { class: "slot-empty-hover",
                        div { class: "slot-empty-plus",
                            Icon { kind: IconKind::Plus, size: 13 }
                        }
                        span { class: "slot-empty-label", "Drop or Add" }
                    }
                }
            }
        }
    }
}
