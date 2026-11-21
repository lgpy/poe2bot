# PoE2 Wanted-Uniques Discord Bot — Design

Date: 2026-11-21

## Intent

A Discord bot for a group playing a Path of Exile 2 private league. Players
register the builds they're playing; the bot pulls the unique items each build
needs and keeps one shared, readable "wanted uniques" list, so everyone knows
what to pick up and who to hand it to. It also produces a loot-filter snippet so
those uniques' base types get highlighted in game. Items come off the list once
the player who wanted them has them.

This is the bot's first feature; more will follow, so the code should be laid
out so new commands/features slot in without rework.

## Goals

- Players add a build by pasting a **Path of Building (PoE2)** link or code.
- The bot extracts every unique from **every gear set (stage)** in the build,
  de-duplicated per build.
- One always-current list message in a dedicated channel, grouped by slot,
  showing unique name, base type, and the players who want it.
- Players mark items as found manually (`/found`).
- A downloadable loot-filter snippet built from the current list.

## Non-goals (this version)

- Maxroll links (no public API; maybe later as best-effort). Players can export
  Maxroll planner → PoB and paste that.
- Automatic removal via GGG's character API — **phase 2**, once GGG approves an
  OAuth app. Design must leave a clean place for it (see "Phase 2 hook").
- Price checks, trade, stash scanning.
- Multi-Discord-server support. One server.

## Anti-goals

- A list that goes stale or that nobody trusts.
- A bot that spams the channel — the list is edited in place, not reposted.

## Constraints

- Python + discord.py, slash commands. (User's choice: Python.)
- Runs on the user's Windows PC (`python bot.py`); must be movable to a VPS
  later with no code changes. Bot token and settings in a `.env` file.
- Storage: one SQLite file.
- PoE2 loot filters can't match a unique by name, only by `Rarity Unique` +
  `BaseType`. Highlighting a base may also highlight other uniques on it; that's
  accepted.
- GGG's character API sees equipped gear + main inventory only, not stash. So
  manual `/found` remains necessary even after phase 2.

## Approaches considered

- **Language:** Python/discord.py (chosen — user's pick; PoB decoding is
  trivial in Python) vs JavaScript/discord.js (equally capable).
- **Hosting:** user's PC (chosen for now — free, quick) vs always-on VPS
  (later move; no code change).
- **Build input:** PoB (chosen — public, stable format that marks uniques with
  name + base) vs Maxroll links (no public API, fragile scraping; deferred).

## How it works

### PoB input

`/build add <link_or_code> [name]` accepts:
- a raw PoB code,
- a `pobb.in/<id>` link,
- a `poe.ninja` PoE2 PoB link,
- a `pastebin.com/<id>` link.

Links are resolved to the raw code (builder to verify each site's raw URL).
Decoding: URL-safe base64 → zlib inflate → XML. Each `<Item>` is item text whose
header gives `Rarity: UNIQUE`, then the unique name, then the base type.

**Which uniques count:** every unique equipped in any `<ItemSet>` slot, plus
uniques socketed in the passive tree's jewel sockets. *(My call: unequipped
leftovers in PoB's item list are ignored, since they're usually discarded
options.)* Slot comes from the PoB slot name (Weapon, Offhand, Helmet, Body
Armour, Gloves, Boots, Amulet, Ring, Belt, Flask, Charm, Jewel), with Ring 1/2,
Weapon 1/2 swap etc. collapsed into one group.

Build name defaults to the PoB's class/ascendancy + main skill if not given.
After adding, the bot replies (only to that player) with the uniques it found.

### Commands

- `/build add <link_or_code> [name]` — register a build.
- `/build remove <build>` — remove one of your builds and its wanted items
  (autocomplete on your builds). Admins can remove anyone's.
- `/build list [player]` — show a player's builds and their still-needed uniques.
- `/found <unique>` — mark a unique as obtained for you, across all your builds
  (autocomplete on your unfound uniques). `/unfound` reverses a mistake.
- `/filter` — sends the current loot-filter snippet as a `.filter` file.
- `/setup channel <channel>` — admin only; sets where the list lives.

Players may have several builds at once. *(My call:)* `/build add` with the
same name as one of your existing builds replaces it, so re-pasting an updated
PoB as you progress doesn't pile up duplicates.

*(My call:)* quantity is tracked. A build using two of the same unique (e.g. two
copies of a ring or jewel) wants 2; the list shows `×2`, and each `/found`
counts one.

### The shared list

A bot-owned message (or messages, if it outgrows Discord's size limits) in the
configured channel, edited in place after any change. Grouped by slot; each line
is `Unique (Base Type) .... player, player`. Header shows item and player counts.
Found items disappear from the list. If the message is deleted, the bot reposts
it.

```
📜 WANTED UNIQUES — 7 items, 4 players
Belts
  Headhunter (Heavy Belt) ........ Jess, Mako
Rings
  Ventor's Gamble (Gold Ring) .... Rook, Jess, Tal
```

### Loot-filter snippet

One `Show` block covering all wanted base types at `Rarity Unique`, with a loud
style (large font, distinct border/background, beam, minimap icon). Players paste
it at the top of their own filter. Exact styling is the builder's call.

### Data

SQLite tables, roughly: `builds` (id, owner discord id, name, source link,
added at), `wanted` (build id, unique name, base type, slot), `found` (owner
discord id, unique name, found at, source: manual | api), `settings` (list
channel/message ids). "Found" is per player, not per build, so one `/found`
clears it from all that player's builds. **Found is permanent (user's
decision):** a unique a player has marked found stays off their list for any
build they add later too. `/unfound` is the way to put it back. When
`/build add` reports a build's uniques, it notes which ones are already marked
found. With quantity tracking, found counts are per player per unique: a later
build wanting more copies than the player has found lists only the remainder.

### Phase 2 hook

Keep "mark found" as one function taking (player, unique, source). Phase 2 adds
account linking (GGG OAuth, `account:characters` scope) and a periodic job that
reads each linked player's characters and calls that same function. Nothing in
phase 1 should assume found-ness only comes from a command.

## Left to the builder

- Project layout (keep features as separate cogs/modules).
- Exact raw-URL handling for each PoB host.
- Embed vs plain-text formatting of the list, and splitting when too long.
- Filter styling.
- Tests: PoB decoding and unique extraction need tests against real PoB2 codes.
- A README with setup steps for a non-expert: creating the Discord app/bot
  token, inviting it, installing Python, filling `.env`, running it.
