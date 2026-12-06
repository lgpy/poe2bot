# poe2bot: notes for Claude

A Discord bot (Rust, serenity + poise) for a Path of Exile 2 league group, plus the website it
publishes: https://fat-ark-board.pages.dev. Players add Path of Building builds and the bot keeps
one shared Wishlist of the uniques they need, a showcase of items, and a found-uniques log.

## Layout

- `rust/` is the bot. Build and test from here.
- `rust/site/` holds the website source: the Svelte app in `app/`, plus `_headers`,
  `guide/` (the home page's command GIFs and stills; redo them when a command's replies change),
  `logo.png`, `fontin-smallcaps.ttf` (headings and labels; keep it unmodified and keep the
  exljbris credit, which the build adds to `app.css`) and `spectral-*.woff2` (body text). `npm run build` writes `index.html`, `app.js` and `app.css` to `rust/site/dist/`
  (not committed), and those are embedded in the binary. **Edit the source, never `dist/` or the
  top-level `site/` folder**, which the bot generates (with `data.json` and `img/`) and
  overwrites.
- Key files in `rust/src/`:
  - `bot.rs`: gateway intents, events, startup and the background loops
  - `commands/`: slash commands. `showcase.rs` also handles pasted items in #showcase and
    #found-uniques. `admin.rs` holds `/setup`.
  - `showcase.rs`: parses item text copied in game (Ctrl+C and Ctrl+Alt+C) and builds the cards
  - `wanted.rs`, `list_service.rs`: the WISHLIST message in Discord
  - `site.rs`: builds `data.json`, downloads pictures from RePoE
  - `catalog.rs`: the unique catalog (GGG trade data + RePoE) and the name -> picture map (`art` table)
  - `publish.rs`: uploads to Cloudflare Pages
  - `web.rs`: optional web server in the bot, with Discord sign-in
  - `web_wishlist.rs`, `web_showcase.rs`: the changes players can make on "My page"
  - `db.rs`: SQLite (`poe2bot.db` next to `.env`)
  - `main.rs`: startup and `--wipe-player-data`
- Design system: `rust/site/app/src/ui/` holds the components and `src/ui/tokens.css` (colours,
  type, materials); the pages in `src/views/` and the site parts in `src/components/` are built
  from them, and `src/styles/global.css` keeps only the layout. Build new UI from `src/ui`. With
  `npm run dev`, `/design.html` lists every component (`design/DesignSystem.svelte`). The build
  only includes `index.html`, so that page never ships. The plan and record are in
  `docs/superpowers/plans/2026-12-05-design-system.md`.
- `docs/`: old design notes. `README.md`: user-facing command docs.

## Where the live bot runs

The live bot runs on a server, as a Dokploy Compose service (`compose.dokploy.yaml`; setup in
`docs/dokploy.md`). **Don't start a copy anywhere else with the live bot token**: both would
answer, and their data would drift apart. Any `poe2bot.db` on a PC is an old copy.

- To update: push to `main`, wait for the GitHub Actions run to pass, then Deploy in Dokploy.
  Pulling or building on a PC doesn't change the live bot.
- Ask Eric before deploying, restarting or stopping it. It drops the bot offline briefly.
- Settings live in Dokploy's Environment tab. Add or change lines without removing the others.

## Build and test

- Tests: `cargo test --lib` in `rust/`. For the website, `npm run check` and `npm test` in
  `rust/site/app/`.
- Website first: `npm ci` then `npm run build` in `rust/site/app/` (needs Node.js). Cargo needs
  its output, and `rust/build.rs` stops the build if `dist/` is missing or out of date. Page
  changes reach the live site only after an update (see above).
- Build: `cargo build --release`. If a test bot is running on a Windows PC, stop it first:
  Windows locks `rust\target\release\poe2bot.exe`.
- The bot needs the Message Content and Server Members intents switched on in the Discord
  Developer Portal. Without them it can't connect.

## Website publishing

- About every 60 seconds the bot rewrites `site/` when its data has changed. It then runs
  `npx wrangler` (Node.js) to upload a staging copy holding only `index.html`, `app.js`,
  `app.css`, `data.json`, `_headers`, the fonts (`fontin-smallcaps.ttf`, `spectral-*.woff2`) and `img/{items,mech,classes,site,avatars,guide}/<slug>.png` (plus `img/guide/<slug>.gif`). Any other file is
  not published.
- Publishing is enabled by `CLOUDFLARE_*` in `.env`. Without them the site is only written
  locally.
- The page's CSP (`_headers` and a meta tag) is `img-src 'self'`, so every picture must be
  downloaded into `img/` first. Hot-linking won't show. Pictures come from RePoE (`https://repoe-fork.github.io/poe2/`, case-sensitive paths);
  the bot makes no requests to poe2wiki.net (Cloudflare blocks the server), only links to it.

## Channels (set by admins)

- `/setup channel`: where the WISHLIST message lives (its title links to the site).
- `/setup showcase`: pasted items become showcase cards (default #showcase).
- `/setup found`: pasted uniques are logged as found (default #found-uniques).
- On startup the bot creates #showcase and #found-uniques if they're missing. Channel IDs are
  stored in the `settings` table, not `.env`.

## Launch-day wipe

To clear all player data (builds, wishlists, found and drops, showcases, farm picks) while
keeping PoE account links, channels, settings and the catalog: stop the bot, run
`poe2bot --wipe-player-data` **against the server's data volume** and type `WIPE`, then start
the bot again. A dated backup is saved next to the DB first. Running it on a PC only clears the
PC's old copy. Don't run this unless Eric asks.

## Eric's preferences

- **Never ping anyone.** Write players as plain bold names (`**Lar Ping**`), never `<@id>`.
  An empty allowed-mentions list still pinged.
- No emojis in Discord messages or embeds.
- Show a preview (screenshot or mockup) before big UI changes, and ask before building them.
- Finding a unique ticks it off only the finder's own wishlist, never anyone else's.
- Commits go to `main`. Never commit `.claude/settings.local.json`, `.env`, `*.db` or the
  `assets/*-download/` folders.
- Plain, friendly wording in user-facing text. Write non-ASCII characters in Rust strings as
  `\u{..}` escapes (house style).
