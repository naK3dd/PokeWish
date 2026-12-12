use dioxus::prelude::*;
use serde::Deserialize;

use crate::domain::{parse_slot_key, DragMode, PlacedCardSnapshot};
use crate::services::storage::sleep_ms;
use crate::store::binder_store::{use_studio_store, PlaceCardOptions, StudioStore};
use crate::ui::{get_short_variant_badge, get_slot_badge_class, CardImage};

#[derive(Debug, Clone, PartialEq)]
pub enum DragSourcePayload {
    BinderSlot {
        page_index: usize,
        slot_index: usize,
        slot_key: String,
        card: PlacedCardSnapshot,
        owned: bool,
    },
    CatalogCard {
        card: PlacedCardSnapshot,
    },
    StagingCard {
        staged_id: String,
        card: PlacedCardSnapshot,
        owned: bool,
    },
}

impl DragSourcePayload {
    pub fn card(&self) -> &PlacedCardSnapshot {
        match self {
            Self::BinderSlot { card, .. }
            | Self::CatalogCard { card }
            | Self::StagingCard { card, .. } => card,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropTargetPayload {
    BinderSlot {
        page_index: usize,
        slot_index: usize,
        slot_key: String,
    },
    StagingTray,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum PointerDragMessage {
    Activate { x: f64, y: f64 },
    Hover { target: Option<String> },
    Drop { target: Option<String> },
    Cancel,
}

#[derive(Clone, Copy)]
pub struct DragContext {
    pub pending_drag: Signal<Option<DragSourcePayload>>,
    pub active_drag: Signal<Option<DragSourcePayload>>,
    pub initial_pos: Signal<(f64, f64)>,
    pub over_slot_key: Signal<Option<String>>,
    pub over_staging_tray: Signal<bool>,
    pub over_edge: Signal<Option<String>>,
    pub suppress_click: Signal<bool>,
}

impl DragContext {
    pub fn new() -> Self {
        Self {
            pending_drag: Signal::new(None),
            active_drag: Signal::new(None),
            initial_pos: Signal::new((0.0, 0.0)),
            over_slot_key: Signal::new(None),
            over_staging_tray: Signal::new(false),
            over_edge: Signal::new(None),
            suppress_click: Signal::new(false),
        }
    }

    pub fn is_dragging(&self) -> bool {
        self.active_drag.read().is_some()
    }

    /// Starts tracking a potential pointer drag (activates after 6px movement).
    pub fn begin_pointer_drag(&mut self, payload: DragSourcePayload, client_x: f64, client_y: f64) {
        self.pending_drag.set(Some(payload));
        self.initial_pos.set((client_x, client_y));
        let _ = document::eval(&format!(
            "if (window.__tcgBeginPointerDrag) window.__tcgBeginPointerDrag({client_x}, {client_y});"
        ));
    }

    /// Called when the pointer moves >= 6px from the press point.
    pub fn activate_drag(&mut self, client_x: f64, client_y: f64) {
        let pending = self.pending_drag.read().clone();
        if let Some(payload) = pending {
            self.initial_pos.set((client_x, client_y));
            self.active_drag.set(Some(payload));
        }
    }

    /// Updates hovered drop target only when changed (prevents unnecessary re-renders).
    pub fn apply_hover_target(&mut self, target: Option<&str>) {
        let (next_slot, next_tray, next_edge) = match target {
            Some(raw) if raw.starts_with("slot:") => {
                (Some(raw.trim_start_matches("slot:").to_string()), false, None)
            }
            Some("tray") => (None, true, None),
            Some(raw) if raw.starts_with("edge:") => {
                (None, false, Some(raw.trim_start_matches("edge:").to_string()))
            }
            _ => (None, false, None),
        };

        if *self.over_slot_key.peek() != next_slot {
            self.over_slot_key.set(next_slot);
        }
        if *self.over_staging_tray.peek() != next_tray {
            self.over_staging_tray.set(next_tray);
        }
        if *self.over_edge.peek() != next_edge {
            self.over_edge.set(next_edge);
        }
    }

    /// Completes a pointer drag on `pointerup` and resolves the drop target.
    pub fn complete_pointer_drop(&mut self, target: Option<&str>, store: StudioStore) {
        let was_active = self.active_drag.read().is_some();
        if was_active {
            if let Some(raw) = target {
                if let Some(slot_key_str) = raw.strip_prefix("slot:")
                    && let Some(coord) = parse_slot_key(slot_key_str)
                {
                    self.resolve_drop(
                        DropTargetPayload::BinderSlot {
                            page_index: coord.page_index,
                            slot_index: coord.slot_index,
                            slot_key: slot_key_str.to_string(),
                        },
                        store,
                    );
                } else if raw == "tray" {
                    self.resolve_drop(DropTargetPayload::StagingTray, store);
                } else {
                    self.end_drag();
                }
            } else {
                self.end_drag();
            }

            // Suppress stray synthetic click immediately after dropping a card
            self.suppress_click.set(true);
            let mut suppress_sig = self.suppress_click;
            spawn(async move {
                sleep_ms(120).await;
                if *suppress_sig.peek() {
                    suppress_sig.set(false);
                }
            });
        } else {
            self.end_drag();
        }
    }

    pub fn consume_suppressed_click(&mut self) -> bool {
        if *self.suppress_click.peek() {
            self.suppress_click.set(false);
            true
        } else {
            false
        }
    }

    pub fn end_drag(&mut self) {
        self.pending_drag.set(None);
        self.active_drag.set(None);
        self.over_slot_key.set(None);
        self.over_staging_tray.set(false);
        self.over_edge.set(None);
    }

    pub fn resolve_drop(&mut self, target: DropTargetPayload, mut store: StudioStore) {
        let Some(source) = self.active_drag.read().clone() else {
            self.end_drag();
            return;
        };
        match target {
            DropTargetPayload::BinderSlot {
                page_index,
                slot_index,
                ..
            } => match source {
                DragSourcePayload::BinderSlot {
                    page_index: src_page,
                    slot_index: src_slot,
                    ..
                } => {
                    store.move_or_swap_slot(src_page, src_slot, page_index, slot_index, None);
                }
                DragSourcePayload::CatalogCard { card } => {
                    store.place_card_in_slot(
                        page_index,
                        slot_index,
                        card,
                        PlaceCardOptions {
                            owned: Some(false),
                            ..Default::default()
                        },
                    );
                }
                DragSourcePayload::StagingCard { staged_id, .. } => {
                    store.place_staged_card_in_slot(&staged_id, page_index, slot_index, None);
                }
            },
            DropTargetPayload::StagingTray => match source {
                DragSourcePayload::BinderSlot { slot_key, .. } => {
                    store.move_slot_to_staging(&slot_key);
                }
                DragSourcePayload::CatalogCard { card } => {
                    store.add_card_to_staging(card, false);
                }
                DragSourcePayload::StagingCard { .. } => {}
            },
        }
        self.end_drag();
    }
}

impl Default for DragContext {
    fn default() -> Self {
        Self::new()
    }
}

pub fn use_drag_context() -> DragContext {
    use_context::<DragContext>()
}

/// Floating card preview following the cursor at 60fps during pointer drag.
#[component]
pub fn CardDragOverlay() -> Element {
    let drag = use_drag_context();
    let store = use_studio_store();

    let Some(payload) = drag.active_drag.read().clone() else {
        return rsx! {};
    };

    let card = payload.card();
    let (init_x, init_y) = *drag.initial_pos.read();
    let drag_mode = store.state.read().drag_mode;
    let mode_label = match drag_mode {
        DragMode::Swap => "Swap",
        DragMode::Shift => "Shift",
    };

    let image_src = if !card.image_thumb.is_empty() {
        card.image_thumb.clone()
    } else {
        card.image_large.clone()
    };
    let badge = get_short_variant_badge(card.finish, card.foil_pattern, &card.stamps);
    let badge_class = get_slot_badge_class(card.finish, card.foil_pattern, &card.stamps);
    let initial_transform = format!(
        "transform: translate3d({:.1}px, {:.1}px, 0) rotate(2.5deg) scale(1.04);",
        init_x - 71.0,
        init_y - 99.0
    );

    rsx! {
        div {
            id: "tcg-drag-overlay",
            class: "drag-overlay-card tcg-card-aspect tcg-card-radius",
            style: "{initial_transform}",

            CardImage {
                src: image_src,
                alt: card.name.clone(),
                set_code: Some(card.set_code.clone()),
                collector_number: Some(card.collector_number.clone()),
                eager: true,
            }

            if let Some(label) = badge {
                div { class: "slot-top-bar",
                    span { class: "slot-mini-badge {badge_class}", "{label}" }
                }
            }

            span { class: "drag-overlay-mode", "{mode_label}" }
        }
    }
}

/// Installs the zero-re-render pointer tracking, 6px threshold, 60fps overlay positioning,
/// and `elementsFromPoint` drop target hit-testing bridge in the WebView / browser window.
pub const POINTER_DND_BRIDGE_JS: &str = r#"
(() => {
    if (window.__tcgPointerMoveHandler) {
        window.removeEventListener('pointermove', window.__tcgPointerMoveHandler, true);
        window.removeEventListener('pointerup', window.__tcgPointerUpHandler, true);
        window.removeEventListener('pointercancel', window.__tcgPointerCancelHandler, true);
        window.removeEventListener('blur', window.__tcgPointerCancelHandler, true);
    }

    const THRESHOLD = 6;
    let tracking = false;
    let active = false;
    let startX = 0;
    let startY = 0;
    let curX = 0;
    let curY = 0;
    let lastTarget = null;
    let rafId = 0;

    function hitTest(x, y) {
        const els = document.elementsFromPoint(x, y);
        for (const el of els) {
            if (!el || !el.closest) continue;
            if (el.id === 'tcg-drag-overlay' || el.closest('#tcg-drag-overlay')) continue;
            const edge = el.closest('[data-drop-edge]');
            if (edge) return 'edge:' + edge.getAttribute('data-drop-edge');
            const slot = el.closest('[data-drop-slot]');
            if (slot) return 'slot:' + slot.getAttribute('data-drop-slot');
            const tray = el.closest('[data-drop-tray]');
            if (tray) return 'tray';
        }
        return null;
    }

    function positionOverlay() {
        rafId = 0;
        if (!active) return;
        const el = document.getElementById('tcg-drag-overlay');
        if (el) {
            el.style.transform = `translate3d(${(curX - 71).toFixed(1)}px, ${(curY - 99).toFixed(1)}px, 0) rotate(2.5deg) scale(1.04)`;
        }
    }

    function scheduleOverlayPosition() {
        if (!rafId) {
            rafId = requestAnimationFrame(positionOverlay);
        }
    }

    function resetState() {
        tracking = false;
        active = false;
        lastTarget = null;
        if (rafId) {
            cancelAnimationFrame(rafId);
            rafId = 0;
        }
        document.body.classList.remove('is-card-dragging');
    }

    window.__tcgBeginPointerDrag = (x, y) => {
        tracking = true;
        active = false;
        startX = x;
        startY = y;
        curX = x;
        curY = y;
        lastTarget = null;
    };

    window.__tcgPointerMoveHandler = (e) => {
        if (!tracking) return;
        curX = e.clientX;
        curY = e.clientY;

        if (!active) {
            if (Math.hypot(curX - startX, curY - startY) < THRESHOLD) return;
            active = true;
            document.body.classList.add('is-card-dragging');
            dioxus.send({ kind: 'activate', x: curX, y: curY });
        }

        scheduleOverlayPosition();

        const target = hitTest(curX, curY);
        if (target !== lastTarget) {
            lastTarget = target;
            dioxus.send({ kind: 'hover', target });
        }
    };

    window.__tcgPointerUpHandler = (e) => {
        if (!tracking) return;
        const wasActive = active;
        const target = wasActive ? hitTest(e.clientX, e.clientY) : null;
        resetState();
        if (wasActive) {
            dioxus.send({ kind: 'drop', target });
        } else {
            dioxus.send({ kind: 'cancel' });
        }
    };

    window.__tcgPointerCancelHandler = () => {
        if (!tracking) return;
        resetState();
        dioxus.send({ kind: 'cancel' });
    };

    window.addEventListener('pointermove', window.__tcgPointerMoveHandler, true);
    window.addEventListener('pointerup', window.__tcgPointerUpHandler, true);
    window.addEventListener('pointercancel', window.__tcgPointerCancelHandler, true);
    window.addEventListener('blur', window.__tcgPointerCancelHandler, true);
})();
"#;
