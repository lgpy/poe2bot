# Unique Catalog, /want and /unique — Design (short)

Date: 2026-11-21. Builds on `2026-11-21-poe2-unique-tracker-design.md`.

## Intent
Let players add uniques by name (not only via builds) and look up any unique with its
picture and who wants it. The user picked a lookup command for images rather than
images in the shared list (Discord's 10-embed limit would split the list into many messages).

## Goals
- A catalog of every PoE2 unique (name, base type, item class, image URL, wiki page),
  sourced from the PoE2 wiki's public Cargo API, stored in SQLite.
- `/want <unique>` (autocomplete from catalog) adds 1 to the player's personal
  **Wishlist** build; it then behaves like any build unique (shared list, `/found`).
- `/unwant <unique>` removes 1 from the Wishlist (removes the item at 0).
- `/unique <name>` (autocomplete): embed with image thumbnail, base, class,
  "Wanted by: …" (or "Nobody's looking for this"), link to wiki page, credit to poe2wiki.net.
- Uniques from builds that have no base type (e.g. Maxroll .build files) get base and
  slot filled from the catalog, so they show a base and go into the loot filter.

## Non-goals
- Images in the shared list. Changing how multiple wanters are shown (already listed per item).

## Constraints / decisions
- Source: `https://www.poe2wiki.net/w/api.php?action=cargoquery&tables=items&fields=…&where=rarity="Unique"`,
  paged 500 at a time (~492 rows, 480 names). Image URL resolved via `prop=imageinfo`
  in batches of 50 titles. Wiki returns HTML entities (`&#039;`) — unescape.
- Duplicate names: prefer `drop_enabled = 1`, then the first row.
- Refresh on startup when the catalog is empty or older than 7 days; admin
  `/setup refresh-uniques` forces it. A failed refresh keeps the old catalog and logs a warning.
- Wishlist = a normal build named "Wishlist" owned by the player, source `(wishlist)`.
  *(My call: reuses all existing list/found logic.)*
- Item class → slot mapping (e.g. "One Hand Mace" → Weapon, "Shield"/"Quiver"/"Focus" → Offhand,
  "Life Flask" → Flask, "Charm" → Charm, "Jewel" → Jewel). Unknown → Other.

## Approaches
- **Cached catalog in SQLite (chosen):** fast autocomplete, works when the wiki is down.
- Live wiki query per command: slower, breaks with the wiki, rate-limit risk. Rejected.
- User-supplied list: manual upkeep after patches. Rejected (wiki covers it).

## Left to the builder
Embed colours/layout, exact class→slot table, autocomplete ranking (prefix matches first).
