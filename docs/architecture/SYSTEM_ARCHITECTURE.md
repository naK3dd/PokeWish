# System Architecture — PokéWish v2.0.0

PokéWish is a local-first, cross-platform virtual Pokémon TCG binder and wishlist studio implemented in **Rust (Edition 2024)** on **Dioxus `0.7.10`**. A single Rust codebase compiles to both a **Native Desktop** application (backed by `dioxus/desktop`, `tao`, and OS WebView — WebView2 on Windows) and a **WebAssembly (Web)** single-page application (`dioxus/web`).

---

## Cross-Platform Runtime Model

### Entrypoints & Feature Flags

Defined in [`Cargo.toml`](../../Cargo.toml) and [`src/main.rs`](../../src/main.rs):

| Feature Flag | Default | Dioxus Target | Window / Host | Async Timer | TLS / HTTP | External Links |
| :--- | :---: | :--- | :--- | :--- | :--- | :--- |
| `desktop` | Yes | `dioxus/desktop` | `tao::window::WindowBuilder` (`1440×920`, min `960×640`, native menu disabled, embedded 256px RGBA icon) | `tokio::time::sleep` | `reqwest` (`rustls-tls`) | `webbrowser::open` (OS default browser) |
| `web` | No | `dioxus/web` | Browser DOM (`dioxus::launch(App)`) | `gloo-timers::future::TimeoutFuture` | `reqwest` (browser `fetch`) | `window.open(..., '_blank', 'noopener,noreferrer')` |

Release binaries compile with `opt-level = 3`, `lto = true`, `codegen-units = 1`, and `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` so production Windows executables launch without a background console window.

### CSS & Asset Embedding Strategy

All 9 stylesheets are statically embedded into the compiled binary via `include_str!` in [`src/app.rs`](../../src/app.rs) and injected directly into the document as `<style>` blocks in deterministic cascade order:

1. `assets/theme.css` (design tokens, z-index scale, motion tokens, base resets)
2. `assets/styles/motion.css` (shared keyframes & `prefers-reduced-motion` overrides)
3. `assets/styles/primitives.css` (buttons, segmented controls, inputs, badges, tables)
4. `assets/styles/layout.css` (app shell, `TopNavBar`, brand mark, binder switcher)
5. `assets/styles/catalog.css` (catalog search drawer, 16-language picker, result tiles)
6. `assets/styles/binder.css` (double-page binder shell, 5 folio themes, pockets)
7. `assets/styles/tray.css` (collapsible Desk / Staging Tray)
8. `assets/styles/modals.css` (modal backdrops, 3D inspector, export studio, toasts, drag overlay)
9. `assets/holo-effects.css` (GPU-composited 3D holofoil shader layers)

Because styles are embedded with `include_str!`, the desktop app has **zero** runtime asset-path resolution failure modes and boots with complete styling immediately on frame 1 (even offline). Webfonts (`Geist`, `Geist Mono`, `Inter`) are loaded progressively from Google Fonts with crisp system sans/mono fallbacks.

---

## Strict Layered Boundaries

PokéWish enforces a strict, acyclic layered architecture inside `src/`:

```text
config  ←  services  ←  store  ←  features  ←  app
   ↑          ↑          ↑          ↑
   └──────────┴──────────┴──────────┴──  domain  (zero I/O, zero Dioxus)
                                   ui   (pure presentation + domain helpers)
```

| Layer | Path | Allowed Dependencies | Responsibilities | Forbidden |
| :--- | :--- | :--- | :--- | :--- |
| **`config`** | `src/config/mod.rs` | `std` only | Parse and validate `POKEWISH_*` / `TCG_*` env vars once via `OnceLock<AppEnv>`. | Dioxus signals, network I/O, mutable global state. |
| **`domain`** | `src/domain/*` | `serde`, `std` | Canonical types (`types.rs`), pure 2D spread/slot math (`grid_math.rs`), analytics & duplicate aggregation (`diff_engine.rs`), backup JSON validation (`validation.rs`). | `dioxus`, `reqwest`, `document::eval`, `chrono::Utc::now()` side effects. |
| **`services`** | `src/services/*` | `config`, `domain`, `reqwest`, `serde_json`, `dioxus::document::eval` | TCGdex v2 catalog adapter with offline 24-card fallback (`catalog/`), marketplace URL/batch/CSV generators (`marketplace/exporters.rs`), IndexedDB/`localStorage`/clipboard/download/browser/holo bridges (`storage/mod.rs`). | UI components, mutating `StudioStore` directly. |
| **`store`** | `src/store/*` | `domain`, `services::storage`, `dioxus::signals`, `uuid`, `chrono` | `StudioStore` signal wrapper, `BinderState`, 50-step Undo/Redo history stacks, starter seed folios (`seed_data.rs`), debounced persistence trigger (`persist_epoch`). | Raw DOM manipulation, HTTP requests. |
| **`ui`** | `src/ui/*` | `domain`, `dioxus::prelude` | Stateless SVG icon library (`icons.rs`), 5 folio theme registry (`themes.rs`), `CardImage`, badge/variant formatters (`primitives.rs`). | Store mutations, async network fetching. |
| **`features`** | `src/features/*` | `domain`, `services`, `store`, `ui`, `dioxus::prelude` | Vertical UI slices: `binder/`, `catalog/`, `tray/`, `inspector/`, `export/`, `layout/`, and pointer DnD (`dnd.rs`). | Cross-feature internal imports that bypass `store` or `domain`. |
| **`app`** | `src/app.rs` | All layers | Mounts `StudioStore` and `DragContext` via `use_context_provider`, embeds CSS, installs one-time JS bridges, runs 220ms debounced persistence and 2800ms toast auto-dismiss effects. | Domain business math. |

### Why `domain` Has Zero Dioxus Dependency

Keeping `domain/` free of Dioxus, Tokio, and WebView bindings enables:
- Sub-second native execution of all pure unit tests (`grid_math.rs`: 18 tests, `diff_engine.rs`: 4 tests, `validation.rs`: 8 tests).
- Deterministic, side-effect-free refactoring of binder geometry, reflow, and pricing math.
- Direct reuse in a future headless backend, CLI importer, or sync worker without pulling in UI dependencies.

---

## Configuration Architecture (`src/config/mod.rs`)

Runtime configuration is resolved once and cached in a `static OnceLock<AppEnv>`. Native builds check runtime environment variables first, falling back to compile-time `option_env!`. Every key supports the primary `POKEWISH_*` prefix with legacy `TCG_*` fallback:

| Key (`POKEWISH_*` / `TCG_*`) | Default | Validation Rule |
| :--- | :--- | :--- |
| `CATALOG_API_BASE_URL` | `https://api.tcgdex.net/v2` | Must start with `http://` or `https://`; trailing `/` stripped. Invalid values revert the entire `AppEnv` to safe defaults. |
| `TCGPLAYER_AFFILIATE_BASE_URL` | `""` (empty) | Optional Impact.com affiliate tracking wrapper for TCGplayer URLs. |
| `IMAGE_CDN_BASE_URL` | `""` (empty) | Optional custom artwork CDN base URL. |
| `ENABLE_HOLO_SHADERS` | `true` | Disabled only when lowercased value equals `"false"`. |
| `DEFAULT_BATCH_SIZE` | `90` | Must parse as `10..=120` (or `0` to select default `90`). |

---

## JS Interop Bridges (`document::eval`)

Dioxus 0.7 executes inside a WebView (desktop) or browser tab (web). PokéWish isolates all imperative DOM/browser interactions behind narrow, idempotent `document::eval` bridges rather than scattering JS across components:

| Bridge | Location | Direction | Purpose |
| :--- | :--- | :--- | :--- |
| **Holo Tilt Bridge** (`install_holo_tilt_bridge`) | `src/services/storage/mod.rs` | Rust → JS (one-shot init + toggle) | Delegated `pointermove`, `pointerleave`, `pointerout`, `pointercancel`, and `blur` listeners on `document`. Drives `--rx`, `--ry`, `--px`, `--py`, `--holo-opacity` on `[data-holo-tilt]` via `requestAnimationFrame` + `WeakMap`. **Zero Rust re-renders.** |
| **Pointer DnD Bridge** (`POINTER_DND_BRIDGE_JS`) | `src/features/dnd.rs` | Bidirectional (`dioxus.send` JSON) | 6px drag activation threshold, direct 60fps `translate3d` positioning of `#tcg-drag-overlay`, and `document.elementsFromPoint` hit-testing for `slot:*`, `tray`, and `edge:*` drop targets. Sends typed `PointerDragMessage` (`Activate`, `Hover`, `Drop`, `Cancel`) to Rust. |
| **Global Keyboard Bridge** | `src/app.rs` | JS → Rust (string commands) | Captures `Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z`, `Ctrl/Cmd+Y`, `Escape`, `ArrowLeft`, `ArrowRight`, `Delete`/`Backspace`, and `M`. Ignores events when focus is inside `INPUT`, `TEXTAREA`, `SELECT`, or `isContentEditable`. |
| **Persistence Bridge** (`load_workspace` / `save_workspace` / `clear_workspace`) | `src/services/storage/mod.rs` | Bidirectional (JSON string / bool) | Reads/writes IndexedDB `pokewish` v1 (`workspace` store, key `primary-workspace`) with `localStorage` fallback and automatic migration from legacy `tcg-binder-studio`. |
| **Clipboard Bridge** (`copy_to_clipboard`) | `src/services/storage/mod.rs` | Bidirectional (text → bool) | Uses async `navigator.clipboard.writeText` with hidden off-screen `<textarea>` + `document.execCommand('copy')` fallback for restricted WebView contexts. |
| **File Download Bridge** (`download_text_file`) | `src/services/storage/mod.rs` | Rust → JS | Creates a `Blob` + ephemeral object URL + hidden `<a download>` click, revoking the URL after 100ms. |
| **External URL Bridge** (`open_external_url`) | `src/services/storage/mod.rs` | Rust → OS / JS | Validates `http://` or `https://` scheme in Rust before opening via `webbrowser::open` (desktop) or `window.open(..., '_blank', 'noopener,noreferrer')` (web). |

### Idempotency & Cleanup Guarantee

Every global listener installed via `document::eval` stores its handle on `window.__tcg*` (e.g., `window.__tcgHoloTiltInstalled`, `window.__tcgKeyHandler`, `window.__tcgPointerMoveHandler`) and removes any prior listener before re-registering. This prevents duplicate event firing during Dioxus hot-reload (`dx serve`) or component remounts.

---

## Security & CSP Model

PokéWish is a **local-first, zero-backend client** with no authentication tokens, no server-side session cookies, and no arbitrary user-script execution. Its security posture rests on five invariants:

1. **Scheme Allowlisting for External Links:** `open_external_url` in `src/services/storage/mod.rs` rejects every URL that does not begin with `https://` or `http://`, preventing `javascript:`, `file:`, or custom protocol handler abuse.
2. **Untrusted Data Validation at Boundary:** Imported JSON backups are parsed into `serde_json::Value` and strictly validated by `parse_and_validate_backup` (`schema_version == 1`, non-empty `binders`, title `1..=120` chars, description `<= 500` chars, `cols`/`rows` in `1..=6`, `page_count` in `1..=100`) before touching `StudioStore`.
3. **Structured JSON IPC Over `document::eval`:** Payloads crossing the Rust ↔ JS boundary (workspace snapshots, clipboard text, file downloads, drag targets) are passed via `eval.send(...)` / `eval.recv(...)` JSON channels rather than string-interpolated into JS source code. (The sole numeric interpolation is `window.__tcgBeginPointerDrag(f64, f64)` with validated coordinates.)
4. **Tabnabbing Prevention:** Web external links always pass `'noopener,noreferrer'` to `window.open`.
5. **Recommended Web CSP Header:** When deploying the `web` target behind a CDN/reverse proxy, apply a strict Content-Security-Policy matching the actual runtime origins:

```http
Content-Security-Policy:
  default-src 'self';
  script-src 'self' 'wasm-unsafe-eval';
  style-src 'self' 'unsafe-inline' https://fonts.googleapis.com;
  font-src 'self' https://fonts.gstatic.com;
  img-src 'self' https: data: blob:;
  connect-src 'self' https://api.tcgdex.net;
  object-src 'none';
  base-uri 'self';
  frame-ancestors 'none';
```

> **Note:** `'wasm-unsafe-eval'` is required by WebAssembly instantiation in Chromium/Firefox/Safari, and `'unsafe-inline'` for `style-src` accommodates the `include_str!` embedded `<style>` tags injected by `src/app.rs`.

---

## Build & Packaging Matrix

| Workflow | Command | Notes |
| :--- | :--- | :--- |
| Desktop dev run | `cargo run` | Uses default `desktop` feature. |
| Desktop release build | `cargo build --release` | Enables LTO + `codegen-units = 1` + Windows icon embedding via `build.rs`. |
| Web/WASM dev server | `dx serve --platform web --no-default-features --features web` | Uses `[profile.wasm-dev]` (`opt-level = 1`) and `Dioxus.toml` watcher paths (`src`, `assets`). |
| Unit test suite | `cargo test` | Executes all 64 unit tests across 8 modules without requiring a WebView. |
