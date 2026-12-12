# Engineering Patterns & Practices

This guide codifies the production Rust + Dioxus `0.7.10` patterns enforced across PokéWish to keep frame times at 60fps, eliminate async race conditions, and maintain cross-platform determinism.

---

## Signal Scoping & Borrow Hygiene

Dioxus signals (`Signal<T>`) use runtime `RefCell`-style borrow tracking. Violating borrow rules causes panics during renders or event handlers; over-reading causes cascading re-renders.

### Core Rules

1. **Never hold a `.read()` guard across an `.await` or `.set()`:** Always clone the minimal value or extract a copy type inside a tight scope, then release the guard before mutating state or awaiting.
   ```rust
   // ✅ Good: narrow borrow scope before mutating or awaiting
   let can_delete = {
       let st = store.state.read();
       !st.any_modal_open() && !st.selected_slot_keys.is_empty()
   };
   if can_delete {
       store.remove_selected_slots();
   }
   ```
2. **Use `.peek()` in async tasks and guards to avoid accidental subscriptions:** Calling `.read()` inside a `use_effect` subscribes the effect to every future write of that signal. Use `.peek()` when reading a counter/flag solely for deduplication or stale-response checks (see `search_drawer.rs` and `dnd.rs`).
3. **Skip redundant signal writes on high-frequency pointer events:** In `DragContext::apply_hover_target` ([`src/features/dnd.rs`](../../src/features/dnd.rs)), each hover signal is compared via `.peek()` before calling `.set()`:
   ```rust
   if *self.over_slot_key.peek() != next_slot {
       self.over_slot_key.set(next_slot);
   }
   ```
4. **Keep History Snapshots Bounded:** `StudioStore` maintains `past` and `future` `Vec<HistorySnapshot>` stacks capped at `MAX_HISTORY = 50` ([`src/store/binder_store.rs`](../../src/store/binder_store.rs)), draining oldest entries on overflow and clearing `future` on every new mutating action.

---

## Zero-Re-Render RAF DOM Delegation

Continuous 60fps pointer interactions **must never** trigger Dioxus virtual-DOM diffs on every `pointermove`. PokéWish delegates both high-frequency interactions to native JS `requestAnimationFrame` pipelines while keeping Rust as the source of truth for discrete state transitions.

### 1. 3D Holographic Foil Tilt (`install_holo_tilt_bridge`)

Implemented in [`src/services/storage/mod.rs`](../../src/services/storage/mod.rs) and paired with [`assets/holo-effects.css`](../../assets/holo-effects.css):

- A single passive `pointermove` listener on `document` finds the nearest `[data-holo-tilt]` element.
- Tilt angles (`--rx`, `--ry`) and normalized light position (`--px`, `--py`, `--holo-opacity`) are scheduled once per frame using a `WeakMap<Element, number>` to store/cancel pending RAF IDs per card.
- Mutating CSS custom properties directly on `target.style` updates only GPU-composited `transform`, `opacity`, and `background-position` — **0 Rust component re-renders**.
- Pointer exit (`pointerleave`, `pointerout`, `pointercancel`) and window `blur` reset all properties and remove `holo-interacting` (which scopes `will-change: transform` strictly to active hover).

### 2. Pointer-Based Drag-and-Drop (`POINTER_DND_BRIDGE_JS`)

Implemented in [`src/features/dnd.rs`](../../src/features/dnd.rs):

- Avoids inconsistent HTML5 Drag-and-Drop across WebView2 and browsers in favor of unified pointer events.
- Enforces a **6px movement threshold** before emitting `PointerDragMessage::Activate { x, y }`, allowing clean single clicks on cards to open the inspector.
- Positions `#tcg-drag-overlay` via direct `translate3d(...)` style mutation inside the JS loop at 60fps.
- Uses `document.elementsFromPoint(x, y)` for drop-target hit-testing (`slot:*`, `tray`, `edge:*`), sending `Hover` to Rust **only when the target string changes**.
- After `Drop`, sets `suppress_click` for **120ms** to swallow any trailing synthetic `click` event fired by the WebView.

---

## Generation-Counter Async Race Cancellation

Because users type rapidly or switch languages mid-flight, stale HTTP responses must never overwrite fresher UI state. PokéWish uses a monotonic `u64` generation counter pattern (no manual `AbortController` bookkeeping required across platforms).

From [`src/features/catalog/search_drawer.rs`](../../src/features/catalog/search_drawer.rs):

```rust
let mut search_seq = use_signal(|| 0u64);

let next_seq = *search_seq.peek() + 1;
search_seq.set(next_seq);

if !is_empty_en {
    loading.set(true);
}

spawn(async move {
    if !is_empty_en {
        sleep_ms(300).await; // Debounce keystrokes
    }
    if *search_seq.peek() != next_seq {
        return; // Superseded during debounce window
    }

    let result = pokemon_catalog_adapter().search_cards(&filters).await;
    if *search_seq.peek() != next_seq {
        return; // Superseded while network request was in flight
    }

    cards.set(result.cards);
    total_matched.set(result.total_matched);
    source.set(result.source);
    resolved_dex_ids.set(result.resolved_dex_ids);
    loading.set(false);
});
```

The same epoch/sequence check governs:
- `sets_seq` in `search_drawer.rs` when switching between the 16 languages.
- `persist_epoch` in `src/app.rs` for the 220ms debounced `save_workspace` write.
- Toast auto-dismiss matching by UUID in `src/app.rs` (2800ms) so a newer toast is never cleared by an older timer.

---

## Cross-Platform `#[cfg(target_arch = "wasm32")]` Abstractions

Isolate target-specific APIs in thin leaf functions inside `config/` and `services/` so `domain/`, `store/`, `features/`, and `ui/` compile identically on both desktop and web without scattered `#[cfg]` blocks:

| Capability | Native (`not(target_arch = "wasm32")`) | Web (`target_arch = "wasm32"`) | Location |
| :--- | :--- | :--- | :--- |
| Async sleep | `tokio::time::sleep` | `gloo_timers::future::TimeoutFuture` | `src/services/storage/mod.rs` (`sleep_ms`) |
| External URL open | `webbrowser::open` | `document::eval` → `window.open(..., '_blank', 'noopener,noreferrer')` | `src/services/storage/mod.rs` (`open_external_url`) |
| Environment vars | `std::env::var` → `option_env!` | `option_env!` only | `src/config/mod.rs` (`read_env_var`) |
| HTTP TLS backend | `reqwest` with `rustls-tls` | `reqwest` via browser Fetch API | `Cargo.toml` |
| Window host & icon | `dioxus/desktop` + `tao` + `image` PNG decoder | `dioxus::launch(App)` | `src/main.rs` |

---

## Windows Native Resource Embedding (`build.rs` + `rc.exe`)

[`build.rs`](../../build.rs) embeds `assets/icons/pokewish.ico` and Win32 `VERSIONINFO` metadata from `assets/icons/pokewish.rc` into the compiled desktop `.exe`:

1. Early-returns immediately if `CARGO_CFG_TARGET_OS != "windows"`.
2. Emits `cargo:rerun-if-changed` for both `pokewish.rc` and `pokewish.ico`.
3. Locates `rc.exe` via `where.exe rc.exe`, falling back to scanning `C:\Program Files (x86)\Windows Kits\10\bin\*\x64\rc.exe` sorted ascending (picking the newest installed Windows SDK).
4. Compiles `pokewish.res` into `OUT_DIR` via `rc.exe /nologo /fo <res> /I <icon_dir> <rc>` and links it strictly into binary targets via `cargo:rustc-link-arg-bins=<res>`.
5. Degrades gracefully with `cargo:warning=...` rather than failing the build if `rc.exe` or icon files are missing in a stripped CI container.

Runtime window chrome (titlebar/taskbar) also loads `assets/icons/icon-256.png` via `include_bytes!` and the `image` crate in `src/main.rs`.

---

## Error Handling Standards

- **Domain validation returns `Result<T, String>`** with user-facing, actionable error strings (e.g., `parse_and_validate_backup` distinguishes JSON syntax errors, schema mismatches, and empty binders).
- **Network resilience over fatal errors:** The TCGdex catalog adapter falls back gracefully from `LiveApi` → `Cache` → `OfflineFallback` (24 curated offline cards) and surfaces the active `CatalogSource` in the UI instead of crashing or blanking the drawer.
- **No panics in UI/bridge paths:** Storage and clipboard bridges catch all JS exceptions internally and return typed `Option<String>` or `bool` statuses.

---

## Testing Standards

All business logic is tested natively via `cargo test` with **zero browser or WebView dependency**. Current suite: **64 unit tests across 8 modules**.

| Module | Test Count | Focus |
| :--- | :---: | :--- |
| `src/domain/grid_math.rs` | 18 | Slot key parsing, bidirectional grid presets, spread geometry (`first_page_single` true/false), pure swaps, shift-insert ripple & page spill, blank page insert/delete, grid reflow. |
| `src/services/catalog/tcgdex.rs` | 12 | Set code mapping, query parsing, variant normalization, cross-language filtering. |
| `src/services/marketplace/exporters.rs` | 11 | TCGplayer mass entry token formatting, 90-item batch splitting, Impact.com affiliate wrapping, Cardmarket wants list, eBay search/BIN/sold comps URLs, RFC-4180 CSV escaping. |
| `src/domain/validation.rs` | 8 | Schema v1 round-trip, original TypeScript camelCase JSON compatibility, boundary checks (`cols`/`rows` `1..=6`, `page_count` `1..=100`, title `1..=120`, desc `<= 500`), malformed JSON rejection. |
| `src/store/binder_store.rs` | 5 | Store mutations, Undo/Redo stack capping, hydration semantics. |
| `src/ui/primitives.rs` | 5 | Short variant badges and slot CSS badge classes. |
| `src/domain/diff_engine.rs` | 4 | Empty binder metrics, duplicate variant aggregation, unpriced missing count, deterministic location sorting across double-digit pages, page stats bounds. |
| `src/services/storage/mod.rs` | 1 | `WorkspaceSnapshot` camelCase serde round-trip. |

### Writing New Tests
- Prefer co-located `#[cfg(test)] mod tests` blocks in the module under test.
- Test exact boundary values (e.g., `0`, `1`, `120`, `121` chars; `page_index` `2` vs `10` for numeric vs lexicographic sort).
- Verify immutability for pure transforms (assert original `BTreeMap` is unchanged after `swap_binder_slots`).
