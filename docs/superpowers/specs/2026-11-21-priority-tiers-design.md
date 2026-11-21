# Priority Tiers, Compact List, Tiered Filter, Stale Builds — Design (short)

Date: 2026-11-21. Builds on the tracker and catalog designs.

## Intent
With ~30 players the shared list gets too long. Separate the uniques a build needs to work
("build-enabling") from "nice to have", show the important ones prominently, compress the rest,
and drop wants from builds nobody is playing any more. The user's main constraint is that none of
this should be a hassle for players.

## Decisions
- **Tier per want:** each wanted row has `core` (build-enabling). It defaults to off. A unique is
  build-enabling on the shared list if *any* player who still needs it marked it core.
- **Setting it (low hassle):**
  - after `/build add`, the reply has a multi-select "Which of these does your build need to work?"
    showing the build's uniques (first 25). It's optional, only the build's owner can use it, and it
    times out after 15 minutes.
  - `/want <unique> [core]` sets the tier when adding by name.
  - `/priority <unique>` toggles the tier for all of the player's wants of that unique.
- **Shared list:**
  - The header gives the counts: `N build-enabling · M nice-to-have · P players`.
  - The 🔥 build-enabling section has one line per item, sorted by number of players (most first),
    then by slot and name. It shows `[n]` when n ≥ 2 players want the item.
  - The ✨ nice-to-have section has one line per slot, listing `Name (k)`, where k is shown when ≥ 2
    players want the item. Player names are left out here (`/unique` shows them).
  - Lines too long for one message are wrapped at commas, never cut.
- **Loot filter:**
  - The build-enabling bases get a loud block (size 45, beam, sound, minimap star) placed first.
  - The nice-to-have bases that aren't already in the core block get a quieter block (size 40,
    border, small minimap icon, no beam or sound).
- **Stale builds:**
  - A build untouched (not added or replaced, and with no `/found` or `/want` activity by its owner)
    for 21 days is "stale".
  - The bot DMs the owner with a **Keep it** button, which resets the clock. If the owner doesn't
    respond within 3 days, the build is removed.
  - Builds of members who have left the server are removed right away.
  - If DMs are closed, the build is removed after the same 3-day grace period.
  - The check runs every 6 hours. Wishlists are treated as builds.

## Approaches
- Two tiers set by the player (chosen): simple, and the player knows their build.
- Auto-detect build-enabling uniques from guide text: unreliable across PoB and Maxroll. Rejected.
- Voting or admin-curated priority: too much hassle for 30 people. Rejected.

## Left to the builder
Exact embed and button wording, filter colours, migration details.
