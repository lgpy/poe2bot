# Unique Catalog, /want, /unique — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a cached catalog of every PoE2 unique (from the PoE2 wiki), plus `/want`, `/unwant` and `/unique` commands, and use the catalog to fill in base types that builds leave out.

**Architecture:** `catalog.py` is a pure module that parses wiki API responses into `CatalogEntry` and maps item classes to slots. An async `fetch_catalog()` pages the wiki API. `Database` gets a `uniques` table and catalog queries. A new cog `wishlist.py` holds the three commands. `ListService`/`wanted` stay unchanged. Base filling happens in `Database.upsert_build`.

**Tech Stack:** as before (Python 3.12, discord.py, aiohttp, sqlite3, pytest).

**Spec:** `docs/superpowers/specs/2026-11-21-unique-catalog-design.md`

## Global Constraints
- Wiki endpoint: `https://www.poe2wiki.net/w/api.php`. User-Agent: `poe2-wanted-uniques-bot`. Cargo query pages are 500 rows; `imageinfo` takes up to 50 titles per call.
- HTML entities in wiki fields are unescaped with `html.unescape`.
- For duplicate names, prefer `drop enabled == "1"`, then the first row seen.
- Refresh when the catalog is empty or older than 7 days, and on `/setup refresh-uniques`. A failed refresh keeps the old catalog.
- The Wishlist is a normal build named `Wishlist` with source `(wishlist)`.
- All replies are ephemeral. Embeds credit `Data & images: poe2wiki.net`.

## Review Focus
1. Names with apostrophes or other HTML entities (`Kalandra&#039;s Touch`) must match what players type and what builds contain. The test lives in Task 1.
2. When the wiki is down or returns garbage, the old catalog stays and the bot still starts. The test lives in Task 1.
3. `/want` for a name not in the catalog is refused, and nothing is written. The test lives in Task 3.
4. `/unwant` down to 0 removes the item, and an empty Wishlist leaves no stray rows. The test lives in Task 2.
5. Base filling must not overwrite a base the build already gave. The test lives in Task 2.

---

### Task 1: Catalog parsing and fetching
**Files:** Create `poe2bot/catalog.py` and `tests/test_catalog.py`.

**Interfaces (produces):**
- `@dataclass(frozen=True) class CatalogEntry: name: str; base: str; item_class: str; slot: str; image_url: str; wiki_url: str`
- `class_to_slot(item_class: str) -> str`
  - **Weapon:** Bow, Crossbow, Dagger, One/Two Hand Mace, One/Two Hand Sword, Quarterstaff, Spear, Staff, Wand, Talisman
  - **Offhand:** Buckler, Focus, Quiver, Shield, Sceptre
  - **Flask:** Life Flask, Mana Flask
  - **Same name as the class:** Amulet, Belt, Body Armour, Boots, Gloves, Helmet, Ring, Charm, Jewel
  - **Other:** anything else
- `parse_cargo_rows(rows: list[dict]) -> list[CatalogEntry]`. It takes the `cargoquery` list, unescapes entities, dedupes by preferring drop-enabled, and leaves `image_url` empty. `wiki_url` is `https://www.poe2wiki.net/wiki/<name with spaces as _>`, percent-encoded.
- `parse_imageinfo(resp: dict) -> dict[str, str]` maps a file title to its URL.
- `async def fetch_catalog(session) -> list[CatalogEntry]` pages the cargo query, then fills image URLs in batches of 50. Any HTTP or JSON failure raises `CatalogError`.

- [ ] **Step 1: Write the failing tests.**
  - `test_parse_unescapes_and_maps_slot`: a Kalandra&#039;s Touch row gives name `Kalandra's Touch`, slot Ring.
  - `test_dedupe_prefers_drop_enabled`
  - `test_class_to_slot_table`: one class per group, plus Tablet → Other.
  - `test_parse_imageinfo`
  - `test_fetch_catalog_pages_and_fills_images`: a fake session returns 2 cargo pages and then imageinfo.
  - `test_fetch_catalog_error_raises`: a fake 500 response raises `CatalogError`.
- [ ] **Step 2: Run the tests.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests.** Expected: PASS.
- [ ] **Step 5: Commit** with message `feat: unique catalog from poe2wiki`.

### Task 2: Catalog storage, Wishlist, and base filling
**Files:** Modify `poe2bot/db.py` and `tests/test_db.py`.

**Interfaces (produces):**
- `Database.replace_catalog(entries: list[CatalogEntry]) -> None` replaces the whole table in one transaction and sets setting `catalog_updated_at`.
- `Database.catalog_age_days() -> float | None` returns `None` when the catalog is empty.
- `Database.catalog_get(name: str) -> CatalogEntry | None` matches case-insensitively.
- `Database.catalog_search(text: str, limit: int = 25) -> list[str]` puts prefix matches first, then substring matches, each group alphabetical.
- `Database.wishlist_add(owner_id: int, entry: CatalogEntry) -> int` returns the new count. It creates the `Wishlist` build if missing.
- `Database.wishlist_remove(owner_id: int, name: str) -> int` returns the new count. The row is deleted at 0, and the Wishlist build is deleted once it holds no rows.
- `Database.wanters(name: str) -> list[tuple[int, int]]` returns `(owner_id, remaining)` from `remaining_needs`.
- `upsert_build`: for each unique with an empty base, take the base from `catalog_get`. If the stored slot is "Other", take the catalog's slot too. A non-empty base is never overwritten.

- [ ] **Step 1: Write the failing tests.**
  - `test_catalog_roundtrip_and_search_order`
  - `test_catalog_age`
  - `test_wishlist_add_increments_and_shows_in_needs`
  - `test_wishlist_remove_to_zero_cleans_up`
  - `test_wishlist_survives_upsert_of_other_builds`
  - `test_upsert_fills_missing_base_from_catalog`
  - `test_upsert_keeps_given_base`
  - `test_wanters`
- [ ] **Steps 2–5:** run the tests (FAIL), implement, run them again (PASS), then commit with message `feat: catalog storage and wishlist`.

### Task 3: Commands and refresh
**Files:**
- Create `poe2bot/cogs/wishlist.py`.
- Modify `poe2bot/cogs/admin.py` to add `/setup refresh-uniques`.
- Modify `bot.py` to load the cog and refresh the catalog in `setup_hook` when it's stale, without blocking startup on failure.
- Modify `tests/test_glue.py` and `tests/test_wiring.py`.

**Behavior:**
- `/want unique`: autocomplete uses `catalog_search`. A name not in the catalog replies `I don't know a unique called **X**. Pick one from the suggestions.` and writes nothing. Otherwise it replies `Added **X** to your wishlist (want N).` and refreshes the list.
- `/unwant unique`: autocomplete uses the caller's Wishlist items. A name not on the wishlist replies `**X** isn't on your wishlist.` Otherwise it replies, then refreshes.
- `/unique name`: builds an embed with:
  - title = name, url = `wiki_url`
  - thumbnail = `image_url` (when present)
  - a Base field and a Class field
  - a "Wanted by" field: names with ` ×n` where n > 1, or `Nobody's looking for this right now.`
  - footer `Data & images: poe2wiki.net`

  If the name isn't found, it replies with the same message as `/want`.
- `/setup refresh-uniques` (admin): defers, fetches, then calls `replace_catalog` and replies `Loaded N uniques.` On `CatalogError` it replies `Couldn't reach the PoE2 wiki — kept the existing list.`
- When the catalog is empty, `/want` and `/unique` reply `The unique list hasn't loaded yet — an admin can run /setup refresh-uniques.`

- [ ] **Step 1: Write the failing tests.**
  - `test_want_unknown_refused`
  - `test_want_then_unwant`
  - `test_unique_embed_fields`: covers the image, the wanted-by text, and the nobody case.
  - `test_catalog_empty_message`
  - The wiring test checks that `want`, `unwant`, `unique` and `setup refresh-uniques` are registered.
- [ ] **Steps 2–5:** run the tests (FAIL), implement, run them again (PASS), then commit with message `feat: /want, /unwant, /unique`.

### Task 4: Docs and live check
- [ ] Add the new commands to the README table.
- [ ] Restart the bot. The log should show `Loaded N uniques` with N above 400.
- [ ] Live check with the user: `/unique Headhunter` shows the image, `/want` adds an item to the list, `/found` clears it, and `/unwant` works.
- [ ] Commit with message `docs: wishlist and lookup commands`.
