use dioxus::prelude::*;

use crate::domain::{build_spreads, compute_binder_analytics, BinderSpread};
use crate::features::binder::binder_page::BinderPageView;
use crate::features::dnd::use_drag_context;
use crate::services::storage::sleep_ms;
use crate::store::binder_store::use_studio_store;
use crate::ui::icons::{Icon, IconKind};
use crate::ui::primitives::{format_currency, Kbd};
use crate::ui::themes::get_binder_theme;

#[component]
fn EdgeTurnZone(
    side: &'static str,
    delta: isize,
    visible: bool,
    disabled: bool,
) -> Element {
    let mut store = use_studio_store();
    let drag = use_drag_context();
    let mut hover_epoch = use_signal(|| 0u64);

    let is_over = visible && !disabled && drag.over_edge.read().as_deref() == Some(side);

    use_effect(move || {
        let active_over = drag.is_dragging() && drag.over_edge.read().as_deref() == Some(side);
        let next_epoch = *hover_epoch.peek() + 1;
        hover_epoch.set(next_epoch);

        if active_over {
            spawn(async move {
                sleep_ms(520).await;
                if *hover_epoch.peek() == next_epoch
                    && drag.is_dragging()
                    && drag.over_edge.read().as_deref() == Some(side)
                {
                    store.step_spread(delta);
                }
            });
        }
    });

    if !visible || disabled {
        return rsx! {};
    }

    let zone_class = if is_over {
        format!("edge-turn-zone {side} is-over")
    } else {
        format!("edge-turn-zone {side}")
    };

    let icon_kind = if side == "left" {
        IconKind::ChevronLeft
    } else {
        IconKind::ChevronRight
    };
    let label = if side == "left" {
        "Prev Spread"
    } else {
        "Next Spread"
    };

    rsx! {
        div {
            class: "{zone_class}",
            "data-drop-edge": "{side}",
            Icon { kind: icon_kind, size: 18 }
            span { class: "edge-turn-label", "{label}" }
        }
    }
}

#[component]
pub fn BinderSpreadView() -> Element {
    let mut store = use_studio_store();
    let drag = use_drag_context();

    let (
        binder,
        active_spread_index,
        selected_keys,
        ownership_filter,
        ghost_card_style,
        show_prices,
    ) = {
        let state = store.state.read();
        (
            state.active_binder().clone(),
            state.active_spread_index,
            state.selected_slot_keys.clone(),
            state.ownership_filter,
            state.ghost_card_style,
            state.show_prices_on_cards,
        )
    };

    let spreads = build_spreads(binder.page_count, binder.first_page_single);
    let clamped_spread_idx = active_spread_index.min(spreads.len().saturating_sub(1));
    let current_spread = spreads.get(clamped_spread_idx).copied().unwrap_or(BinderSpread {
        spread_index: 0,
        left_page: None,
        right_page: Some(0),
    });

    let analytics = compute_binder_analytics(&binder);
    let theme = get_binder_theme(binder.theme);
    let per_page = binder.cols * binder.rows;
    let is_dragging = drag.is_dragging();

    let shell_width_class = if binder.cols <= 2 {
        "binder-shell-sm"
    } else if binder.cols == 3 {
        "binder-shell-md"
    } else {
        "binder-shell-lg"
    };

    let spread_title = match (current_spread.left_page, current_spread.right_page) {
        (Some(l), Some(r)) => format!("Pages {} – {}", l + 1, r + 1),
        (None, Some(r)) => format!("Page {} (Inside Cover)", r + 1),
        (Some(l), None) => format!("Page {} (Back Cover)", l + 1),
        (None, None) => "Empty Binder".to_string(),
    };

    let prev_disabled = clamped_spread_idx == 0;
    let next_disabled = clamped_spread_idx + 1 >= spreads.len();

    let cover_description = if binder.description.trim().is_empty() {
        "Curate your collector folio, track missing cards, and stage pulls across spreads."
    } else {
        binder.description.as_str()
    };

    rsx! {
        div { class: "spread-workspace",
            EdgeTurnZone {
                side: "left",
                delta: -1,
                visible: is_dragging,
                disabled: prev_disabled,
            }
            EdgeTurnZone {
                side: "right",
                delta: 1,
                visible: is_dragging,
                disabled: next_disabled,
            }

            // Top Spread Sub-Header
            div { class: "spread-subheader {shell_width_class}",
                div { class: "spread-subheader-left",
                    span { class: "spread-label", "{spread_title}" }
                    span { class: "spread-pages-total", "/ {binder.page_count} pages" }
                    span { class: "badge badge-mono", "{binder.cols}×{binder.rows} ({per_page}-pocket)" }
                }

                div { class: "spread-subheader-right",
                    div { class: "progress-inline",
                        div { class: "progress-track",
                            div {
                                class: "progress-fill",
                                style: "width: {analytics.completion_percent}%;",
                            }
                        }
                        span { class: "tabular", "{analytics.owned_count}/{analytics.total_planned_slots}" }
                        if analytics.total_binder_value_usd > 0.0 {
                            span {
                                class: "tabular",
                                style: "color: var(--emerald-text); font-weight: 600;",
                                "{format_currency(Some(analytics.total_binder_value_usd), \"USD\")}"
                            }
                        }
                    }

                    button {
                        r#type: "button",
                        class: "btn btn-outline btn-sm",
                        onclick: move |_| store.set_overview_modal_open(true),
                        Icon { kind: IconKind::Layers, size: 13 }
                        "All Spreads"
                    }

                    button {
                        r#type: "button",
                        class: "btn btn-secondary btn-sm",
                        onclick: move |_| store.add_page_to_active_binder(None),
                        Icon { kind: IconKind::Plus, size: 13 }
                        "Add Leaf"
                    }
                }
            }

            // Physical Double-Page Binder Shell
            div { class: "binder-shell {shell_width_class} {theme.css_class}",
                // Left Page or Inside Front Cover Plate
                if let Some(left_page_index) = current_spread.left_page {
                    BinderPageView {
                        binder: binder.clone(),
                        page_index: left_page_index,
                        side: "left",
                        selected_keys: selected_keys.clone(),
                        ownership_filter,
                        ghost_card_style,
                        show_prices,
                    }
                } else {
                    div { class: "cover-plate cover-plate-left",
                        div {
                            span { class: "badge badge-mono",
                                Icon { kind: IconKind::Sparkles, size: 11 }
                                "Collector Edition · {theme.name}"
                            }
                            h2 { class: "cover-title", "{binder.title}" }
                            p { class: "cover-desc cover-muted", "{cover_description}" }
                        }

                        div { class: "cover-kpis",
                            div { class: "cover-kpi",
                                div { class: "cover-kpi-label", "Collection Progress" }
                                div { class: "cover-kpi-value tabular", "{analytics.completion_percent}%" }
                                div { class: "cover-kpi-sub",
                                    "{analytics.owned_count} of {analytics.total_planned_slots} planned owned"
                                }
                            }
                            div { class: "cover-kpi",
                                div { class: "cover-kpi-label", "Missing Wishlist Est." }
                                div { class: "cover-kpi-value tabular",
                                    "{format_currency(Some(analytics.missing_value_usd), \"USD\")}"
                                }
                                div { class: "cover-kpi-sub",
                                    "{analytics.missing_count} missing slots"
                                }
                            }
                        }

                        div { class: "cover-tips",
                            div { style: "display: flex; align-items: center; gap: 6px; flex-wrap: wrap;",
                                span { "Press" }
                                Kbd { label: "M".to_string() }
                                span { "to switch Swap / Shift-Insert drag mode" }
                            }
                            div { style: "display: flex; align-items: center; gap: 6px; flex-wrap: wrap;",
                                span { "Press" }
                                Kbd { label: "←".to_string() }
                                Kbd { label: "→".to_string() }
                                span { "to flip spreads · Double-click any card to inspect" }
                            }
                        }
                    }
                }

                // Center Spine with 3 Metallic Rings
                div { class: "binder-spine binder-spine-col",
                    div { class: "binder-ring" }
                    div { class: "binder-ring" }
                    div { class: "binder-ring" }
                }

                // Right Page or Inside Back Cover Plate
                if let Some(right_page_index) = current_spread.right_page {
                    BinderPageView {
                        binder: binder.clone(),
                        page_index: right_page_index,
                        side: "right",
                        selected_keys: selected_keys.clone(),
                        ownership_filter,
                        ghost_card_style,
                        show_prices,
                    }
                } else {
                    div { class: "cover-plate cover-plate-right",
                        div {
                            style: "display: flex; flex-direction: column; align-items: center; gap: 10px;",
                            Icon { kind: IconKind::BookOpen, size: 28 }
                            div {
                                style: "font-size: 15px; font-weight: 600; letter-spacing: -0.015em;",
                                "Inside Back Cover"
                            }
                            p {
                                class: "cover-desc cover-muted",
                                style: "font-size: 12px;",
                                "End of folio — add a fresh double-sided sheet to expand this binder."
                            }
                            button {
                                r#type: "button",
                                class: "btn btn-primary btn-sm",
                                onclick: move |_| store.add_page_to_active_binder(None),
                                Icon { kind: IconKind::Plus, size: 13 }
                                "Add Another Leaf"
                            }
                        }
                    }
                }
            }

            // Bottom Spread Pagination Bar
            nav { class: "spread-pagination", "aria-label": "Binder spreads",
                button {
                    r#type: "button",
                    class: "btn btn-outline btn-sm",
                    disabled: prev_disabled,
                    onclick: move |_| store.step_spread(-1),
                    Icon { kind: IconKind::ChevronLeft, size: 13 }
                    "Prev"
                }

                for sp in spreads.iter() {
                    {
                        let idx = sp.spread_index;
                        let is_active = idx == clamped_spread_idx;
                        let pill_class = if is_active {
                            "spread-pill active"
                        } else {
                            "spread-pill"
                        };
                        let pill_label = match (sp.left_page, sp.right_page) {
                            (Some(l), Some(r)) => format!("{}–{}", l + 1, r + 1),
                            (None, Some(r)) => format!("{}", r + 1),
                            (Some(l), None) => format!("{}", l + 1),
                            (None, None) => format!("{}", idx + 1),
                        };

                        rsx! {
                            button {
                                r#type: "button",
                                key: "{idx}",
                                class: "{pill_class}",
                                onclick: move |_| store.set_active_spread_index(idx),
                                "{pill_label}"
                            }
                        }
                    }
                }

                button {
                    r#type: "button",
                    class: "btn btn-outline btn-sm",
                    disabled: next_disabled,
                    onclick: move |_| store.step_spread(1),
                    "Next"
                    Icon { kind: IconKind::ChevronRight, size: 13 }
                }
            }
        }
    }
}
