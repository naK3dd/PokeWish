use dioxus::prelude::*;

use crate::domain::{build_spreads, compute_page_stats, make_slot_key, Binder};
use crate::store::binder_store::use_studio_store;
use crate::ui::icons::{Icon, IconKind};
use crate::ui::primitives::CardImage;

#[component]
fn MiniPagePreview(binder: Binder, page_index: Option<usize>, slots_per_page: usize) -> Element {
    let Some(p_idx) = page_index else {
        return rsx! {
            div { class: "overview-mini-cover", "Cover" }
        };
    };

    let stats = compute_page_stats(&binder.slots, p_idx, slots_per_page);
    let grid_style = format!(
        "grid-template-columns: repeat({}, minmax(0, 1fr));",
        binder.cols
    );

    rsx! {
        div { class: "overview-mini-page",
            div {
                style: "display: flex; align-items: center; justify-content: space-between; gap: 4px; font-size: 10px; font-family: var(--font-mono); color: var(--muted-foreground);",
                span { class: "tabular", "P{p_idx + 1}" }
                span { class: "tabular", "{stats.owned}/{stats.filled}" }
            }
            div {
                class: "overview-mini-grid",
                style: "{grid_style}",
                for s in 0..slots_per_page {
                    {
                        let key = make_slot_key(p_idx, s);
                        if let Some(slot) = binder.slots.get(&key) {
                            let slot_cls = if slot.owned {
                                "overview-mini-slot tcg-card-aspect owned"
                            } else {
                                "overview-mini-slot tcg-card-aspect missing"
                            };
                            rsx! {
                                div {
                                    key: "{key}",
                                    class: "{slot_cls}",
                                    CardImage {
                                        src: slot.card.image_thumb.clone(),
                                        alt: slot.card.name.clone(),
                                        set_code: Some(slot.card.set_code.clone()),
                                        collector_number: Some(slot.card.collector_number.clone()),
                                    }
                                }
                            }
                        } else {
                            rsx! {
                                div {
                                    key: "{key}",
                                    class: "overview-mini-slot tcg-card-aspect",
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
pub fn PageOverviewModal() -> Element {
    let mut store = use_studio_store();

    let (binder, active_spread_index) = {
        let state = store.state.read();
        if !state.overview_modal_open {
            return rsx! {};
        }
        (state.active_binder().clone(), state.active_spread_index)
    };

    let spreads = build_spreads(binder.page_count, binder.first_page_single);
    let clamped_active = active_spread_index.min(spreads.len().saturating_sub(1));
    let slots_per_page = binder.cols * binder.rows;

    rsx! {
        div {
            class: "modal-backdrop",
            onclick: move |_| store.set_overview_modal_open(false),

            div {
                class: "modal-panel modal-xl",
                role: "dialog",
                "aria-modal": "true",
                "aria-label": "All Binder Spreads",
                onclick: move |evt| evt.stop_propagation(),

                header { class: "modal-header",
                    div {
                        h2 { class: "modal-title", "All Binder Spreads" }
                        p { class: "modal-subtitle tabular",
                            "{binder.title} · {binder.page_count} pages across {spreads.len()} spreads"
                        }
                    }

                    div { style: "display: flex; align-items: center; gap: 8px;",
                        button {
                            r#type: "button",
                            class: "btn btn-secondary btn-sm",
                            onclick: move |_| store.add_page_to_active_binder(None),
                            Icon { kind: IconKind::Plus, size: 13 }
                            "Add 2-Page Leaf"
                        }
                        button {
                            r#type: "button",
                            class: "btn btn-ghost btn-icon-sm",
                            title: "Close",
                            "aria-label": "Close spreads overview",
                            onclick: move |_| store.set_overview_modal_open(false),
                            Icon { kind: IconKind::X, size: 15 }
                        }
                    }
                }

                div { class: "modal-body",
                    div { class: "overview-grid",
                        for spread in spreads.iter() {
                            {
                                let spread_idx = spread.spread_index;
                                let is_active = spread_idx == clamped_active;
                                let card_class = if is_active {
                                    "overview-spread-card active"
                                } else {
                                    "overview-spread-card"
                                };
                                let left_page = spread.left_page;
                                let right_page = spread.right_page;

                                rsx! {
                                    button {
                                        r#type: "button",
                                        key: "{spread_idx}",
                                        class: "{card_class}",
                                        onclick: move |_| {
                                            store.set_active_spread_index(spread_idx);
                                            store.set_overview_modal_open(false);
                                        },

                                        div {
                                            style: "display: flex; align-items: center; justify-content: space-between; gap: 8px; width: 100%;",
                                            span {
                                                class: "tabular",
                                                style: "font-size: 12px; font-weight: 600; color: var(--foreground);",
                                                "Spread {spread_idx + 1}"
                                            }
                                            if is_active {
                                                span { class: "badge badge-emerald", "Active" }
                                            }
                                        }

                                        div { class: "overview-mini-pair",
                                            MiniPagePreview {
                                                binder: binder.clone(),
                                                page_index: left_page,
                                                slots_per_page,
                                            }
                                            MiniPagePreview {
                                                binder: binder.clone(),
                                                page_index: right_page,
                                                slots_per_page,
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
}
