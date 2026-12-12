use dioxus::prelude::*;

use crate::domain::{
    compute_page_stats, make_slot_key, Binder, GhostCardStyle, SlotOwnershipFilter,
};
use crate::features::binder::binder_slot::BinderSlotCard;
use crate::store::binder_store::use_studio_store;
use crate::ui::icons::{Icon, IconKind};
use crate::ui::primitives::format_currency;

#[component]
pub fn BinderPageView(
    binder: Binder,
    page_index: usize,
    side: &'static str,
    selected_keys: Vec<String>,
    ownership_filter: SlotOwnershipFilter,
    ghost_card_style: GhostCardStyle,
    show_prices: bool,
) -> Element {
    let mut store = use_studio_store();

    let slots_per_page = binder.cols * binder.rows;
    let stats = compute_page_stats(&binder.slots, page_index, slots_per_page);
    let all_filled_owned = stats.filled > 0 && stats.owned == stats.filled;
    let target_owned_toggle = !all_filled_owned;

    let page_class = if side == "left" {
        "binder-page binder-page-left"
    } else {
        "binder-page binder-page-right"
    };

    let mark_page_title = if all_filled_owned {
        "Mark entire page as wishlist"
    } else {
        "Mark entire page as owned"
    };
    let insert_page_title = format!("Insert blank page after Page {}", page_index + 1);
    let delete_page_title = format!("Delete Page {} (cards move to Staging Tray)", page_index + 1);
    let grid_style = format!("grid-template-columns: repeat({}, minmax(0, 1fr));", binder.cols);

    rsx! {
        section { class: "{page_class}",
            header { class: "page-header",
                div { class: "page-header-left",
                    span { class: "page-title-text", "Page {page_index + 1}" }
                    span { class: "page-stat-pill tabular", "{stats.owned}/{stats.filled} owned" }
                    if stats.value_usd > 0.0 {
                        span { class: "page-stat-pill tabular", "{format_currency(Some(stats.value_usd), \"USD\")}" }
                    }
                }

                div { class: "page-header-actions",
                    if stats.filled > 0 {
                        button {
                            r#type: "button",
                            class: "page-action-btn",
                            title: "{mark_page_title}",
                            "aria-label": "{mark_page_title}",
                            onclick: move |_| {
                                store.mark_page_owned(page_index, target_owned_toggle);
                            },
                            Icon { kind: IconKind::CheckCheck, size: 13 }
                        }
                    }

                    button {
                        r#type: "button",
                        class: "page-action-btn",
                        title: "{insert_page_title}",
                        "aria-label": "{insert_page_title}",
                        onclick: move |_| {
                            store.add_page_to_active_binder(Some(page_index + 1));
                        },
                        Icon { kind: IconKind::FilePlus2, size: 13 }
                    }

                    if binder.page_count > 1 {
                        button {
                            r#type: "button",
                            class: "page-action-btn danger",
                            title: "{delete_page_title}",
                            "aria-label": "{delete_page_title}",
                            onclick: move |_| {
                                store.remove_page_from_active_binder(page_index);
                            },
                            Icon { kind: IconKind::Trash2, size: 13 }
                        }
                    }
                }
            }

            div {
                class: "pocket-grid",
                style: "{grid_style}",
                for slot_index in 0..slots_per_page {
                    {
                        let slot_key = make_slot_key(page_index, slot_index);
                        let slot = binder.slots.get(&slot_key).cloned();
                        let is_selected = selected_keys.iter().any(|k| k == &slot_key);
                        rsx! {
                            BinderSlotCard {
                                key: "{slot_key}",
                                page_index,
                                slot_index,
                                slot,
                                is_selected,
                                ownership_filter,
                                ghost_card_style,
                                show_prices,
                            }
                        }
                    }
                }
            }
        }
    }
}
