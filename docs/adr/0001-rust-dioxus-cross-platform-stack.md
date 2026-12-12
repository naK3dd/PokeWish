# ADR 0001: Rust + Dioxus 0.7.10 Cross-Platform Architecture & Native Desktop Packaging

- **Status:** Accepted (Implemented in `pokewish` v2.0.0)
- **Date:** 2026-12-12
- **Deciders:** PokéWish Engineering
- **Supersedes:** Legacy React 19 + Vite + TypeScript single-page web application (`tcg-binder-studio` v1)
- **Related Files:** [Cargo.toml](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/Cargo.toml), [Dioxus.toml](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/Dioxus.toml), [build.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/build.rs), [src/main.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/main.rs), [src/app.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/app.rs), [assets/icons/pokewish.rc](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/assets/icons/pokewish.rc)

---

## Context

PokéWish v1 was built as a client-side React 19 / Vite / TypeScript application (`tcg-binder-studio`). While functional in a browser tab, collectors increasingly wanted:

1. **A true native desktop studio** with instant launch, zero Node/browser tab overhead, native OS window integration, and a clean executable icon/metadata bundle (`pokewish.exe`) on Windows—without abandoning WebAssembly (WASM) deployability for web users.
2. **Deterministic, type-safe domain logic** for complex binder operations (sparse 2D slot addressing, shift-insert rippling, lossless grid reflow, deterministic wishlist diffing, and multi-marketplace export batching) without runtime type drift or JS serialization surprises.
3. **Zero-overhead static asset delivery** with no broken relative stylesheet paths between desktop WebView2 (`dioxus://` / custom protocol), bundled releases, and WASM builds served from arbitrary subpaths.
4. **A clean, distraction-free studio frame** free of unnecessary native File/Edit/Window menu chrome so the entire viewport belongs to the top navigation bar, catalog drawer, double-page binder spread, and staging tray.
5. **High-frame-rate holographic foil rendering and pointer drag-and-drop** without forcing virtual-DOM reconciliation on every `pointermove`.

---

## Decision

We rewrote PokéWish from React 19 / Vite / TypeScript into **Rust (Edition 2024) + Dioxus 0.7.10**, targeting **Desktop (default feature)** and **Web/WASM (`--features web`)** from a single crate and component tree.

### 1. Single-Crate Dual-Target Feature Matrix (`Cargo.toml`)

- **Core crate (`dioxus = "0.7.10"`)**: Uses `default-features = false` with explicit feature opt-in: `["macro", "hooks", "signals", "html", "document", "asset", "launch"]`.
- **Platform feature gates**:
  - `default = ["desktop"]` → `desktop = ["dioxus/desktop"]` (runs natively via `tao` + WebView2 on Windows, WebKit on macOS/Linux).
  - `web = ["dioxus/web"]` (compiles cleanly to `wasm32-unknown-unknown` via `dx`).
- **Target-specific dependencies**:
  - Native (`cfg(not(target_arch = "wasm32"))`): `tokio = "1.43"` (`time`, `macros`, `rt-multi-thread`), `reqwest = "0.12"` (`json`, `rustls-tls`), `webbrowser = "1"` (launches external TCGplayer/eBay/Cardmarket URLs in the user's OS default browser), and `image = "0.25"` (PNG decoding for runtime window icon).
  - WASM (`cfg(target_arch = "wasm32")`): `gloo-timers = "0.3"` (`futures`), `chrono = "0.4"` (`wasmbind`).
- **Release optimization profile**: `opt-level = 3`, `lto = true`, `codegen-units = 1` for compact, fast desktop binaries.

### 2. Compile-Time Embedded CSS via `include_str!` (`src/app.rs`)

Instead of relying on external CSS `<link>` tags or bundler asset hashing that behave differently between `dioxus::desktop` and `dioxus::web`, all 9 modular stylesheets are embedded directly into the binary at compile time using `include_str!` and injected as inline `<style>` elements in `App`:

```rust
const THEME_CSS: &str      = include_str!("../assets/theme.css");
const MOTION_CSS: &str     = include_str!("../assets/styles/motion.css");
const PRIMITIVES_CSS: &str = include_str!("../assets/styles/primitives.css");
const LAYOUT_CSS: &str     = include_str!("../assets/styles/layout.css");
const CATALOG_CSS: &str    = include_str!("../assets/styles/catalog.css");
const BINDER_CSS: &str     = include_str!("../assets/styles/binder.css");
const TRAY_CSS: &str       = include_str!("../assets/styles/tray.css");
const MODALS_CSS: &str     = include_str!("../assets/styles/modals.css");
const HOLO_CSS: &str       = include_str!("../assets/holo-effects.css");
```

**Why this matters:**
- Styles are **guaranteed present on frame 0** with zero flash of unstyled content (FOUC) and zero network/protocol resolution errors.
- Modular authoring is preserved across 9 focused CSS files (`theme.css`, `motion.css`, `primitives.css`, `layout.css`, `catalog.css`, `binder.css`, `tray.css`, `modals.css`, `holo-effects.css`).
- Editing any CSS file triggers an automatic Rust recompile of `app.rs` through Cargo's `include_str!` dependency tracking.

### 3. Frameless/Menuless Native Desktop Window (`src/main.rs`)

- **Release subsystem suppression**: `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` prevents a stray console window from flashing behind the GUI in release builds while preserving stdout/stderr logging in debug builds.
- **Window geometry**: Default inner size `1440.0 × 920.0` logical pixels, minimum inner size `960.0 × 640.0` logical pixels.
- **Native menu removal**: `Config::new().with_window(window).with_menu(None)` explicitly disables the default OS menu bar (`File` / `Edit` / `Window` / `Help`), maximizing vertical canvas height and presenting a modern studio silhouette alongside `TopNavBar`.
- **Runtime window/taskbar icon**: `load_window_icon()` embeds `assets/icons/icon-256.png` via `include_bytes!`, decodes it to RGBA with `image::load_from_memory_with_format`, and attaches it via `window.with_window_icon(Some(icon))`.

### 4. Windows `rc.exe` Executable Icon & `VERSIONINFO` Pipeline (`build.rs` + `assets/icons/pokewish.rc`)

Dioxus's desktop runner does not automatically embed Win32 PE resources when invoked via `cargo build --release`. To ensure `pokewish.exe` carries its crisp custom icon and official product metadata in Windows Explorer, Alt+Tab, Task Manager, and Properties dialogs:

1. `build.rs` short-circuits immediately when `CARGO_CFG_TARGET_OS != "windows"` (keeping macOS, Linux, and WASM builds clean).
2. It emits `cargo:rerun-if-changed` directives for `assets/icons/pokewish.rc` and `assets/icons/pokewish.ico`.
3. `find_rc_exe()` locates `rc.exe` via `where.exe rc.exe`, falling back to scanning `C:\Program Files (x86)\Windows Kits\10\bin\*\x64\rc.exe` and selecting the highest sorted Windows SDK version.
4. It invokes `rc.exe /nologo /fo <OUT_DIR>/pokewish.res /I assets/icons assets/icons/pokewish.rc`.
5. On success, it links the compiled resource into binary targets via `cargo:rustc-link-arg-bins=<OUT_DIR>/pokewish.res`.
6. On missing `rc.exe` or resource files, it emits a `cargo:warning=...` rather than failing the build hard.

`assets/icons/pokewish.rc` embeds:
- `1 ICON "pokewish.ico"` (multi-resolution 16–256px icon container).
- `1 VERSIONINFO` with `FILEVERSION 2,0,0,0`, `PRODUCTVERSION 2,0,0,0`, `CompanyName = "PokéWish"`, `FileDescription = "PokéWish — Virtual Pokémon Binder & Wishlist Studio"`, `InternalName = "pokewish"`, `OriginalFilename = "pokewish.exe"`, and `ProductName = "PokéWish"`.

### 5. Local-First Compatibility & Zero-Regression Migration

- All Rust domain structs in `src/domain/types.rs` use `#[serde(rename_all = "camelCase")]` to stay **wire-compatible** with legacy TypeScript JSON backups (`schemaVersion: 1`).
- `src/services/storage/mod.rs` persists to IndexedDB (`pokewish`, v1, store `workspace`, key `primary-workspace`) with `localStorage` fallback (`pokewish::primary-workspace`), and transparently migrates legacy `tcg-binder-studio` IndexedDB / `localStorage` data on first mount.

---

## Alternatives Considered

| Alternative | Why Rejected |
| :--- | :--- |
| **Keep React 19 + Vite + Tauri v2** | Maintains a split JS/TS + Rust toolchain, dual state models, IPC serialization boilerplate for every binder mutation, and Node.js build dependencies. |
| **Electron + React** | Heavy runtime footprint (150MB+ Chromium bundle), slow cold start, and excessive memory usage for a local-first binder tool. |
| **Pure Rust Immediate-Mode GUI (`egui` / `iced`)** | Reimplementing complex CSS 3D holographic foil blend modes, multi-layer gradient masks, typography (`Geist` / `Geist Mono`), and crisp vector micro-UI would require substantial custom shader and layout engineering. |
| **External CSS files in `assets/` via `document::Stylesheet`** | Risk of protocol/path mismatches across desktop WebView2, `dx bundle`, and subpath-hosted WASM deployments; `include_str!` guarantees atomic delivery inside the binary. |
| **`winres` / `embed-resource` crate** | Adds an extra build-dependency crate for logic that `build.rs` implements cleanly in 75 lines of stdlib Rust with deterministic Windows SDK discovery. |

---

## Consequences

### Positive
- **Single-language full-stack codebase**: Domain logic, state management, HTTP catalog client, exporters, and UI components all live in type-safe Rust with zero JS runtime bugs.
- **Fast native UX**: Instant launch, no menu bar clutter, native OS browser opening via `webbrowser`, and authentic Windows `.exe` icon & `VERSIONINFO`.
- **Dual-platform portability**: One codebase compiles to both Windows/macOS/Linux desktop binaries and WebAssembly.
- **Zero-regression data continuity**: Existing v1 `tcg-binder-studio` workspaces and JSON backups load seamlessly without manual conversion.
- **64/64 deterministic unit tests**: Core geometry, analytics, validation, store undo/redo, catalog filtering, exporters, and storage serialization are tested natively with `cargo test`.

### Trade-offs & Mitigations
- **WebView2 JS micro-bridges required for high-frequency pointer/DOM work**: Solved cleanly via small, idempotent, zero-re-render JS bridges (`POINTER_DND_BRIDGE_JS` in `src/features/dnd.rs`, `install_holo_tilt_bridge` in `src/services/storage/mod.rs`, keyboard listener in `src/app.rs`).
- **Longer release compile times** due to `lto = true` and `codegen-units = 1`: Acceptable for release builds; debug builds remain fast with incremental compilation.
- **External `rc.exe` dependency on Windows**: Mitigated by automatic Windows Kits path discovery and graceful `cargo:warning` fallback if the SDK is absent.
- **Google Fonts loaded via `<link>`**: `Geist`, `Geist Mono`, and `Inter` gracefully fall back to system sans/mono stacks (`-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif`) when offline.
