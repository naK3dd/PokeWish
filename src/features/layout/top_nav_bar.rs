use dioxus::prelude::*;

use crate::domain::{compute_binder_analytics, DragMode, SlotOwnershipFilter};
use crate::store::use_studio_store;
use crate::ui::{format_currency, Icon, IconKind, Kbd};

struct BinderSummary {
    id: String,
    title: String,
    cols: usize,
    rows: usize,
    page_count: usize,
    owned_count: usize,
    total_planned_slots: usize,
    completion_percent: u32,
}

#[component]
pub fn TopNavBar() -> Element {
    let mut store = use_studio_store();
    let mut switcher_open = use_signal(|| false);

    let (
        active_binder_id,
        active_binder_title,
        analytics,
        binder_summaries,
        search_drawer_open,
        drag_mode,
        ownership_filter,
        ghost_style,
        show_prices_on_cards,
        can_undo,
        can_redo,
    ) = {
        let state = store.state.read();
        let active = state.active_binder();
        let analytics = compute_binder_analytics(active);
        let summaries: Vec<BinderSummary> = state
            .binders
            .iter()
            .map(|b| {
                let stats = compute_binder_analytics(b);
                BinderSummary {
                    id: b.id.clone(),
                    title: b.title.clone(),
                    cols: b.cols,
                    rows: b.rows,
                    page_count: b.page_count,
                    owned_count: stats.owned_count,
                    total_planned_slots: stats.total_planned_slots,
                    completion_percent: stats.completion_percent,
                }
            })
            .collect();
        (
            active.id.clone(),
            active.title.clone(),
            analytics,
            summaries,
            state.search_drawer_open,
            state.drag_mode,
            state.ownership_filter,
            state.ghost_card_style,
            state.show_prices_on_cards,
            !state.past.is_empty(),
            !state.future.is_empty(),
        )
    };

    let catalog_btn_class = if search_drawer_open {
        "btn btn-active"
    } else {
        "btn btn-outline"
    };
    let price_btn_class = if show_prices_on_cards {
        "btn btn-emerald btn-icon"
    } else {
        "btn btn-outline btn-icon"
    };
    let mobile_missing_class = if ownership_filter == SlotOwnershipFilter::Missing {
        "btn btn-amber mobile-only"
    } else {
        "btn btn-outline mobile-only"
    };

    rsx! {
        header { class: "topnav",
            // Left region: Catalog drawer, Brand lockup, Binder switcher, Settings
            div { class: "topnav-region",
                button {
                    r#type: "button",
                    class: "{catalog_btn_class}",
                    title: "Toggle Card Catalog Drawer",
                    "aria-pressed": if search_drawer_open { "true" } else { "false" },
                    onclick: move |_| store.set_search_drawer_open(!search_drawer_open),
                    Icon { kind: IconKind::PanelLeft, size: 15 }
                    span { "Catalog" }
                }

                div { class: "separator-v hide-xl" }

                div { class: "brand-lockup",
                    div { class: "brand-mark",
                        Icon { kind: IconKind::Sparkles, size: 13 }
                    }
                    span { class: "brand-name", "PokéWish" }
                    span { class: "brand-slash", "/" }
                    span { class: "badge badge-mono", "Studio" }
                }

                div { class: "switcher-wrap",
                    button {
                        r#type: "button",
                        class: "switcher-trigger",
                        "aria-expanded": if switcher_open() { "true" } else { "false" },
                        "aria-haspopup": "menu",
                        title: "Switch active binder",
                        onclick: move |_| {
                            let next = !switcher_open();
                            switcher_open.set(next);
                        },
                        span { class: "switcher-title", "{active_binder_title}" }
                        Icon { kind: IconKind::ChevronDown, size: 14, class: "chevron-icon" }
                    }

                    if switcher_open() {
                        div {
                            class: "popover-backdrop",
                            onclick: move |_| switcher_open.set(false),
                        }
                        div {
                            class: "switcher-popover",
                            role: "menu",
                            div { class: "switcher-header",
                                span { "Your Binders" }
                                span { class: "badge badge-mono tabular", "{binder_summaries.len()}" }
                            }
                            div { class: "switcher-list",
                                for item in binder_summaries.iter() {
                                    {
                                        let is_active = item.id == active_binder_id;
                                        let item_id = item.id.clone();
                                        let item_class = if is_active {
                                            "switcher-item active"
                                        } else {
                                            "switcher-item"
                                        };
                                        let meta = format!(
                                            "{}×{} · {}p · {}/{}",
                                            item.cols,
                                            item.rows,
                                            item.page_count,
                                            item.owned_count,
                                            item.total_planned_slots
                                        );
                                        rsx! {
                                            button {
                                                key: "{item.id}",
                                                r#type: "button",
                                                class: "{item_class}",
                                                role: "menuitem",
                                                onclick: move |_| {
                                                    store.set_active_binder(&item_id);
                                                    switcher_open.set(false);
                                                },
                                                div { class: "switcher-item-body",
                                                    div { class: "switcher-item-name", "{item.title}" }
                                                    div { class: "switcher-item-meta tabular", "{meta}" }
                                                }
                                                span { class: "badge badge-emerald badge-mono tabular",
                                                    "{item.completion_percent}%"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: "switcher-footer",
                                button {
                                    r#type: "button",
                                    class: "btn btn-secondary btn-sm btn-block",
                                    onclick: move |_| {
                                        switcher_open.set(false);
                                        store.set_settings_modal_open(true);
                                    },
                                    Icon { kind: IconKind::Plus, size: 13 }
                                    span { "New or Configure Binder" }
                                }
                            }
                        }
                    }
                }

                button {
                    r#type: "button",
                    class: "btn btn-outline btn-icon",
                    title: "Binder Settings & New Binder",
                    "aria-label": "Binder Settings",
                    onclick: move |_| store.set_settings_modal_open(true),
                    Icon { kind: IconKind::Settings2, size: 15 }
                }
            }

            // Center region: Drag mode, Ownership filter, Ghost style, Price overlay, Undo/Redo
            div { class: "topnav-center",
                div {
                    class: "segmented",
                    title: "Drag Mode (Press M to toggle): Swap exchanges pockets, Shift ripples cards forward",
                    button {
                        r#type: "button",
                        class: if drag_mode == DragMode::Swap { "segmented-item active" } else { "segmented-item" },
                        title: "Swap mode (M): dropping exchanges two pockets",
                        onclick: move |_| store.set_drag_mode(DragMode::Swap),
                        Icon { kind: IconKind::ArrowLeftRight, size: 13 }
                        span { "Swap" }
                    }
                    button {
                        r#type: "button",
                        class: if drag_mode == DragMode::Shift { "segmented-item active" } else { "segmented-item" },
                        title: "Shift-Insert mode (M): dropping ripples cards forward",
                        onclick: move |_| store.set_drag_mode(DragMode::Shift),
                        Icon { kind: IconKind::ArrowRightToLine, size: 13 }
                        span { "Shift" }
                    }
                    div {
                        class: "segmented-kbd",
                        title: "Press M to toggle drag mode",
                        Kbd { label: "M".to_string() }
                    }
                }

                div { class: "segmented",
                    button {
                        r#type: "button",
                        class: if ownership_filter == SlotOwnershipFilter::All { "segmented-item active" } else { "segmented-item" },
                        onclick: move |_| store.set_ownership_filter(SlotOwnershipFilter::All),
                        "All"
                    }
                    button {
                        r#type: "button",
                        class: if ownership_filter == SlotOwnershipFilter::Missing { "segmented-item active-amber tabular" } else { "segmented-item tabular" },
                        onclick: move |_| store.set_ownership_filter(SlotOwnershipFilter::Missing),
                        "Missing ({analytics.missing_count})"
                    }
                    button {
                        r#type: "button",
                        class: if ownership_filter == SlotOwnershipFilter::Owned { "segmented-item active-emerald" } else { "segmented-item" },
                        onclick: move |_| store.set_ownership_filter(SlotOwnershipFilter::Owned),
                        "Owned"
                    }
                }

                button {
                    r#type: "button",
                    class: "btn btn-outline",
                    title: "Cycle how unowned wishlist cards appear in binder pockets",
                    onclick: move |_| store.cycle_ghost_card_style(),
                    Icon { kind: IconKind::Eye, size: 14 }
                    span { class: "hide-xl", "{ghost_style.label()}" }
                }

                button {
                    r#type: "button",
                    class: "{price_btn_class}",
                    title: if show_prices_on_cards { "Hide market prices on cards" } else { "Show market prices on cards" },
                    "aria-label": "Toggle card market prices",
                    "aria-pressed": if show_prices_on_cards { "true" } else { "false" },
                    onclick: move |_| store.toggle_show_prices_on_cards(),
                    Icon { kind: IconKind::DollarSign, size: 14 }
                }

                div { class: "separator-v" }

                div { class: "btn-group-tight",
                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-icon",
                        disabled: !can_undo,
                        title: "Undo (Ctrl+Z)",
                        "aria-label": "Undo",
                        onclick: move |_| store.undo(),
                        Icon { kind: IconKind::Undo2, size: 15 }
                    }
                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-icon",
                        disabled: !can_redo,
                        title: "Redo (Ctrl+Shift+Z)",
                        "aria-label": "Redo",
                        onclick: move |_| store.redo(),
                        Icon { kind: IconKind::Redo2, size: 15 }
                    }
                }
            }

            // Right region: Mobile missing filter & Buy Missing CTA
            div { class: "topnav-region",
                button {
                    r#type: "button",
                    class: "{mobile_missing_class}",
                    title: "Toggle Missing Cards Filter",
                    onclick: move |_| {
                        let next = if ownership_filter == SlotOwnershipFilter::Missing {
                            SlotOwnershipFilter::All
                        } else {
                            SlotOwnershipFilter::Missing
                        };
                        store.set_ownership_filter(next);
                    },
                    Icon { kind: IconKind::ListFilter, size: 14 }
                    span { class: "tabular", "{analytics.missing_count}" }
                }

                button {
                    r#type: "button",
                    class: "btn btn-primary",
                    title: "Open Wishlist & Mass-Buy Export Studio",
                    onclick: move |_| store.set_export_modal_open(true),
                    Icon { kind: IconKind::ShoppingCart, size: 14 }
                    span { class: "tabular",
                        if analytics.missing_count > 0 {
                            "Buy Missing ({analytics.missing_count})"
                        } else {
                            "Buy Missing"
                        }
                    }
                    if analytics.missing_value_usd > 0.0 {
                        span { class: "cta-price-pill tabular",
                            "{format_currency(Some(analytics.missing_value_usd), \"USD\")}"
                        }
                    }
                }
            }
        }
    }
}
