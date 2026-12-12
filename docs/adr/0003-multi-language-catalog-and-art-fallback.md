# ADR 0003: Multi-Language Catalog (16 Languages), Cross-Language Dex Search & 3-Tier Artwork Fallback

- **Status:** Accepted (Implemented in `pokewish` v2.0.0)
- **Date:** 2026-12-12
- **Deciders:** PokéWish Engineering
- **Related Files:** [src/domain/types.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/domain/types.rs), [src/services/catalog/tcgdex.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/services/catalog/tcgdex.rs), [src/services/catalog/fallback_catalog.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/services/catalog/fallback_catalog.rs), [src/services/catalog/mod.rs](file:///c:/Users/kitten/Documents/Dev/Pok%C3%A9Wish/src/services/catalog/mod.rs)

---

## Context

Pokémon TCG collecting is inherently global. Collectors frequently build:
- **Multi-language species binders** (e.g., every Meowth printing across English, Japanese, Korean, Traditional Chinese, Simplified Chinese, Thai, Indonesian, French, German, Italian, Spanish, and Portuguese).
- **Vintage & discontinued regional collections** (Dutch *Base–Fossil*, Polish *Diamond & Pearl*, Russian *XY Era*).
- **Japanese/Asian exclusive foil binders** (e.g., *Poké Ball* and *Master Ball* reverse holos from `sv2a` / 151).

However, consuming the **TCGdex v2 REST API** (`https://api.tcgdex.net/v2`) exposes four real-world data gaps:

1. **Language barrier in search**: Typing `"meowth"` while browsing Japanese (`ja`), Korean (`ko`), or Thai (`th`) returns zero hits from the localized `/cards?name=meowth` endpoint because localized records store native names (`ニャース`, `나옹`, etc.).
2. **Missing scans in non-English databases**: Many localized TCGdex card records contain accurate metadata (name, set, collector number, illustrator, HP, `dexId`) but have `image: null`.
3. **Discontinued language catalogs**: For Dutch (`nl`), Polish (`pl`), and Russian (`ru`), TCGdex lists the officially released historical sets (`base1..3`, `dp1..2`, `xy0..8`) without individual translated card records yet.
4. **Offline resilience & rate/latency**: Desktop users expect instant startup showcase cards and graceful degradation if the API is unreachable or offline.

---

## Decision

We implemented a strongly typed 16-language catalog domain (`CardLanguage`) paired with an intelligent cross-language query and artwork resolution pipeline inside `TcgdexPokemonAdapter` (`src/services/catalog/tcgdex.rs`).

### 1. First-Class 16-Language Model (`CardLanguage` in `src/domain/types.rs`)

All 16 official Pokémon TCG print languages are represented as explicit enum variants partitioned into:

- **13 Active Languages (`CardLanguage::ACTIVE`)**:
  - International / Western: `en` (English), `fr` (French), `de` (German), `it` (Italian), `es` (Spanish), `es-mx` (Spanish LatAm), `pt` (Portuguese, serde alias `pt-br`).
  - Asian (`is_asian() == true`): `ja` (Japanese, `from_code` alias `jp`), `ko` (Korean), `zh-tw` (Chinese Trad., alias `zh`), `zh-cn` (Chinese Simp.), `id` (Indonesian), `th` (Thai).
- **3 Discontinued Languages (`CardLanguage::DISCONTINUED`, `is_discontinued() == true`)**:
  - `nl` (Dutch — `era_note`: `"Base–Fossil"`)
  - `pl` (Polish — `era_note`: `"Diamond & Pearl"`)
  - `ru` (Russian — `era_note`: `"XY Era"`)

Each variant provides `as_code()`, `as_upper()`, `display_name()`, `native_name()`, `era_note()`, `is_discontinued()`, `is_asian()`, `ebay_qualifier()` (used for eBay deep-search URLs), and `from_code()`.

### 2. English Name → National Pokédex ID Cross-Language Search (`resolve_english_dex_ids`)

When the user searches in any non-English language with a query `q`:

1. **Direct `#dex` syntax**: If `q` parses via `parse_dex_query` (e.g., `#25`, `#151`), it resolves directly to `vec![dex]` with zero extra network call.
2. **Non-ASCII native queries**: Queries containing non-ASCII characters (e.g., `ニャース`, `피카츄`, `喵喵`) skip English resolution and hit the native language endpoint directly.
3. **English ASCII queries**:
   - Checked against an in-memory `RwLock<HashMap<String, Vec<u32>>>` cache (`dex_id_cache`).
   - Queries `/en/cards?name={q}` and ranks results using `rank_en_brief_match`:
     - Rank `0`: Exact match (`"mew"` == `"mew"`).
     - Rank `1`: Species prefix (`"mew "` or `"mew-"`).
     - Rank `2`: Substring match (prevents `"mewtwo"` from eclipsing `"mew"`).
   - Hydrates the top 2 exact/prefix matches (or top 4 fallback matches) concurrently via `join_all` to extract up to 3 unique `dexId` values.
   - Falls back to scanning `fallback_pokemon_catalog()` if offline.
4. **Target-language query execution**: Searches `/{target_lang}/cards?dexId={dex}` for up to 2 resolved Dex IDs, deduplicating by card ID and recording `resolved_dex_ids` in `CatalogSearchResult` so the UI can confirm the cross-language match.

### 3. 3-Tier Artwork Resolution Pipeline (`hydrate_missing_artwork`)

After hydrating up to 24 matching localized cards concurrently (prioritizing cards with native `image` URLs, newest first), any card with an empty `image_thumb` passes through a 3-tier fallback pipeline run concurrently with `join_all`:

```
Tier 1: Native Scan
  └─ card.image_thumb is already present? → KEEP IT.

Tier 2: Exact Card ID Cross-Lookup
  ├─ 2a (if card.language.is_asian() && != Ja):
  │    GET /ja/cards/{card.id}  (Asian sets share JP set IDs 1:1, e.g. SV4M-001 / SV7-001)
  └─ 2b (if card.language != En):
       GET /en/cards/{card.id}  (Shared international set IDs)

Tier 3: Species + Visual Metadata Match (en_dex_art_cache)
  └─ Fetch & cache up to 12 scanned EN cards for card.dex_numbers[0]
     Ranked strictly:
       1. Exact illustrator (case-insensitive) AND exact HP
       2. Exact illustrator (case-insensitive)
       3. Exact HP
       4. First available scanned card of the same species
     (Falls back to curated offline catalog if EN API is unreachable)
```

Notice that **only `image_thumb` and `image_large` are replaced**—the card's localized `name`, `set_name`, `collector_number`, `language`, `rarity`, and variant metadata remain authentically preserved.

### 4. Historical Set Bridging for Discontinued Languages (`search_discontinued_language`)

For `nl`, `pl`, and `ru`:
- `list_sets()` fetches official released sets from TCGdex (including sets with 0 card records when `is_discontinued == true`), falling back to `discontinued_fallback_sets()` when offline:
  - **Dutch (`nl`)**: `base1` (Base Set), `base2` (Jungle), `base3` (Fossil).
  - **Polish (`pl`)**: `dp1` (Diamond & Pearl), `dp2` (Mysterious Treasures).
  - **Russian (`ru`)**: `xy0` (Kalos Starter Set) through `xy8` (BREAKthrough).
- `search_discontinued_language()` queries English cards constrained strictly to `allowed_set_ids` (matching `{set_id}-` ID prefixes), hydrates up to 24 scanned cards, and stamps `card.language = filters.language` so collectors can plan historical NL/PL/RU binders accurately and generate properly qualified eBay search links (e.g., `"Dutch"`, `"Polish"`, `"Russian"`).

### 5. Set Code Normalization & Offline Fallback

- `SET_CODE_MAP` defines 37 explicit TCGdex-to-TCGplayer/Cardmarket abbreviation mappings (`sv03.5` → `MEW`, `sv04.5` → `PAF`, `swsh7` → `EVS`, `base1` → `BS`, `neo1`..`neo4` → `N1`..`N4`, etc.).
- When idle in English with no search filter—or when any live API call fails—the adapter serves the curated **24-card / 32-variant** offline showcase catalog (`fallback_pokemon_catalog()`), preserving instant first paint and offline usability.
- Four `RwLock<HashMap<...>>` caches (`detail_cache`, `sets_cache`, `dex_id_cache`, `en_dex_art_cache`) minimize redundant HTTP requests within a session.

---

## Alternatives Considered

| Alternative | Why Rejected |
| :--- | :--- |
| **Pass raw search query straight to `/{lang}/cards?name=`** | Forces collectors to know/type Japanese katakana, Korean hangul, Thai, or Chinese card names; breaks multi-language binder workflows. |
| **Bundle a static local translation table for all 1,025+ Pokémon** | Increases binary size and maintenance burden; TCGdex already maintains authoritative English-to-`dexId` mappings and covers new generations automatically. |
| **Show broken image placeholders when `image: null`** | Unacceptable visual regression for a virtual binder studio where artwork is the primary experience. |
| **Hide discontinued languages (NL/PL/RU)** | Collectors actively track vintage Dutch Base–Fossil, Polish DP, and Russian XY cards; historical set bridging delivers immediate planning and eBay search value. |

---

## Consequences

### Positive
- **Effortless cross-language discovery**: Searching `"charizard"`, `"meowth"`, or `"#25"` works consistently across all 16 official Pokémon TCG languages.
- **High artwork coverage**: 3-tier fallback eliminates blank slots on localized cards lacking native scans while prioritizing authentic JP scans for Asian releases.
- **Historic completeness**: NL, PL, and RU collectors get curated era-accurate set lists instead of empty screens.
- **Fast repeat queries**: In-memory `RwLock` caches eliminate duplicate lookups for card details, set lists, Dex IDs, and EN art candidates.
- **12/12 unit tests** in `src/services/catalog/tcgdex.rs` verify fallback counts, Dex/artist/set/finish filtering, foil/stamp mapping, variant priority sorting, and snapshot creation.

### Trade-offs & Mitigations
- **Extra HTTP round-trips on cold cross-language searches**: Bounded by `sample_limit = 2` (exact/prefix) for Dex resolution, `take(24)` hydration cap, concurrent `join_all` fan-out, 12s native timeout, and `RwLock` caching.
- **Tier 3 art match is species-level fallback when exact ID differs**: Clearly ranked by `(illustrator + hp)` → `illustrator` → `hp` → species default, preferring exact JP/EN IDs first in Tier 2.
- **Discontinued language records use bridged EN scans/names**: Cards are explicitly scoped to the official released sets of that language and tagged with the discontinued `CardLanguage` and era badge.
