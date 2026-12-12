# PokéWish — Virtual Pokémon Binder & Wishlist Studio
![alt text](image-1.png)
![alt text](image-2.png)
![alt text](image-4.png)
![alt text](image-5.png)
**PokéWish** is a local-first virtual Pokémon TCG binder sandbox and wishlist studio built in **Rust** and **Dioxus 0.7**, styled with an ultra-polished **shadcn/ui + Vercel Geist** design system and motion choreography across **Native Desktop** and **WebAssembly (Web)**.

## Core Capabilities

- **Physical Double-Page Spreads:** Authentic binder geometry (`Page 1` solo inside front cover, `Pages 2–3`, `4–5` facing spreads), `2×2` / `3×3` / `4×3` / `4×4` pocket grids with lossless grid reflow, and 5 collector folio themes (*Vault Obsidian*, *Gallery White*, *Midnight Indigo*, *Crimson Archive*, *Emerald Forest*).
- **2D Spatial Pointer Drag-and-Drop:**
  - Sparse slot addressing (`pageIndex:slotIndex`) so intentional empty pockets never collapse.
  - Reliable cross-platform pointer-based drag-and-drop (6px activation threshold, 60fps floating card overlay), toggleable **Swap** and **Shift-Insert Ripple** modes (`M`), **520ms edge-hover auto-flip** across spreads, a collapsible **Desk / Staging Tray**, and **50-step Undo/Redo** (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z`, `Ctrl/Cmd+Y`).
- **All 16 Official Pokémon TCG Languages (EN Search → Any Language):**
  - Supports all **13 active** (`EN`, `JA`, `FR`, `DE`, `IT`, `ES`, `ES-MX`, `PT`, `KO`, `ZH-TW`, `ZH-CN`, `ID`, `TH`) and **3 discontinued** (`NL` Base–Fossil, `PL` Diamond & Pearl, `RU` XY Era) card releases.
  - Type any Pokémon name in English (e.g. `Meowth`, `Charizard`) or National Pokédex `#` (e.g. `#25`, `#151`) to find localized printings in any selected language, backed by a **3-tier artwork resolution pipeline** and a 24-card curated offline fallback.
- **Zero-Re-Render 3D Holo Foil Shaders:** Delegated `requestAnimationFrame` CSS custom-property tilt pipeline (`--rx`, `--ry`, `--px`, `--py`, `--holo-opacity`) supporting Holofoil, Reverse Holo, Poké Ball, Master Ball, Cosmos/Galaxy, Gold, and SIR/Rainbow finishes.
- **Checkout & Export Studio (Bulk + Single-Card Purchasing):**
  - Owned vs. Wishlist filtering (`All`, `Missing`, `Owned`) and ghost modes (`Dimmed`, `Full Color`, `Spotlight Missing`).
  - Opens links directly in your **OS default web browser**.
  - **Bulk TCGplayer Mass Entry** (90-item game-grouped batches, Impact.com affiliate tracking) + **Single-Card Buy** buttons on TCGplayer & eBay.
  - Dedicated **eBay Listings** tab (`Buy It Now`, `All`, and `Sold Comps`), **Cardmarket Wants List**, **RFC-4180 CSV**, and **validated JSON** workspace backup/restore (`pokewish-backup-*.json`, compatible with legacy TCG Binder v1 backups).
- **Local-First Persistence:** Automatic 220ms debounced persistence to IndexedDB (`pokewish`) with `localStorage` fallback and automatic migration from legacy `tcg-binder-studio` workspaces.

## Architecture

```text
PokéWish/
├── assets/
│   ├── branding/
│   │   └── pokewish-master.webp  # Lossless 2048×2048 master source artwork
│   ├── icons/
│   │   ├── pokewish.ico          # Multi-size Windows icon (16–256px)
│   │   ├── pokewish.rc           # Win32 ICON + VERSIONINFO resource script
│   │   └── icon-*.png            # Raster icons (16, 32, 64, 128, 256, 512px)
│   ├── theme.css                 # Design tokens, Emil Kowalski motion curves, base invariants
│   ├── holo-effects.css          # GPU-composited 3D holo foil shader layers
│   ├── favicon.svg               # Web SVG favicon
│   └── styles/
│       ├── motion.css            # Shared keyframes & prefers-reduced-motion rules
│       ├── primitives.css        # Buttons, segmented controls, inputs, badges, tables
│       ├── layout.css            # App shell, TopNavBar, PokéWish brand, binder switcher
│       ├── catalog.css           # Card Catalog drawer, 16-language picker, tiles
│       ├── binder.css            # Double-page binder shell, 5 folio themes, pockets
│       ├── tray.css              # Collapsible Desk / Staging Tray
│       └── modals.css            # Modals, 3D Inspector, Export Studio, toasts, drag overlay
├── docs/                         # Enterprise architecture, ADRs, engineering, ops & roadmap
│   ├── README.md                 # Documentation portal index
│   ├── architecture/             # System architecture & data model specs
│   ├── adr/                      # Architecture Decision Records (0001–0003)
│   ├── engineering/              # Rust/Dioxus patterns & design/motion system docs
│   ├── operations/               # Build, icon pipeline & release runbook
│   └── roadmap/                  # Exhaustive accomplished vs. deferred technical ledger
├── build.rs                      # Embeds pokewish.ico & VERSIONINFO into Windows .exe
└── src/
    ├── config/                # POKEWISH_* / TCG_* environment overrides
    ├── domain/                # Pure grid math, diff analytics, backup validation, 16 languages
    ├── services/              # TCGdex v2 cross-lang catalog, marketplace exporters, storage
    ├── store/                 # Signal-based StudioStore with 50-step Undo/Redo & starter folios
    ├── features/              # Dioxus UI slices (binder, catalog, tray, inspector, export, layout)
    └── ui/                    # SVG icon library, folio theme registry, CardImage & helpers
```

## Quick Start

### Run Native Desktop App
```bash
cargo run
```

### Run Unit Tests
```bash
cargo test
```

### Run Web (WASM) with Dioxus CLI (`dx`)
```bash
dx serve --platform web --no-default-features --features web
```

### Release Desktop Build
```bash
cargo build --release
```

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl/Cmd + Z` | Undo (up to 50 steps) |
| `Ctrl/Cmd + Shift + Z` / `Ctrl/Cmd + Y` | Redo |
| `M` | Toggle Swap ↔ Shift-Insert drag mode |
| `←` / `→` | Navigate previous / next binder spread |
| `Delete` / `Backspace` | Remove selected pocket(s) |
| `Escape` | Close active modal or clear selection |
