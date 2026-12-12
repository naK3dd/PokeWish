# Design System & Motion Engineering

PokéWish implements a **shadcn/ui + Vercel Geist** monochrome neutral dark design system tuned for archival card presentation. Every color, radius, shadow, z-index, and animation curve is tokenized in [`assets/theme.css`](../../assets/theme.css) and paired with modular feature stylesheets under `assets/styles/`.

---

## Modular CSS Architecture

Loaded in strict cascade order via `include_str!` in [`src/app.rs`](../../src/app.rs):

| Order | File | Responsibility |
| :---: | :--- | :--- |
| 1 | `assets/theme.css` | `:root` semantic color, typography, radius, shadow, z-index, and motion tokens; global resets; focus ring; custom scrollbars; `.studio-desk` background; `.binder-spine`; `.tcg-card-aspect` (`63 / 88`); `.tabular`. |
| 2 | `assets/styles/motion.css` | GPU-composited `@keyframes` (`pulse-skeleton`, `fade-in`, `dialog-in`, `popover-in`, `toast-in`, `drawer-slide-in`, `spread-enter`) and `@media (prefers-reduced-motion: reduce)` overrides. |
| 3 | `assets/styles/primitives.css` | Buttons, grid-stacked copy buttons (`.btn-copy-stack`), segmented controls, inputs, chips, badges, tables, empty states. |
| 4 | `assets/styles/layout.css` | `.studio-shell`, `TopNavBar`, PokéWish brand lockup, binder switcher popover. |
| 5 | `assets/styles/catalog.css` | Card Catalog drawer, 16-language picker popover, search result tiles, skeletons. |
| 6 | `assets/styles/binder.css` | Double-page binder shell, 5 collector folio themes, empty/filled pocket geometry, hover actions, edge auto-flip zones. |
| 7 | `assets/styles/tray.css` | Collapsible Desk / Staging Tray and staged card items. |
| 8 | `assets/styles/modals.css` | Modal backdrops, 3D Card Inspector, Export Studio tabs, Page Overview modal, floating toast, `#tcg-drag-overlay`. |
| 9 | `assets/holo-effects.css` | Zero-re-render 3D tilt transform & optical blend-mode foil layers (`foil-holo`, `foil-reverse`, `foil-pokeball`, `foil-masterball`, `foil-cosmos`, `foil-gold`, `foil-rainbow`). |

---

## Semantic Token Reference (`assets/theme.css`)

### Surfaces & Foregrounds

| Token | Value | Usage |
| :--- | :--- | :--- |
| `--background` | `#000000` | Studio desk canvas (`color-scheme: dark`). |
| `--background-subtle` | `#09090b` | Recessed panels and drawer chrome. |
| `--card` / `--card-elevated` | `#0c0c0e` / `#111113` | Card containers and raised surfaces. |
| `--popover` | `#0e0e11` | Dropdowns, language picker, binder switcher. |
| `--secondary` / `--secondary-hover` | `#18181b` / `#222226` | Secondary controls & active surface hover. |
| `--muted` | `#141417` | Subtle fills and skeleton bases. |
| `--foreground` / `--foreground-soft` | `#fafafa` / `#e4e4e7` | Primary text and soft body copy. |
| `--muted-foreground` / `--subtle-foreground` | `#a1a1aa` / `#71717a` | Labels, metadata, placeholders. |
| `--primary` / `--primary-foreground` | `#fafafa` / `#09090b` | High-contrast Vercel inverted primary CTA. |
| `--scrim` | `rgba(0, 0, 0, 0.78)` | Modal backdrop overlay. |

### Borders, Status Accents & Typography

- **Hairline Borders:** `--border` (`rgba(255,255,255,0.085)`), `--border-strong` (`0.16`), `--border-subtle` (`0.05`), `--input-border` (`0.12`), `--ring` (`rgba(255,255,255,0.35)`).
- **Status Accents** (each exposes base, `-soft`, `-border`, `-text`): `--emerald` (`#10b981`, owned/success), `--amber` (`#f59e0b`, warnings/discontinued), `--rose` (`#f43f5e`, destructive/missing), `--blue` (`#3b82f6`, active focus/links), `--violet` (`#a855f7`, Master Ball/prestige).
- **Fonts:** `--font-sans` (`"Geist", "Inter", system-ui, ...`), `--font-mono` (`"Geist Mono", "JetBrains Mono", ui-monospace, ...`).
- **Radii:** `--radius-xs` (`4px`), `--radius-sm` (`6px`), `--radius-md` (`8px`), `--radius-lg` (`12px`), `--radius-xl` (`16px`), `--radius-full` (`9999px`). Physical Pokémon card corners use `.tcg-card-radius` (`4.75% / 3.5%`) with `.tcg-card-aspect` (`63 / 88`).

### Z-Index Layering Scale

| Token | Value | Layer |
| :--- | :---: | :--- |
| `--z-drawer` | `20` | Catalog search drawer |
| `--z-tray` | `25` | Collapsible Staging Tray |
| `--z-edge` | `35` | 520ms edge-hover auto-flip zones |
| `--z-nav` | `40` | `TopNavBar` |
| `--z-backdrop` | `45` | Modal scrim backdrop |
| `--z-popover` | `55` | Binder switcher & 16-language picker |
| `--z-modal` | `60` | Inspector, Export Studio, Settings, Overview modals |
| `--z-toast` | `80` | Floating status toast |
| `--z-overlay` | `9999` | `#tcg-drag-overlay` floating card during DnD |

### Collector Folio Themes (`src/ui/themes.rs`)

| `BinderThemeId` | Display Name | Swatch | CSS Class |
| :--- | :--- | :---: | :--- |
| `VaultObsidian` | Vault Obsidian | `#11141c` | `.theme-vault-obsidian` |
| `CollectorIvory` | Gallery White | `#e5e7eb` | `.theme-collector-ivory` |
| `IndigoFolio` | Midnight Indigo | `#1e1b4b` | `.theme-indigo-folio` |
| `CrimsonVelvet` | Crimson Archive | `#4c1120` | `.theme-crimson-velvet` |
| `EmeraldArchive` | Emerald Forest | `#064e3b` | `.theme-emerald-archive` |

---

## Motion Engineering (Emil Kowalski Curves & Budgets)

Animations are strictly **GPU-composited** (`transform`, `opacity`, `filter`) — layout properties (`width`, `height`, `top`, `left`, `margin`) are never animated.

### Easing Curves

| Token | Bezier Curve | Intended Use |
| :--- | :--- | :--- |
| `--ease-out` (alias `--ease-vercel`) | `cubic-bezier(0.23, 1, 0.32, 1)` | Default responsive UI entrances, presses, popovers, dialogs, toasts. |
| `--ease-in-out` | `cubic-bezier(0.77, 0, 0.175, 1)` | Symmetric loops (`pulse-skeleton`). |
| `--ease-drawer` | `cubic-bezier(0.32, 0.72, 0, 1)` | Sheet/drawer slide transitions mimicking physical deceleration. |

### Duration Budgets

| Token | Duration | Applies To |
| :--- | :---: | :--- |
| `--duration-tooltip` | `125ms` | Tooltips and subtle micro-reveals. |
| `--duration-press` | `160ms` | Button active presses, hover color/border transitions, copy-button swap. |
| `--duration-popover` | `200ms` | Dropdowns, language picker, binder switcher. |
| `--duration-modal` | `220ms` | Modal dialogs (`dialog-in`: `translateY(6px) scale(0.96)` → rest). |
| `--duration-drawer` | `320ms` | Catalog drawer (`drawer-slide-in`: `translateX(-16px)` → rest). |
| `--duration-toast` | `360ms` | Floating toast (`toast-in`: `translate(-50%, 14px) scale(0.96)` + `blur(2px)` → crisp). |

---

## Pointer Capability & Reduced-Motion Gating

### `@media (hover: hover) and (pointer: fine)`

To prevent sticky hover states on touchscreens and tablets, **all** visual hover rules — across `binder.css`, `catalog.css`, `layout.css`, `modals.css`, `primitives.css`, `tray.css`, and `holo-effects.css` — are gated inside `@media (hover: hover) and (pointer: fine)`. Touch devices receive clean active/focus feedback without permanently trapped hover overlays.

### `@media (prefers-reduced-motion: reduce)`

Defined in [`assets/styles/motion.css`](../../assets/styles/motion.css):
- Disables skeleton pulsing (`.animate-pulse` stops at static `opacity: 0.6`).
- Downgrades all spatial animations (modals, popovers, drawer, toast, binder shell) to a calm `160ms ease` opacity `fade-in`.
- Strips `transform` transitions and active/hover lifts from interactive controls, drop targets, edge zones, and overview cards, keeping only non-spatial `opacity`, `color`, `background-color`, and `border-color` transitions.

---

## Layout-Shift Prevention Invariants

PokéWish enforces zero cumulative layout shift (CLS) during scrolling, filtering, copying, and async loading:

1. **Reserved Scrollbar Gutters (`scrollbar-gutter: stable`):** Applied to every scrollable region across `binder.css`, `catalog.css`, `layout.css`, `modals.css`, `primitives.css`, and `tray.css` so panels never jitter horizontally when content crosses the viewport height threshold.
2. **Tabular Numerals (`font-variant-numeric: tabular-nums` / `.tabular`):** Applied to every price, percentage, page counter, slot count, and batch total across the app so numbers never reflow horizontally as cards are toggled Owned/Missing or dragged.
3. **Grid-Stacked Copy Buttons (`.btn-copy-stack` + `.btn-copy-layer`):** In [`assets/styles/primitives.css`](../../assets/styles/primitives.css), `"Copy"` and `"Copied"` labels overlap in the same `grid-area: 1 / 1` cell (with `.btn-copy-fixed { min-width: 122px }`). The hidden layer transitions via `opacity`, `scale(0.92)`, and `blur(2px)` — button width never snaps or pushes adjacent toolbar actions.
4. **Intrinsic Card Aspect Ratio & Skeleton Parity:** Both live cards and loading skeletons share `.tcg-card-aspect` (`aspect-ratio: 63 / 88`) and `.tcg-card-radius`, guaranteeing exact geometric parity when network artwork hydrates.
5. **CSS Containment on Holo Stages:** `.holo-stage` applies `contain: layout style;` so 3D perspective transforms inside a single binder pocket never trigger layout invalidation on sibling cards.

---

## Accessibility Invariants

- **Global Focus Rings:** `:focus-visible` applies a high-contrast dual ring (`0 0 0 2px var(--background), 0 0 0 4px var(--ring)`) visible across dark surfaces and folio themes.
- **Screen-Reader Live Regions:** Floating toasts mount with `role="status"` and `aria-live="polite"` ([`src/app.rs`](../../src/app.rs)).
- **Keyboard Operability:** Full keyboard navigation for Undo/Redo, drag mode toggle (`M`), spread stepping (`←`/`→`), deletion (`Delete`/`Backspace`), and dismissal (`Escape`) with automatic guard skipping when typing in inputs/selects/textareas/`contentEditable`.
- **Keyboard Focus Hover Parity:** Pocket hover actions (`.slot-hover-actions`) reveal on `:focus-within` as well as pointer hover so keyboard-only collectors can inspect, toggle ownership, or remove cards.
- **Reduced Motion:** Full compliance with OS `prefers-reduced-motion: reduce` (detailed above).
