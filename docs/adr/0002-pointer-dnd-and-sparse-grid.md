# ADR 0002: Pointer-Based Drag-and-Drop & Sparse `pageIndex:slotIndex` Grid Model

- **Status:** Accepted (Implemented in `pokewish` v2.0.0)
- **Date:** 2026-12-12
- **Deciders:** PokéWish Engineering
- **Related Files:** [src/features/dnd.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/features/dnd.rs), [src/domain/grid_math.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/domain/grid_math.rs), [src/features/binder/spread_view.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/features/binder/spread_view.rs), [assets/styles/modals.css](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/assets/styles/modals.css)

---

## Context

A virtual Pokémon TCG binder must feel like sliding physical sleeved cards across archival binder pockets. Two foundational decisions govern whether that interaction feels trustworthy and tactile:

1. **How dragging works across desktop WebView2 and browsers**:
   Standard HTML5 Drag-and-Drop (`draggable="true"`, `dragstart`, `dragover`, `drop`) exhibits severe reliability issues in **Windows WebView2** and Dioxus desktop apps:
   - Inconsistent `dataTransfer` payload delivery across drag events.
   - Ghost images clipped, opaque, or rendered at wrong DPI scale on high-DPI Windows monitors.
   - Dragging immediately conflicts with single-click card inspection and selection.
   - Frequent missed `drop` events when moving fast across SVG icons, nested badges, or spread borders.
   - Poor touch/pen support and inability to maintain a crisp rotated 60fps card preview.

2. **How pocket coordinates are stored**:
   A naive dense array (`Vec<Option<BinderSlot>>`) tightly couples card positions to a single grid dimension (`cols × rows`). When a collector intentionally leaves empty pockets (e.g., reserving a spot for a future SIR chase card or creating aesthetic page layouts), a dense array either wastes memory, breaks page-relative spacing on resize, or silently collapses intentional gaps.

---

## Decision

### Part A: Custom Pointer-Based Drag-and-Drop Engine (`src/features/dnd.rs`)

We replaced HTML5 Drag-and-Drop completely with a **hybrid Pointer Events + RAF overlay + `elementsFromPoint` hit-testing engine** bridged directly into Dioxus signals (`DragContext`).

#### 1. State Machine & Typed Payloads

`DragContext` tracks:
- `pending_drag: Signal<Option<DragSourcePayload>>` — Armed on `pointerdown`, before the activation threshold is crossed.
- `active_drag: Signal<Option<DragSourcePayload>>` — Live only once pointer movement ≥ `6px`.
- `initial_pos: Signal<(f64, f64)>` — Pointer position at activation so the overlay mounts at the exact cursor location with zero jump.
- `over_slot_key: Signal<Option<String>>` — Currently hovered binder pocket (`"page:slot"`).
- `over_staging_tray: Signal<bool>` — Whether cursor is over the Desk / Staging Tray.
- `over_edge: Signal<Option<String>>` — Whether cursor is over `"left"` or `"right"` spread-turn edge zone.
- `suppress_click: Signal<bool>` — 120ms guard after drop to swallow stray synthetic `click` events.

Supported drag sources (`DragSourcePayload`):
- `BinderSlot { page_index, slot_index, slot_key, card, owned }`
- `CatalogCard { card }`
- `StagingCard { staged_id, card, owned }`

Supported drop targets (`DropTargetPayload`):
- `BinderSlot { page_index, slot_index, slot_key }`
- `StagingTray`

#### 2. 6px Movement Activation Threshold

Inside `POINTER_DND_BRIDGE_JS`:

```js
const THRESHOLD = 6;
if (!active) {
    if (Math.hypot(curX - startX, curY - startY) < THRESHOLD) return;
    active = true;
    document.body.classList.add('is-card-dragging');
    dioxus.send({ kind: 'activate', x: curX, y: curY });
}
```

- Sub-6px taps/clicks cleanly fall through as card selection or inspector open actions.
- Once distance ≥ 6px, the drag activates, adds `is-card-dragging` to `<body>` (disabling text selection and adjusting pointer rules), and emits `{ kind: 'activate', x, y }` to Rust.

#### 3. Zero-Re-Render 60fps `translate3d` Overlay

The floating preview element `#tcg-drag-overlay` (`CardDragOverlay`) is positioned directly via `requestAnimationFrame` mutating GPU-composited `transform` in JS—**never** sending high-frequency coordinates across the IPC bridge into Dioxus state:

```js
function positionOverlay() {
    rafId = 0;
    if (!active) return;
    const el = document.getElementById('tcg-drag-overlay');
    if (el) {
        el.style.transform = `translate3d(${(curX - 71).toFixed(1)}px, ${(curY - 99).toFixed(1)}px, 0) rotate(2.5deg) scale(1.04)`;
    }
}
```

- Offset `(-71, -99)` centers the floating preview under the pointer.
- Subtle `rotate(2.5deg) scale(1.04)` gives physical weight and lift.
- The overlay displays the card artwork, optional variant/foil badge, and live drag-mode pill (`Swap` or `Shift`).

#### 4. `document.elementsFromPoint` Hit-Testing

On `pointermove` and `pointerup`, the bridge walks `document.elementsFromPoint(x, y)` in z-order:
1. Skips `#tcg-drag-overlay` and all descendants so the dragged card never blocks its own drop target.
2. Checks `el.closest('[data-drop-edge]')` → `'edge:left'` / `'edge:right'`.
3. Checks `el.closest('[data-drop-slot]')` → `'slot:{page}:{slot}'`.
4. Checks `el.closest('[data-drop-tray]')` → `'tray'`.
5. Returns `null` otherwise.

**Hover deduplication**: JS only calls `dioxus.send({ kind: 'hover', target })` when `target !== lastTarget`, and Rust checks `.peek()` before calling `.set(...)` on `over_slot_key`, `over_staging_tray`, and `over_edge`. This keeps Dioxus re-renders strictly O(target transitions), not O(pointer frames).

#### 5. Cancellation, Cleanup & Stray Click Suppression

- Capture-phase global listeners on `pointermove`, `pointerup`, `pointercancel`, and `blur` ensure a drag can never get "stuck" if the cursor leaves the window or loses focus.
- After completing a drop, `suppress_click` is set to `true` and automatically cleared after `120ms` (`sleep_ms(120)`), preventing the browser's synthetic trailing `click` event from opening the Card Inspector on the pocket you just dropped into.

#### 6. 520ms Edge-Hover Auto-Flip (`src/features/binder/spread_view.rs`)

While dragging, hovering over the left or right `EdgeTurnZone` (`data-drop-edge="left" | "right"`) arms an epoch-guarded async timer (`sleep_ms(520)`). If the same hover epoch is still active after 520ms and a drag is still in progress, `store.step_spread(delta)` turns the binder page automatically so users can drag cards seamlessly across spreads without dropping into the staging tray first.

---

### Part B: Sparse `pageIndex:slotIndex` Grid & Lossless Reflow (`src/domain/grid_math.rs`)

Binder pockets are stored as a sparse ordered map:

```rust
pub slots: BTreeMap<String, BinderSlot>
```

where every key is strictly formatted as `"{page_index}:{slot_index}"` (`make_slot_key` / `parse_slot_key`).

#### Core Algorithms (Pure, Immutable, Unit-Tested)

1. **Strict key parsing (`parse_slot_key`)**: Accepts only two non-negative `usize` tokens separated by `:`; rejects `"invalid"`, `"1:2:3"`, `"1.5:0"`, `"a:b"`, `"-1:0"`, and `":0"`.
2. **Physical double-page spreads (`build_spreads`)**:
   - When `first_page_single == true` (standard Vault X / Ultra PRO binder): Spread 0 is `[None, Some(0)]` (inside front cover + Page 1); Spread 1 is `[Some(1), Some(2)]`; Spread 2 is `[Some(3), Some(4)]`.
   - When `first_page_single == false`: Spread 0 is `[Some(0), Some(1)]`; Spread 1 is `[Some(2), Some(3)]`.
3. **2D Swap (`swap_binder_slots`)**:
   - Moves source to target and target to source without mutating the input map.
   - Moving into an empty pocket deletes the old key rather than writing a tombstone.
   - Self-swap and empty-source swap are strict no-ops.
4. **Shift-Insert Ripple (`shift_insert_slot`)**:
   - Optionally removes `remove_source_key` first (preventing duplicate ghost entries when moving a card within the same binder).
   - Converts `(target_page, target_slot)` to linear index `cursor_linear = target_page * slots_per_page + target_slot`.
   - Carries the displaced card forward one linear slot at a time until the first empty pocket absorbs the ripple.
   - Automatically expands `page_count` if the ripple spills past the final page.
5. **Lossless Grid Reflow (`reflow_binder_grid`)**:
   - **Expanding** (`new_per_page >= old_per_page`, e.g., `3×3` → `4×3`): Every card keeps its exact `(page_index, slot_index)` untouched—intentional gaps stay intact.
   - **Shrinking** (`new_per_page < old_per_page`, e.g., `4×3` → `3×3`): Sorts all slots by `(page_index, slot_index)` and places each card at its original coordinates if free and in-bounds, or spills overflow forward into the next empty linear pocket, growing `page_count` as needed so **zero cards are ever dropped**.
6. **Page Operations**:
   - `insert_blank_page`: Shifts every slot with `page_index >= insert_at_page` forward by `+1` page.
   - `delete_binder_page`: Removes slots on the deleted page, shifts subsequent pages back by `-1`, and returns `removed_slots` so the caller can park displaced cards in the Staging Tray instead of destroying data.
   - `find_next_empty_slot`: Scans from `preferred_page..page_count`, wraps around `0..preferred_page`, and signals `needs_new_page: true` if every pocket is occupied.

---

## Alternatives Considered

| Alternative | Why Rejected |
| :--- | :--- |
| **HTML5 Drag-and-Drop (`ondragstart` / `ondrop`)** | Broken/flaky ghost images, DPI scaling issues, and dropped events in WebView2; poor UX distinguishing click vs. drag. |
| **Sending `pointermove` (x, y) to Dioxus signals** | Triggers Rust IPC round-trips and potential virtual-DOM work at 60–144Hz, degrading drag smoothness. |
| **Dense `Vec<Vec<Option<BinderSlot>>>` grid** | Wastes empty slots, complicates JSON diffs, collapses intentional aesthetic gaps on resize, and risks silent truncation when shrinking grid size. |
| **Overwriting target pocket on drop** | Destructive for collectors; Swap and Shift-Insert Ripple preserve every card while matching physical binder mental models. |

---

## Consequences

### Positive
- **Rock-solid cross-platform drag-and-drop**: Identical feel on Windows WebView2, macOS/Linux WebKit, and Web/WASM browsers.
- **Butter-smooth 60fps feedback**: RAF-throttled `translate3d` overlay with zero virtual-DOM churn during movement.
- **Zero data loss**: Sparse keys preserve intentional empty pockets; shrinking grids, shift-insert ripples, and page deletions never drop cards.
- **High test coverage**: 18 dedicated unit tests in `src/domain/grid_math.rs` verify every edge case (key parsing, spread pairing, swap, ripple, spill, wrap, insert/delete page, and lossless reflow).

### Trade-offs & Mitigations
- **Requires JS pointer bridge (`POINTER_DND_BRIDGE_JS`)**: Bridge is self-contained, idempotent (removes prior handlers on re-install), and uses a minimal 4-variant serde enum (`Activate`, `Hover`, `Drop`, `Cancel`).
- **Stray click window after drop**: Handled explicitly via the 120ms `suppress_click` guard.
