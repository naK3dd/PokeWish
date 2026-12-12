# Data Model, Persistence & Sync Architecture

PokéWish uses a **self-contained snapshot data model** designed for local-first reliability, lossless spatial editing, instant offline startup, and zero-loss round-tripping with legacy TypeScript **TCG Binder Studio** v1 backups.

All canonical types reside in [`src/domain/types.rs`](../../src/domain/types.rs) and serialize with `#[serde(rename_all = "camelCase")]` so the wire format matches JavaScript/JSON conventions identically.

---

## Entity Relationship Overview

```mermaid
erDiagram
    WorkspaceSnapshot ||--o{ Binder : contains
    WorkspaceSnapshot ||--o{ StagedCard : stages
    Binder ||--o{ BinderSlot : "slots (BTreeMap page:slot)"
    BinderSlot ||--|| PlacedCardSnapshot : holds
    StagedCard ||--|| PlacedCardSnapshot : holds
    PlacedCardSnapshot ||--o{ CardVariant : "availableVariants (optional)"
    CatalogCard ||--o{ CardVariant : offers
    CardVariant ||--|| VariantPriceSnapshot : pricing
```

---

## Canonical Domain Types

### `Binder`

Top-level collection container stored in `StudioStore.state.binders` and persisted inside `WorkspaceSnapshot`:

| Field (JSON camelCase) | Rust Type | Invariant / Notes |
| :--- | :--- | :--- |
| `id` | `String` | Stable identifier (e.g., `binder-kanto-151` or `binder-<8-char-uuid>`). |
| `title` | `String` | `1..=120` Unicode scalar chars (validated on import). |
| `description` | `String` | `0..=500` Unicode scalar chars (validated on import). |
| `game` | `TCGGame` | Lowercase enum: `pokemon`, `mtg`, `onepiece`, `lorcana`, `yugioh`. |
| `cols` | `usize` | `1..=6` (presets: `2`, `3`, `4`). |
| `rows` | `usize` | `1..=6` (presets: `2`, `3`, `4`). |
| `pageCount` | `usize` | `1..=100` physical binder pages. |
| `firstPageSingle` | `bool` | When `true`, Spread 0 renders `[None, Some(0)]` (authentic inside front cover). |
| `theme` | `BinderThemeId` | `vault-obsidian`, `collector-ivory`, `indigo-folio`, `crimson-velvet`, `emerald-archive`. |
| `slots` | `BTreeMap<String, BinderSlot>` | Sparse map keyed by `"{pageIndex}:{slotIndex}"`. |
| `createdAt` / `updatedAt` | `String` | RFC-3339 / ISO-8601 UTC timestamp. |

#### Grid Presets (`BinderGridPreset`)

| Enum Variant | Serde Wire Value | Dimensions (`cols × rows`) | Label | Subtitle |
| :--- | :--- | :---: | :--- | :--- |
| `Grid2x2` | `"2x2"` | 2 × 2 (4 pockets) | `2 × 2` | 4-pocket compact |
| `Grid3x3` | `"3x3"` | 3 × 3 (9 pockets) | `3 × 3` | 9-pocket classic |
| `Grid4x3` | `"4x3"` | 4 × 3 (12 pockets) | `4 × 3` | 12-pocket Vault X |
| `Grid4x4` | `"4x4"` | 4 × 4 (16 pockets) | `4 × 4` | 16-pocket master |

### Sparse `pageIndex:slotIndex` Addressing

Unlike flat arrays where deleting a card collapses empty pockets, PokéWish stores occupied pockets in a **sparse `BTreeMap<String, BinderSlot>`** keyed by `make_slot_key(page_index, slot_index)` (format: `"{page_index}:{slot_index}"`):

- **Intentional gaps are preserved:** Leaving slot `0:4` empty keeps surrounding slots pinned to their exact physical pocket coordinates.
- **Swap (`DragMode::Swap`):** Purely exchanges two keys in the map; moving into an empty pocket deletes the source key.
- **Shift-Insert Ripple (`DragMode::Shift`):** Inserts at the target linear coordinate `target_page * slots_per_page + target_slot` and ripples contiguous occupied pockets forward by `+1` until absorbed by the first empty pocket. Automatically increments `page_count` if a card spills past the final page.
- **Lossless Grid Reflow (`reflow_binder_grid`):** Expanding grid capacity keeps every card at its original `(page_index, slot_index)`. Shrinking preserves exact `(page_index, slot_index)` reading order and spills overflow slots onto subsequent pockets/pages without dropping cards.
- **Malformed key rejection:** `parse_slot_key` returns `None` for any key not matching exactly two non-negative `usize` tokens separated by `:`.

### `BinderSlot`

Represents a single occupied physical pocket inside a `Binder`:

| Field (JSON camelCase) | Rust Type | Notes |
| :--- | :--- | :--- |
| `id` | `String` | Unique slot instance ID. |
| `pageIndex` | `usize` | Zero-based page index (must match map key prefix). |
| `slotIndex` | `usize` | Zero-based pocket index within the page (`0..cols*rows`). |
| `card` | `PlacedCardSnapshot` | Denormalized self-contained card & variant snapshot. |
| `owned` | `bool` | `true` = owned in collection, `false` = wishlist/missing (ghosted). |
| `condition` | `CardCondition` | `NM`, `LP`, `MP`, `HP`, `DMG`. |
| `note` | `Option<String>` | Optional collector note (omitted in JSON when `None`). |
| `addedAt` | `String` | ISO-8601 UTC timestamp. |

### `StagedCard`

An unplaced card parked in the collapsible **Desk / Staging Tray** (or evacuated there when a binder page is deleted):

| Field (JSON camelCase) | Rust Type | Notes |
| :--- | :--- | :--- |
| `id` | `String` | Unique staged entry ID. |
| `card` | `PlacedCardSnapshot` | Full denormalized snapshot. |
| `owned` | `bool` | Preserved when dragged back into a pocket. |
| `condition` | `CardCondition` | Preserved across staging round-trips. |
| `note` | `Option<String>` | Optional collector note. |
| `stagedAt` | `String` | ISO-8601 UTC timestamp. |

### `PlacedCardSnapshot`

Why store a snapshot instead of just a `card_id` foreign key?
1. **100% Offline Reliability:** Placed binders render instantly with names, set codes, rarity, artwork URLs, finishes, stamps, and cached prices even when TCGdex is unreachable.
2. **Immutable Historical Pricing:** Re-opening a binder never breaks due to upstream catalog churn or removed card IDs.
3. **Variant Switching Offline:** Optional `availableVariants: Option<Vec<CardVariant>>` embeds sibling printings so the Card Inspector can switch between Normal / Holo / Reverse / Poké Ball / Master Ball without re-fetching.

### `CatalogCard`, `CardVariant` & `VariantPriceSnapshot`

Returned by the TCGdex v2 catalog adapter (or the 24-card offline fallback):

- **`CatalogCard`:** `id`, `game`, `language`, `name`, `setId`, `setName`, `setCode`, `collectorNumber`, `rarity`, `illustrator?`, `dexNumbers: Vec<u32>`, `types: Vec<String>`, `hp?`, `stage?`, `category?`, `imageThumb`, `imageLarge`, `dominantColor?`, `variants: Vec<CardVariant>`.
- **`CardVariant`:** `id` (`"{card_id}::{finish}::{foil_pattern}"`), `finish` (`normal` | `holo` | `reverse`), `foilPattern` (`standard`, `pokeball`, `masterball`, `greatball`, `ultraball`, `cosmos`, `galaxy`, `cracked-ice`, `rainbow`, `gold`), `stamps: Vec<CardStamp>` (`1st-edition`, `shadowless`, `pre-release`, `pokemon-center`, `staff`, `set-promo`, `gamestop`, `w-promo`, `league`), `label`, `tcgplayerProductId?`, `tcgplayerSubType?`, `cardmarketProductId?`, `pricing: VariantPriceSnapshot`.
- **`VariantPriceSnapshot`:** `tcgplayerMarketUsd?`, `tcgplayerLowUsd?`, `cardmarketTrendEur?`, `updatedAt`.

---

## All 16 Official `CardLanguage` Variants

PokéWish models every official Pokémon TCG printing language (13 active + 3 discontinued) with serde aliases for legacy codes:

| Variant | Wire Code | Legacy Alias | Display Name | Native Name | Status / Era | Asian | eBay Qualifier |
| :--- | :--- | :--- | :--- | :--- | :--- | :---: | :--- |
| `En` | `en` | — | English | English | Active | No | *(none)* |
| `Ja` | `ja` | `jp` | Japanese | 日本語 | Active | Yes | `Japanese` |
| `Fr` | `fr` | — | French | Français | Active | No | `French` |
| `De` | `de` | — | German | Deutsch | Active | No | `German` |
| `It` | `it` | — | Italian | Italiano | Active | No | `Italian` |
| `Es` | `es` | — | Spanish | Español | Active | No | `Spanish` |
| `EsMx` | `es-mx` | — | Spanish (LatAm) | Español (LatAm) | Active | No | `Spanish` |
| `Pt` | `pt` | `pt-br` | Portuguese | Português | Active | No | `Portuguese` |
| `Ko` | `ko` | — | Korean | 한국어 | Active | Yes | `Korean` |
| `ZhTw` | `zh-tw` | `zh` | Chinese (Trad.) | 繁體中文 | Active | Yes | `Chinese` |
| `ZhCn` | `zh-cn` | — | Chinese (Simp.) | 简体中文 | Active | Yes | `Chinese` |
| `Id` | `id` | — | Indonesian | Bahasa Indonesia | Active | Yes | `Indonesian` |
| `Th` | `th` | — | Thai | ไทย | Active | Yes | `Thai` |
| `Nl` | `nl` | — | Dutch | Nederlands | Discontinued (*Base–Fossil*) | No | `Dutch` |
| `Pl` | `pl` | — | Polish | Polski | Discontinued (*Diamond & Pearl*) | No | `Polish` |
| `Ru` | `ru` | — | Russian | Русский | Discontinued (*XY Era*) | No | `Russian` |

---

## Backup Schema v1 & Legacy Interop

Exports produce a `BinderBackupPayload` (`pokewish-backup-*.json`) validated by `parse_and_validate_backup` in [`src/domain/validation.rs`](../../src/domain/validation.rs):

```json
{
  "schemaVersion": 1,
  "exportedAt": "2026-03-15T10:30:00.000Z",
  "binders": [
    {
      "id": "b-ts-1",
      "title": "JP 151 Masterball",
      "description": "",
      "game": "pokemon",
      "cols": 4,
      "rows": 3,
      "pageCount": 12,
      "firstPageSingle": true,
      "theme": "indigo-folio",
      "slots": {
        "0:2": {
          "id": "slot-ts-1",
          "pageIndex": 0,
          "slotIndex": 2,
          "card": {
            "cardId": "sv2a-094",
            "variantId": "sv2a-094::reverse::masterball",
            "game": "pokemon",
            "language": "ja",
            "name": "Gengar",
            "setName": "Pokemon Card 151",
            "setCode": "SV2A",
            "collectorNumber": "094",
            "rarity": "Rare",
            "imageThumb": "https://example.com/gengar-sm.png",
            "imageLarge": "https://example.com/gengar-lg.png",
            "finish": "reverse",
            "foilPattern": "masterball",
            "stamps": ["1st-edition"],
            "variantLabel": "Master Ball Reverse",
            "marketPriceUsd": null,
            "cardmarketEur": 84.25
          },
          "owned": false,
          "condition": "LP",
          "addedAt": "2026-03-10T00:00:00.000Z"
        }
      },
      "createdAt": "2026-03-01T00:00:00.000Z",
      "updatedAt": "2026-03-15T00:00:00.000Z"
    }
  ]
}
```

**Legacy Compatibility Guarantees:**
- Exact camelCase field parity with the original TypeScript **TCG Binder Studio** v1 JSON backup format.
- Optional fields use `#[serde(default, skip_serializing_if = "Option::is_none")]` so older exports omitting `illustrator`, `tcgplayerProductId`, `cardmarketProductId`, `dominantColor`, `availableVariants`, or `note` deserialize cleanly.
- Language aliases (`jp` → `Ja`, `pt-br` → `Pt`, `zh` → `ZhTw`) are accepted automatically on deserialization.
- Validation enforces `schemaVersion == 1`, `binders.len() >= 1`, `title` in `1..=120` chars, `description` `<= 500` chars, `cols`/`rows` in `1..=6`, and `pageCount` in `1..=100`.

---

## Local-First Persistence & Legacy Migration

Implemented in [`src/services/storage/mod.rs`](../../src/services/storage/mod.rs). Writes are debounced by **220ms** inside `src/app.rs` whenever `StudioStore.persist_epoch` increments.

### Storage Keys

| Store | Current Keyspace | Legacy Keyspace (Read-Only Fallback) |
| :--- | :--- | :--- |
| IndexedDB database | `pokewish` (version `1`) | `tcg-binder-studio` (version `1`) |
| IndexedDB object store | `workspace` | `workspace` |
| IndexedDB record key | `primary-workspace` | `primary-workspace` |
| `localStorage` mirror | `pokewish::primary-workspace` | `tcg-binder-studio::primary-workspace` |

### Read / Migration Waterfall (`load_workspace`)

1. Read IndexedDB `pokewish` → `workspace` → `primary-workspace`.
2. If empty/unavailable, read `localStorage["pokewish::primary-workspace"]`.
3. If empty, read legacy IndexedDB `tcg-binder-studio` → `workspace` → `primary-workspace`.
4. If empty, read legacy `localStorage["tcg-binder-studio::primary-workspace"]`.
5. Parse JSON into `WorkspaceSnapshot`. On the next mutating action (220ms debounce), `save_workspace` writes exclusively to the new `pokewish` keyspace — performing zero-friction, non-destructive migration without deleting the user's legacy data.

### Write Strategy (`save_workspace`)

Writes mirror to **both** `localStorage` (wrapped in `try/catch` to survive quota exhaustion by clearing the mirror key cleanly) and IndexedDB `pokewish` (as the primary large-payload store).

---

## Roadmap to Future Cloud Sync

PokéWish v2.0.0 is intentionally local-first. When cloud sync is introduced in a future major version, the existing data model supports a low-friction evolution:

1. **Phase 1 — Content-Addressed Snapshots & Tombstones:** Add `schemaVersion: 2` envelope metadata (`workspaceId`, `deviceId`, monotonic `revision` / Lamport clock) and a `deletedBinders` tombstone map so offline edits never resurrect deleted folios.
2. **Phase 2 — Slot-Level LWW Merge:** Because `Binder.slots` is already a sparse `BTreeMap<String, BinderSlot>` with immutable per-slot `id` and `addedAt` fields, conflicts between two offline devices can be resolved at per-slot granularity using Last-Write-Wins (LWW) timestamps rather than clobbering entire binders.
3. **Phase 3 — Background Sync Queue:** Decouple `save_workspace` into a local commit + dirty-mutation queue synced over HTTPS via a new `src/services/sync/` module, leaving `domain/` and `features/` unchanged.
4. **Phase 4 — Shareable Read-Only Links:** Publish compressed `BinderBackupPayload` snapshots to a read-only permalink endpoint, leveraging the existing `parse_and_validate_backup` boundary validator on load.
