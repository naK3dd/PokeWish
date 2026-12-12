use std::collections::BTreeMap;

use chrono::Utc;
use dioxus::prelude::*;
use uuid::Uuid;

use crate::domain::{
    build_spreads, delete_binder_page, find_next_empty_slot, get_grid_dimensions,
    insert_blank_page, make_slot_key, parse_and_validate_backup, reflow_binder_grid,
    shift_insert_slot, swap_binder_slots, Binder, BinderBackupPayload, BinderGridPreset,
    BinderSlot, BinderThemeId, CardCondition, CardVariant, DragMode, GhostCardStyle,
    PlacedCardSnapshot, SlotOwnershipFilter, StagedCard, TCGGame,
};
use crate::services::storage::WorkspaceSnapshot;
use crate::store::seed_data::{create_starter_binders, create_starter_staging_tray};

pub const MAX_HISTORY: usize = 50;

#[derive(Debug, Clone, PartialEq)]
pub struct HistorySnapshot {
    pub binders: Vec<Binder>,
    pub staging_tray: Vec<StagedCard>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastTone {
    Default,
    Success,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastNotice {
    pub id: String,
    pub message: String,
    pub tone: ToastTone,
}

#[derive(Debug, Clone)]
pub struct CreateBinderInput {
    pub title: String,
    pub description: Option<String>,
    pub grid_preset: BinderGridPreset,
    pub page_count: usize,
    pub first_page_single: bool,
    pub theme: BinderThemeId,
}

#[derive(Debug, Clone, Default)]
pub struct UpdateBinderSettingsPatch {
    pub title: Option<String>,
    pub description: Option<String>,
    pub grid_preset: Option<BinderGridPreset>,
    pub first_page_single: Option<bool>,
    pub theme: Option<BinderThemeId>,
}

#[derive(Debug, Clone, Default)]
pub struct PlaceCardOptions {
    pub owned: Option<bool>,
    pub condition: Option<CardCondition>,
    pub note: Option<String>,
    pub mode: Option<DragMode>,
}

#[derive(Debug, Clone, Default)]
pub struct SlotDetailsPatch {
    pub owned: Option<bool>,
    pub condition: Option<CardCondition>,
    pub note: Option<Option<String>>,
    pub variant: Option<CardVariant>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportBackupResult {
    pub ok: bool,
    pub error: Option<String>,
    pub imported_count: usize,
}

#[derive(Debug, Clone)]
pub struct BinderState {
    pub initialized: bool,
    pub binders: Vec<Binder>,
    pub active_binder_id: String,
    pub staging_tray: Vec<StagedCard>,
    pub active_spread_index: usize,
    pub drag_mode: DragMode,
    pub ownership_filter: SlotOwnershipFilter,
    pub ghost_card_style: GhostCardStyle,
    pub show_prices_on_cards: bool,
    pub selected_slot_keys: Vec<String>,
    pub inspected_slot_key: Option<String>,
    pub search_drawer_open: bool,
    pub staging_tray_open: bool,
    pub export_modal_open: bool,
    pub settings_modal_open: bool,
    pub overview_modal_open: bool,
    pub past: Vec<HistorySnapshot>,
    pub future: Vec<HistorySnapshot>,
    pub toast: Option<ToastNotice>,
}

fn short_id(prefix: &str) -> String {
    let raw = Uuid::new_v4().to_string();
    format!("{prefix}-{}", &raw[..8])
}

fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

impl Default for BinderState {
    fn default() -> Self {
        let initial_binders = create_starter_binders();
        let active_id = initial_binders
            .first()
            .map(|b| b.id.clone())
            .unwrap_or_else(|| "binder-kanto-151".to_string());
        Self {
            initialized: false,
            binders: initial_binders,
            active_binder_id: active_id,
            staging_tray: create_starter_staging_tray(),
            active_spread_index: 0,
            drag_mode: DragMode::Swap,
            ownership_filter: SlotOwnershipFilter::All,
            ghost_card_style: GhostCardStyle::Dimmed,
            show_prices_on_cards: true,
            selected_slot_keys: Vec::new(),
            inspected_slot_key: None,
            search_drawer_open: true,
            staging_tray_open: true,
            export_modal_open: false,
            settings_modal_open: false,
            overview_modal_open: false,
            past: Vec::new(),
            future: Vec::new(),
            toast: None,
        }
    }
}

impl BinderState {
    pub fn active_binder(&self) -> &Binder {
        self.binders
            .iter()
            .find(|b| b.id == self.active_binder_id)
            .unwrap_or(&self.binders[0])
    }

    pub fn active_binder_idx(&self) -> usize {
        self.binders
            .iter()
            .position(|b| b.id == self.active_binder_id)
            .unwrap_or(0)
    }

    pub fn slot_by_key(&self, slot_key: &str) -> Option<&BinderSlot> {
        self.active_binder().slots.get(slot_key)
    }

    pub fn any_modal_open(&self) -> bool {
        self.inspected_slot_key.is_some()
            || self.export_modal_open
            || self.settings_modal_open
            || self.overview_modal_open
    }

    pub fn to_workspace_snapshot(&self) -> WorkspaceSnapshot {
        WorkspaceSnapshot {
            binders: self.binders.clone(),
            active_binder_id: Some(self.active_binder_id.clone()),
            staging_tray: self.staging_tray.clone(),
            updated_at: now_iso(),
        }
    }

    pub fn apply_hydrated(&mut self, saved: Option<WorkspaceSnapshot>) -> bool {
        if let Some(snap) = saved
            && !snap.binders.is_empty()
        {
            let valid_active = snap
                .active_binder_id
                .filter(|id| snap.binders.iter().any(|b| &b.id == id))
                .unwrap_or_else(|| snap.binders[0].id.clone());
            self.binders = snap.binders;
            self.active_binder_id = valid_active;
            self.staging_tray = snap.staging_tray;
            self.initialized = true;
            return false;
        }
        self.initialized = true;
        true
    }

    fn push_history(&mut self) {
        self.past.push(HistorySnapshot {
            binders: self.binders.clone(),
            staging_tray: self.staging_tray.clone(),
        });
        if self.past.len() > MAX_HISTORY {
            let overflow = self.past.len() - MAX_HISTORY;
            self.past.drain(0..overflow);
        }
        self.future.clear();
    }

    pub fn set_toast(&mut self, message: impl Into<String>, tone: ToastTone) {
        self.toast = Some(ToastNotice {
            id: Uuid::new_v4().to_string(),
            message: message.into(),
            tone,
        });
    }

    pub fn clear_toast(&mut self) {
        self.toast = None;
    }

    pub fn set_active_binder(&mut self, binder_id: &str) {
        if self.binders.iter().any(|b| b.id == binder_id) {
            self.active_binder_id = binder_id.to_string();
            self.active_spread_index = 0;
            self.selected_slot_keys.clear();
            self.inspected_slot_key = None;
        }
    }

    pub fn set_active_spread_index(&mut self, index: usize) {
        let active = self.active_binder();
        let spreads = build_spreads(active.page_count, active.first_page_single);
        let max_idx = spreads.len().saturating_sub(1);
        self.active_spread_index = index.min(max_idx);
    }

    pub fn step_spread(&mut self, delta: isize) {
        let next = (self.active_spread_index as isize + delta).max(0) as usize;
        self.set_active_spread_index(next);
    }

    pub fn toggle_drag_mode(&mut self) {
        self.drag_mode = match self.drag_mode {
            DragMode::Swap => DragMode::Shift,
            DragMode::Shift => DragMode::Swap,
        };
        let msg = match self.drag_mode {
            DragMode::Shift => "Shift-Insert mode: dropping ripples cards forward",
            DragMode::Swap => "Swap mode: dropping exchanges two pockets",
        };
        self.set_toast(msg, ToastTone::Default);
    }

    pub fn toggle_select_slot(&mut self, slot_key: &str, multi: bool) {
        if !multi {
            if self.selected_slot_keys.len() == 1 && self.selected_slot_keys[0] == slot_key {
                self.selected_slot_keys.clear();
            } else {
                self.selected_slot_keys = vec![slot_key.to_string()];
            }
        } else if let Some(pos) = self.selected_slot_keys.iter().position(|k| k == slot_key) {
            self.selected_slot_keys.remove(pos);
        } else {
            self.selected_slot_keys.push(slot_key.to_string());
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected_slot_keys.clear();
    }

    pub fn create_binder(&mut self, input: CreateBinderInput) {
        self.push_history();
        let (cols, rows) = get_grid_dimensions(input.grid_preset);
        let now = now_iso();
        let title = {
            let t = input.title.trim();
            if t.is_empty() {
                "Untitled Folio".to_string()
            } else {
                t.to_string()
            }
        };
        let description = input
            .description
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .to_string();
        let new_binder = Binder {
            id: short_id("binder"),
            title: title.clone(),
            description,
            game: TCGGame::Pokemon,
            cols,
            rows,
            page_count: input.page_count.clamp(2, 40),
            first_page_single: input.first_page_single,
            theme: input.theme,
            slots: BTreeMap::new(),
            created_at: now.clone(),
            updated_at: now,
        };
        self.active_binder_id = new_binder.id.clone();
        self.binders.push(new_binder);
        self.active_spread_index = 0;
        self.selected_slot_keys.clear();
        self.set_toast(format!("Created \"{title}\""), ToastTone::Success);
    }

    pub fn update_active_binder_settings(&mut self, patch: UpdateBinderSettingsPatch) {
        self.push_history();
        let idx = self.active_binder_idx();
        let now = now_iso();
        let b = &mut self.binders[idx];

        if let Some(title) = patch.title {
            let trimmed = title.trim();
            if !trimmed.is_empty() {
                b.title = trimmed.to_string();
            }
        }
        if let Some(description) = patch.description {
            b.description = description.trim().to_string();
        }
        if let Some(first_page_single) = patch.first_page_single {
            b.first_page_single = first_page_single;
        }
        if let Some(theme) = patch.theme {
            b.theme = theme;
        }
        if let Some(preset) = patch.grid_preset {
            let (new_cols, new_rows) = get_grid_dimensions(preset);
            if new_cols != b.cols || new_rows != b.rows {
                let reflowed =
                    reflow_binder_grid(&b.slots, b.cols, b.rows, new_cols, new_rows, b.page_count);
                b.cols = new_cols;
                b.rows = new_rows;
                b.slots = reflowed.slots;
                b.page_count = reflowed.page_count;
            }
        }
        b.updated_at = now;
        let spreads = build_spreads(b.page_count, b.first_page_single);
        self.active_spread_index = self.active_spread_index.min(spreads.len().saturating_sub(1));
        self.set_toast("Binder settings saved", ToastTone::Success);
    }

    pub fn delete_binder(&mut self, binder_id: &str) {
        if self.binders.len() <= 1 {
            self.set_toast("Keep at least one binder in your studio", ToastTone::Warning);
            return;
        }
        self.push_history();
        self.binders.retain(|b| b.id != binder_id);
        if self.active_binder_id == binder_id
            && let Some(first) = self.binders.first()
        {
            self.active_binder_id = first.id.clone();
        }
        self.active_spread_index = 0;
        self.selected_slot_keys.clear();
        self.inspected_slot_key = None;
        self.set_toast("Binder deleted", ToastTone::Default);
    }

    pub fn add_page_to_active_binder(&mut self, at_index: Option<usize>) {
        self.push_history();
        let idx = self.active_binder_idx();
        let now = now_iso();
        let b = &mut self.binders[idx];
        match at_index {
            None => {
                b.page_count += 2;
                b.updated_at = now;
                self.set_toast("Added 2-page binder leaf", ToastTone::Success);
            }
            Some(at) if at >= b.page_count => {
                b.page_count += 2;
                b.updated_at = now;
                self.set_toast(format!("Inserted blank Page {}", at + 1), ToastTone::Success);
            }
            Some(at) => {
                let res = insert_blank_page(&b.slots, b.page_count, at);
                b.slots = res.slots;
                b.page_count = res.page_count;
                b.updated_at = now;
                self.set_toast(format!("Inserted blank Page {}", at + 1), ToastTone::Success);
            }
        }
    }

    pub fn remove_page_from_active_binder(&mut self, page_index: usize) {
        let idx = self.active_binder_idx();
        if self.binders[idx].page_count <= 1 {
            return;
        }
        self.push_history();
        let now = now_iso();
        let res = {
            let b = &self.binders[idx];
            delete_binder_page(&b.slots, b.page_count, page_index)
        };
        let rescued_count = res.removed_slots.len();
        let mut rescued: Vec<StagedCard> = res
            .removed_slots
            .into_iter()
            .map(|slot| StagedCard {
                id: short_id("rescued"),
                card: slot.card,
                owned: slot.owned,
                condition: slot.condition,
                note: slot.note,
                staged_at: now.clone(),
            })
            .collect();
        if !rescued.is_empty() {
            rescued.append(&mut self.staging_tray);
            self.staging_tray = rescued;
            self.staging_tray_open = true;
        }
        let b = &mut self.binders[idx];
        b.slots = res.slots;
        b.page_count = res.page_count;
        b.updated_at = now;
        let spreads = build_spreads(b.page_count, b.first_page_single);
        self.active_spread_index = self.active_spread_index.min(spreads.len().saturating_sub(1));
        self.selected_slot_keys.clear();
        self.inspected_slot_key = None;

        if rescued_count > 0 {
            let suffix = if rescued_count > 1 { "s" } else { "" };
            self.set_toast(
                format!(
                    "Removed Page {} ({rescued_count} card{suffix} moved to Staging Tray)",
                    page_index + 1
                ),
                ToastTone::Default,
            );
        } else {
            self.set_toast(format!("Removed Page {}", page_index + 1), ToastTone::Default);
        }
    }

    pub fn place_card_in_slot(
        &mut self,
        page_index: usize,
        slot_index: usize,
        card: PlacedCardSnapshot,
        options: PlaceCardOptions,
    ) {
        self.push_history();
        let idx = self.active_binder_idx();
        let mode = options.mode.unwrap_or(self.drag_mode);
        let now = now_iso();
        let card_name = card.name.clone();
        let new_slot = BinderSlot {
            id: short_id("slot"),
            page_index,
            slot_index,
            card,
            owned: options.owned.unwrap_or(false),
            condition: options.condition.unwrap_or(CardCondition::NM),
            note: options.note,
            added_at: now.clone(),
        };
        let key = make_slot_key(page_index, slot_index);
        let b = &mut self.binders[idx];
        if mode == DragMode::Shift && b.slots.contains_key(&key) {
            let res = shift_insert_slot(
                &b.slots,
                b.cols * b.rows,
                b.page_count,
                page_index,
                slot_index,
                new_slot,
                None,
            );
            b.slots = res.slots;
            b.page_count = res.page_count;
        } else {
            b.slots.insert(key, new_slot);
            if page_index + 1 > b.page_count {
                b.page_count = page_index + 1;
            }
        }
        b.updated_at = now;
        self.set_toast(
            format!("Placed {card_name} on Page {}", page_index + 1),
            ToastTone::Success,
        );
    }

    pub fn quick_add_card_to_binder(&mut self, card: PlacedCardSnapshot, owned: bool) {
        self.push_history();
        let idx = self.active_binder_idx();
        let preferred_page = {
            let b = &self.binders[idx];
            let spreads = build_spreads(b.page_count, b.first_page_single);
            let cur = spreads.get(self.active_spread_index);
            cur.and_then(|s| s.left_page.or(s.right_page)).unwrap_or(0)
        };
        let spot = find_next_empty_slot(&self.binders[idx], preferred_page);
        let now = now_iso();
        let card_name = card.name.clone();
        let key = make_slot_key(spot.page_index, spot.slot_index);
        let b = &mut self.binders[idx];
        if spot.needs_new_page {
            b.page_count = spot.page_index + 1;
        }
        b.slots.insert(
            key,
            BinderSlot {
                id: short_id("slot"),
                page_index: spot.page_index,
                slot_index: spot.slot_index,
                card,
                owned,
                condition: CardCondition::NM,
                note: None,
                added_at: now.clone(),
            },
        );
        b.updated_at = now;
        self.set_toast(
            format!(
                "Added {card_name} to Page {}, Pocket #{}",
                spot.page_index + 1,
                spot.slot_index + 1
            ),
            ToastTone::Success,
        );
    }

    pub fn move_or_swap_slot(
        &mut self,
        source_page: usize,
        source_slot: usize,
        target_page: usize,
        target_slot: usize,
        override_mode: Option<DragMode>,
    ) {
        let src_key = make_slot_key(source_page, source_slot);
        let dst_key = make_slot_key(target_page, target_slot);
        if src_key == dst_key {
            return;
        }
        let idx = self.active_binder_idx();
        let Some(source_item) = self.binders[idx].slots.get(&src_key).cloned() else {
            return;
        };

        self.push_history();
        let mode = override_mode.unwrap_or(self.drag_mode);
        let now = now_iso();
        let b = &mut self.binders[idx];

        if mode == DragMode::Shift && b.slots.contains_key(&dst_key) {
            let res = shift_insert_slot(
                &b.slots,
                b.cols * b.rows,
                b.page_count,
                target_page,
                target_slot,
                source_item,
                Some(&src_key),
            );
            b.slots = res.slots;
            b.page_count = res.page_count;
        } else {
            b.slots = swap_binder_slots(&b.slots, source_page, source_slot, target_page, target_slot);
        }
        b.updated_at = now;
        self.selected_slot_keys.clear();
    }

    pub fn remove_slot(&mut self, slot_key: &str) {
        let idx = self.active_binder_idx();
        if !self.binders[idx].slots.contains_key(slot_key) {
            return;
        }
        self.push_history();
        let b = &mut self.binders[idx];
        b.slots.remove(slot_key);
        b.updated_at = now_iso();
        self.selected_slot_keys.retain(|k| k != slot_key);
        if self.inspected_slot_key.as_deref() == Some(slot_key) {
            self.inspected_slot_key = None;
        }
    }

    pub fn remove_selected_slots(&mut self) {
        if self.selected_slot_keys.is_empty() {
            return;
        }
        self.push_history();
        let idx = self.active_binder_idx();
        let count = self.selected_slot_keys.len();
        let keys: Vec<String> = std::mem::take(&mut self.selected_slot_keys);
        let b = &mut self.binders[idx];
        for key in &keys {
            b.slots.remove(key);
            if self.inspected_slot_key.as_deref() == Some(key.as_str()) {
                self.inspected_slot_key = None;
            }
        }
        b.updated_at = now_iso();
        let suffix = if count > 1 { "s" } else { "" };
        self.set_toast(format!("Removed {count} card{suffix}"), ToastTone::Default);
    }

    pub fn toggle_slot_owned(&mut self, slot_key: &str) {
        let idx = self.active_binder_idx();
        if !self.binders[idx].slots.contains_key(slot_key) {
            return;
        }
        self.push_history();
        let b = &mut self.binders[idx];
        if let Some(slot) = b.slots.get_mut(slot_key) {
            slot.owned = !slot.owned;
        }
        b.updated_at = now_iso();
    }

    pub fn update_slot_details(&mut self, slot_key: &str, patch: SlotDetailsPatch) {
        let idx = self.active_binder_idx();
        if !self.binders[idx].slots.contains_key(slot_key) {
            return;
        }
        self.push_history();
        let b = &mut self.binders[idx];
        if let Some(slot) = b.slots.get_mut(slot_key) {
            if let Some(owned) = patch.owned {
                slot.owned = owned;
            }
            if let Some(condition) = patch.condition {
                slot.condition = condition;
            }
            if let Some(note) = patch.note {
                slot.note = note;
            }
            if let Some(variant) = patch.variant {
                slot.card.variant_id = variant.id;
                slot.card.finish = variant.finish;
                slot.card.foil_pattern = variant.foil_pattern;
                slot.card.stamps = variant.stamps;
                slot.card.variant_label = variant.label;
                slot.card.tcgplayer_product_id = variant.tcgplayer_product_id;
                slot.card.tcgplayer_sub_type = variant.tcgplayer_sub_type;
                slot.card.cardmarket_product_id = variant.cardmarket_product_id;
                slot.card.market_price_usd = variant.pricing.tcgplayer_market_usd;
                slot.card.cardmarket_eur = variant.pricing.cardmarket_trend_eur;
            }
        }
        b.updated_at = now_iso();
    }

    pub fn mark_page_owned(&mut self, page_index: usize, owned: bool) {
        self.push_history();
        let idx = self.active_binder_idx();
        let b = &mut self.binders[idx];
        for slot in b.slots.values_mut() {
            if slot.page_index == page_index {
                slot.owned = owned;
            }
        }
        b.updated_at = now_iso();
        let label = if owned { "Owned" } else { "Missing / Wishlist" };
        self.set_toast(format!("Marked Page {} as {label}", page_index + 1), ToastTone::Default);
    }

    pub fn move_slot_to_staging(&mut self, slot_key: &str) {
        let idx = self.active_binder_idx();
        let Some(slot) = self.binders[idx].slots.get(slot_key).cloned() else {
            return;
        };
        self.push_history();
        let now = now_iso();
        let card_name = slot.card.name.clone();
        let b = &mut self.binders[idx];
        b.slots.remove(slot_key);
        b.updated_at = now.clone();
        self.staging_tray.insert(
            0,
            StagedCard {
                id: short_id("stage"),
                card: slot.card,
                owned: slot.owned,
                condition: slot.condition,
                note: slot.note,
                staged_at: now,
            },
        );
        self.staging_tray_open = true;
        self.selected_slot_keys.retain(|k| k != slot_key);
        if self.inspected_slot_key.as_deref() == Some(slot_key) {
            self.inspected_slot_key = None;
        }
        self.set_toast(format!("Parked {card_name} on Desk Tray"), ToastTone::Default);
    }

    pub fn add_card_to_staging(&mut self, card: PlacedCardSnapshot, owned: bool) {
        self.push_history();
        let card_name = card.name.clone();
        self.staging_tray.insert(
            0,
            StagedCard {
                id: short_id("stage"),
                card,
                owned,
                condition: CardCondition::NM,
                note: None,
                staged_at: now_iso(),
            },
        );
        self.staging_tray_open = true;
        self.set_toast(format!("Added {card_name} to Desk Tray"), ToastTone::Default);
    }

    pub fn place_staged_card_in_slot(
        &mut self,
        staged_id: &str,
        page_index: usize,
        slot_index: usize,
        override_mode: Option<DragMode>,
    ) {
        let Some(pos) = self.staging_tray.iter().position(|s| s.id == staged_id) else {
            return;
        };
        self.push_history();
        let staged = self.staging_tray.remove(pos);
        let now = now_iso();
        let incoming = BinderSlot {
            id: short_id("slot"),
            page_index,
            slot_index,
            card: staged.card,
            owned: staged.owned,
            condition: staged.condition,
            note: staged.note,
            added_at: now.clone(),
        };
        let mode = override_mode.unwrap_or(self.drag_mode);
        let dst_key = make_slot_key(page_index, slot_index);
        let idx = self.active_binder_idx();
        let existing = self.binders[idx].slots.get(&dst_key).cloned();

        let b = &mut self.binders[idx];
        if mode == DragMode::Shift && existing.is_some() {
            let res = shift_insert_slot(
                &b.slots,
                b.cols * b.rows,
                b.page_count,
                page_index,
                slot_index,
                incoming,
                None,
            );
            b.slots = res.slots;
            b.page_count = res.page_count;
        } else {
            b.slots.insert(dst_key, incoming);
            if let Some(displaced) = existing {
                self.staging_tray.insert(
                    0,
                    StagedCard {
                        id: short_id("stage"),
                        card: displaced.card,
                        owned: displaced.owned,
                        condition: displaced.condition,
                        note: displaced.note,
                        staged_at: now.clone(),
                    },
                );
            }
        }
        b.updated_at = now;
    }

    pub fn remove_from_staging(&mut self, staged_id: &str) {
        if !self.staging_tray.iter().any(|s| s.id == staged_id) {
            return;
        }
        self.push_history();
        self.staging_tray.retain(|s| s.id != staged_id);
    }

    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.past.pop() else {
            return false;
        };
        self.future.insert(
            0,
            HistorySnapshot {
                binders: self.binders.clone(),
                staging_tray: self.staging_tray.clone(),
            },
        );
        if self.future.len() > MAX_HISTORY {
            self.future.truncate(MAX_HISTORY);
        }
        self.binders = previous.binders;
        self.staging_tray = previous.staging_tray;
        if !self.binders.iter().any(|b| b.id == self.active_binder_id)
            && let Some(first) = self.binders.first()
        {
            self.active_binder_id = first.id.clone();
        }
        self.selected_slot_keys.clear();
        self.set_toast("Undid last action", ToastTone::Default);
        true
    }

    pub fn redo(&mut self) -> bool {
        if self.future.is_empty() {
            return false;
        }
        let next = self.future.remove(0);
        self.past.push(HistorySnapshot {
            binders: self.binders.clone(),
            staging_tray: self.staging_tray.clone(),
        });
        if self.past.len() > MAX_HISTORY {
            let overflow = self.past.len() - MAX_HISTORY;
            self.past.drain(0..overflow);
        }
        self.binders = next.binders;
        self.staging_tray = next.staging_tray;
        if !self.binders.iter().any(|b| b.id == self.active_binder_id)
            && let Some(first) = self.binders.first()
        {
            self.active_binder_id = first.id.clone();
        }
        self.selected_slot_keys.clear();
        self.set_toast("Redid action", ToastTone::Default);
        true
    }

    pub fn export_backup_json(&self) -> String {
        let payload = BinderBackupPayload {
            schema_version: 1,
            exported_at: now_iso(),
            binders: self.binders.clone(),
        };
        serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn import_backup_json(&mut self, json_text: &str) -> ImportBackupResult {
        match parse_and_validate_backup(json_text) {
            Ok(parsed) => {
                let count = parsed.binders.len();
                self.push_history();
                self.active_binder_id = parsed.binders[0].id.clone();
                self.binders = parsed.binders;
                self.active_spread_index = 0;
                self.selected_slot_keys.clear();
                self.inspected_slot_key = None;
                let suffix = if count > 1 { "s" } else { "" };
                self.set_toast(format!("Imported {count} binder{suffix}"), ToastTone::Success);
                ImportBackupResult {
                    ok: true,
                    error: None,
                    imported_count: count,
                }
            }
            Err(err) => ImportBackupResult {
                ok: false,
                error: Some(err),
                imported_count: 0,
            },
        }
    }

    pub fn reset_demo_workspace(&mut self) {
        self.push_history();
        let starters = create_starter_binders();
        self.active_binder_id = starters[0].id.clone();
        self.binders = starters;
        self.staging_tray = create_starter_staging_tray();
        self.active_spread_index = 0;
        self.selected_slot_keys.clear();
        self.inspected_slot_key = None;
        self.set_toast("Restored starter showcase binders", ToastTone::Default);
    }

    pub fn handle_escape(&mut self) {
        if self.inspected_slot_key.is_some() {
            self.inspected_slot_key = None;
        } else if self.export_modal_open {
            self.export_modal_open = false;
        } else if self.settings_modal_open {
            self.settings_modal_open = false;
        } else if self.overview_modal_open {
            self.overview_modal_open = false;
        } else if !self.selected_slot_keys.is_empty() {
            self.selected_slot_keys.clear();
        }
    }
}

/// Copy-able reactive handle provided to the Dioxus component tree via context.
#[derive(Clone, Copy)]
pub struct StudioStore {
    pub state: Signal<BinderState>,
    pub persist_epoch: Signal<u64>,
}

impl StudioStore {
    pub fn new() -> Self {
        Self {
            state: Signal::new(BinderState::default()),
            persist_epoch: Signal::new(0),
        }
    }

    fn bump_persist(&mut self) {
        if self.state.read().initialized {
            let next = *self.persist_epoch.read() + 1;
            self.persist_epoch.set(next);
        }
    }

    pub fn mutate_and_persist<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut BinderState) -> R,
    {
        let res = f(&mut self.state.write());
        self.bump_persist();
        res
    }

    pub fn mutate<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut BinderState) -> R,
    {
        f(&mut self.state.write())
    }

    pub fn apply_hydrated(&mut self, saved: Option<WorkspaceSnapshot>) {
        let needs_initial_save = self.state.write().apply_hydrated(saved);
        if needs_initial_save {
            self.bump_persist();
        }
    }

    pub fn set_active_binder(&mut self, binder_id: &str) {
        self.mutate_and_persist(|s| s.set_active_binder(binder_id));
    }

    pub fn set_active_spread_index(&mut self, index: usize) {
        self.mutate(|s| s.set_active_spread_index(index));
    }

    pub fn step_spread(&mut self, delta: isize) {
        self.mutate(|s| s.step_spread(delta));
    }

    pub fn set_drag_mode(&mut self, mode: DragMode) {
        self.mutate(|s| s.drag_mode = mode);
    }

    pub fn toggle_drag_mode(&mut self) {
        self.mutate(|s| s.toggle_drag_mode());
    }

    pub fn set_ownership_filter(&mut self, filter: SlotOwnershipFilter) {
        self.mutate(|s| s.ownership_filter = filter);
    }

    pub fn cycle_ghost_card_style(&mut self) {
        self.mutate(|s| s.ghost_card_style = s.ghost_card_style.next());
    }

    pub fn toggle_show_prices_on_cards(&mut self) {
        self.mutate(|s| s.show_prices_on_cards = !s.show_prices_on_cards);
    }

    pub fn set_search_drawer_open(&mut self, open: bool) {
        self.mutate(|s| s.search_drawer_open = open);
    }

    pub fn set_staging_tray_open(&mut self, open: bool) {
        self.mutate(|s| s.staging_tray_open = open);
    }

    pub fn set_export_modal_open(&mut self, open: bool) {
        self.mutate(|s| s.export_modal_open = open);
    }

    pub fn set_settings_modal_open(&mut self, open: bool) {
        self.mutate(|s| s.settings_modal_open = open);
    }

    pub fn set_overview_modal_open(&mut self, open: bool) {
        self.mutate(|s| s.overview_modal_open = open);
    }

    pub fn set_inspected_slot_key(&mut self, key: Option<String>) {
        self.mutate(|s| s.inspected_slot_key = key);
    }

    pub fn show_toast(&mut self, message: impl Into<String>, tone: ToastTone) {
        self.mutate(|s| s.set_toast(message, tone));
    }

    pub fn clear_toast(&mut self) {
        self.mutate(|s| s.clear_toast());
    }

    pub fn toggle_select_slot(&mut self, slot_key: &str, multi: bool) {
        self.mutate(|s| s.toggle_select_slot(slot_key, multi));
    }

    pub fn clear_selection(&mut self) {
        self.mutate(|s| s.clear_selection());
    }

    pub fn create_binder(&mut self, input: CreateBinderInput) {
        self.mutate_and_persist(|s| s.create_binder(input));
    }

    pub fn update_active_binder_settings(&mut self, patch: UpdateBinderSettingsPatch) {
        self.mutate_and_persist(|s| s.update_active_binder_settings(patch));
    }

    pub fn delete_binder(&mut self, binder_id: &str) {
        self.mutate_and_persist(|s| s.delete_binder(binder_id));
    }

    pub fn add_page_to_active_binder(&mut self, at_index: Option<usize>) {
        self.mutate_and_persist(|s| s.add_page_to_active_binder(at_index));
    }

    pub fn remove_page_from_active_binder(&mut self, page_index: usize) {
        self.mutate_and_persist(|s| s.remove_page_from_active_binder(page_index));
    }

    pub fn place_card_in_slot(
        &mut self,
        page_index: usize,
        slot_index: usize,
        card: PlacedCardSnapshot,
        options: PlaceCardOptions,
    ) {
        self.mutate_and_persist(|s| s.place_card_in_slot(page_index, slot_index, card, options));
    }

    pub fn quick_add_card_to_binder(&mut self, card: PlacedCardSnapshot, owned: bool) {
        self.mutate_and_persist(|s| s.quick_add_card_to_binder(card, owned));
    }

    pub fn move_or_swap_slot(
        &mut self,
        source_page: usize,
        source_slot: usize,
        target_page: usize,
        target_slot: usize,
        override_mode: Option<DragMode>,
    ) {
        self.mutate_and_persist(|s| {
            s.move_or_swap_slot(source_page, source_slot, target_page, target_slot, override_mode)
        });
    }

    pub fn remove_slot(&mut self, slot_key: &str) {
        self.mutate_and_persist(|s| s.remove_slot(slot_key));
    }

    pub fn remove_selected_slots(&mut self) {
        self.mutate_and_persist(|s| s.remove_selected_slots());
    }

    pub fn toggle_slot_owned(&mut self, slot_key: &str) {
        self.mutate_and_persist(|s| s.toggle_slot_owned(slot_key));
    }

    pub fn update_slot_details(&mut self, slot_key: &str, patch: SlotDetailsPatch) {
        self.mutate_and_persist(|s| s.update_slot_details(slot_key, patch));
    }

    pub fn mark_page_owned(&mut self, page_index: usize, owned: bool) {
        self.mutate_and_persist(|s| s.mark_page_owned(page_index, owned));
    }

    pub fn move_slot_to_staging(&mut self, slot_key: &str) {
        self.mutate_and_persist(|s| s.move_slot_to_staging(slot_key));
    }

    pub fn add_card_to_staging(&mut self, card: PlacedCardSnapshot, owned: bool) {
        self.mutate_and_persist(|s| s.add_card_to_staging(card, owned));
    }

    pub fn place_staged_card_in_slot(
        &mut self,
        staged_id: &str,
        page_index: usize,
        slot_index: usize,
        override_mode: Option<DragMode>,
    ) {
        self.mutate_and_persist(|s| {
            s.place_staged_card_in_slot(staged_id, page_index, slot_index, override_mode)
        });
    }

    pub fn remove_from_staging(&mut self, staged_id: &str) {
        self.mutate_and_persist(|s| s.remove_from_staging(staged_id));
    }

    pub fn undo(&mut self) {
        if self.mutate(|s| s.undo()) {
            self.bump_persist();
        }
    }

    pub fn redo(&mut self) {
        if self.mutate(|s| s.redo()) {
            self.bump_persist();
        }
    }

    pub fn export_backup_json(&self) -> String {
        self.state.read().export_backup_json()
    }

    pub fn import_backup_json(&mut self, json_text: &str) -> ImportBackupResult {
        let res = self.mutate(|s| s.import_backup_json(json_text));
        if res.ok {
            self.bump_persist();
        }
        res
    }

    pub fn reset_demo_workspace(&mut self) {
        self.mutate_and_persist(|s| s.reset_demo_workspace());
    }

    pub fn handle_escape(&mut self) {
        self.mutate(|s| s.handle_escape());
    }
}

impl Default for StudioStore {
    fn default() -> Self {
        Self::new()
    }
}

pub fn use_studio_store() -> StudioStore {
    use_context::<StudioStore>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starter_state_loads_expected_seed_binders_and_tray() {
        let state = BinderState::default();
        assert_eq!(state.binders.len(), 2);
        assert_eq!(state.active_binder().id, "binder-kanto-151");
        assert_eq!(state.active_binder().slots.len(), 25);
        assert_eq!(state.binders[1].slots.len(), 3);
        assert_eq!(state.staging_tray.len(), 2);
    }

    #[test]
    fn undo_and_redo_restore_binder_mutations() {
        let mut state = BinderState::default();
        let initial_owned = state.slot_by_key("0:0").unwrap().owned;
        state.toggle_slot_owned("0:0");
        assert_eq!(state.slot_by_key("0:0").unwrap().owned, !initial_owned);
        assert_eq!(state.past.len(), 1);
        assert!(state.undo());
        assert_eq!(state.slot_by_key("0:0").unwrap().owned, initial_owned);
        assert_eq!(state.future.len(), 1);
        assert!(state.redo());
        assert_eq!(state.slot_by_key("0:0").unwrap().owned, !initial_owned);
    }

    #[test]
    fn delete_page_rescues_cards_into_staging_tray() {
        let mut state = BinderState::default();
        let tray_before = state.staging_tray.len();
        state.remove_page_from_active_binder(0);
        // Page 0 had 9 cards in starter Kanto 151 binder
        assert_eq!(state.staging_tray.len(), tray_before + 9);
        assert_eq!(state.active_binder().page_count, 5);
    }

    #[test]
    fn backup_export_and_import_roundtrip() {
        let mut state = BinderState::default();
        let json = state.export_backup_json();
        let res = state.import_backup_json(&json);
        assert!(res.ok);
        assert_eq!(res.imported_count, 2);
    }

    #[test]
    fn staged_swap_displaces_existing_binder_card_back_to_tray() {
        let mut state = BinderState::default();
        let staged_id = state.staging_tray[0].id.clone();
        let original_at_0_0 = state.slot_by_key("0:0").unwrap().card.card_id.clone();
        let staged_card_id = state.staging_tray[0].card.card_id.clone();

        state.place_staged_card_in_slot(&staged_id, 0, 0, Some(DragMode::Swap));

        assert_eq!(state.slot_by_key("0:0").unwrap().card.card_id, staged_card_id);
        assert_eq!(state.staging_tray[0].card.card_id, original_at_0_0);
    }
}
