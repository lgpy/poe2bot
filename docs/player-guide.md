<!-- Player guide. The bot's /guide command embeds this file: each "MESSAGE n" block becomes one embed (the first heading is its title). Keep each block under 4000 characters and the whole guide under 6000. -->

<!-- ===== MESSAGE 1 ===== -->
# How to use the league bot

The bot keeps one shared **wanted list** of every unique our builds need, so whoever finds one knows who to hand it to.
Everything is also on the website: **https://fat-ark-board.pages.dev**

## 1. Add your build
Type `/build add` and give it **one** of these:
• a **pobb.in**, **poe.ninja** or **pastebin** link to your Path of Building
• a pasted **PoB code**
• a **.build file** from Maxroll or Mobalytics (download it from their planner, then attach it with the `file` option)

The bot reads every unique in every stage of the build and adds them to the list under your name.
Re-adding a build with the **same name** updates it (your picks are kept).

## 2. Mark what your build needs to work
Right after adding, pick the uniques your build **can't work without** from the dropdown. They go to the top of the list as **build-enabling**; the rest are "nice to have". Change one later with `/priority`.

## 3. Got it? Tick it off
`/found <unique>` — removes it from your list (start typing, pick from the suggestions)
`/unfound <unique>` — undo
Found items stay found, even for builds you add later.

<!-- ===== MESSAGE 2 ===== -->
## Want something that isn't in a build?
`/want <unique>` — add any unique to your wishlist by name (set `core: True` if your build needs it)
`/unwant <unique>` — take it off again

## Look things up
`/unique <name>` — picture, base type and who wants it
`/build list` — your builds and what's still missing (found items are ticked)
`/builds` — what everyone is playing, by class (`class:` to filter)
`/farms` — what everyone is farming

## Tell us what you're farming
`/farming` — tick the mechanics you're running right now (Breach, Delirium, Ritual…), untick when you stop.

<!-- ===== MESSAGE 3 ===== -->
## Quick start
1. `/build add` your build
2. Pick your must-haves from the dropdown
3. `/farming` what you're running
4. Check the list or website before you vendor a unique

Questions or something broken? Ping an admin.
Run `/guide` any time to see this again.
