use dioxus::prelude::*;

use crate::domain::{CardLanguage, CatalogCard, CatalogSearchFilters, FinishFilter};
use crate::services::catalog::{
    fallback_pokemon_catalog, pokemon_catalog_adapter, CatalogSetSummary, CatalogSource,
};
use crate::services::storage::sleep_ms;
use crate::store::use_studio_store;
use crate::ui::{Icon, IconKind};

use super::search_card_tile::SearchCardTile;

const QUICK_CHIPS: [&str; 6] = ["Pikachu", "Charizard", "Gengar", "Mew", "Umbreon", "#151"];

#[component]
pub fn CardSearchDrawer() -> Element {
    let mut store = use_studio_store();
    let drawer_open = use_memo(move || store.state.read().search_drawer_open);

    let mut query = use_signal(String::new);
    let mut language = use_signal(|| CardLanguage::En);
    let mut lang_menu_open = use_signal(|| false);
    let mut set_id = use_signal(String::new);
    let mut illustrator = use_signal(String::new);
    let mut finish_filter = use_signal(|| FinishFilter::Any);
    let mut filters_open = use_signal(|| false);

    let mut sets = use_signal(Vec::<CatalogSetSummary>::new);
    let mut cards = use_signal(|| fallback_pokemon_catalog().to_vec());
    let mut total_matched = use_signal(|| fallback_pokemon_catalog().len());
    let mut source = use_signal(|| CatalogSource::OfflineFallback);
    let mut resolved_dex_ids = use_signal(Vec::<u32>::new);
    let mut loading = use_signal(|| false);
    let mut search_seq = use_signal(|| 0u64);
    let mut sets_seq = use_signal(|| 0u64);

    // Load expansion sets for the active catalog language when drawer is open.
    use_effect(move || {
        let open = drawer_open();
        let lang = language();
        if !open {
            return;
        }
        let next_seq = *sets_seq.peek() + 1;
        sets_seq.set(next_seq);
        spawn(async move {
            let loaded = pokemon_catalog_adapter().list_sets(lang).await;
            if *sets_seq.peek() == next_seq {
                sets.set(loaded);
            }
        });
    });

    // Debounced catalog search with generation counter to discard stale responses.
    use_effect(move || {
        let q = query();
        let lang = language();
        let sid = set_id();
        let artist = illustrator();
        let finish = finish_filter();

        let filters = CatalogSearchFilters {
            query: q.clone(),
            language: lang,
            set_id: sid.clone(),
            rarity: "all".to_string(),
            illustrator: artist.clone(),
            finish_filter: finish,
        };

        let is_empty_en = q.trim().is_empty()
            && lang == CardLanguage::En
            && sid.is_empty()
            && artist.trim().is_empty()
            && finish == FinishFilter::Any;

        let next_seq = *search_seq.peek() + 1;
        search_seq.set(next_seq);

        if !is_empty_en {
            loading.set(true);
        }

        spawn(async move {
            if !is_empty_en {
                sleep_ms(300).await;
            }
            if *search_seq.peek() != next_seq {
                return;
            }

            let result = pokemon_catalog_adapter().search_cards(&filters).await;
            if *search_seq.peek() != next_seq {
                return;
            }

            cards.set(result.cards);
            total_matched.set(result.total_matched);
            source.set(result.source);
            resolved_dex_ids.set(result.resolved_dex_ids);
            loading.set(false);
        });
    });

    if !drawer_open() {
        return rsx! {};
    }

    let current_query = query();
    let current_lang = language();
    let is_lang_menu_open = lang_menu_open();
    let current_set_id = set_id();
    let current_illustrator = illustrator();
    let current_finish = finish_filter();
    let is_filters_open = filters_open();
    let is_loading = loading();
    let current_source = source();
    let current_total = total_matched();
    let current_resolved_dex: Vec<u32> = resolved_dex_ids.read().clone();
    let current_cards: Vec<CatalogCard> = cards.read().clone();
    let current_sets: Vec<CatalogSetSummary> = sets.read().clone();

    let search_placeholder = if current_lang == CardLanguage::En {
        "Search name, #25 dex, or set...".to_string()
    } else {
        format!(
            "Type English name (e.g. Meowth), #52, or {}...",
            current_lang.display_name()
        )
    };

    let active_filter_count = usize::from(!current_set_id.is_empty())
        + usize::from(!current_illustrator.trim().is_empty())
        + usize::from(current_finish != FinishFilter::Any);

    let count_display = if is_loading {
        "Searching...".to_string()
    } else if current_total > current_cards.len() {
        format!("Top {} of {}", current_cards.len(), current_total)
    } else if current_cards.len() == 1 {
        "1 card".to_string()
    } else {
        format!("{} cards", current_cards.len())
    };

    rsx! {
        aside { class: "catalog-drawer",
            // Header
            div { class: "drawer-header",
                div {
                    div { class: "drawer-title", "Card Catalog" }
                    div { class: "drawer-subtitle", "Drag cards onto pockets or click to add" }
                }

                div { style: "display: flex; align-items: center; gap: 6px;",
                    div { class: "lang-picker-wrap",
                        button {
                            r#type: "button",
                            class: if current_lang.is_discontinued() {
                                "lang-picker-trigger discontinued"
                            } else {
                                "lang-picker-trigger"
                            },
                            title: "Select card release language (type English Pokémon names to search any language)",
                            aria_label: "Select card language",
                            "aria-expanded": if is_lang_menu_open { "true" } else { "false" },
                            onclick: move |_| lang_menu_open.set(!lang_menu_open()),
                            Icon { kind: IconKind::Globe, size: 13 }
                            span { class: "font-mono", style: "font-weight: 600;", "{current_lang.as_upper()}" }
                            Icon { kind: IconKind::ChevronDown, size: 12, class: "chevron-icon" }
                        }

                        if is_lang_menu_open {
                            div {
                                class: "popover-backdrop",
                                onclick: move |_| lang_menu_open.set(false),
                            }
                            div {
                                class: "lang-picker-popover",
                                onclick: move |evt| evt.stop_propagation(),

                                div { class: "lang-group-label",
                                    span { "Active Languages" }
                                    span { class: "font-mono tabular", "{CardLanguage::ACTIVE.len()}" }
                                }
                                for lang in CardLanguage::ACTIVE {
                                    button {
                                        key: "lang-{lang.as_code()}",
                                        r#type: "button",
                                        class: if current_lang == lang { "lang-option active" } else { "lang-option" },
                                        onclick: move |_| {
                                            if language() != lang {
                                                language.set(lang);
                                                set_id.set(String::new());
                                            }
                                            lang_menu_open.set(false);
                                        },
                                        div { class: "lang-option-left",
                                            span { class: "lang-code-pill", "{lang.as_upper()}" }
                                            span { style: "font-weight: 500;", "{lang.display_name()}" }
                                        }
                                        span { class: "lang-native-sub", "{lang.native_name()}" }
                                    }
                                }

                                div { class: "lang-group-divider" }

                                div { class: "lang-group-label",
                                    span { "Discontinued (Historical)" }
                                    span { class: "font-mono tabular", "{CardLanguage::DISCONTINUED.len()}" }
                                }
                                for lang in CardLanguage::DISCONTINUED {
                                    button {
                                        key: "lang-{lang.as_code()}",
                                        r#type: "button",
                                        class: if current_lang == lang { "lang-option active" } else { "lang-option" },
                                        onclick: move |_| {
                                            if language() != lang {
                                                language.set(lang);
                                                set_id.set(String::new());
                                            }
                                            lang_menu_open.set(false);
                                        },
                                        div { class: "lang-option-left",
                                            span { class: "lang-code-pill", "{lang.as_upper()}" }
                                            span { style: "font-weight: 500;", "{lang.display_name()}" }
                                        }
                                        if let Some(era) = lang.era_note() {
                                            span { class: "lang-era-tag", "{era}" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-icon-sm",
                        title: "Close Catalog Drawer",
                        aria_label: "Close Catalog Drawer",
                        onclick: move |_| store.set_search_drawer_open(false),
                        Icon { kind: IconKind::X, size: 15 }
                    }
                }
            }

            // Controls: Search, Quick Chips, Collapsible Filters
            div { class: "drawer-controls",
                div { class: "search-row",
                    div { class: "search-input-wrap",
                        span { class: "search-input-icon",
                            Icon { kind: IconKind::Search, size: 14 }
                        }
                        input {
                            r#type: "text",
                            class: "input",
                            value: "{current_query}",
                            placeholder: "{search_placeholder}",
                            oninput: move |evt| query.set(evt.value()),
                        }
                        if !current_query.is_empty() {
                            button {
                                r#type: "button",
                                class: "search-clear-btn",
                                title: "Clear search",
                                aria_label: "Clear search",
                                onclick: move |_| query.set(String::new()),
                                Icon { kind: IconKind::X, size: 12 }
                            }
                        }
                    }

                    button {
                        r#type: "button",
                        class: if is_filters_open || active_filter_count > 0 { "btn btn-active btn-sm btn-filter" } else { "btn btn-outline btn-sm btn-filter" },
                        title: "Toggle catalog filters",
                        "aria-expanded": if is_filters_open { "true" } else { "false" },
                        onclick: move |_| filters_open.set(!filters_open()),
                        Icon { kind: IconKind::SlidersHorizontal, size: 14 }
                        if active_filter_count > 0 {
                            span {
                                class: "badge badge-mono tabular",
                                style: "height: 16px; padding: 0 5px; font-size: 10px;",
                                "{active_filter_count}"
                            }
                        }
                    }
                }

                // Cross-language search indicator when viewing a non-English language
                if current_lang != CardLanguage::En {
                    div { class: "drawer-lang-hint",
                        span {
                            style: "overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
                            if current_lang.is_discontinued() {
                                "{current_lang.display_name()} ({current_lang.era_note().unwrap_or(\"Historical\")})"
                            } else {
                                "Viewing {current_lang.display_name()} ({current_lang.native_name()})"
                            }
                        }
                        if !current_resolved_dex.is_empty() && !current_query.trim().starts_with('#') {
                            span { class: "badge badge-blue badge-mono tabular",
                                "EN → {current_lang.as_upper()} #{current_resolved_dex[0]}"
                            }
                        } else if current_lang.is_discontinued() {
                            span { class: "lang-era-tag", "Discontinued" }
                        } else {
                            span { class: "badge badge-mono", "EN Search" }
                        }
                    }
                }

                // Quick discovery chips
                div { class: "quick-chips",
                    for chip in QUICK_CHIPS {
                        {
                            let is_active = current_query.trim().eq_ignore_ascii_case(chip);
                            rsx! {
                                button {
                                    key: "{chip}",
                                    r#type: "button",
                                    class: if is_active { "chip active" } else { "chip" },
                                    onclick: move |_| {
                                        if query().trim().eq_ignore_ascii_case(chip) {
                                            query.set(String::new());
                                        } else {
                                            query.set(chip.to_string());
                                        }
                                    },
                                    "{chip}"
                                }
                            }
                        }
                    }
                }

                // Collapsible Filter Panel
                if is_filters_open {
                    div { class: "filter-panel",
                        div {
                            label { class: "field-label", "Expansion Set" }
                            select {
                                class: "select",
                                value: "{current_set_id}",
                                onchange: move |evt| set_id.set(evt.value()),
                                option { value: "", "All Sets ({current_lang.as_upper()})" }
                                for s in current_sets.iter() {
                                    option {
                                        key: "{s.id}",
                                        value: "{s.id}",
                                        "{s.name} ({s.set_code})"
                                    }
                                }
                            }
                        }

                        div {
                            label { class: "field-label", "Illustrator" }
                            input {
                                r#type: "text",
                                class: "input",
                                value: "{current_illustrator}",
                                placeholder: "e.g. Shinji Kanda, Mitsuhiro Arita",
                                oninput: move |evt| illustrator.set(evt.value()),
                            }
                        }

                        div {
                            label { class: "field-label", "Finish / Foil Pattern" }
                            div { class: "finish-pills",
                                for (opt, label) in FinishFilter::UI_OPTIONS {
                                    button {
                                        key: "{label}",
                                        r#type: "button",
                                        class: if current_finish == opt { "chip active" } else { "chip" },
                                        onclick: move |_| finish_filter.set(opt),
                                        "{label}"
                                    }
                                }
                            }
                        }

                        if active_filter_count > 0 {
                            button {
                                r#type: "button",
                                class: "btn btn-ghost btn-xs",
                                style: "align-self: flex-start;",
                                onclick: move |_| {
                                    set_id.set(String::new());
                                    illustrator.set(String::new());
                                    finish_filter.set(FinishFilter::Any);
                                },
                                Icon { kind: IconKind::RotateCcw, size: 11 }
                                span { "Reset filters" }
                            }
                        }
                    }
                }
            }

            // Status Bar
            div { class: "drawer-status-bar",
                if current_source == CatalogSource::LiveApi {
                    span { class: "badge badge-emerald",
                        Icon { kind: IconKind::Globe, size: 11 }
                        span { "Live TCGdex v2" }
                    }
                } else {
                    span { class: "badge badge-amber",
                        Icon { kind: IconKind::Sparkles, size: 11 }
                        span { "Curated Showcase" }
                    }
                }

                span { class: "tabular font-mono", "{count_display}" }
            }

            // Results Area
            div { class: "drawer-grid-scroll",
                if is_loading {
                    div { class: "catalog-grid",
                        for idx in 0..6 {
                            div { key: "skeleton-{idx}", class: "catalog-tile",
                                div {
                                    class: "catalog-tile-art tcg-card-aspect tcg-card-radius animate-pulse",
                                }
                                div { class: "tile-meta",
                                    div {
                                        class: "skeleton-line animate-pulse",
                                        style: "width: 78%;",
                                    }
                                    div {
                                        class: "skeleton-line animate-pulse",
                                        style: "width: 52%; height: 10px;",
                                    }
                                }
                                div { class: "tile-variants",
                                    div {
                                        class: "skeleton-line animate-pulse",
                                        style: "width: 44%; height: 18px;",
                                    }
                                    div {
                                        class: "skeleton-line animate-pulse",
                                        style: "width: 34%; height: 18px;",
                                    }
                                }
                                div { class: "tile-actions skeleton-actions animate-pulse" }
                            }
                        }
                    }
                } else if current_cards.is_empty() {
                    div { class: "drawer-empty-state",
                        div { class: "drawer-empty-icon",
                            Icon { kind: IconKind::Search, size: 16 }
                        }
                        div {
                            div {
                                style: "font-size: 13px; font-weight: 600; color: var(--foreground);",
                                "No matching cards found"
                            }
                            div {
                                style: "font-size: 11.5px; color: var(--muted-foreground); margin-top: 3px; line-height: 1.45;",
                                "Try another name, a National Dex number like "
                                span { class: "kbd", "#25" }
                                ", or broaden your filters."
                            }
                        }
                        button {
                            r#type: "button",
                            class: "btn btn-secondary btn-sm",
                            onclick: move |_| {
                                query.set(String::new());
                                set_id.set(String::new());
                                illustrator.set(String::new());
                                finish_filter.set(FinishFilter::Any);
                                language.set(CardLanguage::En);
                            },
                            Icon { kind: IconKind::RotateCcw, size: 12 }
                            span { "Reset search" }
                        }
                    }
                } else {
                    div { class: "catalog-grid",
                        for card in current_cards {
                            {
                                let card_key = format!("{}-{}", card.language.as_code(), card.id);
                                rsx! {
                                    SearchCardTile {
                                        key: "{card_key}",
                                        card,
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
