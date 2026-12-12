use dioxus::prelude::*;

use crate::config::app_env;
use crate::features::binder::{BinderSpreadView, PageOverviewModal};
use crate::features::catalog::CardSearchDrawer;
use crate::features::dnd::{CardDragOverlay, DragContext, PointerDragMessage, POINTER_DND_BRIDGE_JS};
use crate::features::export::CartExportModal;
use crate::features::inspector::CardInspectorModal;
use crate::features::layout::{BinderSettingsModal, TopNavBar};
use crate::features::tray::StagingTray;
use crate::services::storage::{install_holo_tilt_bridge, load_workspace, save_workspace, sleep_ms};
use crate::store::{StudioStore, ToastTone};
use crate::ui::{Icon, IconKind};

const THEME_CSS: &str = include_str!("../assets/theme.css");
const MOTION_CSS: &str = include_str!("../assets/styles/motion.css");
const PRIMITIVES_CSS: &str = include_str!("../assets/styles/primitives.css");
const LAYOUT_CSS: &str = include_str!("../assets/styles/layout.css");
const CATALOG_CSS: &str = include_str!("../assets/styles/catalog.css");
const BINDER_CSS: &str = include_str!("../assets/styles/binder.css");
const TRAY_CSS: &str = include_str!("../assets/styles/tray.css");
const MODALS_CSS: &str = include_str!("../assets/styles/modals.css");
const HOLO_CSS: &str = include_str!("../assets/holo-effects.css");

#[component]
pub fn App() -> Element {
    let mut store = use_context_provider(StudioStore::new);
    let mut drag = use_context_provider(DragContext::new);

    // One-time mount: hydrate persistence, install zero-rerender holo tilt bridge & global keyboard listener
    let mut mounted = use_signal(|| false);
    use_effect(move || {
        if *mounted.read() {
            return;
        }
        mounted.set(true);

        install_holo_tilt_bridge(app_env().enable_holo_shaders);

        // Pointer-based DnD bridge (6px threshold, 60fps overlay, elementsFromPoint hit-testing)
        spawn(async move {
            let mut eval = document::eval(POINTER_DND_BRIDGE_JS);
            while let Ok(msg) = eval.recv::<PointerDragMessage>().await {
                match msg {
                    PointerDragMessage::Activate { x, y } => drag.activate_drag(x, y),
                    PointerDragMessage::Hover { target } => {
                        drag.apply_hover_target(target.as_deref());
                    }
                    PointerDragMessage::Drop { target } => {
                        drag.complete_pointer_drop(target.as_deref(), store);
                    }
                    PointerDragMessage::Cancel => drag.end_drag(),
                }
            }
        });

        spawn(async move {
            let saved = load_workspace().await;
            store.apply_hydrated(saved);
        });

        // Global keyboard shortcuts bridge (respects input/textarea/select/contentEditable guard)
        spawn(async move {
            let mut eval = document::eval(
                r#"
                if (window.__tcgKeyHandler) {
                    window.removeEventListener('keydown', window.__tcgKeyHandler);
                }
                window.__tcgKeyHandler = (e) => {
                    const el = e.target;
                    const tag = el && el.tagName ? el.tagName.toUpperCase() : '';
                    const isInput = tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || (el && el.isContentEditable);
                    if (isInput) return;

                    const mod = e.ctrlKey || e.metaKey;
                    const key = e.key;

                    if (mod && key.toLowerCase() === 'z' && !e.shiftKey) {
                        e.preventDefault();
                        dioxus.send('undo');
                        return;
                    }
                    if ((mod && key.toLowerCase() === 'z' && e.shiftKey) || (mod && key.toLowerCase() === 'y')) {
                        e.preventDefault();
                        dioxus.send('redo');
                        return;
                    }
                    if (key === 'Escape') {
                        dioxus.send('escape');
                        return;
                    }
                    if (key === 'ArrowRight') {
                        dioxus.send('arrow-right');
                        return;
                    }
                    if (key === 'ArrowLeft') {
                        dioxus.send('arrow-left');
                        return;
                    }
                    if (key === 'Delete' || key === 'Backspace') {
                        dioxus.send('delete');
                        return;
                    }
                    if (!mod && key.toLowerCase() === 'm') {
                        dioxus.send('toggle-drag-mode');
                    }
                };
                window.addEventListener('keydown', window.__tcgKeyHandler);
                "#,
            );

            while let Ok(action) = eval.recv::<String>().await {
                match action.as_str() {
                    "undo" => store.undo(),
                    "redo" => store.redo(),
                    "escape" => store.handle_escape(),
                    "arrow-right" => {
                        if !store.state.read().any_modal_open() {
                            store.step_spread(1);
                        }
                    }
                    "arrow-left" => {
                        if !store.state.read().any_modal_open() {
                            store.step_spread(-1);
                        }
                    }
                    "delete" => {
                        let can_delete = {
                            let st = store.state.read();
                            !st.any_modal_open() && !st.selected_slot_keys.is_empty()
                        };
                        if can_delete {
                            store.remove_selected_slots();
                        }
                    }
                    "toggle-drag-mode" if !store.state.read().any_modal_open() => {
                        store.toggle_drag_mode();
                    }
                    _ => {}
                }
            }
        });
    });

    // Debounced 220ms workspace persistence
    use_effect(move || {
        let epoch = *store.persist_epoch.read();
        if epoch == 0 {
            return;
        }
        spawn(async move {
            sleep_ms(220).await;
            if *store.persist_epoch.read() == epoch {
                let snapshot = store.state.read().to_workspace_snapshot();
                save_workspace(&snapshot).await;
            }
        });
    });

    // Auto-dismiss floating studio toast after 2800ms
    use_effect(move || {
        let toast_id = store.state.read().toast.as_ref().map(|t| t.id.clone());
        let Some(id) = toast_id else {
            return;
        };
        spawn(async move {
            sleep_ms(2800).await;
            let matches = store
                .state
                .read()
                .toast
                .as_ref()
                .map(|t| t.id == id)
                .unwrap_or(false);
            if matches {
                store.clear_toast();
            }
        });
    });

    let toast = store.state.read().toast.clone();

    rsx! {
        document::Title { "PokéWish — Virtual Pokémon Binder & Wishlist Studio" }
        document::Link { rel: "preconnect", href: "https://fonts.googleapis.com" }
        document::Link { rel: "preconnect", href: "https://fonts.gstatic.com", crossorigin: "anonymous" }
        document::Stylesheet { href: "https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700&family=Geist+Mono:wght@400;500;600&family=Inter:wght@400;500;600;700&display=swap" }
        style { "{THEME_CSS}" }
        style { "{MOTION_CSS}" }
        style { "{PRIMITIVES_CSS}" }
        style { "{LAYOUT_CSS}" }
        style { "{CATALOG_CSS}" }
        style { "{BINDER_CSS}" }
        style { "{TRAY_CSS}" }
        style { "{MODALS_CSS}" }
        style { "{HOLO_CSS}" }

        div { class: "studio-shell studio-desk",
            TopNavBar {}

            div { class: "studio-body",
                CardSearchDrawer {}

                main { class: "studio-main",
                    BinderSpreadView {}
                    StagingTray {}
                }
            }

            if let Some(notice) = toast {
                div {
                    key: "{notice.id}",
                    class: match notice.tone {
                        ToastTone::Success => "studio-toast success",
                        ToastTone::Warning => "studio-toast warning",
                        ToastTone::Default => "studio-toast",
                    },
                    role: "status",
                    aria_live: "polite",
                    match notice.tone {
                        ToastTone::Success => rsx! { Icon { kind: IconKind::CheckCircle2, size: 14 } },
                        ToastTone::Warning => rsx! { Icon { kind: IconKind::AlertCircle, size: 14 } },
                        ToastTone::Default => rsx! { Icon { kind: IconKind::Sparkles, size: 14 } },
                    }
                    span { "{notice.message}" }
                }
            }

            CardInspectorModal {}
            CartExportModal {}
            BinderSettingsModal {}
            PageOverviewModal {}
            CardDragOverlay {}
        }
    }
}
