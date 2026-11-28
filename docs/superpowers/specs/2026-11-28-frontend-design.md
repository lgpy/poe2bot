# PoE2 Bot — Frontend Design Doc

Nov 28, 2026 · Eric

Saved from the [design doc](https://claude.ai/artifact/CnarxY4jkc6y5y17pLjrdu). Step-by-step plans:
[2026-11-28-svelte-migration.md](../plans/2026-11-28-svelte-migration.md).

## Overview and goals

The frontend is the Fat Ark League Board ([fat-ark-board.pages.dev](https://fat-ark-board.pages.dev)): a read-only static site the Discord bot regenerates and publishes about every 60 seconds. Discord stays the place where players act; the site is where they look.

**Who uses it**

- League players checking who needs which unique before they vendor or trade it
- New players reading tips and finding tools
- Admins (Eric) sharing one link instead of re-explaining the bot

**Goals**

1. Answer "does anyone need this unique?" in under 10 seconds, on a phone.
2. Show the league at a glance: what people play, farm, and have found.
3. Stay safe to publish: no Discord ids, no secrets, nothing a player types can run as script.
4. Stay zero-maintenance: no server, no database, no build step for the page.

**Non-goals**

- Logging in or editing data on the site. All writes go through slash commands.
- Real-time updates. A delay of about 1 minute is fine.
- Controlling the bot (start, stop, config) from the browser.

## Current state

The frontend already exists and works: one HTML page, one script, one JSON snapshot. This doc describes it so future changes stay consistent.

| File | Size | Role |
| --- | --- | --- |
| `rust/site/index.html` | 135 KB, 819 lines | All markup and CSS, plus static content (home, guide, resources) |
| `rust/site/app.js` | 40 KB | Fetches `data.json`, renders every view, hash routing, filters, item drawer |
| `rust/site/_headers` | 0.4 KB | CSP and security headers for Cloudflare Pages |
| `data.json` | generated | Snapshot written by `rust/src/site.rs` |
| `img/{items,mech,classes,site}/` | generated | Pictures, downloaded locally because the CSP blocks hot-linking |

All three source files are embedded in the bot binary with `include_str!`, so a page change needs a `cargo build --release` and a bot restart. The top-level `site/` folder is output: never edit it.

The bot writes `data.json` only when its content hash changes, then uploads an allowlisted staging copy with `wrangler@4.166.0`. Without the `CLOUDFLARE_*` keys in `.env`, the site is only written locally.

## Architecture

Data flows one way, from Discord to the browser; the page never writes back. Keep it that way: it is why the site needs no server, login or database.

```text
Players in Discord  -->  Bot (Rust)  -->  SQLite database
(slash commands,         (serenity +      (poe2bot.db)
 pasted items)            poise)               |
                                               v
poe2wiki  ------------>  site/ folder  <--  site.rs export
(unique pictures)        (data.json,        (every 60 s, if hash changed)
                          img/, page files)
                               |
                               v
publish.rs + wrangler  -->  Cloudflare Pages  -->  Browser (app.js)
(allowlisted copy only)     (fat-ark-board        (renders data.json)
                             .pages.dev)
```

Players change data through slash commands; the bot stores it in SQLite, exports a snapshot each minute, and wrangler uploads an allowlisted copy that the browser renders. The browser box is the frontend this doc covers.

**Stack:** plain HTML, CSS and vanilla JavaScript. No framework, bundler or npm install for the page. CSP is `script-src 'self'` and `img-src 'self' data:`, so no inline scripts and no hot-linked images.

## Screens and features

The page has nine views, switched by the URL hash, plus a Recently found column on every view except Home. Each view has a help line under its title; there are no summary pills in the header.

| View | Hash | Shows | Data used |
| --- | --- | --- | --- |
| Home | `#home` | Launch countdown, league at a glance (the only place with the summary counts), recent finds | `items`, `builds`, `found` |
| Wishlist | `#wanted` | Build-enabling cards above, nice-to-have rows below, each with a section per slot; filter by slot, player, search; item drawer | `items`, `players`, `slot_order` |
| Builds | `#builds` | Class cards and popularity bars, grouped by ascendancy | `builds`, `classes` |
| Farms | `#farms` | One tile per mechanic: how many farm it and who | `mechanics`, `farms` |
| Players | `#players` | Roster with counts; links to each player | `players`, `builds`, `items` |
| Player | `#player-<key>` | One player's builds, wishlist and finds | all, filtered by key |
| Showcase | `#showcase` | Crafted and dropped item cards with in-game style tooltips | `showcase` |
| Found uniques | `#found-all` | Full found log, filterable | `found` |
| New player tips, Resources | `#guide`, `#resources` | Static text and tool links written in the HTML | none |

**Shared behaviour**

- Loading state with filters disabled until `data.json` arrives; an error box naming the HTTP status if it fails.
- "Updated N min ago" in the header, refreshed each minute, full time on hover.
- Missing or broken pictures fall back to a dashed placeholder.
- Back and forward work, because every view and player has its own hash.

## Data contract

`data.json` is the only interface between bot and page. Its shape is documented at the top of `rust/src/site.rs`, and the page reads exactly that, so a field change means editing both in the same commit.

| Key | Type | Notes |
| --- | --- | --- |
| `generated_at` | RFC 3339 UTC | Drives "Updated N min ago"; blanked when hashing so an unchanged league doesn't redeploy |
| `slot_order` | string[] | Order of gear slots on the Wishlist |
| `players` | key → name | "(left server)" when unknown |
| `items` | object[] | Needed uniques: name, base, slot, image, wiki link, `core`, `wanters[]` |
| `builds` | object[] | Player, build name, class, ascendancy, `link` (allowlisted hosts only) |
| `classes`, `mechanics` | object[] | Name and icon path |
| `farms` | mechanic → key[] | Every mechanic present, possibly empty |
| `found` | object[] | Newest first, capped at `FOUND_LIMIT` |
| `showcase` | object[] | Newest first; parsed item, source (crafted or dropped), note |

**Rules for changing it**

1. Add fields; don't rename or remove them. The page may be cached for a minute while a new bot is running.
2. Player keys stay opaque: `p` + 10 hex of a salted SHA-256 of the Discord id. Never export ids or the salt.
3. Image paths must match `^img/[a-z]+/[a-z0-9-]+\.png$` and links must be `https:`; the page drops anything else.
4. Every string reaches the DOM through `esc()`. Item buttons carry a numeric index, never the item name.

## UX and visual design

**Principles**

- Phone first: 16 px side gutter, no horizontal scroll, safe-area insets respected.
- Build-enabling beats nice-to-have: bigger cards, orange accent, always on top.
- Plain, friendly wording; no emojis; players shown as names, never mentions.
- Visible focus ring (`--unique`) and real buttons, so the drawer and navigation work by keyboard.
- Show a mock-up to Eric before any big UI change, and get a yes before building it.

### Ledger redesign (approved 28 Nov 2026)

Eric picked the Ledger direction from three mock-ups ([design canvas](https://claude.ai/artifact/AWex66tBQMHCgkcUKwLp7s)). It replaces the stash-tab theme on every view with a neutral, data-first dark look where orange means unique items. The Wishlist (desktop and phone) and Builds mock-ups are the reference; the work is phase 0 in the implementation plans.

**Tokens.** Replace the values on `:root`, keeping names where the meaning is the same. `--gold` is removed.

| Token | Value | Used for |
| --- | --- | --- |
| `--bg` | #111317 | Page background |
| `--panel` | #171a1f | Cards, meter panels, item drawer |
| `--panel-2` | #1a1d22 | Inputs and filter buttons |
| `--raised` | #1f232a | Selected nav item |
| `--well` | #0c0d10 | Square behind item pictures |
| `--line` | #262a31 | Borders, table rules, column dividers |
| `--line-2` | #2c3139 | Control borders |
| `--fg` | #e6e8eb | Body text |
| `--muted` | #9aa1ab | Secondary text: base, slot, times |
| `--faint` | #8a919b | Table headers, nav group labels, counts |
| `--unique`, `--core` | #e8813a | Unique names, Build-enabling label, meter fill, focus ring |
| `--nice` | #9db5c9 | Nice to have label |
| `--ok` | #5fbf7a | Live dot by "Updated", found |
| `--bad` | #d06a5a | Errors (unchanged) |

**Type.** Space Grotesk 600 to 700 for page titles, the logo name and big numbers (`--font-display`, `--font-title`). Inter 400 to 600 for everything else (`--font-body`), 14 px base, with `font-variant-numeric: tabular-nums` on counts. Cinzel, Spectral SC, Alegreya Sans and JetBrains Mono go. The CSP already allows Google Fonts.

**Desktop layout (768 px and wider)**

- Top bar: logo, "Fat Ark" and "League Board" on the left; search box with a `/` hint and "Updated N min ago" with a green dot on the right.
- Left sidebar nav, 220 px, in two groups. League: Home, Wishlist (count in orange), Builds, Farms, Players, Showcase, Found uniques. Help: New player tips, Resources. It replaces both the main nav and the board tab strip; every hash stays the same.
- Main column: page title at 30 px, one line of help text under it, filters to the right of the title. The summary counts are on Home only; there are no stats pills in the header.
- Right column, 300 px: Recently found, then a "See all found uniques" link. It is hidden on Home, which has its own latest finds. Below 1100 px wide it drops under the main column.
- The top bar search is the Wishlist search and matches player names as well as items. Typing in it from another view goes to the Wishlist, and "/" focuses it.

**Phone layout (under 768 px)**

- The top bar shrinks to the logo, a search button and a menu button. The search button opens the search box.
- The nav becomes a strip of links under the top bar that scrolls sideways.
- Filters become full-width buttons, two to a row.
- Cards stack one per row; tables become tappable rows (picture, name, "slot · wanted by", chevron).
- Recently found moves below the main column.
- Every tap target is at least 44 px tall.

**Building blocks**

- Section label: 13 px, uppercase, 0.06em letter spacing, in its colour (orange for Build-enabling, `--nice` for Nice to have, `--muted` otherwise), count after it in `--faint` ("· 4").
- Build-enabling card: a real button on `--panel` with a 1 px `--line` border and 10 px radius; 72 px `--well` square holding the picture; name in orange at 16 px; "base · slot" in `--muted`; "Wanted by" with names in bold. Two per row on desktop.
- Table: 1 px `--line` border, 10 px radius, header row in `--faint` at 12 px. It scrolls sideways inside its box when narrow. Used for Nice to have, Who plays what and Found uniques.
- Wishlist slot sections: Build-enabling and Nice to have each have a section per slot, in `slot_order`.
- Meter row (Builds, Farms): icon, name with a subtitle, 8 px bar filled in the class or mechanic colour, count on the right. Classes or mechanics nobody uses go on one muted line under the panel ("Nobody yet: ...") instead of empty bars.
- Showcase tooltips keep the in-game mod colours; only the card frame takes Ledger styles.

**Class and mechanic colours.** Builds keeps the old class colours on the meters, class names and sigil rings, and on the ascendancy names in every builds table, player pages included. Farms keeps a colour per mechanic on the bar, name, count and icon glow.

| Class | Colour | Class | Colour |
| --- | --- | --- | --- |
| Warrior | #d0533f | Druid | #3fae93 |
| Mercenary | #e08b3c | Monk | #4fa3d9 |
| Huntress | #d9b54a | Sorceress | #6f86f0 |
| Ranger | #7cb84f | Witch | #a978de |
| Duelist | #b8c0cc | Shadow | #d0679a |

| Mechanic | Colour | Mechanic | Colour |
| --- | --- | --- | --- |
| Abyss | #6fbf5a | Delirium | #d8dbe0 |
| Ritual | #e0503c | Trial of the Sekhemas | #d9a95a |
| Expedition | #4f8fd9 | Trial of Chaos | #c23a6b |
| Breach | #9b6ad8 | Vaal Temple | #9e2b25 |

### Stash-tab theme (retired)

Phase 0 replaced the old stash-tab theme (warm black, gold headings, Cinzel and Alegreya Sans) with the Ledger tokens above. There is still only one dark theme and no light mode. New UI reuses the tokens on `:root` rather than new hex values. The class and mechanic colours above are the one part of the old look that stays.

## Shipping a frontend change

Every change follows the same seven steps; the restart in step 6 takes the bot offline briefly.

1. Write a one-paragraph spec: which view, what the player sees, what data it needs.
2. Mock it up (screenshot or HTML) and get Eric's yes for anything bigger than a tweak.
3. If it needs new data, add the field to `site.rs` and its doc comment first, with a test in `cargo test --lib`.
4. Edit `rust/site/index.html` and `app.js`, never the generated `site/` folder.
5. Check it locally: open the generated `site/` folder through any static server, at phone and desktop width.
6. Stop the bot, `cargo build --release`, start it again (ask Eric first).
7. Within about a minute the site redeploys; check the live page and commit to `main`.

## Migration to Svelte and ui-sdk

Proposal: rebuild the page in Svelte 5 with ui-sdk components, keeping the same look, the same `data.json` and the same static hosting. Players should notice better keyboard and screen-reader behaviour, not a new site.

**What stays the same**

- Static site, no backend; `data.json` is still the only input and its shape doesn't change.
- Hash URLs (`#wanted`, `#player-<key>`), so existing links keep working.
- The Ledger theme and tokens, with the class and mechanic colours. We style ui-sdk parts through `data-slot` and state attributes, without `web.css`.
- CSP: `script-src 'self'` still holds, because Vite emits external script files.

**Build setup (recommended)**

- Plain Vite + Svelte 5 in `rust/site/`, no SvelteKit: there is nothing to server-render and routing is one hash switch.
- Vite builds to `rust/site/dist/` with fixed names (`index.html`, `app.js`, `app.css`), so the Rust side changes little: `include_str!` points at `dist/`, and `app.css` joins `STAGED_FILES` in `publish.rs` and the write list in `site.rs`.
- Build order becomes `npm run build` in `rust/site`, then `cargo build --release`. A `build.rs` check can fail the cargo build if `dist/` is missing or older than the Svelte source.

**Current UI mapped to ui-sdk**

| Today (hand-rolled) | ui-sdk component |
| --- | --- |
| Sidebar nav (a sideways strip plus a menu button on phones) | None: plain links with `aria-current` |
| Item drawer (`role="dialog"`) | Drawer |
| Slot, player, class and source filters | Select (Combobox for the player filter, which grows with the league) |
| Search box | Input with a Label |
| Showcase item tooltips, "Updated" full time | Tooltip (Hover Card for the item tooltip, since it holds a lot) |
| Class popularity bars | Meter |
| Class sigils with letter fallback | Avatar |
| Guide sections | Accordion |

**Phases**

1. Scaffold Vite + Svelte + `@ui-sdk/svelte` in `rust/site/`, port the Ledger CSS tokens, load `data.json`, render the header, sidebar and Recently found.
2. Port views one at a time, simplest first: Farms, Builds, Players and Player, Found, Wishlist, Showcase, then the static Home, guide and resources.
3. Rewrite the Rust tests that grep `index.html` and `app.js` (`index_html_is_the_real_page` and friends) as Vitest tests on the components, keeping the security checks: escaping, URL allowlists, no inline scripts.
4. Add the agent and keyboard tests ui-sdk recommends, plus `svelte-check`.
5. Switch `site.rs` and `publish.rs` to `dist/`, rebuild, and compare old and new side by side before restarting the bot.

Step-by-step plans for each phase: [2026-11-28-svelte-migration.md](../plans/2026-11-28-svelte-migration.md)

**Risks**

- A Node build step now sits in front of every Rust build; forgetting it ships a stale page.
- Bundle size grows from 40 KB of script; worth checking on phones.
- Svelte escapes text by default, but any `{@html}` (item mods, guide text) must keep today's `esc()` rules.

## Open questions

- [ ] What should the frontend do next? This doc covers what exists; add the next feature or redesign here and it becomes the spec.
- [ ] Split `index.html` (135 KB, CSS and static content mixed in)? Moving CSS to its own file would need adding it to the publish allowlist and the CSP.
- [ ] Should page edits stop needing a rebuild? Reading `rust/site/` from disk in debug builds would let you iterate without restarting the bot.
- [ ] Is a 1-minute delay still fine, or do players want a "refresh now" signal after `/found`?
- [ ] Would players use a per-player bookmark ("my wishlist") view, given there is no login?
- [ ] Clean up build names for display? Stored names carry prefixes like "$$-" and "[0.5.5]", and one has a broken character. The Ledger mock-ups show them tidied.
