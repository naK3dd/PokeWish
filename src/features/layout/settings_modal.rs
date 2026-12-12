use dioxus::prelude::*;

use crate::domain::{get_grid_preset, BinderGridPreset, BinderThemeId};
use crate::store::{use_studio_store, CreateBinderInput, UpdateBinderSettingsPatch};
use crate::ui::{all_binder_themes, Icon, IconKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsMode {
    Edit,
    Create,
}

#[component]
pub fn BinderSettingsModal() -> Element {
    let mut store = use_studio_store();

    let mut mode = use_signal(|| SettingsMode::Edit);
    let mut title = use_signal(String::new);
    let mut description = use_signal(String::new);
    let mut grid_preset = use_signal(|| BinderGridPreset::Grid3x3);
    let mut page_count = use_signal(|| 6usize);
    let mut first_page_single = use_signal(|| true);
    let mut theme = use_signal(|| BinderThemeId::VaultObsidian);

    let mut was_open = use_signal(|| false);
    let mut last_mode = use_signal(|| SettingsMode::Edit);
    let mut last_binder_id = use_signal(String::new);

    let (
        is_open,
        active_id,
        active_title,
        active_description,
        active_cols,
        active_rows,
        active_page_count,
        active_first_page_single,
        active_theme,
        binder_count,
    ) = {
        let state = store.state.read();
        let active = state.active_binder();
        (
            state.settings_modal_open,
            active.id.clone(),
            active.title.clone(),
            active.description.clone(),
            active.cols,
            active.rows,
            active.page_count,
            active.first_page_single,
            active.theme,
            state.binders.len(),
        )
    };

    if !is_open {
        if *was_open.peek() {
            was_open.set(false);
        }
        return rsx! {};
    }

    let just_opened = !*was_open.peek();
    if just_opened {
        was_open.set(true);
        mode.set(SettingsMode::Edit);
        last_mode.set(SettingsMode::Edit);
        last_binder_id.set(active_id.clone());
        title.set(active_title.clone());
        description.set(active_description.clone());
        grid_preset.set(get_grid_preset(active_cols, active_rows));
        page_count.set(active_page_count);
        first_page_single.set(active_first_page_single);
        theme.set(active_theme);
    } else {
        let current_mode = mode();
        if current_mode != *last_mode.peek() || active_id != *last_binder_id.peek() {
            last_mode.set(current_mode);
            last_binder_id.set(active_id.clone());
            match current_mode {
                SettingsMode::Create => {
                    title.set(String::new());
                    description.set(String::new());
                    grid_preset.set(BinderGridPreset::Grid3x3);
                    page_count.set(6);
                    first_page_single.set(true);
                    theme.set(BinderThemeId::VaultObsidian);
                }
                SettingsMode::Edit => {
                    title.set(active_title.clone());
                    description.set(active_description.clone());
                    grid_preset.set(get_grid_preset(active_cols, active_rows));
                    page_count.set(active_page_count);
                    first_page_single.set(active_first_page_single);
                    theme.set(active_theme);
                }
            }
        }
    }

    let current_mode = mode();
    let delete_id = active_id.clone();

    rsx! {
        div {
            class: "modal-backdrop",
            onclick: move |_| store.set_settings_modal_open(false),
            div {
                class: "modal-panel modal-sm",
                role: "dialog",
                "aria-modal": "true",
                "aria-label": "Binder Settings",
                onclick: move |evt| evt.stop_propagation(),

                // Header with mode tabs
                div { class: "modal-header",
                    div { style: "display: flex; flex-direction: column; gap: 8px;",
                        div { class: "segmented", role: "tablist",
                            button {
                                r#type: "button",
                                role: "tab",
                                "aria-selected": if current_mode == SettingsMode::Edit { "true" } else { "false" },
                                class: if current_mode == SettingsMode::Edit { "segmented-item active" } else { "segmented-item" },
                                onclick: move |_| mode.set(SettingsMode::Edit),
                                Icon { kind: IconKind::Settings2, size: 13 }
                                span { "Binder Settings" }
                            }
                            button {
                                r#type: "button",
                                role: "tab",
                                "aria-selected": if current_mode == SettingsMode::Create { "true" } else { "false" },
                                class: if current_mode == SettingsMode::Create { "segmented-item active" } else { "segmented-item" },
                                onclick: move |_| mode.set(SettingsMode::Create),
                                span { "+ New Binder" }
                            }
                        }
                        p { class: "modal-subtitle",
                            if current_mode == SettingsMode::Create {
                                "Configure pocket layout, starting pages, and cover finish for a new folio."
                            } else {
                                "Customize this binder's name, pocket grid, spread parity, and backing finish."
                            }
                        }
                    }

                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-icon-sm",
                        title: "Close",
                        "aria-label": "Close binder settings",
                        onclick: move |_| store.set_settings_modal_open(false),
                        Icon { kind: IconKind::X, size: 16 }
                    }
                }

                // Form body + footer
                form {
                    style: "display: flex; flex-direction: column; flex: 1; min-height: 0;",
                    onsubmit: move |evt| {
                        evt.prevent_default();
                        let submit_mode = *mode.peek();
                        let title_val = title.peek().clone();
                        let desc_val = description.peek().clone();
                        let preset_val = *grid_preset.peek();
                        let pages_val = *page_count.peek();
                        let single_val = *first_page_single.peek();
                        let theme_val = *theme.peek();

                        match submit_mode {
                            SettingsMode::Create => {
                                store.create_binder(CreateBinderInput {
                                    title: title_val,
                                    description: if desc_val.trim().is_empty() {
                                        None
                                    } else {
                                        Some(desc_val)
                                    },
                                    grid_preset: preset_val,
                                    page_count: pages_val,
                                    first_page_single: single_val,
                                    theme: theme_val,
                                });
                            }
                            SettingsMode::Edit => {
                                store.update_active_binder_settings(UpdateBinderSettingsPatch {
                                    title: Some(title_val),
                                    description: Some(desc_val),
                                    grid_preset: Some(preset_val),
                                    first_page_single: Some(single_val),
                                    theme: Some(theme_val),
                                });
                            }
                        }
                        store.set_settings_modal_open(false);
                    },

                    div { class: "modal-body",
                        // Binder Name
                        div {
                            label {
                                class: "field-label",
                                r#for: "binder-settings-title",
                                "Binder Name"
                            }
                            input {
                                id: "binder-settings-title",
                                r#type: "text",
                                class: "input",
                                placeholder: "e.g., Scarlet & Violet 151 Master Set",
                                value: "{title()}",
                                oninput: move |evt| title.set(evt.value()),
                            }
                        }

                        // Collector Notes / Theme Description
                        div {
                            label {
                                class: "field-label",
                                r#for: "binder-settings-description",
                                "Collector Notes / Theme Description"
                            }
                            input {
                                id: "binder-settings-description",
                                r#type: "text",
                                class: "input",
                                placeholder: "e.g., Complete Kanto illustration rares & promo chase slots",
                                value: "{description()}",
                                oninput: move |evt| description.set(evt.value()),
                            }
                        }

                        // Physical Pocket Grid
                        div {
                            div { class: "section-label",
                                span { "Physical Pocket Grid" }
                                if current_mode == SettingsMode::Edit {
                                    span { style: "font-weight: 400; text-transform: none; letter-spacing: 0; font-size: 11px;",
                                        "Reflows placed cards automatically"
                                    }
                                }
                            }
                            div { class: "option-grid-4",
                                for preset in BinderGridPreset::ALL {
                                    {
                                        let is_selected = grid_preset() == preset;
                                        let card_class = if is_selected {
                                            "choice-card active"
                                        } else {
                                            "choice-card"
                                        };
                                        rsx! {
                                            button {
                                                key: "{preset.label()}",
                                                r#type: "button",
                                                class: "{card_class}",
                                                onclick: move |_| grid_preset.set(preset),
                                                span { style: "font-size: 13px; font-weight: 600; font-family: var(--font-mono);",
                                                    "{preset.label()}"
                                                }
                                                span { style: "font-size: 10.5px; color: var(--muted-foreground); line-height: 1.25;",
                                                    "{preset.subtitle()}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Initial Pages slider (create mode only)
                        if current_mode == SettingsMode::Create {
                            div {
                                div { class: "section-label",
                                    label { r#for: "binder-settings-pages", "Initial Pages" }
                                    span { class: "badge badge-mono", "{page_count()} pages" }
                                }
                                input {
                                    id: "binder-settings-pages",
                                    r#type: "range",
                                    class: "range-slider",
                                    min: "2",
                                    max: "24",
                                    step: "2",
                                    value: "{page_count()}",
                                    oninput: move |evt| {
                                        if let Ok(parsed) = evt.value().parse::<usize>() {
                                            page_count.set(parsed.clamp(2, 24));
                                        }
                                    },
                                }
                                p { class: "field-hint",
                                    "You can add or remove pages anytime from the binder stage."
                                }
                            }
                        }

                        // Realistic Physical Spread Parity
                        label { class: "checkbox-card",
                            input {
                                r#type: "checkbox",
                                checked: first_page_single(),
                                onchange: move |evt| first_page_single.set(evt.value() == "true"),
                            }
                            div { style: "display: flex; flex-direction: column; gap: 3px; flex: 1;",
                                div { style: "display: flex; align-items: center; gap: 6px; font-size: 12.5px; font-weight: 500; color: var(--foreground);",
                                    Icon { kind: IconKind::BookOpen, size: 14 }
                                    span { "Realistic Physical Spread Parity" }
                                }
                                span { style: "font-size: 11.5px; color: var(--muted-foreground); line-height: 1.4;",
                                    "Starts Page 1 on the right facing the inside front cover, matching physical Vault X & Ultra PRO zip binders."
                                }
                            }
                        }

                        // Folio Backing & Finish
                        div {
                            div { class: "section-label",
                                span { style: "display: inline-flex; align-items: center; gap: 5px;",
                                    Icon { kind: IconKind::Palette, size: 13 }
                                    "Folio Backing & Finish"
                                }
                            }
                            div { class: "option-grid-5",
                                for item in all_binder_themes() {
                                    {
                                        let is_selected = theme() == item.id;
                                        let swatch_class = if is_selected {
                                            "theme-swatch-card active"
                                        } else {
                                            "theme-swatch-card"
                                        };
                                        let dot_style = format!("background: {};", item.swatch);
                                        rsx! {
                                            button {
                                                key: "{item.css_class}",
                                                r#type: "button",
                                                class: "{swatch_class}",
                                                title: "{item.name}",
                                                onclick: move |_| theme.set(item.id),
                                                span { class: "theme-swatch-dot", style: "{dot_style}" }
                                                span { "{item.short_name}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Footer actions
                    div { class: "modal-footer",
                        div { style: "display: flex; align-items: center; gap: 8px;",
                            if current_mode == SettingsMode::Edit && binder_count > 1 {
                                button {
                                    r#type: "button",
                                    class: "btn btn-destructive",
                                    title: "Delete this binder",
                                    onclick: move |_| {
                                        store.delete_binder(&delete_id);
                                        store.set_settings_modal_open(false);
                                    },
                                    Icon { kind: IconKind::Trash2, size: 14 }
                                    span { "Delete" }
                                }
                            }
                            button {
                                r#type: "button",
                                class: "btn btn-outline",
                                title: "Restore starter showcase binders and desk tray",
                                onclick: move |_| {
                                    store.reset_demo_workspace();
                                    store.set_settings_modal_open(false);
                                },
                                Icon { kind: IconKind::RotateCcw, size: 14 }
                                span { "Reset Demo" }
                            }
                        }

                        div { style: "display: flex; align-items: center; gap: 8px;",
                            button {
                                r#type: "button",
                                class: "btn btn-ghost",
                                onclick: move |_| store.set_settings_modal_open(false),
                                "Cancel"
                            }
                            button {
                                r#type: "submit",
                                class: "btn btn-primary",
                                if current_mode == SettingsMode::Create {
                                    "Create Binder"
                                } else {
                                    "Save Changes"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
