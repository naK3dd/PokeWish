# PokéWish Build, Icon Pipeline & Release Runbook

Operational guide for building, testing, linting, regenerating branding assets, configuring environment overrides, and troubleshooting **PokéWish v2.0.0** (Rust Edition 2024 + Dioxus 0.7.10).

---

## 1. Prerequisites

| Tool | Required For | Notes |
| :--- | :--- | :--- |
| **Rust toolchain** (`rustup`, `cargo`) | All builds & tests | Must support **Edition 2024** (`Cargo.toml`). |
| **Windows 10/11 SDK (`rc.exe`)** | Windows `.exe` icon & `VERSIONINFO` | Auto-discovered by [build.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/build.rs) via `where.exe rc.exe` or `C:\Program Files (x86)\Windows Kits\10\bin\*\x64\rc.exe`. |
| **WebView2 Runtime** | Running desktop app on Windows | Pre-installed on Windows 11; available from Microsoft for Windows 10. |
| **Dioxus CLI (`dx`)** | Web/WASM builds & hot-reload | Install via `cargo install dioxus-cli`. |
| **Target `wasm32-unknown-unknown`** | Web/WASM builds | Install via `rustup target add wasm32-unknown-unknown`. |
| **Python + Pillow** *(optional)* | Regenerating icon rasters / `.ico` | Only needed when modifying [pokewish-master.webp](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/assets/branding/pokewish-master.webp). |

---

## 2. Standard Development Commands

Run all commands from the project root (`c:\Users\kitten\Documents\Dev\PokéWish`):

```powershell
# Run native desktop app (debug build)
cargo run

# Run full unit test suite (expects 64/64 passing)
cargo test

# Run Clippy with strict warnings check
cargo clippy --all-targets

# Format check (CI parity)
cargo fmt --check
```

### Expected Test Breakdown (`64/64`)

| Module | Tests |
| :--- | :---: |
| `src/domain/grid_math.rs` | 18 |
| `src/services/catalog/tcgdex.rs` | 12 |
| `src/services/marketplace/exporters.rs` | 11 |
| `src/domain/validation.rs` | 8 |
| `src/store/binder_store.rs` | 5 |
| `src/ui/primitives.rs` | 5 |
| `src/domain/diff_engine.rs` | 4 |
| `src/services/storage/mod.rs` | 1 |
| **Total** | **64** |

---

## 3. Clean Release Desktop Build

To guarantee fresh resource embedding (`pokewish.ico` + `VERSIONINFO`), clean LTO optimization, and no stale build artifacts:

```powershell
# 1. Clean previous artifacts
cargo clean

# 2. Verify tests pass
cargo test

# 3. Build optimized release binary (opt-level = 3, lto = true, codegen-units = 1)
cargo build --release
```

**Output artifact:**
- Windows: `target\release\pokewish.exe`

**Post-build verification checklist (Windows):**
1. Confirm `build.rs` did **not** emit a `cargo:warning=` about missing `rc.exe` or resource files.
2. Right-click `target\release\pokewish.exe` → **Properties** → **Details**:
   - Product name: `PokéWish`
   - File description: `PokéWish — Virtual Pokémon Binder & Wishlist Studio`
   - File version / Product version: `2.0.0.0`
   - Original filename: `pokewish.exe`
3. Launch `target\release\pokewish.exe`:
   - No background console window flashes (`#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`).
   - No OS menu bar (`File`/`Edit`/`Window`) appears (`.with_menu(None)`).
   - Window opens at `1440 × 920` logical pixels with the PokéWish icon in the titlebar and taskbar.
   - Dragging a card from Catalog → Binder Pocket, Swap/Shift toggle (`M`), and `Ctrl+Z` undo work smoothly.

---

## 4. Web / WebAssembly (WASM) Build via `dx`

[Dioxus.toml](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/Dioxus.toml) defaults to `desktop`; pass `--no-default-features --features web` when targeting WebAssembly:

```powershell
# Local WASM dev server with live reload (watches src/ and assets/)
dx serve --platform web --no-default-features --features web

# Production WASM build
dx build --platform web --release --no-default-features --features web

# Type-check WASM compilation without bundling
cargo check --target wasm32-unknown-unknown --no-default-features --features web
```

> **Note:** All 9 stylesheets are embedded via `include_str!` inside [src/app.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/app.rs), so `[web.resource] style = []` in `Dioxus.toml` is intentionally empty.

---

## 5. Windows Icon & Branding Asset Pipeline

### Source & Output Inventory

| Asset Path | Role | Size / Notes |
| :--- | :--- | :--- |
| `assets/branding/pokewish-master.webp` | Lossless master source artwork | ~7.09 MB (`2048×2048`) |
| `assets/icons/icon-512.png` | High-res desktop bundle / macOS / web | 545 KB |
| `assets/icons/icon-256.png` | Runtime `tao` window icon (`include_bytes!`) | 134 KB |
| `assets/icons/icon-128.png` | Bundle / dock / HiDPI icon | 37 KB |
| `assets/icons/icon-64.png` | Mid-size UI / shell icon | 11 KB |
| `assets/icons/icon-32.png` | Standard taskbar / small icon | 3.4 KB |
| `assets/icons/icon-16.png` | Tray / Explorer list icon | 1.1 KB |
| `assets/icons/pokewish.ico` | Multi-resolution Win32 PE icon (`16–256px`) | 196 KB |
| `assets/icons/pokewish.rc` | Win32 `ICON` + `VERSIONINFO` resource script | Linked by `build.rs` |
| `assets/favicon.svg` | Web SVG favicon | Vector |

### Regenerating Derived Icons from `pokewish-master.webp`

Whenever `assets/branding/pokewish-master.webp` is updated, regenerate all raster PNGs and the multi-size `.ico` using Pillow:

```powershell
python -c "
from PIL import Image
src = Image.open('assets/branding/pokewish-master.webp').convert('RGBA')
for size in [16, 32, 64, 128, 256, 512]:
    resized = src.resize((size, size), Image.Resampling.LANCZOS)
    resized.save(f'assets/icons/icon-{size}.png', format='PNG', optimize=True)
src.save(
    'assets/icons/pokewish.ico',
    format='ICO',
    sizes=[(16,16), (32,32), (48,48), (64,64), (128,128), (256,256)],
)
print('Icons regenerated.')
"
```

After regenerating, rebuild the Windows binary (`cargo build --release`) so `build.rs` re-runs `rc.exe` and `src/main.rs` re-embeds the updated `icon-256.png`.

> **Windows Icon Cache Note:** If Windows Explorer still displays the old icon after replacing `pokewish.exe`, copy/rename the binary or clear the thumbnail cache via `ie4uinit.exe -show`.

### Bumping Application Version

When releasing a new version (e.g., `2.1.0`), update all three places together:
1. `Cargo.toml` → `version = "2.1.0"`
2. `assets/icons/pokewish.rc` → `FILEVERSION 2,1,0,0`, `PRODUCTVERSION 2,1,0,0`, `FileVersion`, and `ProductVersion`
3. Run `cargo build --release` to embed the updated `VERSIONINFO`.

---

## 6. Environment Variable Configuration

Handled centrally in [src/config/mod.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/config/mod.rs) (see also [.env.example](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/.env.example)).

Every variable checks:
1. Runtime `POKEWISH_*` (desktop native only)
2. Runtime `TCG_*` legacy fallback (desktop native only)
3. Compile-time `option_env!("POKEWISH_*")`
4. Compile-time `option_env!("TCG_*")` legacy fallback
5. Built-in default

| Primary Variable | Legacy Fallback | Default | Validation / Effect |
| :--- | :--- | :--- | :--- |
| `POKEWISH_CATALOG_API_BASE_URL` | `TCG_CATALOG_API_BASE_URL` | `https://api.tcgdex.net/v2` | Must start with `http://` or `https://`; trailing `/` trimmed. Invalid value resets `parse_env()` to defaults. |
| `POKEWISH_TCGPLAYER_AFFILIATE_BASE_URL` | `TCG_TCGPLAYER_AFFILIATE_BASE_URL` | *(empty)* | Optional Impact.com affiliate tracking prefix wrapped around TCGplayer Mass Entry and single-card links. |
| `POKEWISH_IMAGE_CDN_BASE_URL` | `TCG_IMAGE_CDN_BASE_URL` | *(empty)* | Optional custom image CDN override reserved for mirror deployments. |
| `POKEWISH_ENABLE_HOLO_SHADERS` | `TCG_ENABLE_HOLO_SHADERS` | `true` | Any case-insensitive value other than `"false"` keeps the 3D holo tilt bridge enabled. |
| `POKEWISH_DEFAULT_BATCH_SIZE` | `TCG_DEFAULT_BATCH_SIZE` | `90` | Integer `10..=120` (`0` uses default `90`). Controls max unique lines per TCGplayer Mass Entry URL. |

### Desktop Runtime Example (PowerShell)

```powershell
$env:POKEWISH_ENABLE_HOLO_SHADERS = "false"
$env:POKEWISH_DEFAULT_BATCH_SIZE = "60"
cargo run
```

### WASM Compile-Time Example (PowerShell)

```powershell
$env:POKEWISH_TCGPLAYER_AFFILIATE_BASE_URL = "https://partner.tcgplayer.com/c/12345/1830156/21018"
dx build --platform web --release --no-default-features --features web
```

---

## 7. Troubleshooting Runbook

| Symptom | Likely Cause | Resolution |
| :--- | :--- | :--- |
| **`cargo:warning=Windows SDK rc.exe not found`** | Windows 10/11 SDK not installed or outside standard path | Install "Windows 11 SDK" via Visual Studio Installer or add the folder containing `rc.exe` to `PATH`, then re-run `cargo build --release`. |
| **Old icon appears in Windows Explorer after rebuild** | Explorer icon cache | Run `ie4uinit.exe -show` or restart `explorer.exe`. Verify `target\release\pokewish.exe` Details tab shows updated timestamp/version. |
| **Catalog shows only 24 curated cards / offline mode** | Network blocked, firewall, or invalid `POKEWISH_CATALOG_API_BASE_URL` | Verify access to `https://api.tcgdex.net/v2/en/sets`. Unset any malformed `POKEWISH_*` / `TCG_*` override. |
| **Changes in `assets/*.css` don't show up** | Stale binary or cached WebView2 view | Rebuild via `cargo run` / `cargo build --release` (CSS is embedded with `include_str!`). |
| **Drag-and-drop feels stuck after Alt+Tab** | Missed `pointerup` outside WebView | Window `blur` and `pointercancel` listeners automatically invoke `resetState()` and cancel active drag. Clicking anywhere resets state. |
| **Legacy v1 workspace data not appearing** | Different WebView origin/port | Storage reads `pokewish` IndexedDB → `pokewish::primary-workspace` localStorage → legacy `tcg-binder-studio` IndexedDB → legacy `tcg-binder-studio::primary-workspace` localStorage. Export a JSON backup from v1 and import it in **Binder Settings → Import Backup**. |
| **`cargo build --release` fails with linker lock** | Previous `pokewish.exe` still running | Close the running PokéWish window or run `Stop-Process -Name pokewish -ErrorAction SilentlyContinue`, then rebuild. |
