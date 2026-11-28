# Svelte migration: implementation plans

Saved from the [design doc](https://claude.ai/artifact/CnarxY4jkc6y5y17pLjrdu). Design:
[2026-11-28-frontend-design.md](../specs/2026-11-28-frontend-design.md).

One plan per phase of the migration. Each phase ends with a working build and a commit to `main`; the live site keeps running the old page until phase 5.

Phase 0 restyles today's page to the Ledger design first, so phases 1 to 5 port the new look rather than the stash-tab one.

## Conventions

These rules apply to every phase, so each plan below only lists what is new.

- **Side by side until phase 5.** The Svelte app lives in `rust/site/app/` and builds to `rust/site/dist/`. The old `index.html` and `app.js` stay embedded and live until the switch.
- **Svelte 5 runes only:** `$state`, `$derived`, `$props`, `$effect`. No module-level `$state`; shared data goes through `setContext` in `App.svelte`.
- **ui-sdk rules:** import each component from its own entry (`@ui-sdk/svelte/tooltip`), name every control, style from `data-slot` and state attributes, key lists by id, never by index.
- **No `{@html}`** unless a plan step says so. Svelte escapes text by default, which replaces today's `esc()`.
- **Checks before every commit:** `npm run check` (svelte-check), `npm test` (Vitest), `npm run build`, plus `cargo test --lib` from phase 3 on.
- **Preview first.** Each ported view gets a screenshot next to the old one, at 375 px and 1280 px, before it's marked done.
- **Commits** go to `main`, one per view or step, never including `.env`, `*.db` or `node_modules/`.

## Phase 0: Ledger restyle on the current page

**Done when:** the live site shows the Ledger design on all nine views at 375 px and 1280 px, Wishlist and Builds match their mock-ups, no stash-tab hex value is left in `rust/site/index.html`, and `cargo test --lib` passes.

The spec is "Ledger redesign" under UX and visual design in the design doc; the mock-ups are on the [design canvas](https://claude.ai/artifact/AWex66tBQMHCgkcUKwLp7s). This phase edits only `rust/site/index.html` and `rust/site/app.js`: no Svelte, no new files, no change to `data.json`. Commit or set aside the uncommitted edits to those two files before starting.

1. **Tokens and fonts.** Set the `:root` values from the Ledger token table and add `--raised`, `--well`, `--line-2` and `--faint`. Delete `--gold`, pointing its uses at `--unique` (focus ring, links) or `--fg` (headings). Swap the Google Fonts link to Inter and Space Grotesk and set the four `--font-*` variables.
2. **Shell.** Replace the top `nav.main` and the board `nav.tabs` with one sidebar nav in two groups (League, Help), plus a slim top bar holding the logo, search and Updated. In `app.js`, set `aria-current="page"` on the current link for main pages and board tabs alike; every hash keeps working. Move Recently found to a right-hand column.
3. **Phone.** Under 768 px: the nav becomes a sideways-scrolling strip, Recently found drops below the main column, filters sit two to a row, and every tap target is 44 px or taller. The page itself never scrolls sideways.
4. **Wishlist.** Restyle `itemCard` as the Build-enabling card (72 px picture well, two per row) and the nice-to-have rows as a table, turning into tappable rows on phones. Both have a section per slot. The item drawer takes `--panel` and the new type. The top-bar search filters the Wishlist as today's search box does.
5. **Builds and Farms.** Class popularity and the farm tiles become meter rows on `--panel`, keeping the old class and mechanic colours; unused classes or mechanics collapse into one "Nobody yet: ..." line. Who plays what becomes a table.
6. **Other views.** Players, Player, Showcase, Found uniques, Home, New player tips and Resources reuse the section label, card and table styles. Showcase tooltips keep their in-game mod colours.
7. **Tests.** Run `cargo test --lib` and update any `site.rs` test that checks old font or class names. Keep every security check as it is.
8. **Preview.** Serve the generated `site/` folder locally, screenshot it at 375 px and 1280 px next to the mock-ups, and show Eric before shipping.
9. **Ship** (ask Eric first; the bot drops offline briefly): stop the bot, `cargo build --release`, start it again, check the live page within about a minute, commit to `main`.

## Phase 1: scaffold, data and routing

**Done when:** `npm run dev` shows the real header, sidebar nav (with the Wishlist count), page titles with their help lines and the Recently found column from live `data.json`, every hash URL lands on the right (still empty) view, and `npm run build` writes `dist/index.html`, `dist/app.js` and `dist/app.css` that load under the current CSP.

1. **Create the project** in `rust/site/app/`: Vite, Svelte 5, TypeScript. Install `@ui-sdk/core`, `@ui-sdk/svelte`, `vitest`, `@testing-library/svelte`, `jsdom`, `svelte-check`. Add `node_modules/` and `dist/` to `.gitignore`.
2. **Configure `vite.config.ts`** for this bot:
   - `base: './'` so the page works from any folder.
   - `build.outDir: '../dist'`, one bundle with fixed names: `entryFileNames: 'app.js'`, `assetFileNames: 'app.css'`, `codeSplitting: false` (Vite 8's name for `inlineDynamicImports`), `modulePreload: false`.
   - In dev only, serve the repo's generated `site/` folder as `publicDir`, so `data.json` and `img/` are the bot's real output. Build sets `publicDir: false`.
3. **Port the shell:** move the `<head>` (meta, CSP meta tag, fonts, favicon, Open Graph) into the Vite `index.html`, and the Ledger `:root` tokens, base and layout CSS into `src/styles/global.css`, with `@layer ui-sdk;` on its first line.
4. **Port data loading** to `src/lib/data.ts`: TypeScript types for `data.json`, and today's `load()`, `safePath()`, `safeUrl()`, `safeBuildUrl()` as pure functions. Unit-test them against a fixture copied from a real `data.json`.
5. **App state:** `App.svelte` fetches `data.json` with `cache: 'no-store'`, keeps loading, error and ready states in `$state`, and shares the loaded data through `setContext`. A one-minute timer drives "Updated N min ago".
6. **Routing:** `src/lib/route.svelte.ts` reads `location.hash` and listens for `hashchange`, giving `{ page, tab, player, guidePart }` the same way `route()` does today: main pages (Home, Guide, Resources, Board), board tabs, `#player-<key>` and `#guide-<part>`. Moving focus to the new view's heading and scrolling to top carry over.
7. **Navigation:** Ledger replaced the main nav and the board tab strip with one sidebar (a sideways strip plus a menu button on phones). It stays plain links with `aria-current="page"`; no ui-sdk Tabs.
8. **Header and sidebar:** brand, search box, Updated label (with a **Tooltip** for the full time), the sidebar nav and the Recently found column, as components. There are no header stats pills: the summary counts are on Home only, and each view has a help line under its title. Recently found is the right-hand column and is hidden on Home. The top bar search also matches player names (the matching itself ports with the Wishlist); typing in it goes to the Wishlist, "/" focuses it, and on phones a search button opens it.
9. **Check** the built `dist/` in a browser through a static server, with the CSP header from `_headers`: no console errors, fonts load, hashes route.

## Phase 2: port the views

**Done when:** all nine views match the old page in screenshots at 375 px and 1280 px, with the same filters, counts and links, and every one has a component test.

Views go simplest first, so the shared pieces (thumbnails, player links, class colours) are built early and reused.

**Across views**

- Like the current page, filters keep their values when you switch views.
- The launch countdown strip isn't in the shell yet. It goes under the top bar on every view and ports with Home.
- `EmptyView.svelte` is a stand-in. Replace it view by view and delete it at the end; until then, unported views keep using it.
- `#guide-<part>` routing looks for elements with ids `g-builds`, `g-gear` and `g-tips`, so the guide needs them.
- As on the current page, "/" does nothing while the item drawer is open, and changing view or following a player link closes the drawer. The shell doesn't handle the drawer yet.

| # | View | Replaces in `app.js` | ui-sdk parts | Watch out for |
| --- | --- | --- | --- | --- |
| 1 | Farms | `renderFarms`, `meterRow`, `mechClass` | Meter (meter rows) | Each mechanic keeps its colour; mechanics nobody farms go on the "Nobody yet" line |
| 2 | Builds | `renderBuilds`, `classCard`, `fillClassFilter` | Select (class filter), Meter (popularity bars), Avatar (class sigil) | Old class colours (Witch is purple), also on ascendancy names in the builds table; letter fallback when a class has no icon |
| 3 | Players and Player | `renderPlayers`, `renderPlayer`, `playerInfo` | none | "Player not found" for unknown keys; farmers with no builds still listed; the player page's builds table keeps the class colours |
| 4 | Found uniques | `renderFoundAll`, `fillFoundFilters` | Select (player filter) | Relative times tick every minute |
| 5 | Wishlist | `renderWanted`, `itemCard`, `itemPill`, `openItem`, `closeItem` | Select (slot), Combobox (player), Input + Label (search), Drawer (item details) | Build-enabling cards above nice-to-have rows, with a section per slot in both, in `slot_order`; search matches player names too; focus returns to the card when the drawer closes |
| 6 | Showcase | `renderShowcase`, `tooltip`, `modLine` | Select (source, slot), Hover Card (item tooltip) | Mod kinds and tiers keep their colours; the tooltip must open on tap as well as hover |
| 7 | Home | `renderLaunch`, `renderHomeFound`, `renderStats` | none | The summary counts show here only; Recently found is hidden here; the launch countdown strip sits under the top bar on every view |
| 8 | New player tips | static HTML, `markGuidePart` | Accordion (guide sections) | `#guide-<part>` opens and scrolls to its section |
| 9 | Resources | static HTML | none | External links keep `rel="noopener noreferrer"` |

**Showcase has no popup.** The current page draws each in-game tooltip straight on its card, so the port does too and uses no Hover Card. (ui-sdk's Hover Card also needs a link as its trigger, and a tap follows it without opening the card.) This replaces the Hover Card entries above and in phase 4's keyboard test.

**New player tips has no accordion.** The current page keeps all three parts on show, with an "On this page" menu that highlights the one being read, so the port does the same. This replaces the Accordion entries above and in phase 4.

**For every view**

1. Build it as `src/views/<Name>.svelte`, reading data from context and filters from `$state`, with derived lists in `$derived`.
2. Move its CSS from `index.html` into the component's `<style>`; restyle ui-sdk parts through `[data-slot]` and state attributes.
3. Keep the old empty, loading and error wording word for word.
4. Write a Vitest component test: renders from the fixture, filters narrow the list, links point to the right hash.
5. Screenshot old and new at both widths, fix differences, commit.

## Phase 3: move the page tests

**Done when:** no Rust test greps Svelte source or minified output for app behaviour, every check in today's `index_html_is_the_real_page` and its neighbours has a new home, and both `cargo test --lib` and `npm test` pass.

The split: Rust keeps checks on the **shipped files** (things that must be true of whatever gets uploaded); Vitest takes checks on **behaviour**.

| Today's check (in `site.rs` tests) | New home |
| --- | --- |
| CSP meta has `script-src 'self'`, no `'unsafe-inline'` for scripts | Rust, on `dist/index.html` |
| Exactly one `<script>`, no `onclick=` or `onerror=` | Rust, on `dist/index.html` |
| `_headers` content and security headers | Rust, unchanged |
| Title and poe2wiki credit present | Rust, on `dist/index.html` |
| Removed features never come back (the `gone` list) | Rust, on `dist/` files |
| Fetches `data.json` | Vitest: `App` calls fetch with `data.json` and `no-store` |
| Wiki links only to `poe2wiki.net`; build links only to allowlisted hosts | Vitest: `data.ts` unit tests with hostile URLs |
| `#player-<key>` route and "Player not found" | Vitest: route and Player view tests |
| External links have `rel="noopener noreferrer"` | Vitest: every rendered `a[target]` |
| No `role="button"`; cards are `<article>` with a real `<button>` | Vitest: Wishlist view test |

1. Add the Vitest tests above, then delete the matching Rust assertions.
2. Add a hostile fixture (names with `<script>`, `__proto__` keys, `javascript:` links, bad image paths) and assert nothing renders as markup and no bad URL reaches an `href` or `src`.
3. Point the remaining Rust tests at `include_str!("../site/dist/index.html")` behind the phase 5 switch; until then they stay on the old files.

## Phase 4: agent, keyboard and type checks

**Done when:** an agent test can filter the Wishlist and open an item by name, every control is reachable by Tab and named, text passes contrast in every state, and `svelte-check` reports zero errors.

1. **Use ui-sdk parts for every control.** The agent bridge only sees ui-sdk components, so plain `<button>`s (item cards' Open button, drawer Close, Showcase filters) become **Button**, and bare inputs become **Input** inside a **Field**.
2. **Name everything uniquely.** Each item card's button says "Open \<item name>"; filters are labelled "Slot", "Player", "Search uniques"; Avatars get `role="img"` with the class name; the guide Accordion gets an `aria-label`.
3. **Agent test** with `createAgent` from `@ui-sdk/svelte/agent`: load the fixture, set the Slot filter to "Ring", search "Mageblood", open it, and check the Drawer shows who wants it. Nothing on the site changes data, so no `data-agent-confirm` marks are needed.
4. **Keyboard test in a real browser:** Tab through every view once; the sidebar links work with Tab and Enter, and "/" focuses the search; Escape closes the Drawer and focus returns to its card; the Hover Card opens on focus and tap.
5. **Contrast:** measure painted colours for `--muted` text on `--panel`, `--nice` and `--core` labels, and the focus ring, in hover, focus, selected and open states. Text needs 4.5:1, edges and rings 3:1.
6. **Types:** `npm run check` (svelte-check) clean, and `tsc` strict on `src/lib/`.
7. **Bundle size:** compare `dist/app.js` + `app.css` (gzipped) with today's 40 KB script, and test load on a throttled phone profile.

## Phase 5: switch the bot to dist/ and cut over

**Done when:** fat-ark-board.pages.dev serves the Svelte page, the bot uploads `app.css` with the rest, the old `index.html` and `app.js` are deleted, and the docs describe the new build.

1. **Embed the build** in `rust/src/site.rs`: `INDEX_HTML` and `APP_JS` point at `../site/dist/`, add `APP_CSS`, and add `app.css` to the `pages` list that `export_site` writes.
2. **Publish it:** add `"app.css"` to `STAGED_FILES` in `rust/src/publish.rs` (the array grows from 4 to 5) and update its test.
3. **Guard against stale builds:** a `rust/build.rs` that fails with a clear message if `rust/site/dist/app.js` is missing or older than any file in `rust/site/app/src/`, and emits `rerun-if-changed` for both folders.
4. **Preview before going live:** deploy `dist/` plus a copy of the current `data.json` and `img/` to a Pages preview branch (`wrangler pages deploy --branch svelte-preview`), and check the preview URL on a phone and a desktop.
5. **Cut over** (ask Eric first; the bot drops offline briefly): stop the bot, `npm ci && npm run build` in `rust/site/app`, `cargo build --release`, start it again. Within about a minute the live site updates; check it.
6. **Clean up:** delete `rust/site/index.html` and `rust/site/app.js`, and update `CLAUDE.md` (layout, build steps), `README.md` and `rust/README.md` (VPS build now needs Node).
7. **Rollback plan:** the old page is one `git revert` away. Revert the phase 5 commit, rebuild, restart; `data.json` didn't change, so nothing else needs undoing.
