# PoE2 Wanted-Uniques Bot

A Discord bot for a Path of Exile 2 private league. Players paste their Path of Building
builds. The bot keeps one shared list of every unique people still need, so everyone knows
what to pick up and who to hand it to.

The bot is only online while the computer running it is on.

## One-time setup

### 1. Create the bot in Discord

1. Go to <https://discord.com/developers/applications> → **New Application**, and name it.
2. Open **Bot** on the left. Click **Reset Token** and copy the token. It's a password, so
   never share it.
3. On the same page, turn on **Server Members Intent**. The bot needs it to show
   players' names.
4. Open **OAuth2 → URL Generator**:
   - Under Scopes, tick `bot` and `applications.commands`.
   - Under Bot Permissions, tick **View Channels**, **Send Messages**, **Attach Files**
     and **Read Message History**.
   - Open the generated URL and add the bot to your server.

### 2. Get your server id

In Discord, go to **User Settings → Advanced** and turn on **Developer Mode**. Then
right-click your server icon and choose **Copy Server ID**.

### 3. Configure

Copy `.env.example` to `.env`, then fill in `DISCORD_TOKEN` and `GUILD_ID`.

### 4. Build

The bot is written in Rust. You need Rust (from <https://rustup.rs>), and on Windows also the
Microsoft C++ Build Tools. You also need [Node.js](https://nodejs.org) to build the website,
which goes inside the program. In PowerShell, from the `rust\site\app` folder:

```powershell
npm ci
```

```powershell
npm run build
```

Then, from the `rust` folder:

```powershell
cargo build --release
```

The first build takes a few minutes. Rebuild after changing any code or icons. After changing
the website, run `npm run build` again before `cargo build --release`.

## Running it

From the repo folder:

```powershell
.\rust\target\release\poe2bot.exe
```

Leave that window open. Closing it, or pressing Ctrl+C, stops the bot. The log at startup shows
which database file it uses. To run it on a Linux VPS, see [rust/README.md](rust/README.md).

The first time, an admin runs `/setup channel` and picks the channel where the list should
live. A dedicated channel like `#wanted-uniques` works best.

## Commands

| Command | What it does |
|---|---|
| `/build add <link or code> [name]` | Adds a build from a pobb.in, poe.ninja or pastebin link, or a pasted PoB code. The bot picks up uniques from every gear set in the build. If you reuse one of your build names, it replaces that build. |
| `/build remove <build>` | Removes one of your builds. Admins can remove anyone's. |
| `/builds [class] [public]` | Shows what everyone is playing, grouped by class and ascendancy, with how many players are on each. Pick a class to see just that one. Set `public` to True to post it in the channel. |
| `/farming` | Opens a dropdown of league mechanics with the ones you're farming already ticked. Tick what you're farming now and untick what you've stopped. |
| `/farms [public]` | Shows what everyone on the server is farming: each mechanic, how many people farm it, and who. |
| `/build list [player]` | Shows a player's builds and their uniques (✅ = found). |
| `/found <unique>` | Marks a unique as obtained. It stays found, even for builds you add later. |
| `/unfound <unique>` | Undoes a `/found`. |
| `/want <unique> [core]` | Adds a unique to your personal **Wishlist** by name. Start typing and pick a suggestion. Set `core` to True if your build needs it to work. Run it twice to want 2. |
| `/priority <unique>` | Switches one of your uniques between build-enabling and nice to have. |
| `/unwant <unique>` | Removes one from your Wishlist. |
| `/unique <name>` | Looks up a unique: picture, base type, item class, who wants it, and a wiki link. |
| `/guide [public]` | Shows how to use the bot (the text of `docs/player-guide.md`, built into the program, as a few embeds). Set `public` to True to post it in the channel for everyone, for example so an admin can pin it. Public guides are never deleted automatically; private ones stay for at least 5 minutes. |
| `/setup channel <channel>` | Admins only. Sets where the list lives. |
| `/account link <account>` | Links your PoE account (`Name#1234`), so the website's leaderboard shows your Discord username. |
| `/setup account <player> <account>` | Admins only. Links a PoE account to someone, or moves it if it's linked to the wrong person. |
| `/setup ladder <url>` | Admins only. Sets the private league (its pathofexile.com page) shown on the leaderboard. The bot reads it every 15 minutes. |
| `/setup icons` | Admins only. Uploads the game icons for farming mechanics to the bot. |
| `/setup refresh-uniques` | Admins only. Reloads the unique list from GGG's trade data and the RePoE game-file export, for example after a patch. The bot also refreshes it every week by itself. |

The bot gets unique names and base types from GGG's public trade data, and item classes and
pictures from the [RePoE](https://repoe-fork.github.io/poe2/) game-file export. Links to the
[PoE2 wiki](https://www.poe2wiki.net) are only for people to click.

### Replies clean themselves up
The bot deletes its command replies after a while, so channels don't fill up with them. Set
`REPLY_DELETE_SECONDS` in `.env` and restart the bot to change how long they stay:
- **Default:** 60 seconds. Any number from 5 to 840 works (smaller or larger values are moved
  into that range); `0` means replies are never deleted.
- **What's deleted:** every reply to a slash command, public or private, including the extra
  messages of long answers (`/builds`, `/farms`, `/build list`), the "Something went wrong"
  reply, and the answers you get after using a dropdown or the "Keep my builds" button.
- **Stays longer:** replies with a dropdown (`/build add`, `/farming`) and a private `/guide`
  stay for at least 5 minutes (at most 14), so there's time to use them.
- **Public `/guide`:** never deleted, so an admin can pin it.
- **Never deleted:** the shared wanted list, the reminder DMs about old builds (only the
  reply to the "Keep my builds" button goes), and any other message that isn't a reply to a
  command, dropdown or button.

### Build-enabling vs nice to have
After `/build add`, the reply has a dropdown: pick the uniques your build **needs to work**.
Picking is optional, and anything you don't pick counts as nice to have.
- The shared list is a pair of cards. **WISHLIST** (orange) shows the build-enabling
  items in one column per slot (Amulets, Rings, Belts…), each with who wants it. Within each
  slot, the most-wanted items come first. Its title links to the website when publishing is on,
  and it says when the list last changed.
- **NICE TO HAVE** (grey-blue) packs the other items together, one line per slot.
- A very long list continues in extra "(cont.)" cards and, if needed, extra messages.

### Mechanic icons
`/farming` and `/farms` show the game's icon for each mechanic, taken from
[poe2db](https://poe2db.tw) (atlas map icons, map buttons and minimap icons). They're stored in
`rust/assets/mechanics/` and built into the program.
- **Upload:** the bot uploads them to itself as application emojis named `poe2_…`, so they use none
  of your server's emoji slots and need no extra permission.
- **Old server copies:** earlier versions uploaded these to your server. The bot deletes those
  `poe2_…` emojis once it has its own, which needs the **Manage Expressions** permission. Without
  it, delete them by hand.
- **When it happens:** the bot uploads any missing icons each time it starts. An admin can also run
  `/setup icons` to upload them right away.
- **Swapping an image:** replace its file, rebuild, and restart the bot. It notices the change,
  replaces its emojis, and deletes emojis for mechanics that were removed from the list.
- **Fallback:** until the icons are uploaded, plain emojis are shown instead.

### Class icons
Put a PNG for each class in `assets/classes/`, named after the class (`monk.png`,
`witch.png` and so on). Then restart the bot. No rebuild is needed. It uploads them as emojis and shows them next to
each class in `/builds`.

### Changing the mechanics list
The mechanics offered by `/farming` are in `rust/src/mechanics.rs` (names and fallback emojis).
Their icon images are listed in `rust/src/icons.rs`. Edit those when the league changes, then
rebuild and restart the bot.

### Old builds drop off
If you haven't touched a build for 21 days, the bot DMs you a **Keep my builds** button.
Anything you do with the bot counts as touching your builds: `/found`, `/want`, `/priority`
and so on. Without an answer within 3 days, the build is removed from the list. Builds from
people who leave the server are removed automatically.

Discord limits a typed command option to 6000 characters, and big builds can be longer than
that. For a big build, use a pobb.in link, or save the code to a `.txt` file and attach it
with `/build add file:`.

Maxroll guides: download the build from Maxroll's planner. You get a PoE2 `.build` file.
Attach it with `/build add file:`. The bot reads the uniques from every stage. Sometimes the
file doesn't include a unique's base type. Those uniques still appear on the list.

## Website

By default the bot checks for changes every 60 seconds. To check more often (for example while
testing), add `SITE_CHECK_SECONDS=15` to `.env` (anything from 10 to 3600) and restart the bot.

While it runs, the bot keeps a small static website up to date in a `site` folder next to
your `.env` file. The site shows the wanted uniques with filters and search, who plays which class,
and what everyone is farming. It contains `index.html`, `app.js`, `app.css`, `_headers`,
`data.json` and an `img` folder with item pictures, mechanic icons and class icons. Players appear by their
display name only. Their Discord ids are replaced with keys like `p3fa9c1d2e4`, made from a
secret random salt the bot keeps in its database (it's never put on the site), so the keys stay
the same between updates but can't be turned back into Discord ids.
- **Player pages:** the Players tab lists everyone with what they play and how many builds,
  wanted uniques and farms they have. Each player has their own page (`#player-<key>`) with
  their builds, the uniques they still need and what they farm. Player names anywhere on the
  site link to their page.
- **Build links:** builds added from a pobb.in, poe.ninja or pastebin link get an "Open build"
  link to that page (the normal page, not the raw code). Builds added from a Maxroll or
  Mobalytics `.build` file link to the build page saved in the file. Builds added from a pasted code or
  a `.txt` file have no link; to get one, add the build again from its link (same name
  replaces it). Builds added from a link before this feature get their link automatically.
  Only https links to pobb.in, poe.ninja, pastebin.com, maxroll.gg and mobalytics.gg are ever
  shown.
- **How often it updates:** the bot checks once a minute and rewrites the files only when
  something changed. The first update happens about 10 seconds after startup.
- **Item pictures:** they're downloaded from RePoE, at most 10 per minute, so on a
  fresh install they appear gradually. Until a picture arrives, the site shows a blank slot.
  A failed download is tried again after an hour.
- **Different folder:** set `SITE_DIR` in `.env`. A relative path is taken from the `.env`
  folder, the same way as `DB_PATH`. Use a folder that holds only the website. The bot refuses
  a `SITE_DIR` that is, or contains, the `.env` folder, the database's folder or the bot's own
  folders. It also refuses one that already holds `.env`, a `.db` file, `.git` or `Cargo.toml`.
  If it refuses, the website is switched off and the log says why.
- **Viewing it:** the page loads `data.json`, so it must be served by a web server. Opening
  the file directly in a browser won't work. To try it locally, run
  `python -m http.server -d site` and open <http://localhost:8000>.

The page itself is the Svelte app in `rust/site/app`, and its security headers are in
`rust/site/_headers`. Both are built into the program, so rebuild after changing them (see
[Build](#4-build)).

### Publishing to Cloudflare Pages
The bot can upload the folder to [Cloudflare Pages](https://pages.cloudflare.com) each time the
site changes. Then anyone can see it at `https://<project>.pages.dev`. Publishing is on only when
`.env` has all three of these keys:

| Key | What it is |
|---|---|
| `CLOUDFLARE_PAGES_PROJECT` | The Pages project name, for example `fat-ark-board`: lowercase letters, digits and `-`. The site is then at `https://fat-ark-board.pages.dev`. |
| `CLOUDFLARE_ACCOUNT_ID` | Your Cloudflare account id. |
| `CLOUDFLARE_API_TOKEN` | An API token with the **Cloudflare Pages: Edit** permission. Treat it as a password. |

- **Node.js needed:** the computer running the bot needs Node.js (from <https://nodejs.org>),
  because the bot uploads with `npx wrangler pages deploy`.
- **What gets uploaded:** only the site's own files: the page, its script and stylesheet,
  `_headers`, `data.json` and the `.png` pictures. They're copied to `.wrangler-work/out` next to `.env`
  before each upload, so nothing else that ends up in the site folder is ever published.
- **What wrangler can see:** it gets only the Cloudflare keys and the system variables it
  needs to run. It never sees the Discord token.
- **How it runs:** one upload runs at a time. If the site changes during an upload, the bot
  uploads once more afterwards. An upload taking over 3 minutes is stopped. A failed upload is
  retried every 10 minutes until it works.
- **Logs:** the log says "Site published to Cloudflare" after each upload. If an upload fails,
  the log shows the end of wrangler's output, with the token removed.
- **Scratch folder:** wrangler runs in a `.wrangler-work` folder next to `.env`. The bot's
  folder path must not contain `& | ^ % " < >`, otherwise publishing is switched off.
- **Turned off:** if any key is missing, the startup log says publishing is off and the site
  is only written locally.

### Sign in with Discord
The bot can serve the website itself, so server members can sign in and see **My page**: their
own wishlist, showcase, builds and farms. There they can add uniques, change priority, mark them found and
remove them, with the Discord list updating to match. They can also paste an item to showcase
it, edit its note and remove it. The Cloudflare copy of the site has no sign-in unless
`BACKEND_URL` is set (see below). The steps here try it on your own computer.

**Showcase on My page:** it works like `/showcase add`, so showcasing a unique this way doesn't
mark it found. "Also post it in #showcase" posts the usual card, without pinging anyone.
Removing an item deletes its post. Editing a note changes the website only. Each player can add
10 items an hour.

**Keeping up to date:** the bot updates the website a few seconds after anything changes, and
open pages check for new data every 30 seconds while visible, and when you return to the tab.
Signed-in members get the bot's own copy, so their changes show without waiting for the
Cloudflare upload.

**Farming on My page:** at the bottom, with the same picks as `/farming`. Each tick or untick
saves straight away.

**Builds on My page:** add a build from a link or PoB code (like `/build add`; files stay
Discord-only), tick its build-enabling uniques, or remove it. **Set as playing** picks the build
that gives you your class colour, icon and label across the site, including your home page entry
even if you're on the ladder. Without a pick, your newest build counts. Each player can add 20
builds an hour.

**Remove** on My page takes a unique off your wishlist even if your builds want it, and updating
a build doesn't bring it back. Add it again (on My page or with `/want`) to restore it.

1. In the [Developer Portal](https://discord.com/developers/applications), open your bot's
   application, then **OAuth2**.
2. Under **Redirects**, add `http://localhost:8080/auth/callback` and save.
3. Copy the **Client Secret** into `.env` as `DISCORD_CLIENT_SECRET` (resetting it shows a new
   one). It's a password, so never share it.
4. Add `PUBLIC_URL=http://localhost:8080` to `.env`, restart the bot, and open that address. Use
   it exactly: sign-in fails from `127.0.0.1` when `PUBLIC_URL` says `localhost`.

| Key | What it is |
|---|---|
| `PUBLIC_URL` | The address people open. It must be `https://`, except for localhost. |
| `DISCORD_CLIENT_SECRET` | The application's client secret. |
| `WEB_ADDR` | Where the bot listens. The default, `127.0.0.1:8080`, only accepts connections from the same computer. |

Sign-in only asks Discord who you are (the `identify` permission), and only members of your
server get in. A sign-in lasts 7 days, including through bot restarts. Putting this
on a server needs HTTPS in front of the bot. To keep your Cloudflare Pages address, set
`BACKEND_URL` to the bot's own HTTPS address: [docs/dokploy.md](docs/dokploy.md#my-page-sign-in)
has the steps for Dokploy.

## Starting fresh for a new league

To clear everything players have entered (builds, wishlists, found uniques, showcases and farm
picks) while keeping the channels, settings and `/account link` links:

1. Close the bot's window to stop it.
2. In PowerShell, from the repo folder, run
   `rust\target\release\poe2bot.exe --wipe-player-data`, type `WIPE` and press Enter. A dated
   backup (`poe2bot-backup-YYYYMMDD-HHMMSS.db`) is saved next to the database first.
3. Start the bot as usual. It posts an empty wishlist and the website empties within a minute.

Old showcase and found-unique posts stay in their Discord channels; delete those by hand if
you want the channels clean.

## Running the tests

From the `rust` folder (after building the website):

```powershell
cargo test
```

For the website, from the `rust\site\app` folder:

```powershell
npm test
```

## Credits and licence

This is a fan project. It isn't affiliated with or endorsed by Grinding Gear Games.
Path of Exile names, game art and item text belong to Grinding Gear Games.

- Item pictures come from the [RePoE](https://repoe-fork.github.io/poe2/) game-file export;
  links go to the [community wiki](https://www.poe2wiki.net).
- The item cards use the Fontin SmallCaps font by [exljbris](https://www.exljbris.com).
- Other sites' icons and logos belong to their owners.

The code is under the [MIT licence](LICENSE). The licence doesn't cover the font, game art,
other sites' icons and logos, or the third-party files in `.agents/`.
