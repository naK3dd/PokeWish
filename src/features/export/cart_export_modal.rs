use chrono::Utc;
use dioxus::prelude::*;

use crate::config::app_env;
use crate::domain::{compute_binder_analytics, CardLanguage, FoilPattern};
use crate::services::marketplace::{
    build_cardmarket_wants_text, build_ebay_buy_it_now_url, build_ebay_search_url,
    build_ebay_sold_comps_url, build_missing_cards_csv, build_tcgplayer_mass_entry_batches,
    build_tcgplayer_single_card_url, TcgplayerExportOptions,
};
use crate::services::storage::{
    copy_to_clipboard, download_text_file, open_external_url, sleep_ms,
};
use crate::store::{use_studio_store, ToastTone};
use crate::ui::{format_currency, slugify_title, CardImage, Icon, IconKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExportTab {
    Tcgplayer,
    Ebay,
    Cardmarket,
    Backup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EbayFilter {
    All,
    Specialty,
}

#[component]
pub fn CartExportModal() -> Element {
    let mut store = use_studio_store();

    let mut active_tab = use_signal(|| ExportTab::Tcgplayer);
    let mut ebay_filter = use_signal(|| EbayFilter::All);
    let mut affiliate_url = use_signal(|| app_env().tcgplayer_affiliate_base_url.clone());
    let mut affiliate_open =
        use_signal(|| !app_env().tcgplayer_affiliate_base_url.trim().is_empty());
    let mut opened_batches = use_signal(Vec::<usize>::new);
    let mut copied_batch = use_signal(|| Option::<usize>::None);
    let mut copied_batch_seq = use_signal(|| 0u64);
    let mut copied_wants = use_signal(|| false);
    let mut copied_wants_seq = use_signal(|| 0u64);
    let mut backup_text = use_signal(String::new);
    let mut import_status = use_signal(|| Option::<Result<usize, String>>::None);

    let snapshot = {
        let state = store.state.read();
        if state.export_modal_open {
            Some((state.active_binder().clone(), state.binders.len()))
        } else {
            None
        }
    };

    let Some((binder, binder_count)) = snapshot else {
        return rsx! {};
    };

    let analytics = compute_binder_analytics(&binder);
    let trimmed_affiliate = affiliate_url.read().trim().to_string();
    let affiliate_opt = if trimmed_affiliate.is_empty() {
        None
    } else {
        Some(trimmed_affiliate)
    };
    let affiliate_active = affiliate_opt.is_some();

    let affiliate_opt_ref = affiliate_opt.clone();

    let batches = build_tcgplayer_mass_entry_batches(
        &analytics.missing_line_items,
        &TcgplayerExportOptions {
            batch_size: Some(app_env().default_batch_size),
            impact_affiliate_base_url: affiliate_opt,
        },
    );

    let missing_unique = analytics.missing_line_items.len();
    let exact_id_items = analytics
        .missing_line_items
        .iter()
        .filter(|item| item.card.tcgplayer_product_id.is_some_and(|id| id > 0))
        .count();
    let exact_match_rate: u32 = if missing_unique == 0 {
        100
    } else {
        ((exact_id_items as f64 / missing_unique as f64) * 100.0).round() as u32
    };

    let mut batch_ranges: Vec<(usize, usize)> = Vec::with_capacity(batches.len());
    let mut running_offset = 0usize;
    for batch in &batches {
        let start = running_offset + 1;
        let end = running_offset + batch.item_count;
        batch_ranges.push((start, end));
        running_offset = end;
    }

    let wants_text = build_cardmarket_wants_text(&analytics.missing_line_items);
    let csv_text = build_missing_cards_csv(&analytics.missing_line_items);
    let csv_filename = format!("{}-missing-cards.csv", slugify_title(&binder.title));

    let current_tab = active_tab();
    let current_ebay_filter = ebay_filter();
    let ebay_items: Vec<_> = analytics
        .missing_line_items
        .iter()
        .filter(|item| match current_ebay_filter {
            EbayFilter::All => true,
            EbayFilter::Specialty => {
                item.card.language != CardLanguage::En
                    || matches!(
                        item.card.foil_pattern,
                        FoilPattern::Masterball | FoilPattern::Pokeball
                    )
                    || item.card.tcgplayer_product_id.is_none()
            }
        })
        .cloned()
        .collect();

    rsx! {
        div {
            class: "modal-backdrop",
            onclick: move |_| store.set_export_modal_open(false),

            div {
                class: "modal-panel modal-xl",
                role: "dialog",
                "aria-modal": "true",
                "aria-label": "Checkout & Export Studio",
                onclick: move |evt| evt.stop_propagation(),

                // Header
                div { class: "modal-header",
                    div { style: "min-width: 0; flex: 1;",
                        h2 {
                            class: "modal-title",
                            style: "margin: 0;",
                            "Checkout & Export Studio"
                        }
                        div { class: "modal-subtitle tabular",
                            "{binder.title} · {analytics.missing_count} missing of {analytics.total_planned_slots} planned pockets ({analytics.completion_percent}% complete)"
                        }
                    }

                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-icon-sm",
                        title: "Close export studio (Esc)",
                        "aria-label": "Close export studio",
                        onclick: move |_| store.set_export_modal_open(false),
                        Icon { kind: IconKind::X, size: 16 }
                    }
                }

                // Tabs Bar
                div { class: "modal-tabs", role: "tablist",
                    button {
                        r#type: "button",
                        role: "tab",
                        "aria-selected": if current_tab == ExportTab::Tcgplayer { "true" } else { "false" },
                        class: if current_tab == ExportTab::Tcgplayer { "modal-tab active" } else { "modal-tab" },
                        onclick: move |_| active_tab.set(ExportTab::Tcgplayer),
                        Icon { kind: IconKind::ShoppingCart, size: 14 }
                        span { "TCGplayer Cart" }
                        if !batches.is_empty() {
                            span { class: "badge badge-mono tabular", "{batches.len()}" }
                        }
                    }

                    button {
                        r#type: "button",
                        role: "tab",
                        "aria-selected": if current_tab == ExportTab::Ebay { "true" } else { "false" },
                        class: if current_tab == ExportTab::Ebay { "modal-tab active" } else { "modal-tab" },
                        onclick: move |_| active_tab.set(ExportTab::Ebay),
                        Icon { kind: IconKind::Globe, size: 14 }
                        span { "eBay Listings" }
                        if missing_unique > 0 {
                            span { class: "badge badge-mono tabular", "{missing_unique}" }
                        }
                    }

                    button {
                        r#type: "button",
                        role: "tab",
                        "aria-selected": if current_tab == ExportTab::Cardmarket { "true" } else { "false" },
                        class: if current_tab == ExportTab::Cardmarket { "modal-tab active" } else { "modal-tab" },
                        onclick: move |_| active_tab.set(ExportTab::Cardmarket),
                        Icon { kind: IconKind::FileSpreadsheet, size: 14 }
                        span { "Cardmarket & CSV" }
                    }

                    button {
                        r#type: "button",
                        role: "tab",
                        "aria-selected": if current_tab == ExportTab::Backup { "true" } else { "false" },
                        class: if current_tab == ExportTab::Backup { "modal-tab active" } else { "modal-tab" },
                        onclick: move |_| active_tab.set(ExportTab::Backup),
                        Icon { kind: IconKind::Database, size: 14 }
                        span { "Backup & Restore" }
                    }
                }

                // Modal Body
                div { class: "modal-body",
                    match current_tab {
                        ExportTab::Tcgplayer => rsx! {
                            // 4-Card KPI Strip
                            div { class: "kpi-grid-4",
                                div { class: "kpi-card",
                                    div { class: "kpi-label", "Missing Unique" }
                                    div { class: "kpi-value tabular", "{missing_unique}" }
                                }
                                div { class: "kpi-card",
                                    div { class: "kpi-label", "Total Qty" }
                                    div { class: "kpi-value tabular", "{analytics.missing_count}" }
                                }
                                div { class: "kpi-card",
                                    div { class: "kpi-label", "Est. USD Total" }
                                    div {
                                        class: "kpi-value tabular",
                                        style: "color: var(--emerald-text);",
                                        "{format_currency(Some(analytics.missing_value_usd), \"USD\")}"
                                    }
                                }
                                div { class: "kpi-card",
                                    div { class: "kpi-label", "Exact ID Match Rate" }
                                    div {
                                        class: "kpi-value tabular",
                                        style: "display: flex; align-items: baseline; gap: 6px; flex-wrap: wrap;",
                                        span { "{exact_match_rate}%" }
                                        span {
                                            style: "font-size: 11.5px; font-weight: 500; color: var(--muted-foreground);",
                                            "({exact_id_items}/{missing_unique})"
                                        }
                                    }
                                }
                            }

                            // Collapsible Impact.com Affiliate Tracking URL Panel
                            div { class: "affiliate-box",
                                button {
                                    r#type: "button",
                                    class: "affiliate-toggle",
                                    "aria-expanded": if affiliate_open() { "true" } else { "false" },
                                    onclick: move |_| {
                                        let next = !*affiliate_open.read();
                                        affiliate_open.set(next);
                                    },
                                    div {
                                        style: "display: flex; align-items: center; gap: 8px;",
                                        Icon { kind: IconKind::Tag, size: 14 }
                                        span { "Impact.com Affiliate Tracking URL" }
                                        if affiliate_active {
                                            span { class: "badge badge-emerald", "Active" }
                                        }
                                    }
                                    if affiliate_open() {
                                        Icon { kind: IconKind::ChevronUp, size: 14 }
                                    } else {
                                        Icon { kind: IconKind::ChevronDown, size: 14 }
                                    }
                                }

                                if affiliate_open() {
                                    div {
                                        style: "padding: 10px 12px 12px; border-top: 1px solid var(--border-subtle);",
                                        input {
                                            r#type: "url",
                                            class: "input font-mono",
                                            style: "font-size: 12px;",
                                            placeholder: "https://partner.tcgplayer.com/c/12345/1830156/21018",
                                            value: "{affiliate_url}",
                                            oninput: move |evt| affiliate_url.set(evt.value()),
                                        }
                                        div { class: "field-hint",
                                            "Optional partner redirect prefix. Mass Entry checkout URLs automatically append ?u= or &u= when set."
                                        }
                                    }
                                }
                            }

                            // Batch Cards or 100% Complete Banner
                            if batches.is_empty() {
                                div { class: "alert-banner emerald",
                                    Icon { kind: IconKind::CheckCircle2, size: 18 }
                                    div {
                                        div {
                                            style: "font-weight: 600; color: var(--emerald-text);",
                                            "Binder 100% Complete"
                                        }
                                        div {
                                            style: "margin-top: 2px; opacity: 0.9;",
                                            "Every planned pocket in \"{binder.title}\" is marked owned. Nothing left to order on TCGplayer."
                                        }
                                    }
                                }
                            } else {
                                div {
                                    style: "display: flex; flex-direction: column; gap: 10px;",
                                    for (idx, batch) in batches.iter().enumerate() {
                                        {
                                            let (start, end) = batch_ranges[idx];
                                            let batch_idx = batch.batch_index;
                                            let is_opened = opened_batches.read().contains(&batch_idx);
                                            let is_copied = copied_batch() == Some(batch_idx);
                                            let est_usd = format_currency(Some(batch.estimated_usd), "USD");
                                            let fallback_suffix = if batch.text_fallback_count > 0 {
                                                format!(", {} text match", batch.text_fallback_count)
                                            } else {
                                                String::new()
                                            };
                                            let plain_text = batch.plain_text_lines.join("\n");
                                            let affiliate_batch_url = batch.affiliate_url.clone();
                                            let batch_num = idx + 1;

                                            rsx! {
                                                div {
                                                    key: "batch-{batch_idx}",
                                                    class: if is_opened { "batch-card opened" } else { "batch-card" },
                                                    div { style: "display: flex; flex-direction: column; gap: 5px; min-width: 0;",
                                                        div { class: "batch-header",
                                                            span {
                                                                class: "tabular",
                                                                style: "font-size: 13.5px; font-weight: 600; color: var(--foreground);",
                                                                "Batch {batch_num} (Cards {start}–{end})"
                                                            }
                                                            span { class: "badge", "{batch.product_line}" }
                                                            if is_opened {
                                                                span { class: "badge badge-emerald",
                                                                    Icon { kind: IconKind::Check, size: 11 }
                                                                    "Opened"
                                                                }
                                                            }
                                                        }
                                                        div {
                                                            class: "font-mono tabular",
                                                            style: "font-size: 11.5px; color: var(--muted-foreground);",
                                                            "{batch.item_count} unique · {batch.total_quantity} qty · {est_usd} · {batch.exact_id_count} exact ID{fallback_suffix}"
                                                        }
                                                    }

                                                    div { class: "batch-actions",
                                                        button {
                                                            r#type: "button",
                                                            class: if is_copied { "btn btn-emerald btn-sm btn-copy-fixed" } else { "btn btn-secondary btn-sm btn-copy-fixed" },
                                                            onclick: move |_| {
                                                                let text_to_copy = plain_text.clone();
                                                                let next_seq = *copied_batch_seq.read() + 1;
                                                                copied_batch_seq.set(next_seq);
                                                                spawn(async move {
                                                                    let ok = copy_to_clipboard(&text_to_copy).await;
                                                                    if ok {
                                                                        copied_batch.set(Some(batch_idx));
                                                                        store.show_toast(
                                                                            format!("Copied Batch {batch_num} card list"),
                                                                            ToastTone::Success,
                                                                        );
                                                                        sleep_ms(1800).await;
                                                                        if *copied_batch_seq.read() == next_seq {
                                                                            copied_batch.set(None);
                                                                        }
                                                                    } else {
                                                                        store.show_toast(
                                                                            "Clipboard copy unavailable in this browser",
                                                                            ToastTone::Warning,
                                                                        );
                                                                    }
                                                                });
                                                            },
                                                            if is_copied {
                                                                Icon { kind: IconKind::Check, size: 13 }
                                                                span { "Copied" }
                                                            } else {
                                                                Icon { kind: IconKind::Copy, size: 13 }
                                                                span { "Copy Batch Text" }
                                                            }
                                                        }

                                                        button {
                                                            r#type: "button",
                                                            class: "btn btn-primary btn-sm",
                                                            onclick: move |_| {
                                                                open_external_url(&affiliate_batch_url);
                                                                if !opened_batches.read().contains(&batch_idx) {
                                                                    opened_batches.write().push(batch_idx);
                                                                }
                                                                store.show_toast(
                                                                    format!("Opened Batch {batch_num} in default browser"),
                                                                    ToastTone::Success,
                                                                );
                                                            },
                                                            Icon { kind: IconKind::ExternalLink, size: 13 }
                                                            span { "Open in TCGplayer Mass Entry" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                // Single-Card Direct Purchase List (TCGplayer + eBay)
                                div { class: "data-table-wrap",
                                    div { class: "export-section-header",
                                        div {
                                            style: "display: flex; align-items: center; gap: 8px;",
                                            span {
                                                style: "font-size: 12.5px; font-weight: 600; color: var(--foreground);",
                                                "Buy Single Cards Individually"
                                            }
                                            span { class: "badge badge-mono tabular",
                                                "{analytics.missing_line_items.len()} cards"
                                            }
                                        }
                                        span {
                                            style: "font-size: 11.5px; color: var(--muted-foreground);",
                                            "Opens directly in your default web browser"
                                        }
                                    }

                                    div { class: "table-scroll-box",
                                        table { class: "data-table",
                                            thead {
                                                tr {
                                                    th { "Card" }
                                                    th { "Variant" }
                                                    th { style: "text-align: right;", "Qty" }
                                                    th { style: "text-align: right;", "Est. USD" }
                                                    th { style: "text-align: right;", "Buy Single" }
                                                }
                                            }
                                            tbody {
                                                for item in analytics.missing_line_items.iter() {
                                                    {
                                                        let tcg_single_url = build_tcgplayer_single_card_url(
                                                            item,
                                                            affiliate_opt_ref.as_deref(),
                                                        );
                                                        let ebay_single_url = build_ebay_buy_it_now_url(item);
                                                        let has_exact_id = item.card.tcgplayer_product_id.is_some_and(|id| id > 0);
                                                        let thumb_src = if !item.card.image_thumb.is_empty() {
                                                            item.card.image_thumb.clone()
                                                        } else {
                                                            item.card.image_large.clone()
                                                        };
                                                        rsx! {
                                                            tr { key: "single-{item.variant_id}",
                                                                td {
                                                                    div { class: "table-card-cell",
                                                                        div { class: "tcg-card-aspect table-thumb",
                                                                            CardImage {
                                                                                src: thumb_src,
                                                                                alt: item.card.name.clone(),
                                                                                set_code: Some(item.card.set_code.clone()),
                                                                                collector_number: Some(item.card.collector_number.clone()),
                                                                            }
                                                                        }
                                                                        div { style: "min-width: 0;",
                                                                            div {
                                                                                style: "display: flex; align-items: center; gap: 5px; flex-wrap: wrap;",
                                                                                span {
                                                                                    style: "font-weight: 600; color: var(--foreground);",
                                                                                    "{item.card.name}"
                                                                                }
                                                                                if item.card.language != CardLanguage::En {
                                                                                    span { class: "badge badge-mono badge-amber",
                                                                                        "{item.card.language.as_upper()}"
                                                                                    }
                                                                                }
                                                                            }
                                                                            div {
                                                                                class: "font-mono",
                                                                                style: "font-size: 11px; color: var(--muted-foreground);",
                                                                                "{item.card.set_code} #{item.card.collector_number}"
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                td {
                                                                    span { class: "badge", "{item.card.variant_label}" }
                                                                }
                                                                td { class: "font-mono tabular cell-num",
                                                                    "{item.quantity}"
                                                                }
                                                                td { class: "font-mono tabular cell-price",
                                                                    "{format_currency(item.estimated_total_usd, \"USD\")}"
                                                                }
                                                                td { style: "text-align: right; white-space: nowrap;",
                                                                    div {
                                                                        style: "display: inline-flex; align-items: center; gap: 6px;",
                                                                        button {
                                                                            r#type: "button",
                                                                            class: "btn btn-secondary btn-xs",
                                                                            title: if has_exact_id {
                                                                                "Open exact TCGplayer product page in default browser"
                                                                            } else {
                                                                                "Search this card on TCGplayer in default browser"
                                                                            },
                                                                            onclick: move |_| open_external_url(&tcg_single_url),
                                                                            Icon { kind: IconKind::ExternalLink, size: 11 }
                                                                            span { "TCGplayer" }
                                                                        }
                                                                        button {
                                                                            r#type: "button",
                                                                            class: "btn btn-outline btn-xs",
                                                                            title: "Check eBay Buy It Now listings in default browser",
                                                                            onclick: move |_| open_external_url(&ebay_single_url),
                                                                            Icon { kind: IconKind::ExternalLink, size: 11 }
                                                                            span { "eBay" }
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

                            // Pro Checkout Tip Banner
                            div { class: "alert-banner",
                                Icon { kind: IconKind::Info, size: 16 }
                                div {
                                    strong { style: "color: var(--foreground);", "Pro Checkout Tip: " }
                                    "Use Mass Entry batches above to bulk-buy all missing cards at once and run TCGplayer's Cart Optimizer, or click TCGplayer / eBay on any row to inspect and buy a single card directly in your default browser."
                                }
                            }
                        },

                        ExportTab::Ebay => rsx! {
                            // eBay Controls Bar
                            div {
                                style: "display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 10px;",
                                div { class: "segmented", role: "group", "aria-label": "Filter eBay listings",
                                    button {
                                        r#type: "button",
                                        class: if current_ebay_filter == EbayFilter::All { "segmented-item active tabular" } else { "segmented-item tabular" },
                                        onclick: move |_| ebay_filter.set(EbayFilter::All),
                                        "All Missing ({missing_unique})"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if current_ebay_filter == EbayFilter::Specialty { "segmented-item active-amber" } else { "segmented-item" },
                                        onclick: move |_| ebay_filter.set(EbayFilter::Specialty),
                                        "Non-EN, Master Ball & Unmapped"
                                    }
                                }

                                if !ebay_items.is_empty() {
                                    button {
                                        r#type: "button",
                                        class: "btn btn-primary btn-sm",
                                        onclick: {
                                            let top_urls: Vec<String> = ebay_items
                                                .iter()
                                                .take(5)
                                                .map(build_ebay_buy_it_now_url)
                                                .collect();
                                            let open_count = top_urls.len();
                                            move |_| {
                                                for url in &top_urls {
                                                    open_external_url(url);
                                                }
                                                store.show_toast(
                                                    format!("Opened {open_count} eBay listing tab(s) in default browser"),
                                                    ToastTone::Success,
                                                );
                                            }
                                        },
                                        Icon { kind: IconKind::ExternalLink, size: 13 }
                                        span {
                                            class: "tabular",
                                            {
                                                let n = ebay_items.len().min(5);
                                                format!("Open Top {n} Buy It Now")
                                            }
                                        }
                                    }
                                }
                            }

                            if ebay_items.is_empty() {
                                div { class: "alert-banner emerald",
                                    Icon { kind: IconKind::CheckCircle2, size: 18 }
                                    div {
                                        div {
                                            style: "font-weight: 600; color: var(--emerald-text);",
                                            if missing_unique == 0 {
                                                "Binder 100% Complete"
                                            } else {
                                                "No Specialty eBay Cards Matched"
                                            }
                                        }
                                        div {
                                            style: "margin-top: 2px; opacity: 0.9;",
                                            if missing_unique == 0 {
                                                "All planned cards are marked owned."
                                            } else {
                                                "Switch to \"All Missing\" above to browse eBay Buy It Now listings and sold comps for every missing card."
                                            }
                                        }
                                    }
                                }
                            } else {
                                div { class: "data-table-wrap",
                                    div { class: "export-section-header",
                                        div {
                                            style: "display: flex; align-items: center; gap: 8px;",
                                            span {
                                                style: "font-size: 12.5px; font-weight: 600; color: var(--foreground);",
                                                "eBay Active Listings & Sold Comps"
                                            }
                                            span { class: "badge badge-mono tabular", "{ebay_items.len()} cards" }
                                        }
                                        span {
                                            style: "font-size: 11.5px; color: var(--muted-foreground);",
                                            "Auto-includes language & Poké Ball / Master Ball qualifiers"
                                        }
                                    }

                                    div { class: "table-scroll-box",
                                        table { class: "data-table",
                                            thead {
                                                tr {
                                                    th { "Card" }
                                                    th { "Variant" }
                                                    th { style: "text-align: right;", "Est. USD" }
                                                    th { style: "text-align: right;", "Check eBay Listings" }
                                                }
                                            }
                                            tbody {
                                                for item in ebay_items.iter() {
                                                    {
                                                        let bin_url = build_ebay_buy_it_now_url(item);
                                                        let all_url = build_ebay_search_url(item);
                                                        let sold_url = build_ebay_sold_comps_url(item);
                                                        let thumb_src = if !item.card.image_thumb.is_empty() {
                                                            item.card.image_thumb.clone()
                                                        } else {
                                                            item.card.image_large.clone()
                                                        };
                                                        rsx! {
                                                            tr { key: "ebay-{item.variant_id}",
                                                                td {
                                                                    div { class: "table-card-cell",
                                                                        div { class: "tcg-card-aspect table-thumb",
                                                                            CardImage {
                                                                                src: thumb_src,
                                                                                alt: item.card.name.clone(),
                                                                                set_code: Some(item.card.set_code.clone()),
                                                                                collector_number: Some(item.card.collector_number.clone()),
                                                                            }
                                                                        }
                                                                        div { style: "min-width: 0;",
                                                                            div {
                                                                                style: "display: flex; align-items: center; gap: 6px; flex-wrap: wrap;",
                                                                                span {
                                                                                    style: "font-weight: 600; color: var(--foreground);",
                                                                                    "{item.card.name}"
                                                                                }
                                                                                if item.card.language != CardLanguage::En {
                                                                                    span { class: "badge badge-mono badge-amber",
                                                                                        "{item.card.language.as_upper()}"
                                                                                    }
                                                                                }
                                                                            }
                                                                            div {
                                                                                class: "font-mono",
                                                                                style: "font-size: 11px; color: var(--muted-foreground); margin-top: 1px;",
                                                                                "{item.card.set_code} #{item.card.collector_number} · {item.card.set_name}"
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                td {
                                                                    span { class: "badge", "{item.card.variant_label}" }
                                                                }
                                                                td { class: "font-mono tabular cell-price",
                                                                    "{format_currency(item.estimated_total_usd, \"USD\")}"
                                                                }
                                                                td { style: "text-align: right; white-space: nowrap;",
                                                                    div {
                                                                        style: "display: inline-flex; align-items: center; gap: 6px;",
                                                                        button {
                                                                            r#type: "button",
                                                                            class: "btn btn-primary btn-xs",
                                                                            title: "Active Buy It Now listings sorted lowest price + shipping",
                                                                            onclick: move |_| open_external_url(&bin_url),
                                                                            Icon { kind: IconKind::ExternalLink, size: 11 }
                                                                            span { "Buy It Now" }
                                                                        }
                                                                        button {
                                                                            r#type: "button",
                                                                            class: "btn btn-secondary btn-xs",
                                                                            title: "All active eBay listings (auctions + BIN)",
                                                                            onclick: move |_| open_external_url(&all_url),
                                                                            span { "All" }
                                                                        }
                                                                        button {
                                                                            r#type: "button",
                                                                            class: "btn btn-outline btn-xs",
                                                                            title: "Recently sold eBay listings for price comparison",
                                                                            onclick: move |_| open_external_url(&sold_url),
                                                                            span { "Sold Comps" }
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

                            div { class: "alert-banner",
                                Icon { kind: IconKind::Info, size: 16 }
                                div {
                                    strong { style: "color: var(--foreground);", "eBay Collector Tip: " }
                                    "\"Buy It Now\" sorts active CCG singles by lowest price + shipping, while \"Sold Comps\" lets you verify recent completed sales before bidding or sending offers—especially useful for Japanese, Korean, and Master Ball cards."
                                }
                            }
                        },

                        ExportTab::Cardmarket => rsx! {
                            // Cardmarket Wants List + CSV Download
                            div {
                                style: "display: flex; flex-direction: column; gap: 8px;",
                                div {
                                    style: "display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 8px;",
                                    div {
                                        style: "font-size: 12px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.06em; color: var(--muted-foreground);",
                                        "Cardmarket Want List"
                                    }
                                    div {
                                        style: "display: flex; align-items: center; gap: 8px;",
                                        button {
                                            r#type: "button",
                                            class: if copied_wants() { "btn btn-emerald btn-sm btn-copy-fixed" } else { "btn btn-secondary btn-sm btn-copy-fixed" },
                                            disabled: analytics.missing_line_items.is_empty(),
                                            onclick: {
                                                let wants_for_copy = wants_text.clone();
                                                move |_| {
                                                    let text = wants_for_copy.clone();
                                                    let next_seq = *copied_wants_seq.read() + 1;
                                                    copied_wants_seq.set(next_seq);
                                                    spawn(async move {
                                                        let ok = copy_to_clipboard(&text).await;
                                                        if ok {
                                                            copied_wants.set(true);
                                                            store.show_toast(
                                                                "Copied Cardmarket wants list",
                                                                ToastTone::Success,
                                                            );
                                                            sleep_ms(1800).await;
                                                            if *copied_wants_seq.read() == next_seq {
                                                                copied_wants.set(false);
                                                            }
                                                        } else {
                                                            store.show_toast(
                                                                "Clipboard copy unavailable in this browser",
                                                                ToastTone::Warning,
                                                            );
                                                        }
                                                    });
                                                }
                                            },
                                            if copied_wants() {
                                                Icon { kind: IconKind::Check, size: 13 }
                                                span { "Copied" }
                                            } else {
                                                Icon { kind: IconKind::Copy, size: 13 }
                                                span { "Copy Wants List" }
                                            }
                                        }

                                        button {
                                            r#type: "button",
                                            class: "btn btn-primary btn-sm",
                                            disabled: analytics.missing_line_items.is_empty(),
                                            onclick: {
                                                let filename = csv_filename.clone();
                                                let csv = csv_text.clone();
                                                move |_| {
                                                    download_text_file(
                                                        &filename,
                                                        &csv,
                                                        "text/csv;charset=utf-8",
                                                    );
                                                    store.show_toast(
                                                        format!("Downloaded {filename}"),
                                                        ToastTone::Success,
                                                    );
                                                }
                                            },
                                            Icon { kind: IconKind::Download, size: 13 }
                                            span { "Download CSV" }
                                        }
                                    }
                                }

                                textarea {
                                    class: "textarea font-mono",
                                    style: "font-size: 12px;",
                                    rows: 5,
                                    readonly: true,
                                    placeholder: "No missing cards — your binder is complete.",
                                    value: "{wants_text}",
                                }
                            }

                            // Itemized Missing Cards Table
                            div { class: "data-table-wrap",
                                div { class: "export-section-header",
                                    div {
                                        style: "display: flex; align-items: center; gap: 8px;",
                                        span {
                                            style: "font-size: 12.5px; font-weight: 600; color: var(--foreground);",
                                            "Itemized Missing Cards"
                                        }
                                        span { class: "badge badge-mono tabular",
                                            "{analytics.missing_line_items.len()} unique"
                                        }
                                    }
                                    div {
                                        class: "font-mono tabular",
                                        style: "font-size: 12px; color: var(--muted-foreground);",
                                        "Est. {format_currency(Some(analytics.missing_value_usd), \"USD\")} · {format_currency(Some(analytics.missing_value_eur), \"EUR\")}"
                                    }
                                }

                                if analytics.missing_line_items.is_empty() {
                                    div {
                                        style: "padding: 24px 16px; text-align: center; font-size: 12.5px; color: var(--muted-foreground);",
                                        "No missing cards in this binder."
                                    }
                                } else {
                                    div { class: "table-scroll-box",
                                        table { class: "data-table",
                                            thead {
                                                tr {
                                                    th { "Card" }
                                                    th { "Variant" }
                                                    th { "Pockets" }
                                                    th { style: "text-align: right;", "Qty" }
                                                    th { style: "text-align: right;", "Est. USD" }
                                                    th { style: "text-align: right;", "Est. EUR" }
                                                    th { style: "text-align: right;", "Buy Single" }
                                                }
                                            }
                                            tbody {
                                                for item in analytics.missing_line_items.iter() {
                                                    {
                                                        let pockets = item
                                                            .locations
                                                            .iter()
                                                            .map(|loc| format!("P{}#{}", loc.page_index + 1, loc.slot_index + 1))
                                                            .collect::<Vec<_>>()
                                                            .join(", ");
                                                        let tcg_single_url = build_tcgplayer_single_card_url(
                                                            item,
                                                            affiliate_opt_ref.as_deref(),
                                                        );
                                                        let ebay_url = build_ebay_buy_it_now_url(item);
                                                        let thumb_src = if !item.card.image_thumb.is_empty() {
                                                            item.card.image_thumb.clone()
                                                        } else {
                                                            item.card.image_large.clone()
                                                        };
                                                        rsx! {
                                                            tr { key: "{item.variant_id}",
                                                                td {
                                                                    div { class: "table-card-cell",
                                                                        div { class: "tcg-card-aspect table-thumb",
                                                                            CardImage {
                                                                                src: thumb_src,
                                                                                alt: item.card.name.clone(),
                                                                                set_code: Some(item.card.set_code.clone()),
                                                                                collector_number: Some(item.card.collector_number.clone()),
                                                                            }
                                                                        }
                                                                        div { style: "min-width: 0;",
                                                                            div {
                                                                                style: "display: flex; align-items: center; gap: 6px; flex-wrap: wrap;",
                                                                                span {
                                                                                    style: "font-weight: 600; color: var(--foreground);",
                                                                                    "{item.card.name}"
                                                                                }
                                                                                if item.card.language != CardLanguage::En {
                                                                                    span { class: "badge badge-mono badge-amber",
                                                                                        "{item.card.language.as_upper()}"
                                                                                    }
                                                                                }
                                                                            }
                                                                            div {
                                                                                class: "font-mono",
                                                                                style: "font-size: 11px; color: var(--muted-foreground); margin-top: 1px;",
                                                                                "{item.card.set_code} #{item.card.collector_number} · {item.card.set_name}"
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                td {
                                                                    span { class: "badge", "{item.card.variant_label}" }
                                                                }
                                                                td {
                                                                    class: "font-mono",
                                                                    style: "font-size: 11px; color: var(--muted-foreground); white-space: nowrap;",
                                                                    "{pockets}"
                                                                }
                                                                td { class: "font-mono tabular cell-num",
                                                                    "{item.quantity}"
                                                                }
                                                                td { class: "font-mono tabular cell-price",
                                                                    "{format_currency(item.estimated_total_usd, \"USD\")}"
                                                                }
                                                                td {
                                                                    class: "font-mono tabular cell-num",
                                                                    style: "font-weight: 400; color: var(--foreground-soft);",
                                                                    "{format_currency(item.estimated_total_eur, \"EUR\")}"
                                                                }
                                                                td { style: "text-align: right; white-space: nowrap;",
                                                                    div {
                                                                        style: "display: inline-flex; align-items: center; gap: 5px;",
                                                                        button {
                                                                            r#type: "button",
                                                                            class: "btn btn-secondary btn-xs",
                                                                            title: "Open {item.card.name} on TCGplayer",
                                                                            onclick: move |_| open_external_url(&tcg_single_url),
                                                                            Icon { kind: IconKind::ExternalLink, size: 11 }
                                                                            span { "TCG" }
                                                                        }
                                                                        button {
                                                                            r#type: "button",
                                                                            class: "btn btn-outline btn-xs",
                                                                            title: "Search {item.card.name} on eBay",
                                                                            onclick: move |_| open_external_url(&ebay_url),
                                                                            Icon { kind: IconKind::ExternalLink, size: 11 }
                                                                            span { "eBay" }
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
                        },

                        ExportTab::Backup => rsx! {
                            // Download Full Backup Card
                            div {
                                class: "backup-card",
                                style: "display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 12px;",
                                div { style: "display: flex; flex-direction: column; gap: 4px; max-width: 56ch;",
                                    div {
                                        style: "font-size: 14px; font-weight: 600; color: var(--foreground);",
                                        "Download Full Backup"
                                    }
                                    div {
                                        class: "tabular",
                                        style: "font-size: 12.5px; color: var(--muted-foreground); line-height: 1.45;",
                                        {
                                            let suffix = if binder_count == 1 { "" } else { "s" };
                                            format!("Export all {binder_count} binder{suffix}, pocket placements, variants, conditions, and notes as a portable schema v1 JSON archive.")
                                        }
                                    }
                                }

                                button {
                                    r#type: "button",
                                    class: "btn btn-primary",
                                    onclick: move |_| {
                                        let json = store.export_backup_json();
                                        let filename = format!(
                                            "pokewish-backup-{}.json",
                                            Utc::now().format("%Y-%m-%d")
                                        );
                                        download_text_file(
                                            &filename,
                                            &json,
                                            "application/json;charset=utf-8",
                                        );
                                        store.show_toast(
                                            format!("Downloaded {filename}"),
                                            ToastTone::Success,
                                        );
                                    },
                                    Icon { kind: IconKind::Download, size: 14 }
                                    span { "Download .json Backup" }
                                }
                            }

                            // Restore Workspace Card
                            div {
                                class: "backup-card",
                                style: "display: flex; flex-direction: column; gap: 12px;",
                                div {
                                    div {
                                        style: "font-size: 14px; font-weight: 600; color: var(--foreground);",
                                        "Restore Workspace"
                                    }
                                    div {
                                        style: "font-size: 12.5px; color: var(--muted-foreground); margin-top: 3px;",
                                        "Upload a .json backup file or paste raw backup JSON below. Restoring saves an undo checkpoint automatically."
                                    }
                                }

                                // File Upload Input
                                div { class: "upload-dropzone",
                                    div {
                                        style: "display: flex; align-items: center; gap: 8px; font-size: 12.5px; color: var(--foreground-soft);",
                                        Icon { kind: IconKind::Upload, size: 15 }
                                        span { "Import from .json file" }
                                    }
                                    input {
                                        r#type: "file",
                                        accept: "application/json,.json",
                                        style: "font-size: 12px; color: var(--muted-foreground);",
                                        onchange: move |evt| async move {
                                            if let Some(file) = evt.files().into_iter().next() {
                                                match file.read_string().await {
                                                    Ok(text) => {
                                                        backup_text.set(text.clone());
                                                        let res = store.import_backup_json(&text);
                                                        if res.ok {
                                                            import_status.set(Some(Ok(res.imported_count)));
                                                        } else {
                                                            import_status.set(Some(Err(
                                                                res.error.unwrap_or_else(|| {
                                                                    "Backup file failed validation.".to_string()
                                                                }),
                                                            )));
                                                        }
                                                    }
                                                    Err(err) => {
                                                        import_status.set(Some(Err(format!(
                                                            "Failed to read uploaded file: {err}"
                                                        ))));
                                                    }
                                                }
                                            }
                                        },
                                    }
                                }

                                // Manual Paste Area
                                div {
                                    label { class: "field-label", "Or paste backup JSON manually" }
                                    textarea {
                                        class: "textarea font-mono",
                                        style: "font-size: 12px;",
                                        rows: 6,
                                        placeholder: "{{ \"schemaVersion\": 1, \"binders\": [ ... ] }}",
                                        value: "{backup_text}",
                                        oninput: move |evt| {
                                            backup_text.set(evt.value());
                                            if import_status.read().is_some() {
                                                import_status.set(None);
                                            }
                                        },
                                    }
                                }

                                div {
                                    style: "display: flex; align-items: center; justify-content: flex-end; gap: 8px;",
                                    button {
                                        r#type: "button",
                                        class: "btn btn-primary",
                                        disabled: backup_text.read().trim().is_empty(),
                                        onclick: move |_| {
                                            let raw = backup_text.read().clone();
                                            let res = store.import_backup_json(&raw);
                                            if res.ok {
                                                import_status.set(Some(Ok(res.imported_count)));
                                            } else {
                                                import_status.set(Some(Err(
                                                    res.error.unwrap_or_else(|| {
                                                        "Backup JSON failed validation.".to_string()
                                                    }),
                                                )));
                                            }
                                        },
                                        Icon { kind: IconKind::Upload, size: 14 }
                                        span { "Validate & Restore Backup" }
                                    }
                                }

                                // Inline Validation / Restore Status Alert
                                if let Some(status) = import_status.read().clone() {
                                    match status {
                                        Ok(count) => rsx! {
                                            div { class: "alert-banner emerald",
                                                Icon { kind: IconKind::CheckCircle2, size: 16 }
                                                div {
                                                    {
                                                        let suffix = if count == 1 { "" } else { "s" };
                                                        format!("Validated and restored {count} binder{suffix}. Your workspace has been updated.")
                                                    }
                                                }
                                            }
                                        },
                                        Err(msg) => rsx! {
                                            div { class: "alert-banner rose",
                                                Icon { kind: IconKind::AlertCircle, size: 16 }
                                                div { "{msg}" }
                                            }
                                        },
                                    }
                                }
                            }
                        },
                    }
                }
            }
        }
    }
}
