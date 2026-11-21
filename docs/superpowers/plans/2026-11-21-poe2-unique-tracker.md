# PoE2 Wanted-Uniques Bot Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Discord bot where players paste PoE2 Path of Building builds. The bot keeps one shared, always-current "wanted uniques" list, and players tick off items with `/found`.

**Architecture:** Pure, tested core modules handle PoB decoding, link parsing, storage, list aggregation and rendering, and filter generation. Thin discord.py cogs sit on top and call into them. A single `ListService` owns the list message(s) and re-renders after every change. "Mark found" is one DB function taking `source`, so the phase-2 API sync can call it later.

**Tech Stack:** Python 3.12, discord.py 2.x (its bundled aiohttp handles HTTP), python-dotenv, stdlib sqlite3 + xml.etree + zlib, pytest.

**Spec:** `docs/superpowers/specs/2026-11-21-poe2-unique-tracker-design.md`

## Global Constraints

- Python + discord.py, slash commands only. One Discord server.
- Runs with `python bot.py` on Windows; no OS-specific code, so it can move to a VPS unchanged.
- Bot token and settings come from `.env` (`DISCORD_TOKEN`, `GUILD_ID`, optional `DB_PATH`, default `poe2bot.db`). `.env` is git-ignored; `.env.example` is committed.
- Storage is one SQLite file.
- Uniques count from every `<ItemSet>` slot plus tree jewel sockets. Unequipped items in PoB's item list are ignored.
- Quantity is tracked. A build's count for a unique is the max over its item sets, plus the max over its tree specs for jewels. A player's need for a unique is the max over their builds. Remaining = need − found count, floored at 0.
- Found is per player, per unique, and permanent. It applies to builds added later. `/unfound` reverses it.
- `/build add` with the same name as one of your own builds replaces that build.
- Admin = member with the `Manage Server` permission.
- All command replies are ephemeral, except the shared list itself.
- The list is edited in place, never reposted, unless its message was deleted.

## Review Focus

1. **PoB code pasted with Discord formatting** (backticks, code fences, stray spaces or newlines): it should still decode. Test lives in Task 2.
2. **Garbage code, dead link, or unreachable site:** the player gets a clear error and nothing is saved. Tests live in Tasks 2 and 3.
3. **Item text with extra header lines or `\r\n` line endings:** name and base are still read correctly. Test lives in Task 2.
4. **The same unique in Ring 1 and Ring 2 and repeated in a second item set:** the count is 2, not 4. Test lives in Task 2.
5. **A list longer than Discord's 2000-character message limit:** it splits at line boundaries, never mid-line, and the header appears only once. Test lives in Task 5.

---

## File Structure

```
bot.py                      entry point: load config, build Bot, add cogs, run
requirements.txt            discord.py>=2.4, python-dotenv>=1.0, pytest>=8
.env.example  .gitignore  README.md
poe2bot/__init__.py
poe2bot/config.py           Config dataclass + load_config()
poe2bot/pob.py              decode PoB code → ParsedBuild (pure)
poe2bot/sources.py          parse link/code → SourceRef (pure); fetch_code (async)
poe2bot/db.py               Database: schema + all queries
poe2bot/wanted.py           aggregate needs → WantedLine; render to message chunks
poe2bot/lootfilter.py       WantedLine list → .filter text
poe2bot/list_service.py     ListService: owns/refreshes list messages
poe2bot/cogs/builds.py      /build add|remove|list
poe2bot/cogs/found.py       /found, /unfound
poe2bot/cogs/admin.py       /setup channel, /filter, on_raw_message_delete
tests/fixtures/real_pob2.txt   one real PoB2 code (from a pobb.in/poe.ninja PoE2 build)
tests/test_pob.py  tests/test_sources.py  tests/test_db.py
tests/test_wanted.py  tests/test_lootfilter.py
```

---

### Task 0: Environment and project skeleton

The machine has neither Python nor git installed. Installing software changes the user's system, so get the user's OK before step 1.

**Files:**
- Create: `requirements.txt`, `.gitignore` (`.env`, `*.db`, `__pycache__/`, `.venv/`), `.env.example`, `poe2bot/__init__.py`, `poe2bot/cogs/__init__.py`, `tests/__init__.py`

- [ ] **Step 1:** With the user's OK, run `winget install -e --id Python.Python.3.12` and `winget install -e --id Git.Git`. Then open a new shell.
- [ ] **Step 2:** Run `python --version` and `git --version`. Expected: `Python 3.12.x`, and a git version line.
- [ ] **Step 3:** Run `git init`, then `python -m venv .venv`, then `.venv\Scripts\pip install -r requirements.txt`.
- [ ] **Step 4:** Run `.venv\Scripts\python -m pytest`. Expected: `no tests ran` (exit code 5 is fine).
- [ ] **Step 5:** Commit: `chore: project skeleton`.

### Task 1: Config

**Files:** Create `poe2bot/config.py`

**Interfaces:**
- Produces: `@dataclass(frozen=True) class Config: token: str; guild_id: int; db_path: str` and `load_config() -> Config`. It calls `dotenv.load_dotenv()`. A missing `DISCORD_TOKEN` or `GUILD_ID` raises `SystemExit` with a message naming the missing variable and pointing at `.env.example`.

- [ ] **Step 1:** Implement it. No test is needed; it's three env reads.
- [ ] **Step 2:** Commit: `feat: config loading`.

### Task 2: PoB decoding and unique extraction

**Files:** Create `poe2bot/pob.py`, `tests/test_pob.py`, `tests/fixtures/real_pob2.txt`

**Interfaces:**
- Produces:
  - `class PobError(Exception)`. Its message is user-facing, e.g. "That doesn't look like a Path of Building code."
  - `@dataclass(frozen=True) class UniqueNeed: name: str; base: str; slot: str; count: int`
  - `@dataclass(frozen=True) class ParsedBuild: default_name: str; uniques: list[UniqueNeed]` (sorted by `SLOT_ORDER`, then name)
  - `SLOT_ORDER: list[str] = ["Weapon", "Offhand", "Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Ring", "Belt", "Flask", "Charm", "Jewel", "Other"]`
  - `normalize_slot(pob_slot: str) -> str`
  - `decode_pob(code: str) -> xml.etree.ElementTree.Element`
  - `parse_pob(code: str) -> ParsedBuild`

PoB XML shape. Verify it against the real fixture in step 1 and adjust the tests if it differs.

```xml
<PathOfBuilding2>
  <Build className="Monk" ascendClassName="Invoker" mainSocketGroup="1"/>
  <Skills activeSkillSet="1"><SkillSet id="1"><Skill><Gem nameSpec="Ice Strike"/></Skill></SkillSet></Skills>
  <Tree activeSpec="1"><Spec><Sockets><Socket nodeId="123" itemId="9"/></Sockets></Spec></Tree>
  <Items activeItemSet="1">
    <Item id="1">Rarity: UNIQUE
Headhunter
Heavy Belt
...mods...</Item>
    <ItemSet id="1" title="Early"><Slot name="Belt" itemId="1"/></ItemSet>
  </Items>
</PathOfBuilding2>
```

- [ ] **Step 1: Get a real fixture.** Copy the code of one current PoE2 build that has uniques (for example from poe.ninja's PoE2 builds page, via its PoB export, or a `pobb.in` link plus `/raw`) into `tests/fixtures/real_pob2.txt`. Decode it once by hand and note its root tag and three of its uniques. Those go in the real-fixture test.

- [ ] **Step 2: Write failing tests.** Tests build synthetic codes with a helper `encode(xml: str) -> str` (zlib compress, then urlsafe base64):
  - `test_decodes_real_fixture`: `parse_pob(real)` contains the three uniques noted in step 1, each with the right base.
  - `test_unique_from_item_set`: Headhunter in Belt gives `UniqueNeed("Headhunter", "Heavy Belt", "Belt", 1)`.
  - `test_ignores_non_unique_and_unequipped`: a RARE item in a slot, and a UNIQUE that's in `<Items>` but in no set, both produce nothing.
  - `test_two_rings_count_two_not_four` (Review Focus 4): the same unique in Ring 1 and Ring 2 in set 1, and again in Ring 1 and Ring 2 in set 2, gives count 2.
  - `test_max_across_sets`: set 1 has it once, set 2 has it twice, so the count is 2.
  - `test_tree_jewel`: a unique jewel socketed in the tree gives slot `"Jewel"`.
  - `test_extra_header_lines_and_crlf` (Review Focus 3): item text `"Item Class: Belts\r\nRarity: UNIQUE\r\nHeadhunter\r\nHeavy Belt\r\n"` gives name `Headhunter` and base `Heavy Belt`.
  - `test_tolerates_discord_formatting` (Review Focus 1): a code wrapped in ```` ``` ````, single backticks, spaces and newlines still decodes.
  - `test_garbage_raises` (Review Focus 2): `"hello"`, `""`, and valid base64 of non-zlib bytes each raise `PobError`.
  - `test_default_name`: gives `"Invoker – Ice Strike"`. With no ascendancy it falls back to the class name. With no skills it's just the class name.
  - `test_normalize_slot`: `"Weapon 1"→Weapon`, `"Weapon 2 Swap"→Offhand`, `"Ring 2"→Ring`, `"Flask 1"→Flask`, `"Charm 3"→Charm`, `"Body Armour"→Body Armour`, `"Something Odd"→Other`.

- [ ] **Step 3:** Run `.venv\Scripts\python -m pytest tests/test_pob.py -v`. Expected: FAIL (module missing).
- [ ] **Step 4:** Implement it. In `decode_pob`, strip backticks and all whitespace, pad the base64, then `zlib.decompress`. Map any decode or XML error to `PobError`. Accept any root whose tag starts with `PathOfBuilding`. When reading an item's text, find the `Rarity:` line. If it's `UNIQUE`, the next two non-empty lines are the name and the base. Slots that reference itemId 0 or a missing id are skipped.
- [ ] **Step 5:** Run the tests. Expected: all pass.
- [ ] **Step 6:** Commit: `feat: PoB2 unique extraction`.

### Task 3: Link sources

**Files:** Create `poe2bot/sources.py`, `tests/test_sources.py`

**Interfaces:**
- Consumes: `PobError` (Task 2).
- Produces:
  - `@dataclass(frozen=True) class SourceRef: kind: Literal["code", "url"]; value: str` (for `url`, `value` is the raw-content URL)
  - `parse_source(text: str) -> SourceRef`
  - `async def fetch_code(ref: SourceRef, session: aiohttp.ClientSession) -> str`

URL rules (the raw URL comes from the id):
- `pobb.in/<id>` → `https://pobb.in/<id>/raw`
- `pastebin.com/<id>` or `pastebin.com/raw/<id>` → `https://pastebin.com/raw/<id>`
- `poe.ninja/poe2/pob/<id>` → that site's raw endpoint. **Verify the exact raw URL in the browser before you write this branch**, and record it in a code comment.
- Any other URL raises `PobError("I can read pobb.in, poe.ninja and pastebin links, or a pasted PoB code.")`.
- Non-URL text → `SourceRef("code", text)`.

- [ ] **Step 1: Write failing tests:** `test_pobb_link` (with and without `https://`, with a trailing slash), `test_pastebin_both_forms`, `test_poe_ninja_link`, `test_raw_code_passthrough`, `test_unknown_site_raises`, `test_link_in_angle_brackets` (Discord's `<https://…>` no-embed form). For `fetch_code`: `test_fetch_http_error_raises_poberror` (Review Focus 2) using a stub session whose `get` returns status 404, and a timeout, each raising `PobError` with "Couldn't fetch that link".
- [ ] **Step 2:** Run the tests. Expected: FAIL.
- [ ] **Step 3:** Implement it. `fetch_code` uses a 10-second total timeout. For `code` it returns the value unchanged.
- [ ] **Step 4:** Run the tests. Expected: PASS.
- [ ] **Step 5:** Commit: `feat: PoB link sources`.

### Task 4: Database

**Files:** Create `poe2bot/db.py`, `tests/test_db.py`

**Interfaces:**
- Consumes: `UniqueNeed` (Task 2).
- Produces:
  - `@dataclass(frozen=True) class BuildRow: id: int; owner_id: int; name: str; source: str; added_at: str`
  - `@dataclass(frozen=True) class Need: owner_id: int; name: str; base: str; slot: str; remaining: int`
  - `class Database(path: str)` (opens the file and creates the schema if it's missing). It has:
    - `upsert_build(owner_id: int, name: str, source: str, uniques: list[UniqueNeed]) -> int`. It replaces the owner's build with the same name (case-insensitive) and returns the build id.
    - `remove_build(build_id: int) -> bool`
    - `get_build(build_id: int) -> BuildRow | None`
    - `list_builds(owner_id: int | None = None) -> list[BuildRow]`
    - `build_uniques(build_id: int) -> list[UniqueNeed]`
    - `mark_found(owner_id: int, unique_name: str, source: Literal["manual", "api"] = "manual", amount: int = 1) -> int`. It returns the new found count. **This is the phase-2 hook.**
    - `unmark_found(owner_id: int, unique_name: str) -> int`. It decrements, floors at 0, and returns the new count.
    - `found_counts(owner_id: int) -> dict[str, int]`
    - `remaining_needs() -> list[Need]`. Only rows with `remaining > 0`.
    - `get_setting(key: str) -> str | None` and `set_setting(key: str, value: str) -> None`

Schema: `builds(id PK, owner_id, name, source, added_at)` with a unique index on `(owner_id, lower(name))`. `wanted(build_id FK ON DELETE CASCADE, name, base, slot, count)`. `found(owner_id, name, count, source, updated_at, PK(owner_id, name))`. `settings(key PK, value)`. Turn on `PRAGMA foreign_keys`.

- [ ] **Step 1: Write failing tests** (use the `tmp_path` db):
  - `test_upsert_replaces_same_name`: adding "Ice Monk" twice leaves one build holding the second build's uniques.
  - `test_remove_cascades`
  - `test_need_is_max_across_builds`: build A wants Ring×2 and build B wants Ring×1, so the need is 2.
  - `test_found_reduces_and_hides`: one `mark_found` leaves remaining 1. A second hides the row.
  - `test_found_is_permanent_for_new_builds`: mark found, then add a new build that needs it, and it doesn't appear.
  - `test_found_partial_for_bigger_need`: found 1, then a later build wants 2, so remaining is 1.
  - `test_unfound_floors_at_zero`
  - `test_found_is_per_player`: player A finding it doesn't affect player B.
  - `test_unique_name_match_is_case_insensitive`: `mark_found(…, "headhunter")` clears "Headhunter".
  - `test_settings_roundtrip`
- [ ] **Step 2:** Run the tests. Expected: FAIL.
- [ ] **Step 3:** Implement it. Compute `remaining_needs` in SQL: per (owner, lower(name)) take MAX(count) across the owner's builds, then subtract COALESCE(found.count, 0). Take base and slot from any row of that group.
- [ ] **Step 4:** Run the tests. Expected: PASS.
- [ ] **Step 5:** Commit: `feat: sqlite storage`.

### Task 5: List aggregation and rendering

**Files:** Create `poe2bot/wanted.py`, `tests/test_wanted.py`

**Interfaces:**
- Consumes: `Need` (Task 4), `SLOT_ORDER` (Task 2).
- Produces:
  - `@dataclass(frozen=True) class WantedLine: name: str; base: str; slot: str; wanters: list[tuple[int, int]]`. `wanters` is `(owner_id, remaining)` pairs.
  - `aggregate(needs: list[Need]) -> list[WantedLine]`. Sorted by `SLOT_ORDER`, then name. Wanters are sorted by owner id.
  - `render_list(lines: list[WantedLine], name_of: Callable[[int], str], limit: int = 2000) -> list[str]`

Exact copy:
- Header: `📜 **WANTED UNIQUES** — {n} item(s), {p} player(s)`. Use singular or plural to match the number.
- Slot heading: `__{plural}__`, using `{"Weapon":"Weapons","Offhand":"Off-hands","Helmet":"Helmets","Body Armour":"Body Armours","Gloves":"Gloves","Boots":"Boots","Amulet":"Amulets","Ring":"Rings","Belt":"Belts","Flask":"Flasks","Charm":"Charms","Jewel":"Jewels","Other":"Other"}`
- Item line: `• **{name}** ({base}) — {wanter}, {wanter}`. A wanter is shown as `name_of(id)`, plus ` ×{remaining}` when remaining > 1.
- Empty list: `📜 **WANTED UNIQUES** — nothing wanted right now. Add a build with /build add.`
- `name_of` is supplied by the caller. The cog's version falls back to `"(left server)"`.

- [ ] **Step 1: Write failing tests:** `test_aggregate_groups_players`, `test_sort_order`, `test_render_exact_format` (one belt and one ring, with an exact expected string), `test_quantity_suffix`, `test_empty`, `test_splits_on_line_boundaries` (Review Focus 5): 300 items with `limit=2000`. Every chunk is ≤ 2000 characters, no line is cut, only chunk 0 has the header, and joining the chunks gives back every item line.
- [ ] **Step 2:** Run the tests. Expected: FAIL.
- [ ] **Step 3:** Implement it.
- [ ] **Step 4:** Run the tests. Expected: PASS.
- [ ] **Step 5:** Commit: `feat: wanted list rendering`.

### Task 6: Loot-filter snippet

**Files:** Create `poe2bot/lootfilter.py`, `tests/test_lootfilter.py`

**Interfaces:**
- Consumes: `WantedLine` (Task 5).
- Produces: `build_filter(lines: list[WantedLine]) -> str`

Output (bases de-duplicated and sorted, each one quoted):

```
# PoE2 wanted uniques — paste at the TOP of your filter
# Generated {YYYY-MM-DD}. Highlights base types; other uniques on these bases light up too.
Show
    Rarity Unique
    BaseType == "Gold Ring" "Heavy Belt"
    SetFontSize 45
    SetTextColor 255 255 255 255
    SetBorderColor 255 0 255 255
    SetBackgroundColor 175 96 37 255
    PlayAlertSound 6 300
    PlayEffect Pink
    MinimapIcon 0 Pink Star
```

With no lines, it outputs only the two comment lines plus `# Nothing wanted right now.`

- [ ] **Step 1: Write failing tests:** `test_exact_block` (date injected through an optional `today: date` param), `test_dedupes_bases`, `test_empty`, `test_quotes_in_base_escaped_or_rejected`. A base containing `"` is skipped, since real bases never have one.
- [ ] **Step 2–4:** Run (FAIL), implement, run (PASS).
- [ ] **Step 5:** Commit: `feat: loot filter snippet`.

### Task 7: Bot wiring, list service and commands

These are thin glue layers over tested modules. They get verified by hand in Task 8.

**Files:** Create `bot.py`, `poe2bot/list_service.py`, `poe2bot/cogs/builds.py`, `poe2bot/cogs/found.py`, `poe2bot/cogs/admin.py`

**Interfaces:**
- Consumes: everything above.
- Produces:
  - `class ListService(bot, db: Database)` with `async def refresh(self) -> None`. It reads setting `list_channel_id` and `list_message_ids` (a JSON list). It renders the list and edits the existing messages in order. It sends new ones if there are more chunks, and deletes the extras if there are fewer. A `discord.NotFound` on any message triggers a full repost. It saves the ids. An `asyncio.Lock` serializes calls. If no channel is set, it does nothing.
  - `bot.py`: `intents = discord.Intents.default(); intents.members = True` (needed for display names). It creates `Database(cfg.db_path)` and `ListService`, then loads the three cogs. In `setup_hook` it syncs the command tree to `discord.Object(cfg.guild_id)`, which makes the commands appear instantly.

Command behavior (every reply ephemeral):
- `/build add link_or_code [name]`: `defer(ephemeral=True)` → `parse_source` → `fetch_code` → `parse_pob`. On `PobError`, reply with its message and stop. Otherwise `upsert_build(user, name or default_name, original text, uniques)`. Reply `Added **{name}** — {k} uniques:` followed by one line per unique, `• Name (Base) ×n`, with ` — already found ✅` where the found count covers the need. Say `(replaced your previous build with this name)` when it replaced one. With zero uniques, reply `No uniques found in that build — nothing added to the list.` and still save the build. Then `refresh()`.
- `/build remove build`: autocomplete lists the caller's builds. Admins get everyone's, shown as `name — owner`. Values are build ids. Non-owners who aren't admins get `That's not your build.` Then `refresh()`.
- `/build list [player]`: shows each of the player's builds with its uniques, marking found ones ✅.
- `/found unique`: autocomplete lists the caller's unique names with remaining > 0. It calls `mark_found` and replies `Marked **X** found. Remaining: n` or `…— off your list.` If the name isn't one the caller needs, it replies `**X** isn't on your list.` and writes nothing. Then `refresh()`.
- `/unfound unique`: autocomplete lists names with found count > 0. It calls `unmark_found`, replies, then `refresh()`.
- `/filter`: sends `build_filter(aggregate(db.remaining_needs()))` as `discord.File(io.BytesIO(...), "wanted-uniques.filter")`.
- `/setup channel channel`: admin only (`@app_commands.default_permissions(manage_guild=True)` plus a runtime check). It saves the channel, clears the old message ids (deleting the old messages if it can), and calls `refresh()`.
- `on_raw_message_delete`: if the deleted id is in `list_message_ids`, call `refresh()`.
- In `on_ready` or after setup, call `refresh()` once, so the list catches up after downtime.

- [ ] **Step 1:** Implement the code.
- [ ] **Step 2:** Run `.venv\Scripts\python -m pytest`. Expected: everything still passes.
- [ ] **Step 3:** Run `.venv\Scripts\python -c "import bot"`. Expected: no import errors (it doesn't connect at import time).
- [ ] **Step 4:** Commit: `feat: discord commands and live list`.

### Task 8: README and live smoke test

**Files:** Create `README.md`

- [ ] **Step 1:** Write `README.md` for a non-expert, covering:
  - Creating the app at discord.com/developers and getting the token.
  - Turning on the **Server Members Intent**.
  - The invite URL with scopes `bot applications.commands` and the permissions View Channel, Send Messages, Manage Messages, Attach Files, Read Message History.
  - Getting the server id with Developer Mode.
  - Copying `.env.example` to `.env`.
  - The venv and install commands.
  - `python bot.py`.
  - Running `/setup channel` first.
  - A command reference.
  - Pasting the filter snippet at the top of a filter.
  - A note that the bot is only online while the PC is on.
- [ ] **Step 2:** The user fills in `.env` and runs the bot. Walk through it together:
  - `/setup channel`
  - `/build add` with a pobb.in link: the list appears.
  - `/build add` with the same name: it replaces the build.
  - `/found` on an item: it disappears.
  - `/build add` a build containing that item again: it stays hidden (found is permanent).
  - `/unfound`: it returns.
  - Delete the list message: it reposts.
  - `/filter`: the file downloads and its text looks right.
  - `/build remove`
  - A garbage code: it gets a clean error.
- [ ] **Step 3:** Commit: `docs: setup README`.
