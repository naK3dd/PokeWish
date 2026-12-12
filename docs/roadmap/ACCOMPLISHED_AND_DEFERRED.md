# PokéWish — Accomplished vs. Deferred Technical Ledger

**Application:** PokéWish v2.0.0 (`pokewish`, Rust Edition 2024 + Dioxus 0.7.10)  
**Test Baseline:** **64 / 64 unit tests passing** across 8 modules  
**Last Updated:** 2026-12-12

This document is the authoritative engineering ledger separating **every implemented and verified subsystem** in the current repository from **every deferred / roadmap capability** with concrete implementation blueprints.

---

## Part 1: Accomplished Subsystems (Shipped in v2.0.0)

### 1.1 Cross-Platform Application Shell & Native Packaging

| Component | File(s) | Key Implementation Details |
| :--- | :--- | :--- |
| **Crate & Feature Matrix** | [Cargo.toml](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/Cargo.toml) | `pokewish` v2.0.0, Edition 2024; `dioxus = "0.7.10"` (`default-features = false`); `desktop` default feature + `web` WASM feature; release profile `opt-level = 3`, `lto = true`, `codegen-units = 1`. |
| **Frameless/Menuless Window** | [src/main.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/main.rs) | `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`; `LogicalSize::new(1440.0, 920.0)` default / `960.0 × 640.0` min; `.with_menu(None)` removes OS menu bar completely. |
| **Runtime Window Icon** | [src/main.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/main.rs) | `load_window_icon()` embeds `assets/icons/icon-256.png` via `include_bytes!`, decodes RGBA via `image = "0.25"`, attaches via `with_window_icon(Some(icon))`. |
| **Windows PE Icon & VERSIONINFO** | [build.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/build.rs), [assets/icons/pokewish.rc](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/assets/icons/pokewish.rc) | Auto-discovers `rc.exe` via `where.exe` or Windows Kits `10\bin\*\x64\rc.exe`; compiles `pokewish.ico` + `VERSIONINFO` (`2.0.0.0`, `"PokéWish"`) and links via `cargo:rustc-link-arg-bins`. Graceful `cargo:warning` when SDK absent. |
| **Branding Asset Pipeline** | `assets/branding/pokewish-master.webp`, `assets/icons/*`, `assets/favicon.svg` | Lossless `pokewish-master.webp` (7.09 MB) → `icon-16.png`, `icon-32.png`, `icon-64.png`, `icon-128.png`, `icon-256.png`, `icon-512.png`, multi-size `pokewish.ico` (196 KB), and web SVG favicon. |
| **Dioxus Bundle Config** | [Dioxus.toml](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/Dioxus.toml) | `identifier = "app.pokewish.desktop"`, `publisher = "PokéWish"`, icons `[pokewish.ico, icon-256.png, icon-512.png]`, live watcher on `["src", "assets"]`. |
| **Compile-Time Embedded CSS** | [src/app.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/app.rs) | All 9 stylesheets (`theme.css`, `motion.css`, `primitives.css`, `layout.css`, `catalog.css`, `binder.css`, `tray.css`, `modals.css`, `holo-effects.css`) embedded via `include_str!` and rendered inline. |
| **Environment Overrides** | [src/config/mod.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/config/mod.rs), [.env.example](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/.env.example) | `OnceLock<AppEnv>` reading `POKEWISH_*` with legacy `TCG_*` fallback at runtime (desktop) and compile time (`option_env!`). Validates HTTP(S) URLs and batch sizes (`10..=120`). |

---

### 1.2 Pure Domain Engine (`src/domain/`) — **30 Unit Tests**

| Module | Tests | Data Structures & Algorithms |
| :--- | :---: | :--- |
| [src/domain/types.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/domain/types.rs) | — | `TCGGame` (`Pokemon`, `Mtg`, `Onepiece`, `Lorcana`, `Yugioh`), `CardLanguage` (**16 total**: 13 `ACTIVE` + 3 `DISCONTINUED`), `FinishType`, `FoilPattern` (10 patterns), `CardStamp` (9 stamps), `CardCondition` (5 grades: `NM`–`DMG`), `BinderGridPreset` (`2×2`, `3×3`, `4×3`, `4×4`), `BinderThemeId` (5 themes), `DragMode` (`Swap`/`Shift`), `SlotOwnershipFilter`, `GhostCardStyle`, `FinishFilter`, `CatalogCard`, `PlacedCardSnapshot`, `BinderSlot`, `Binder` (`slots: BTreeMap<String, BinderSlot>`), `StagedCard`, `BinderBackupPayload`. All structs serialize `camelCase` for v1 compatibility. |
| [src/domain/grid_math.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/domain/grid_math.rs) | **18** | `make_slot_key` / `parse_slot_key` (strict `"{page}:{slot}"` validation), `get_grid_dimensions` / `get_grid_preset`, `build_spreads` / `get_spread_index_for_page` (single-page cover and paired spread modes), `swap_binder_slots` (pure, deletes emptied key), `shift_insert_slot` (linear ripple with gap absorption & auto page creation), `find_next_empty_slot` (wrap-around + `needs_new_page`), `insert_blank_page`, `delete_binder_page` (returns `removed_slots`), `reflow_binder_grid` (lossless on shrink, exact position preservation on expand). |
| [src/domain/diff_engine.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/domain/diff_engine.rs) | **4** | `compute_binder_analytics`: deterministic `(page_index, slot_index)` ordering, deduplication by `variant_id`, USD/EUR totals, `completion_percent`, `unpriced_missing_count` (excludes owned unpriced cards), descending value sort (`-1.0` sentinel for unpriced). `compute_page_stats`: scoped per-page filled/owned/missing/USD stats. |
| [src/domain/validation.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/domain/validation.rs) | **8** | `parse_and_validate_backup`: enforces `schema_version == 1`, non-empty `binders`, title length `1..=120`, description `<= 500`, `cols`/`rows` in `1..=6`, `page_count` in `1..=100`. Verified against legacy TypeScript camelCase JSON backups. |

---

### 1.3 Multi-Language Catalog Service (`src/services/catalog/`) — **12 Unit Tests**

| Feature | File(s) | Details |
| :--- | :--- | :--- |
| **TCGdex v2 Adapter** | [src/services/catalog/tcgdex.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/services/catalog/tcgdex.rs) | Singleton `OnceLock<TcgdexPokemonAdapter>` with 4 `RwLock<HashMap<...>>` caches (`detail_cache`, `sets_cache`, `dex_id_cache`, `en_dex_art_cache`), 12s native `reqwest` timeout, concurrent `join_all` hydration (cap 24 cards). |
| **16 Languages Support** | `src/domain/types.rs`, `tcgdex.rs` | 13 active (`en`, `ja`, `fr`, `de`, `it`, `es`, `es-mx`, `pt`, `ko`, `zh-tw`, `zh-cn`, `id`, `th`) + 3 discontinued (`nl` Base–Fossil, `pl` Diamond & Pearl, `ru` XY Era). |
| **EN Name → Dex ID Search** | `tcgdex.rs` | `resolve_english_dex_ids`: direct `#dex` parsing, native non-ASCII bypass, ranked English species matching (`exact → prefix → substring`), offline fallback resolution. |
| **3-Tier Artwork Fallback** | `tcgdex.rs` | `hydrate_missing_artwork`: Tier 1 native scan → Tier 2a `ja` exact ID (for Asian languages) / Tier 2b `en` exact ID → Tier 3 `dexId` + `(illustrator + hp)` → `illustrator` → `hp` → species default. |
| **Discontinued Set Bridging** | `tcgdex.rs` | `search_discontinued_language` + `discontinued_fallback_sets`: constrains EN queries to official historical sets (`base1..3`, `dp1..2`, `xy0..8`) and stamps target `CardLanguage`. |
| **Variant & Pricing Normalization** | `tcgdex.rs` | Supports both `variants_detailed` and legacy boolean flags; resolves TCGplayer market/low USD and Cardmarket trend/avg EUR; maps 10 foil patterns and 9 stamps; sorts highest-priority foil printing first. |
| **Set Code Map & Offline Fallback** | `tcgdex.rs`, [fallback_catalog.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/services/catalog/fallback_catalog.rs) | `SET_CODE_MAP` (37 official abbreviations) + curated **24-card / 32-variant** offline showcase catalog. |

---

### 1.4 Marketplace Exporters (`src/services/marketplace/`) — **11 Unit Tests**

File: [src/services/marketplace/exporters.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/services/marketplace/exporters.rs)

- **TCGplayer Mass Entry Batching**: Groups missing cards by `TCGGame` product line (`Pokemon`, `Magic`, `YuGiOh`, `Disney Lorcana`, `One Piece Card Game`), chunks into `10..=120` (default `90`) lines per URL, prefers exact `Quantity-ProductID` tokens with `Quantity Name [SetCode] Number` fallback, strips `||` delimiter collisions.
- **Impact.com Affiliate Wrapping**: `wrap_with_impact_affiliate` appends `?u=` or `&u=` properly depending on existing query parameters.
- **Single-Card Purchase URLs**: `build_tcgplayer_single_card_url` links directly to `/product/{id}` or falls back to game-scoped product search.
- **eBay Deep-Search URLs**: `build_ebay_search_url`, `build_ebay_buy_it_now_url` (`LH_BIN=1&_sop=15`), and `build_ebay_sold_comps_url` (`LH_Complete=1&LH_Sold=1`) with automatic foil (`Master Ball`, `Poke Ball`) and language qualifiers in category `183454`.
- **Cardmarket Wants List**: `build_cardmarket_wants_text` formats `Quantity Name (SetCode Number)` lines.
- **RFC-4180 CSV Export**: `build_missing_cards_csv` escapes commas, double quotes, and embedded newlines; outputs 11 structured columns including human-readable page locations (`P1#1; P3#9`).

---

### 1.5 Local-First Storage & Zero-Re-Render Bridges (`src/services/storage/`) — **1 Unit Test**

File: [src/services/storage/mod.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/services/storage/mod.rs)

- **IndexedDB + `localStorage` Persistence**: Primary DB `pokewish` (v1, store `workspace`, key `primary-workspace`), mirrored to `pokewish::primary-workspace`. Transparent one-way migration read from legacy `tcg-binder-studio` IndexedDB and `localStorage`.
- **Debounced Save Pipeline**: `220ms` epoch-guarded debounce in [src/app.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/app.rs) using cross-platform `sleep_ms` (`tokio::time::sleep` on native, `gloo_timers` on WASM).
- **Clipboard & File Download**: `copy_to_clipboard` (async Clipboard API + `execCommand('copy')` fallback) and `download_text_file` (Blob + temporary `<a download>`).
- **External Browser Handoff**: `open_external_url` validates `http://`/`https://`, uses `webbrowser::open` on desktop and `window.open(..., '_blank', 'noopener,noreferrer')` on WASM.
- **Zero-Re-Render 3D Holo Tilt Bridge**: `install_holo_tilt_bridge` attaches a single delegated passive `pointermove` listener with `WeakMap` RAF throttling driving `--rx`, `--ry`, `--px`, `--py`, and `--holo-opacity` on `[data-holo-tilt]` elements.

---

### 1.6 State Management (`src/store/`) — **5 Unit Tests**

File: [src/store/binder_store.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/store/binder_store.rs), [src/store/seed_data.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/store/seed_data.rs)

- Signal-backed `StudioStore` provided via Dioxus context (`use_context_provider`).
- **50-step Undo/Redo** (`MAX_HISTORY = 50`) storing `HistorySnapshot { binders, staging_tray }`.
- Full CRUD for binders (create, rename, theme/grid reflow, delete), slots (place, swap, shift-insert, delete, toggle owned, update condition/note/variant), staging tray (add, park, place, clear), and JSON backup import/export.
- Global keyboard shortcut bridge (`src/app.rs`) with `INPUT`/`TEXTAREA`/`SELECT`/`contentEditable` guard: `Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z`/`Y`, `M`, `←`/`→`, `Delete`/`Backspace`, `Escape`.
- Auto-dismissing floating toast notifications (`2800ms` epoch-guarded timer).

---

### 1.7 UI Feature Slices, Design System & Motion Polish — **5 Unit Tests**

- **Primitives & Helpers** ([src/ui/primitives.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/ui/primitives.rs), [src/ui/icons.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/ui/icons.rs), [src/ui/themes.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/ui/themes.rs)): 5 unit tests covering currency formatting, variant badges, badge CSS classes; 5 collector folio themes (*Vault Obsidian*, *Gallery White*, *Midnight Indigo*, *Crimson Archive*, *Emerald Forest*); inline Lucide-style SVG icon library; `CardImage` with fallback handling.
- **Pointer Drag-and-Drop** ([src/features/dnd.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/features/dnd.rs)): 6px activation threshold, RAF `translate3d` floating overlay (`CardDragOverlay`), `elementsFromPoint` hit-testing, hover deduplication, 120ms stray click suppression, 520ms edge-hover auto-flip.
- **Feature Views**:
  - `layout/`: `TopNavBar` (branding, binder switcher popover, Undo/Redo, drag mode toggle, ownership filter, ghost mode toggle, price toggle, Export & Settings triggers) and `BinderSettingsModal` (grid reflow, theme picker, cover mode, JSON backup import/export, delete binder).
  - `catalog/`: `CardSearchDrawer` (16-language selector popover, search input, set/artist/finish filters, instant offline showcase + live TCGdex results) and `SearchCardTile`.
  - `binder/`: `BinderSpreadView`, `BinderPageView`, `BinderSlotView`, `EdgeTurnZone`, `PageOverviewModal`.
  - `tray/`: Collapsible `StagingTray` (Desk) drop zone.
  - `inspector/`: `CardInspectorModal` (3D holo card inspection, variant selector, owned/condition/note editing, single-card buy links).
  - `export/`: `CartExportModal` (TCGplayer Mass Entry batches, eBay Listings/BIN/Sold Comps tab, Cardmarket Wants List, RFC-4180 CSV download, JSON backup).
- **Design System & Motion Polish** (`assets/theme.css`, `assets/styles/motion.css`, `assets/holo-effects.css`):
  - Monochrome neutral dark palette (`#000000`–`#18181b`), hairline borders, semantic accents (emerald/amber/rose/blue/violet), `Geist` / `Geist Mono` typography, tabular numerals.
  - Emil Kowalski motion tokens: `--ease-out: cubic-bezier(0.23, 1, 0.32, 1)`, `--ease-in-out: cubic-bezier(0.77, 0, 0.175, 1)`, `--ease-drawer: cubic-bezier(0.32, 0.72, 0, 1)`, calibrated durations (`125ms`–`360ms`).
  - GPU-composited keyframes (`pulse-skeleton`, `fade-in`, `dialog-in`, `popover-in`, `toast-in`, `drawer-slide-in`, `spread-enter`).
  - Complete `@media (prefers-reduced-motion: reduce)` downgrade to calm opacity/color transitions and `transform: none`.
  - Multi-layer 3D holographic foil shaders for Holofoil, Reverse Holo, Poké Ball, Master Ball, Cosmos/Galaxy, Gold, and SIR/Rainbow finishes.

---

## Part 2: Deferred / Future Capabilities (Roadmap Blueprints)

The following capabilities are **intentionally deferred** from v2.0.0 to keep the studio fast, local-first, zero-account, and rock-solid. Each includes a concrete architectural blueprint for future implementation.

### 2.1 Cloud Authentication, Sync & Shareable Public Binders
- **Why Deferred:** Requires backend infrastructure, auth tokens, conflict resolution, and recurring hosting cost; v2.0.0 prioritizes local-first ownership with JSON backup portability.
- **Implementation Blueprint:**
  1. Introduce a `SyncProvider` trait in `src/services/sync/` alongside the existing `storage` module.
  2. Add Supabase / PostgreSQL (or Cloudflare D1/R2) backend storing `binders` and `slots` keyed by `(user_id, binder_id)` with `updated_at` and monotonic revision vector.
  3. Implement optimistic offline-first sync: IndexedDB remains source of truth; background queue pushes dirty `WorkspaceSnapshot` diffs and performs slot-level Last-Write-Wins (LWW) merge on `updated_at`.
  4. Generate read-only share links (`/s/{public_slug}`) rendered cleanly by the existing Web/WASM target in viewer mode (read-only `BinderSpreadView` + `CardInspectorModal`).

### 2.2 Live / Scheduled Pricing Ingestion & Historical Charts
- **Why Deferred:** TCGdex pricing fields are point-in-time snapshots, and live commercial APIs (TCGplayer, PriceCharting, eBay Sold API) require paid keys or server-side caching proxies.
- **Implementation Blueprint:**
  1. Deploy a lightweight scheduled worker (cron) fetching daily market USD/EUR snapshots and graded comps (PSA 9/10) keyed by `variant_id`.
  2. Expose a CORS-friendly JSON endpoint configured via `POKEWISH_PRICING_API_BASE_URL` (matching `src/config/mod.rs` conventions).
  3. Add a `Refresh Prices` action in `TopNavBar` / `CartExportModal` that diffs incoming prices against `PlacedCardSnapshot.market_price_usd` without clobbering manual overrides.
  4. Render 30/90/365-day sparkline charts inside `CardInspectorModal` and binder valuation trendlines in `BinderSettingsModal`.

### 2.3 Multi-TCG Catalog Adapter Expansion (MTG, One Piece, Lorcana, Yu-Gi-Oh!)
- **Why Deferred:** `TCGGame`, `product_line_for_game`, and `tcgplayer_search_slug` already support all 5 games, but live catalog adapters beyond Pokémon (TCGdex) are deferred to avoid half-baked card search UX.
- **Implementation Blueprint:**
  1. Extract a `#[async_trait]` `CatalogAdapter` trait from `TcgdexPokemonAdapter` in `src/services/catalog/mod.rs` (`list_sets`, `get_card_by_id`, `search_cards`).
  2. Implement adapters behind feature flags or lazy `OnceLock` singletons:
     - **MTG**: Scryfall API (`api.scryfall.com`, supports prints/finishes/foil/etched + TCGplayer IDs).
     - **Yu-Gi-Oh!**: YGOPRODeck API v7.
     - **One Piece / Lorcana**: Community JSON / Lorcast APIs.
  3. Route `CardSearchDrawer` queries through `catalog_adapter_for(active_binder.game)`.

### 2.4 Automated E2E, Visual Regression & Native Smoke Testing
- **Why Deferred:** Current verification relies on 64/64 pure Rust unit tests plus manual desktop visual/interactive QA.
- **Implementation Blueprint:**
  1. Build the Web/WASM target in CI (`dx build --platform web --release --no-default-features --features web`).
  2. Add a Playwright test suite covering:
     - Pointer drag-and-drop (`Catalog → Pocket`, `Pocket ↔ Pocket` Swap, Shift-Insert ripple, `Pocket → Staging Tray`).
     - 520ms edge-hover auto-flip.
     - 16-language selector + EN-to-JA Dex resolution (with mocked TCGdex fixtures).
     - `CartExportModal` URL formatting & CSV download.
     - `prefers-reduced-motion: reduce` visual snapshots.
  3. Add a Windows headless smoke check verifying `target\release\pokewish.exe` starts, loads its Win32 `ICON`/`VERSIONINFO` resource, and exits cleanly.

### 2.5 Native Installers, Code Signing & Auto-Update Pipeline
- **Why Deferred:** Distributing unsigned `.exe` binaries works for local/dev use, whereas public distribution requires Authenticode certificates and installer packaging.
- **Implementation Blueprint:**
  1. Add GitHub Actions release matrix (`windows-latest`, `macos-latest`, `ubuntu-latest`).
  2. Package Windows MSI/NSIS installer via `dx bundle` or WiX/NSIS referencing `assets/icons/pokewish.ico` and `app.pokewish.desktop`.
  3. Sign Windows binaries via Azure Trusted Signing / SignTool (`EV`/`OV` cert) and macOS bundles via `codesign` + `notarytool`.
  4. Add an optional non-intrusive update checker querying GitHub Releases JSON API on launch.

### 2.6 Native Filesystem Persistence & Backup Directory Watching
- **Why Deferred:** IndexedDB + `localStorage` gives 100% parity across Desktop and Web/WASM with zero platform divergence; native file dialogs are optional polish.
- **Implementation Blueprint:**
  1. Gate a native persistence backend behind `#[cfg(not(target_arch = "wasm32"))]` writing atomic `workspace.json` snapshots to `%APPDATA%\PokéWish\` / `dirs::data_dir()` with rolling `.bak` backups.
  2. Add native OS Open/Save file pickers (`rfd` crate) for `Import Backup` / `Export JSON` / `Export CSV` on desktop while keeping the existing Blob download bridge on WASM.

### 2.7 Power-User Binder Workflows
- **Auto-Sort / Set Order Wizard**: One-click sorting of a binder page or entire binder by National Dex `#`, collector number, rarity, or market value (preserving undo snapshot).
- **Bulk Set Importer**: Import an entire TCGdex set checklist directly into sequential binder pages as ghost/unowned pockets for instant master-set tracking.
- **Keyboard Focus Traversal & Screen Reader Polish**: Full arrow-key roving focus grid across pockets (`roving tabindex`) and `aria-label` announcements for pointer drag-and-drop equivalents.
- **High-DPI Print / PDF Sheet Export**: Generate printable proxy/checklist sheets matching the active `cols × rows` spread layout.
- **Configurable `POKEWISH_IMAGE_CDN_BASE_URL` Rewrite**: Wire `app_env().image_cdn_base_url` directly into `normalize_full_card()` URL construction when a self-hosted CDN mirror is specified (currently parsed and stored in `AppEnv` and ready for activation).
