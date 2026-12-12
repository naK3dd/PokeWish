# PokéWish Engineering Documentation Portal

**Version:** `2.0.0` · **Runtime:** Rust (Edition 2024) + Dioxus `0.7.10` · **Targets:** Native Desktop (WebView2 / tao) & Web (WASM)

Welcome to the authoritative technical documentation for **PokéWish**, a local-first virtual Pokémon TCG binder sandbox and wishlist studio. This portal documents the runtime architecture, sparse spatial data model, persistence/migration contract, Rust/Dioxus engineering standards, and design/motion system governing the repository.

---

## System Overview

```mermaid
flowchart TB
    subgraph Shell["Platform Shell (src/main.rs)"]
        Desktop["Desktop Binary\n(dioxus/desktop + tao + WebView2)"]
        Web["Web/WASM Target\n(dioxus/web)"]
    end

    subgraph Presentation["Presentation & State"]
        App["App Root (src/app.rs)"]
        Features["Feature Slices (src/features/*)\nbinder · catalog · tray · inspector · export · layout · dnd"]
        UI["UI Primitives & Themes (src/ui/*)\nicons · themes · CardImage · badges"]
        Store["StudioStore (src/store/*)\nSignal-backed state · 50-step Undo/Redo"]
    end

    subgraph Core["Pure Core"]
        Domain["Domain Layer (src/domain/*)\ntypes · grid_math · diff_engine · validation"]
        Config["Config (src/config/mod.rs)\nPOKEWISH_* / TCG_* env overrides"]
    end

    subgraph IO["Services & Bridges (src/services/*)"]
        Catalog["TCGdex v2 Adapter + Fallback\n(src/services/catalog/*)"]
        Market["Marketplace Exporters\n(src/services/marketplace/exporters.rs)"]
        Storage["Storage & DOM Bridges\n(src/services/storage/mod.rs)"]
    end

    subgraph WebView["Browser / WebView Runtime"]
        IDB["IndexedDB (pokewish)\n+ localStorage fallback"]
        RAF["Zero-Re-Render RAF Bridges\n3D Holo Tilt & Pointer DnD Overlay"]
        CSS["Embedded CSS Bundle\ntheme · styles/* · holo-effects"]
    end

    Desktop --> App
    Web --> App
    App --> Features
    App --> CSS
    Features --> UI
    Features --> Store
    Store --> Domain
    Features --> Catalog
    Features --> Market
    App --> Storage
    Catalog --> Config
    Catalog --> Domain
    Market --> Domain
    Storage --> IDB
    App --> RAF
```

---

## Documentation Index

| Document | Audience | Primary Focus |
| :--- | :--- | :--- |
| [SYSTEM_ARCHITECTURE.md](./architecture/SYSTEM_ARCHITECTURE.md) | Architects, Staff Engineers | Rust/Dioxus 0.7 cross-platform runtime, strict layered boundaries, `document::eval` JS interop bridges, configuration, and security/CSP model. |
| [DATA_MODEL_AND_SYNC.md](./architecture/DATA_MODEL_AND_SYNC.md) | Backend, Data, Full-Stack | Complete domain schema (`Binder`, `BinderSlot`, `PlacedCardSnapshot`, `CatalogCard`, `CardVariant`, `StagedCard`, 16 `CardLanguage` variants), sparse `pageIndex:slotIndex` addressing, backup schema v1 interop, IndexedDB + `localStorage` persistence & legacy migration, and cloud sync roadmap. |
| [PATTERNS_AND_PRACTICES.md](./engineering/PATTERNS_AND_PRACTICES.md) | Rust / Dioxus Engineers | Signal scoping & borrow hygiene, zero-re-render RAF DOM delegation, generation-counter async race cancellation, `wasm32` / native abstractions, Windows resource embedding (`build.rs` + `rc.exe`), error handling, and unit testing standards. |
| [DESIGN_SYSTEM_AND_MOTION.md](./engineering/DESIGN_SYSTEM_AND_MOTION.md) | Frontend, Design Engineers | shadcn/ui + Vercel Geist semantic token reference, modular CSS architecture, Emil Kowalski motion curve/duration budgets, pointer-capability & reduced-motion gating, layout-shift prevention invariants, and accessibility guarantees. |

---

## Role-Based Reading Paths

### New Engineer Onboarding
1. Start with [README.md](../README.md) for local build/test commands and keyboard shortcuts.
2. Read [SYSTEM_ARCHITECTURE.md](./architecture/SYSTEM_ARCHITECTURE.md) to internalize the strict unidirectional module boundaries.
3. Read [PATTERNS_AND_PRACTICES.md](./engineering/PATTERNS_AND_PRACTICES.md) before writing Dioxus hooks, `document::eval` bridges, or async effects.

### Feature / Domain Work (Grid Math, Languages, Exports)
1. [DATA_MODEL_AND_SYNC.md](./architecture/DATA_MODEL_AND_SYNC.md) for sparse map invariants, snapshot immutability, and schema v1 compatibility.
2. [PATTERNS_AND_PRACTICES.md](./engineering/PATTERNS_AND_PRACTICES.md) for pure-function extraction and deterministic unit tests.

### UI, Styling, Animation & Holo Shaders
1. [DESIGN_SYSTEM_AND_MOTION.md](./engineering/DESIGN_SYSTEM_AND_MOTION.md) for semantic tokens, z-index layering, motion budgets, and `@media (hover: hover) and (pointer: fine)` rules.
2. [SYSTEM_ARCHITECTURE.md](./architecture/SYSTEM_ARCHITECTURE.md#js-interop-bridges-documenteval) for the zero-re-render RAF tilt and pointer DnD bridge contracts.

### Release & Platform Engineering
1. [SYSTEM_ARCHITECTURE.md](./architecture/SYSTEM_ARCHITECTURE.md#build--packaging-matrix) for `desktop` vs. `web` feature flags and `Cargo.toml` release profiles.
2. [PATTERNS_AND_PRACTICES.md](./engineering/PATTERNS_AND_PRACTICES.md#windows-native-resource-embedding-buildrs--rcexe) for Win32 icon and `VERSIONINFO` compilation.

---

## Repository & Docs Directory Layout

```text
PokéWish/
├── assets/
│   ├── theme.css                     # Core design tokens, z-index scale, motion tokens, base resets
│   ├── holo-effects.css              # GPU-composited 3D holofoil shader layers
│   ├── favicon.svg                   # Web SVG favicon
│   ├── branding/pokewish-master.webp # Lossless 2048×2048 master brand artwork
│   ├── icons/                        # pokewish.ico, pokewish.rc, icon-{16..512}.png
│   └── styles/                       # motion, primitives, layout, catalog, binder, tray, modals
├── docs/
│   ├── README.md                     # This portal index
│   ├── architecture/
│   │   ├── SYSTEM_ARCHITECTURE.md
│   │   └── DATA_MODEL_AND_SYNC.md
│   └── engineering/
│       ├── PATTERNS_AND_PRACTICES.md
│       └── DESIGN_SYSTEM_AND_MOTION.md
├── src/
│   ├── main.rs                       # Platform entrypoint (desktop tao window / web launch)
│   ├── lib.rs                        # Crate root module exports
│   ├── app.rs                        # Root component, embedded CSS, global effects & bridges
│   ├── config/                       # POKEWISH_* / TCG_* runtime & compile-time config
│   ├── domain/                       # Pure business logic & serde models (zero I/O, zero Dioxus)
│   ├── services/                     # TCGdex v2 catalog, marketplace exporters, storage & bridges
│   ├── store/                        # StudioStore signals, 50-step Undo/Redo, starter seed folios
│   ├── features/                     # Vertical UI slices (binder, catalog, tray, inspector, export, layout, dnd)
│   └── ui/                           # Reusable primitives, SVG icons, folio theme registry
├── build.rs                          # Windows rc.exe resource compiler hook
├── Cargo.toml                        # Crate manifest (pokewish v2.0.0, edition 2024)
└── Dioxus.toml                       # Dioxus platform & bundle metadata
```

---

## ADR Governance Rules

Architecture Decision Records (ADRs) live under `docs/adr/` (created on demand when introducing irreversible architectural shifts). Every ADR **must** follow these rules:

1. **Naming:** Zero-padded four-digit prefix with kebab-case slug, e.g., `docs/adr/0001-local-first-sparse-slot-map.md`.
2. **Required Sections:** *Status* (`Proposed` | `Accepted` | `Superseded` | `Deprecated`), *Context*, *Decision*, *Consequences* (positive, negative, neutral), and *Alternatives Considered*.
3. **Immutability:** Once `Accepted`, an ADR is **never** silently rewritten. Supersede it with a new ADR that links back and updates the old ADR's status line.
4. **Trigger Threshold:** Author an ADR before changing:
   - The persisted backup schema version (`schema_version`) or IndexedDB object store keyspace.
   - Cross-platform feature boundaries (`desktop` vs. `web`) or adding a new runtime dependency to `wasm32`.
   - The state management model (`StudioStore` signal topology) or JS interop bridge contract.
   - Security boundaries, CSP posture, or external network origins.
5. **Review Gate:** Documentation and code changes affecting architectural invariants must link the governing ADR (or update the relevant spec in `docs/architecture/` or `docs/engineering/`) in the same pull request.
