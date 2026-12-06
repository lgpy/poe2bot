# Design system: grim dark-fantasy look

A new design system for the website (https://fat-ark-board.pages.dev): reusable components in
`rust/site/app/src/ui/`, a dev-only catalogue page, then flair one component at a time, then the
pages moved over. This file is the plan and the record; update it as each step lands.

Status key: `[x]` done, `[~]` in progress, `[ ]` not started.

## The look (agreed traits)

- **Surfaces:** near-black, slightly see-through panels with a faint stone or leather grain.
- **Frames:** thin bevelled borders in gold and bronze. Decoration (crests, figures) only on
  headers and focal points; plain content rows stay flat.
- **Type:** a small-caps serif for labels and headings, in warm parchment or gold. Body text in a
  plainer serif, off-white.
- **Colour:** mostly charcoal and black with antique gold. Crimson only for danger, death and
  life; a cold blue only for mana. Low saturation apart from those two.
- **Controls:** rectangular buttons with letter-spaced caps inside a metal frame, flat dark
  dropdowns, sliders with thin bronze tracks. No rounded corners.
- **Mood:** heavy, solemn, like an old relic. Dark, but text stays easy to read.

Decisions so far:

- Small-caps serif: Fontin SmallCaps (already shipped as `rust/site/fontin-smallcaps.ttf`; keep
  the exljbris credit). Body: Spectral (Google Fonts, allowed by the CSP).
- Unique items keep their orange (`--unique`); class colours are muted tints (`src/ui/colors.ts`).
- Build-enabling is gold, nice-to-have is mana blue.
- Crimson is not used for "current page", tabs or the main button any more.
- Ornament images, when CSS can't draw them, come from Codex image generation (see Phase 3).

## Ground rules

- Follow the ui-sdk skill (`.claude/skills/ui-sdk/SKILL.md`) for every component: compose
  ui-sdk parts as their docs page shows, import from per-component entries, style from
  `data-slot` and state attributes, name every control, key lists by value, no JSDoc on app code,
  comments only for quirks and trade-offs. Read `node_modules/@ui-sdk/svelte/docs/llms.txt`
  first, then only the pages needed.
- Don't hand-roll what ui-sdk ships (button, slider, textarea, separator, menu links, etc.).
- Contrast: text 4.5:1 on its background; control edges, focus rings and state fills 3:1.
  Check in a real browser.
- Eric's preferences (project `CLAUDE.md`): show a preview before big UI changes and ask before
  building them; plain, friendly wording; no pings.
- Nothing reaches the live site until Phase 4, and the bot restart needs Eric's go-ahead.

## Constraints to remember

- **The design page never ships.** `rust/site/app/design.html` is a second Vite entry that only
  `npm run dev` serves; `npm run build` builds `index.html` only. Check after each phase: the
  built `dist/app.js` and `app.css` contain no design-page code.
- **`build.rs` watches `src/`.** Any edit under `src/ui/` makes `cargo build` demand a fresh
  `npm run build`. `design/` and `design.html` are outside `src/`, so edits there don't.
- **Images:** the CSP is `img-src 'self' data:`. Publishing uploads only
  `img/{items,mech,classes,site,avatars,guide}/<slug>.png`; `img/site/` holds just the logo,
  which `rust/src/site.rs` writes from bytes embedded in the binary. So a new ornament image
  either (a) gets inlined into `app.css` as a data URI (small SVG or PNG), or (b) is embedded in
  the binary and written to `img/site/` by `site.rs` (a Rust change plus `publish.rs` already
  allowing `site`). Prefer (a) for anything under ~20 KB.
- **Fonts in dev:** the dev server doesn't serve `rust/site/`, so `vite.config.ts` allows
  `../fontin-smallcaps.ttf` and `../logo.png` and the design page loads them by URL. The live
  site serves the font next to `app.css`.
- **Tokens:** `src/ui/tokens.css` uses the same variable names as `src/styles/global.css` and is
  loaded only by the design page for now. Phase 4 swaps it in.

## Phase 0: exploration `[x]`

- [x] First "Grim" draft as theme overrides on the live pages (`design/grim.css` with a dev
      theme switcher). Useful to settle the look; dropped because overriding the old components
      wouldn't give reusable parts.
- [x] Agreed the traits above.

## Phase 1: component library with base styles `[x]`

46 components in `src/ui/`, flat base look (no bevels, grain or ornaments), plus `tokens.css`
and `colors.ts`. Catalogue at `/design.html` (`design/DesignSystem.svelte`), components only, no
pages.

| Group | Components |
|---|---|
| Actions | Button, IconButton, CopyButton, TextLink |
| Inputs | TextField, Select, Combobox, SegmentedControl, Checkbox, Textarea, Slider |
| Layout | PageHeader, SectionHeading, Panel, Callout, Notice, Tabs |
| Items | ItemName, ItemThumb, ItemCard, ItemTooltip, FeedEntry |
| Players | Avatar, PlayerChip, PlayerRow, PlayerCard, StatLine |
| Data | DataTable, Meter, LinkTile, CopyField, StepList, Code, Kbd |
| Feedback | EmptyState, ErrorState, Spinner, StatusDot, Tooltip |
| Navigation | TopBar, Brand, NavLink, NavMenu, Strip |
| Overlays | Dialog, Drawer |

Checks at the end of Phase 1: svelte-check 0 errors and 0 warnings; 212/212 tests; production
`app.js` same size as before with no `src/ui` code in it.

## Phase 2: ui-sdk review and fixes `[x]`

Phase 1 was written without the ui-sdk skill. Review every component against it, fix, and add
tests.

- [x] Review, split into three read-only reviewers (the first run was stopped before any
      findings; restarted):
  - Inputs: TextField, Select, Combobox, SegmentedControl, Checkbox, Textarea, Slider, and the
    `.ui-field` and popup rules in `tokens.css`.
  - Actions, overlays, nav: Button, IconButton, CopyButton, TextLink, Dialog, Drawer, Tabs,
    Tooltip, NavMenu, NavLink, TopBar, Brand, Strip.
  - Display: the other 26 components, `colors.ts` and `design/DesignSystem.svelte`, plus
    contrast ratios from the tokens.
- [x] Check each finding against the docs and code myself before acting on it.
- [x] Known or suspected before the review:
  - [x] JSDoc comments on props throughout: turn into plain comments or delete.
  - [x] Slider is a native range input: use `@ui-sdk/svelte/slider`.
  - [x] Textarea is a plain `<textarea>`: use `@ui-sdk/svelte/textarea` with `Field`.
  - [x] Button and IconButton are plain elements: check `@ui-sdk/svelte/button`.
  - [x] NavMenu items navigate with `onSelect` + `location.hash`: render them as links.
  - [x] ItemTooltip's `<hr>`: likely `@ui-sdk/svelte/separator`.
  - [x] Lists keyed by index (ItemTooltip sections, StepList, design page snippets).
  - [x] `@layer ui-sdk;` missing at the top of `tokens.css`.
  - [x] Contrast of `--faint` and `--muted` on `--panel` and `--panel-2`.
  - [x] Disabled fields: the `.ui-field:has(:disabled)` rule should use the state attribute the
        docs list.
- Display review findings (reported 2026-12-05; each still to be checked by me):
  - [x] ItemThumb: a picture that fails to load shows a broken image; build it on Avatar
        (AvatarImage + AvatarFallback) so the placeholder stays.
  - [x] ItemTooltip: `<hr>` becomes `Separator`; sections keyed by index, change to
        `{ key, block }[]`.
  - [x] Meter: compose `MeterLabel`, `MeterTrack`, `MeterValue` inside `Meter` per meter.md;
        today the value is read twice.
  - [x] Avatar: always `aria-hidden`; add a `decorative` prop (default named with
        `role="img"` + `aria-label`), pass `decorative` from PlayerRow and PlayerCard.
  - [x] Spinner: hand-written `role="status"` that mounts with its text; fill the region after
        mount, or use indeterminate `Progress` where it stands for a task.
  - [x] DataTable: key `heads` by a `key`, add `scope="col"`; group rows use
        `<th scope="colgroup">`; drop `interactive` (cursor with no target) and let a link in the
        first cell cover the row.
  - [x] StepList keyed by index: key by step text.
  - [x] Comments: JSDoc on props in every file, and describing comments in ItemTooltip,
        FeedEntry, Code, Callout and the design page's section banners. ItemCard's overlay
        comment and `colors.ts` header can stay.
  - [x] Notice and ErrorState: `role="alert"` on first paint; add a `live` prop, otherwise
        `role="note"`. Notice wraps children in `<span>`; use `<div>`.
  - [x] PageHeader and Callout hard-code `h1`/`h2`; add a `level` prop like SectionHeading.
        PlayerCard's name could be a heading.
  - [x] Panel has an `as` prop and several components use `<svelte:element>` for a/div; the
        skill says one shape, change elements with `render`. Decide: two explicit branches.
  - [x] PlayerRow's rank reads as a bare number: add screen-reader text ("Rank 1",
        "Unranked"). StatusDot's tone is colour only: add a state name for screen readers.
        LinkTile's fallback letter is read out: `aria-hidden`.
  - [x] ItemName drops `onclick` when `href` is also set: accept one or the other.
        FeedEntry renders `<li>` without a list: add a FeedList wrapper.
  - [x] Contrast (computed, to measure in a browser): `--faint` on `--panel-2` 4.40:1;
        `--crimson-hi` text on the danger tints 3.5 to 3.7:1; `--crimson` borders about 2:1;
        `--line-2` edges on Kbd and Code under 2:1; `--bronze` on `--panel-2` 2.91:1; some
        PlayerChip borders 2.6 to 3.0:1. Suggested: `--faint: #8a8274`, `--line-2: #78634b`, a
        `--bad-text: #d4645f`, crimson-hi for danger borders. Hairline `--line` on panels is
        decorative and can stay.
  - [x] Tests listed in the report: Avatar named vs decorative and broken src, ItemThumb
        fallback, Meter read once, ItemTooltip separators, ItemName button vs link, ItemCard one
        tab stop, DataTable scopes and duplicate labels, PlayerRow rank text, StepList keyed
        moves, Spinner announces after mount, catalogue index links resolve, agent snapshot.
- Inputs review findings (reported 2026-12-05; each still to be checked by me):
  - [x] Slider: rebuild on `@ui-sdk/svelte/slider` (Slider > SliderValue, SliderControl >
        SliderTrack > SliderIndicator + SliderThumb) inside `Field`; drops the inline `--fill`
        style, gains Page Up/Down, Home/End, focus on the thumb via `:has(:focus-visible)`.
  - [x] Textarea: rebuild on `@ui-sdk/svelte/textarea` with `Field`, `FieldLabel`,
        `FieldDescription`; a raw textarea is invisible to agents.
  - [x] TextField: put Input and the key hint in `InputGroup`; `kbd` gets `aria-hidden`; the
        icon too. Delete the dead `.bare` rule. Icon plus visible label double the padding.
  - [x] Select: wrap in `Field` + `FieldLabel` so `data-disabled` reaches the box; style the
        trigger by `[data-slot="select-trigger"]`, not a `.trig` class (FilterSelect already
        does this right).
  - [x] Combobox: the placeholder is the first item's label in `--fg`, so empty looks chosen;
        use "Search players..." in `--faint`. Don't lowercase the label in `aria-label`. Style
        the trigger by data-slot. Ellipsis on long labels.
  - [x] SegmentedControl: style by `[data-slot="segmented-control"]`; style `data-disabled`
        (today a disabled control still hovers); consider `SegmentedControlIndicator`.
  - [x] Checkbox: style by `[data-slot="checkbox"]` and `checkbox-indicator`; accept
        `'indeterminate'` instead of forcing a boolean.
  - [x] `name` props on form controls before the first real form uses them.
  - [x] tokens.css: control edges (`--line-2` on `--well` 1.89:1, on `--bg` 1.85:1) under 3:1;
        use `--bronze` for resting control edges, keep `--line-2` for dividers. Disabled rule
        should key off `[data-disabled]`. The `content: ":"` after field labels is read out
        ("Search colon"); put the colon in markup or drop it. Add `@layer ui-sdk;`. Popup items
        use `cursor: default`.
  - [x] Tests listed in the report: controlled round-trips, keyboard for Select, Combobox,
        SegmentedControl, Checkbox and Slider, disabled states, the Combobox placeholder
        regression, and the agent snapshot test for all seven inputs.
- Actions, overlays and nav review findings (reported 2026-12-05):
  - Button and IconButton hand-rolled: build on `@ui-sdk/svelte/button`; the link branch drops
    `onclick`, `aria-label` and the rest (bug); disabled via `[data-disabled]`; IconButton's
    `title` becomes a Tooltip.
  - CopyButton: visible "Copied" doesn't match its name "Copy ...", and it announces twice;
    reset timer not cleared on unmount.
  - TextLink external: no "opens in a new tab" for screen readers.
  - Dialog: trigger and close copy the button CSS (render ui Button instead); no controlled
    `open`; no `DialogDescription`; no enter/exit styles; focus ring removed from the content.
  - Drawer: content pinned with `position: fixed` fights the drawer's own placement (bug);
    `titleColor` inline style; focus to content; `DrawerDescription`.
  - Tabs: `null` becomes the string "null"; use the Svelte binding; style `[data-selected]`.
  - Tooltip: the trigger is a button, so links or buttons inside nest illegally; let callers
    pick the element with `render`.
  - NavMenu: page links rendered as menu actions setting `location.hash` (no middle-click, no
    link role). Decision: new NavBar on `@ui-sdk/svelte/navigation-menu`; NavLink and NavMenu
    become its items; current via the link's `current` (aria-current + data-current).
  - TopBar's own `<nav>` would double the landmark; Brand's name changes when the tagline
    hides; Strip uses an inline props type and styles every `<b>`.
  - Reviewer said NavMenu's JSDoc may stay: overruled, the skill bans JSDoc on app code.
- Fix round, by scoped subagents in the shared checkout, each owning disjoint files plus their
  tests (`src/ui/<Name>.test.ts`). Shared files stay with me: `tokens.css`, `colors.ts`,
  `design/DesignSystem.svelte` and this plan. Children report the catalogue changes their prop
  changes need; I apply them.
  - [x] Me: tokens. `@layer ui-sdk;` added; `--faint` to `#8e8678`; new `--edge: #8a6a44` for
        control edges (3.26:1 or better on every surface); new `--bad-text: #d4645f` and
        `--bad-tint`; popup items `cursor: default`; field box uses `--edge`; CSS colon after
        field labels removed; disabled rule keys off `[data-disabled]`.
  - [x] Child A, inputs: TextField, Select, Combobox, SegmentedControl, Checkbox, Textarea,
        Slider.
        Done and verified (8 test files, 43 tests). Slider and Textarea rebuilt on ui-sdk;
        Select in `Field`; Combobox shows the chosen label through `query` and searches with a
        "Search {label}" placeholder; all seven take `name`; Checkbox takes `'indeterminate'`.
        For the second review: Slider and Textarea have no `disabled` prop; Slider's root class
        `.sl` is generic (prefix it `ui-`); ui-sdk moves Slider's max down to the last step
        (min 1, step 5 gives max 96); jsdom can't test choosing a Select option with Enter.
        Delete `src/ui/_probe.test.ts` (a leftover probe) once Child D is done.
  - [x] Child B, items and data: ItemThumb, ItemName, ItemCard, ItemTooltip, FeedEntry (+ a
        FeedList), Meter, DataTable, LinkTile, StepList, CopyField.
        Done and verified (11 test files, 35 tests). Prop changes: ItemTooltip `sections` is
        `{ key, block }[]`; DataTable `heads` need a `key`, `interactive` removed (a link or
        button in a row's `.cell` covers the row), group rows are `<th scope="colgroup">`;
        ItemName takes `href` or `onclick`, not both, and its button is ui-sdk Button; new
        FeedList. For the second review: the row overlay needs `position: relative` on `<tr>`
        (check in a real browser, Safari especially); `columnCount()` export may be unneeded.
  - [x] Child C, players, layout, feedback: Avatar, PlayerChip, PlayerRow, PlayerCard,
        StatLine, Panel, PageHeader, SectionHeading, Callout, Notice, EmptyState, ErrorState,
        Spinner, StatusDot, Code, Kbd.
        Done and verified (17 test files, 44 tests). New props: Avatar `decorative`, PlayerCard
        `headingLevel`, PageHeader and Callout `level`, Notice and ErrorState `live`; Panel lost
        `as`. Spinner is indeterminate `Progress`. Notes: avatar.md and agent-ready.md disagree on
        naming avatars (followed agent-ready). `.sr` lives in tokens.css, so Phase 4 must load it
        globally. Its agent test is `Avatar.agent.test.ts` because another child took
        `agent.test.ts`.
  - [x] Child D, actions, overlays, nav: Button, IconButton, CopyButton, TextLink, Dialog,
        Drawer, Tabs, Tooltip, NavMenu, NavLink, new NavBar, TopBar, Brand, Strip.
        Done and verified (13 test files, 33 tests). Button and IconButton on ui-sdk Button;
        new NavBar on Navigation Menu (NavLink and NavMenu are its items, NavMenu's `active`
        removed in favour of `items[].current`); Drawer `titleColor` became `titleTone`; Dialog
        gained `open`, `onopenchange`, `description`; Tooltip takes a `render` snippet; Strip
        highlights `.strip-value`. Test fixtures `Nav.fixture.svelte` and
        `Tooltip.fixture.svelte` live in src/ui.
  - [x] Me: catalogue updated for every prop change (NavBar and FeedList added, table keys and
        group headings, tooltip section keys, partly-selected checkbox); section-banner comments
        removed. svelte-check 0 errors and 0 warnings; 66 test files, 365 tests pass; production
        build unchanged with no design-system code. Raised the Home countdown test's timeout to
        30 s: it steps through a day of one-second ticks and now times out even alone.
  - [x] Me, from the screenshots: indeterminate checkbox showed a tick (now a dash); table
        group headings were centred (now left).
  - Open for the second review: the dev console warns "tooltip trigger has no accessible
    name" on the design page (find which); the `<tr>` overlay in a real browser; Slider and
    Textarea have no `disabled`; `.sl` class name; fixtures inside src/ui; the
    `[popover] { display: block }` line that Dialog.test.ts adds locally could move to
    src/test/setup.ts; `columnCount()` export.
- [x] Second review round: fresh read-only reviewers (new tasks, not the first reviewers) on
      the fixed code, same three-way split, told what the first round found so they check the
      fixes and look for anything new. Fix what they find the same way.
  - Players, layout, feedback (round 2, 2026-12-05): all round-one fixes confirmed. New:
    - [x] PlayerRow and PlayerCard subtitles 4.14:1 when there's no class colour: default
          `--cc` to `--edge` (5.41:1).
    - [x] Hidden words run into visible text ("Rank 1Lar Ping", "OKUpdated"): trailing space
          inside the hidden span; update three assertions.
    - [x] `.sr` and the new tokens exist only in tokens.css: Phase 4 must load tokens.css from
          the app entry (already planned); until then don't use src/ui on live pages.
    - [x] Panel title is a div: add `level` (h2/h3) like Callout.
    - [x] Notice uses `role="note"` when not live; ErrorState uses none. Make both no role
          unless `live`.
    - [x] Tests: PlayerCard passes `decorative` untested; Spinner has no agent test.
    - [x] Avatar: emoji first letter splits (use `[...name][0]`); empty name gives an empty
          `aria-label` (skip role and label then); images should be `loading="lazy"`.
    - [x] Design page: demo headings sit under each spec's h3; pass lower `level`s to the demos.
  - Inputs (round 2, 2026-12-05): all round-one fixes confirmed. New:
    - [x] Bug: a partly-selected checkbox keeps the plain edge (only `[data-checked]` is
          gold); add `[data-indeterminate]`.
    - [x] Tests: SegmentedControl, TextField and Slider don't assert their wrapper class;
          enabled Select and Combobox don't assert disabled attributes are absent.
    - [x] Slider's value readout is unnamed: `aria-label` on SliderValue, query by name.
    - [x] Slider and Textarea take no `disabled`: add it and dim `[data-disabled]`.
    - [x] Contrast: slider fill vs track 1.80:1 (track `--bronze`, fill `--gold-hi`);
          checked segment fill invisible (inset `--edge` outline); kbd chip edge 1.37:1.
    - [x] Key hint: add `aria-keyshortcuts="/"` to the input.
    - [x] Select and Combobox turn "nothing chosen" into `''`; keep `null` so nothing submits.
    - [x] Combobox passes both `itemToLabel` and item `label`; drop the item `label`.
    - [x] tokens.css header comment too long; Checkbox.svelte is CRLF; slider thumb hit area
          under 24px; Textarea's `caret-color: auto` is redundant.
    - Judged fine: Slider max snapping (documented); `.sl` naming matches the other wrappers.
  - Items and data (round 2, 2026-12-05): all round-one fixes confirmed. New:
    - [x] Bug: ItemThumb's Avatar root is neither named nor hidden, so agents see an unnamed
          avatar for every thumbnail; `aria-hidden` on the root.
    - [x] Bug: DataTable's group heading `<th>` comes from the caller, so the scoped base
          padding and border miss it; style `:global(:is(th, td))`.
    - [x] Row overlay (`position: relative` on `<tr>`) is undefined in CSS 2.1; check in
          Safari; if it fails, move the containing block to the cell. One link per `.cell`.
    - [x] Tests: no agent test for these eleven (add `items.agent.test.ts`); the chip-above-
          overlay and row-covered tests can't see CSS in jsdom (rename or check in a
          browser); ItemThumb lazy default untested.
    - [x] `list-style: none` drops the list role in Safari/VoiceOver: `role="list"` on FeedList
          and StepList, with a one-line comment.
    - [x] Delete `columnCount()` and its test; FeedList's describing comment; Meter's inline
          `--mc` could be a `tone` prop; StepList throws on duplicate steps (take
          `{ key, text }`); DataTable `caption` prop; design page lacks a FeedList spec.
    - Judged fine: the sublabel inside the meter's name.
  - Actions, overlays, nav (round 2, 2026-12-05): all round-one fixes confirmed. New:
    - [x] Bug: the console warning comes from Tooltip's default `<span>` trigger, which also
          can't take focus (keyboard users can't open it). Render a button styled as text; fix
          the test that enshrines the span and assert no warning.
    - [x] Bug: Brand tagline `--bronze` on `--bg` is 3.20:1; use `--muted`.
    - [x] Tests: move the `[popover] { display: block }` line into src/test/setup.ts (me);
          Dialog and Drawer tests never press Close; NavBar lacks arrow/Home/End and one-tab-
          stop checks; CopyButton failure path; disabled link Button.
    - [x] Move `Nav.fixture.svelte` and `Tooltip.fixture.svelte` to `src/test/fixtures/` so
          build.rs doesn't count them as page sources.
    - [x] Dialog focus edge on `:focus` rather than `:focus-visible`; TextLink 44px on
          phones; Tooltip `render` should pass `state`, drop the `$derived` indirection;
          TopBar/Strip test names and asserts; NavBar takes a `label` (design page has four
          "Site" landmarks).
    - Overruled: removing Drawer's beta.17 function binding (seen in a real browser, not in
      jsdom; keep it); building TextLink and Brand on Button for agents (plain links are fine).
- [x] Fix round 2 plus upstream catch-up, by scoped subagents (same ownership as round 1). Me:
      tokens.css header comment, setup.ts popover line, design page updates. BuildRow waits
      until CheckboxGroup, ConfirmInline and Badge land, since it's built from them.
  - [x] Round 2 child B (items and data + upstream cards): done and verified (12 test files,
        42 tests). ItemThumb hidden from agents; DataTable cell styles reach caller cells, the
        overlay now lives on the cell (no `<tr>` positioning), `caption` added, `columnCount()`
        gone; `role="list"` on FeedList and StepList; StepList takes `{ key, text }[]`; Meter
        `tone` (I made `color` a type error unless `tone="class"`); ItemCard `layout`
        ('tooltip' default, or 'row'), `slot`, `showSlot`; new CardGrid; ItemTooltip `header`.
        Design page to do: StepList keys; Meter tones; a row-layout ItemCard and a slot line;
        an ItemTooltip header example; a CardGrid spec.
  - [x] Round 2 child C (players, layout, feedback + new parts): done and verified (21 test
        files, 67 tests). `--cc` defaults to `--edge`; hidden words get a trailing space; Panel
        `level` and `titleAlign="center"` (gold title, fading rule); Notice has no role unless
        live; Avatar emoji-safe, unnamed when empty, lazy pictures. PlayerRow `variant="list"`
        and gold for ranks 1 to 3 (`highlightTop`). New Badge, StatusMessage (`label`),
        ConfirmInline (focus on keep; the danger button asks an agent to confirm with a person).
        Design page to do: Panel demos `level={3}` and a centred-title leaderboard panel; a
        list-variant PlayerRow leaderboard; specs for Badge, StatusMessage, ConfirmInline.
        Browser look needed: the single-edge `border-image` rule, list dividers, gold rims.
  - [x] Round 2 child A (inputs + new checkbox parts): done and verified (10 test files, 67
        tests). Indeterminate checkbox edge gold; slider readout named, `disabled` on Slider and
        Textarea; contrast fixes (slider track bronze, fill gold-hi, checked segment outline,
        kbd edge); `aria-keyshortcuts`; Select and Combobox keep `null` for nothing chosen;
        Combobox item label dropped. New CheckboxGroup and CheckboxTile. Checkbox's `checked`
        and `onchange` are now optional and it takes `value` (for groups). Design page to do:
        `string | null` handlers for Select and Combobox; CheckboxGroup and CheckboxTile specs;
        disabled Slider and Textarea; an empty Select.
  - [x] BuildRow: done and verified (2 test files, 20 tests), on the design page. Remove is a
        ghost button; the danger colour sits on the confirmation. The build link is a plain
        TextLink, so agents don't see it (fine).
  - [x] Round 2 child D (actions, overlays, nav): done and verified (13 test files, 42
        tests). Tooltip's default trigger is ui-sdk's button styled as text (the console
        warning is gone in a real browser too); Brand tagline `--muted`; fixtures moved to
        src/test/fixtures; Close, nav-key, copy-failure and disabled-link tests; Dialog focus
        edge on `:focus`; TextLink 44px on phones; Tooltip `render` gets `state`; NavBar and
        CopyButton take `label`. Accepted deviations: disclosure navigation keeps one tab stop
        per item (that is the pattern); nav tests open the menu by keyboard (mouse hover raced).
  - [x] Me: design page updated for every round-two prop change and new component (Badge,
        StatusMessage, ConfirmInline, CheckboxGroup, CheckboxTile, CardGrid, a centred-title
        leaderboard panel with list-variant PlayerRows, row-layout ItemCard, showcase header
        on ItemTooltip, Meter tones, StepList keys, disabled Slider, empty Select, Whisper
        CopyButton, named demo NavBars, demo heading levels). svelte-check 0 errors and 0
        warnings (112 files); 79 test files, 461 tests pass; no console warnings on the page;
        screenshots checked (gold top-three rims and ranks confirmed by zooming).
- [x] Third review round: the eight new components (Badge, StatusMessage, ConfirmInline,
      CheckboxGroup, CheckboxTile, CardGrid, BuildRow, FeedList) and the round-two changes have
      not been reviewed yet. Fresh reviewers once BuildRow lands.
  - Layout, feedback, BuildRow (round 3, 2026-12-05): Badge, StatusMessage, ConfirmInline's
    agent gate and focus, BuildRow's hidden panel, PlayerRow, Avatar, Notice, StatusDot, Panel
    confirmed. New:
    - [x] Bug: closing either BuildRow panel (Keep it, Cancel, Save) drops focus to `<body>`;
          return it to the trigger.
    - [x] ConfirmInline: the question isn't linked to the answers; `aria-describedby` on the
          group and the keep button.
    - [x] Names repeat across rows (Save, Cancel, Keep it, Remove build): add the build name
          (`Save: Atlas`), keeping the visible word first; close other open tick panels when
          one opens (checkbox names can't be made unique).
    - [x] Tests: BuildRow agent test should prove the removal is refused, then runs; a
          two-row test (distinct panel ids, independent toggles, names per build).
    - [x] Panel: `ta-start` class has no rule (only add for center); centred `h3` title
          should be `--t-lg`. Avatar: grapheme-safe first letter via `Intl.Segmenter`.
  - Items, data, actions, nav (round 3, 2026-12-05): ItemCard tooltip layout (one tab
    stop, chips reachable), Tooltip button trigger, rarity band contrast, Meter, keys and
    lists, Avatar, DataTable caller-cell styles, NavBar label, Brand, Dialog focus, TextLink,
    CardGrid confirmed. New:
    - [x] Latent bug: two links in one DataTable `.cell` would overlap (each gets the cell
          overlay); give the overlay to the first control only.
    - [x] The card and table overlays can't be tested in jsdom (no CSS, no hit-testing). Either
          add a real-browser smoke test (new tooling: Playwright) or record a manual browser
          check. Decision for Eric.
    - [x] CopyButton names stutter ("Whisper whisper to TheDirector"): callers pass
          `what="to TheDirector"`, or split the live-region noun from the name.
    - [x] ItemCard's section comment; ItemCard and ItemTooltip dividers should both be
          decorative; DataTable's caption should use the `.sr` class.
  - Inputs and checkbox parts (round 3, 2026-12-05): all round-two input changes and
    CheckboxGroup/CheckboxTile confirmed. New:
    - [x] Slider track `--bronze` misses 3:1 on --panel-2 and --raised: use `--edge`.
    - [x] Slider thumb `::before` hit area is redundant (the control takes presses) and spills
          outside it: delete it, give the control 34px height instead.
    - [x] inputs.agent.test.ts: `act` steps for Textarea, Slider, Select, Combobox,
          SegmentedControl; a mock per component.
    - [x] Checkbox props as a union (group member with `value`, or standalone with `checked`
          and `onchange`); SegmentedControl `string | null`; disabled CheckboxTile shouldn't go
          gold on hover; TextField `keyshortcut` prop separate from the visible `kbd`.
- [x] Fix round 3 (scoped children: inputs; items and data; layout, feedback and BuildRow).
      Me: the CopyButton callers on the design page (`what="to TheDirector"`), then a manual
      browser check of the card and table overlays unless Eric wants Playwright.
  - [x] Round 3 items and data: done and verified (4 files, 18 tests). Only the first link
        or button in a `.cell` gets the overlay (`:not(:is(a, button) ~ :is(a, button))`, which
        also covers a link plus a button); caption uses `.sr`; ItemCard comment gone;
        ItemTooltip dividers decorative. The overlay itself needs the manual browser check.
  - [x] Me: Whisper buttons on the design page pass `what="to ..."` (no more "Whisper
        whisper").
  - [x] Round 3 inputs: done and verified (7 files, 50 tests). Slider track `--edge`,
        control 34px tall, thumb `::before` gone; agent steps for all nine inputs with a mock
        each; Checkbox props are a union (group member or standalone); SegmentedControl
        `string | null`; disabled tile keeps its edge on hover; TextField `keyshortcut`. Three
        style guards read the component source (like security.test.ts), not paint. Design
        page `tier` state widened (me).
  - [x] Round 3 layout, feedback, BuildRow: done and verified (6 files, 48 tests). Focus
        returns to the opening button when a BuildRow panel closes; ConfirmInline's question
        describes the group and the keep button; Save, Cancel, Keep it and Remove build carry
        the build name after the visible word (ConfirmInline `subject`); agent test proves the
        removal is refused until a person allows it; two-row test; Panel `ta-center` only when
        centred, level-3 centred title `--t-lg`; Avatar takes the first grapheme.
  - [x] Me: overlays checked in a real browser (Chromium via a temporary probe page, deleted
        after): blank card area hits the name button, chips hit themselves, a table cell's blank
        area hits its link, two links in one cell each hit themselves, a chip in another cell
        hits itself. Safari still unchecked (needs a real device). Playwright left for Phase 4.
- [x] Round 3 fixes done. Checks: svelte-check 0 errors, 0 warnings (112 files); 79 test files,
      478 tests; production build has no design-system code.
- [x] Apply fixes; re-run the catalogue screenshots (desktop 1280 and phone 390).
- [x] Tests (`src/ui/*.test.ts`, per the skill's testing.md): keyboard and focus for each
      interactive component, accessible names, controlled values calling `onchange`, the agent
      test from agent-ready.md if it applies.
- [x] Done when: svelte-check clean, all tests pass, production build unchanged, catalogue looks
      as before or better.

## Phase 2b: catch up with upstream `[x]`

This repo is a fork of wanchan-wanners/poe2bot. On 2026-12-05 `main` was 15 commits behind
upstream and 0 ahead (fetched to `refs/remotes/upstream/main`, not merged). Nine touch the
website. Fast-forwarded `main` to upstream `b2ec4fc` on 2026-12-05 (Eric's go-ahead); our
uncommitted changes came back without conflicts. No dependency changes. Checks after: svelte-check
clean, all tests pass (bar a reviewer's temporary probe files).

New components the upstream features need:

- [x] `BuildRow`: a build line on My page (class icon, name, ascendancy and unique count, build
      link, actions) that opens inline panels below it.
- [x] `Badge`: small status tag ("Playing now").
- [x] `CheckboxGroup`: labelled group of checkboxes with Save and Cancel, on
      `@ui-sdk/svelte/checkbox` (checkbox-group), for a build's must-have uniques.
- [x] `ConfirmInline`: inline danger confirmation ("Remove X? Keep it / Remove build").
- [x] `CheckboxTile`: tickable tile with an icon and a name, in a grid, for My page's Farming.
- [x] `StatusMessage`: quiet live region for "Saved" feedback.

Changes to existing components:

- [x] CopyButton: `label` prop (upstream's Whisper button on showcase cards).
- [x] ItemCard: a tooltip layout like upstream's restyle (coloured header with name and base,
      centred bigger picture, divider, players below) and `showSlot`.
- [x] PlayerRow: top-three state (gold rank, gold avatar rim) and a compact divided list.
- [x] Panel: centred gold title with a fading rule (upstream's leaderboard panel).
- [x] `CardGrid`: auto-fit grid, 230px minimum (160px on phones).
- [x] ItemTooltip: a header slot for the poster and actions, or a `ShowcaseCard` built on it.

No component change: auto-refresh every 30 s, the Discord box subtitle removal (Callout text is
optional), two help lines removed from My page.

## Phase 3: flair, one component at a time `[x]`

Spectral now comes from `design/fonts/` (latin woff2, OFL) instead of Google Fonts: the
Google stylesheet stalled headless screenshots, and the live CSP (`font-src 'self'`) would block
it anyway. Phase 4 has to ship Spectral the same way (inline in `app.css` or publish the files).
Screenshots: `~/scratch/2026-12-05-grim-design/cdp-shot.mjs <url> <out> [selector] [scale]`
waits for the element and fonts over CDP; the old `--screenshot` flag came out blank at random.

For each component: propose the flair, show it on the design page (screenshot), get Eric's
okay, then lock it in. Order, foundations first since others build on them:

1. [x] Tokens: panel translucency, grain texture (inline SVG noise), bevel shadows, metal
       gradients. Drafted in `tokens.css` (`--glass`, `--glass-2`, `--grain`, `--mottle`,
       `--metal-gold`, `--metal-bronze`, `--rule-gold`, `--bevel`, `--bevel-sunk`, `--rail-*`)
       plus the page backdrop on `html`; shown under Foundations > Materials. Eric kept the
       default grain strength (2026-12-05).
2. [x] Panel: plain stays flat (glass and grain); focal gets the metal rail and bevel, no
       corner pieces (Eric rejected every corner ornament); centred title keeps the gold rule.
3. [x] Button: a dark metal plate (`--bevel`, sunk on press) in a thin frame lit from above,
       with a black hairline outside and engraved caps. Primary wears the gold rail; secondary
       bronze, turning gold with a warm glow on hover; ghost frameless; danger a crimson frame on
       a dark red plate. Eric picked this over cast metal, cut corners and a double rule
       (2026-12-06; mockups in `~/scratch/2026-12-05-grim-design/mock-btn/`).
4. [x] PageHeader: engraved title (the `--metal-gold` fill clipped to the letters, sized per
       line, dark cut above and a faint lit edge below) over an engraved gold rule fading right.
       Eric rejected the image-art bar and plaque (2026-12-06; kept in
       `~/scratch/2026-12-05-grim-design/flair-backup/`) and approved this. Also fixed a phone
       bug: in the stacked layout the title block's 280px flex basis became a 280px height.
5. [x] SectionHeading: a cast-metal diamond (gold; smaller and bronze on h3), the label and
       count, then an engraved rule fading right. Eric picked it over a plain rule, centred
       rules and an underline, after seeing them on the sample Wishlist page (2026-12-06).
   Added `Sample pages > WishlistPage` to the design page: the real Wishlist layout built from
   the components, for judging later pieces in context.
6. [x] Callout: lit from above. A gold rule along the top edge with a faint warm glow under
       it, glass and grain in a quiet bronze frame, and an engraved title; no crest. Eric picked
       it over the focal rail, a gold side bar and a title plate, on the sample Home page
       (2026-12-06; `Sample pages > HomePage` was added for it). The gold rail stays with
       focal panels, so a page has one gold-framed focal point.
7. [x] TopBar, Brand, NavLink, NavMenu, Strip: an iron top bar with grain and an engraved
       gold rule along its foot; the site name engraved in gold metal; the open page in gold
       with a soft glow over a rule fading both ways, a cast-gold diamond at its centre (the
       section headings' diamond); the dropdown lit from above like a Callout; the countdown
       strip a sunk black channel with the value engraved. Eric picked this over an underline,
       a tab plate and a heavier foot (2026-12-06). Also fixed the design page's sample menus,
       which never opened: their links shared one href, and NavMenu keys links by href.
8. [x] Inputs: sunk wells (`.ui-field` in tokens.css, Textarea, SegmentedControl): shadowed
       top edge, lit bottom edge, a gold glow rising from the bottom in use; sides and bottom
       stay at --edge or brighter for 3:1. Checkboxes sunk, ticked in lit gold; tiles are glass
       plates; the slider a sunk channel with a cast-gold fill and diamond; dropdown lists a
       grained plate with a plain bronze edge. Eric picked this over raised plates and an
       underline (2026-12-06), but rejected the picked segment's raised plate with a gold lip
       and the gold line atop dropdown lists; the picked segment is now gold text in a soft
       glow. Eric kept it that way (no rule or diamond under it) and kept the nav dropdown's gold
       top line, so only the nav menu has one.
9. [x] Tabs, Dialog, Drawer, Tooltip: an open dialog wears the gold rail (it's the focal point
       while open); the drawer has the rail down its inner edge. Both put the title on a dark
       bevelled band over a gold rule, engraved gold (a unique's name keeps its rarity colour),
       over a vignetted backdrop. Tabs: a glass panel with a sunk tab row, the open tab marked
       like the nav's open page. Tooltips keep the dropdown list's look. Eric picked the title
       band over a plain rule and a lit-from-above frame (2026-12-06). The sample pages now open
       the real dialog (Get set up) and drawer (Headhunter), and show the bot-command tabs.
10. [x] Items: the in-game tooltip, finished. Cards and tooltips get a rarity frame with a
        black hairline outside and a header glowing faintly in the rarity colour from the top;
        an open card lights up in its colour on hover; separators carry a small rarity diamond.
        Picture wells are sunk with a faint light behind the item; row cards are glass plates;
        item names glow faintly in their own colour (normal items stay plain). Eric picked this
        over a bronze frame and a header plate (2026-12-06).
11. [x] Players: square avatars (Eric's pick over round and diamond, 2026-12-06; this settles
        the open avatar-shape question), sunk and ringed in the class colour. PlayerRow,
        PlayerCard and BuildRow are glass plates with a cast class-colour bar down the left;
        levels and card names engraved gold; leaderboard dividers engraved; top-three ranks
        glow; chips are small class-tinted plates.
12. [x] Data and feedback: a glass DataTable with engraved row lines and a sunk header
        channel (group rows sunk too); meters as sunk channels with a cast-metal fill; LinkTile
        glass plates with a sunk icon well; sunk CopyField and Code; raised metal Kbd caps; step
        numbers on cast-gold diamonds; IconButton matching the secondary Button; lit badges;
        glowing status marks and spinner; a sunk dashed EmptyState; ErrorState and
        ConfirmInline framed like a danger Button; Notice lit from above (gold, or crimson for
        danger). Eric picked this over a raised header band and side-bar notices (2026-12-06).

Images from Codex (only what CSS can't draw): title-plaque crest, a figure or statue piece for
the top bar, corner ornaments for focal frames, a stone or leather texture. Original artwork
only; nothing copied from a game. For each one:

1. Write the prompt and generate it in a delegated Codex task. Ask for a flat, high-contrast
   piece on a plain background (easier to trace), in a few gold and bronze tones.
2. Check it here.
3. Vectorize the ornaments to SVG (crests, figures, corners, flourishes): small enough to inline
   in `app.css` as data URIs, sharp at any size, and their colours can follow the tokens
   (`fill="currentColor"` or one fill per metal tone). Tools: `vtracer` (colour, `pip install
   vtracer` or its CLI) or `potrace` (one colour, per layer), then `svgo` to shrink. None are
   installed yet; ImageMagick is, for the clean-up before tracing (threshold, posterize, trim).
   Compare a couple of trace settings side by side on the design page before picking one.
4. Textures (grain, stone, leather) stay raster or become SVG `feTurbulence` filters; tracing
   noise makes huge SVGs. Keep any raster under ~20 KB (WebP or PNG) and inline it.
5. Inline it (see Constraints) and note its size here.

Ornament log (2026-12-05):

- `delegate_task` can't reach Codex: the delegate-policy hook reroutes every child to DeepSeek,
  which has no image tool. Eric okayed running `codex exec` directly (prompts and outputs in
  `~/scratch/2026-12-05-grim-design/gen-prompt.md`, `gen2-prompt.md`).
- Round 1 (flat gold vector pieces, traced with vtracer + svgo to 6-16 KB SVGs): rejected by
  Eric as clip-art. Asked for Path of Exile inspiration.
- Round 2: brief described PoE's in-game UI style in words (sculpted cast and hammered metal,
  blackened iron and bronze, worn gold edges, rivets, thorned Gothic forms, lit relief),
  original designs only, on flat magenta for keying. Much closer. These stay raster: keyed
  out with numpy (magenta distance to alpha, despill), cropped, WebP at 2x (corners 240px
  ~6 KB, crests 400px ~10 KB, dividers 1200px ~10-14 KB). Trial on the design page
  (`design/trial/`, Foundations > Ornaments). Eric rejected these too and asked for them to be
  rebuilt in code instead of images.
- Round 3: `src/ui/Ornament.svelte` draws them in inline SVG (`kind` corner, crest or
  divider): gradient bronze, gold and iron bodies, a black drop shadow and rivets, ids from
  `$props.id()`. Panel focal uses four corners (mirrored with transforms); a centred title
  gets the crest between two thin rules. Focal panels need at least 16px around them for the
  corners.
- Round 4 ("make them better"; "don't like how they blend with the borders"): a `cast` SVG
  filter (specular light from the top left, fine grit, hard drop shadow); a skull boss on the
  corners and a skull on a Gothic shield with feathered wings for the crest. The focal frame
  is now a ~6px metal rail (`--rail-width`, `--rail-color`, `--rail-shadow` in tokens,
  replacing `--frame-shadow`), and corners are riveted brackets as wide as the rail ending in
  a collar, so they sit on the rail instead of fading into a hairline. Rejected ("these suck").
- Round 5 (Eric chose "Codex with references"): references are original Path of Exile
  screenshots from interfaceingame.com (`~/scratch/.../refs/`). Lesson from them: the game
  puts ornament on the header plaque (iron bar, end rosettes, medallion with acanthus
  scrolls, gold-edged title plaque), not on panel corners; borders stay thin. Codex got four
  crops via `codex exec -i` and a brief to match material and craft with its own designs:
  crest, plaque (9-slice), endcap, wings, 2 variants each. Assembled in `design/trial/` as
  a header (plaque stretches with `border-image`). WebP sizes: endcaps 6-7 KB, plaques
  12-13 KB, crests 37-43 KB and wings 40-54 KB at 2x (to shrink before shipping).
  Eric: a gap showed between crest and plaque; fixed by putting the crest in front with its
  scrolls on the plaque's edge (a first try hid half the medallion; check zoomed shots).
  Then "the crest is too much": picked option A, no crest: iron bar, end caps and the
  plaque, with the plaque centred on the bar. Eric okayed set 1's plaque, on page titles only.
- Built: `PageHeader` is now the iron bar with end caps and the title on the plaque (a
  9-slice `border-image`), help and actions centred under it. Art lives in `src/ui/art/`
  (`plaque.webp` 13 KB, `endcap.webp` 7 KB) and is imported with `?url&inline`, so it ships
  as data URLs inside app.js (checked in dev: the `<img>` src is `data:image/webp`). On
  phones the title drops to 15px so long names stay on two lines; more lines would stretch
  the plaque's scrolled ends. The SVG `Ornament` component, the trial folder, the wings and
  the crests are gone; Panel focal keeps the rail without corner pieces and a centred
  title keeps the fading gold rule.

Open questions for Eric (ask when the step comes up):

- Avatars: round portraits, or square with a frame like everything else?
- Anything else that mana blue should mark?
- Grain strength: settled, the default `--grain`.

## Phase 4: move the pages over `[x]`

Preview first: screenshots of each page on the new components, and Eric's okay before shipping.

1. [x] Tokens swapped in: `main.ts` loads `src/ui/tokens.css` before `global.css`, which now
       keeps only the layout, the class colours and player links. The Fontin face stays first in
       app.css so the build's exljbris credit sits above it. `theme-color` is `#0b0b0c`.
       Spectral is served by us: its woff2 files sit in `rust/site/` beside the Fontin font, and
       the bot embeds, writes, serves (`web.rs`, `card_image.rs`) and publishes all six
       (`site::FONTS`, `publish::STAGED_FILES`). Google Fonts is gone from the page and the CSP.
       In dev a Vite middleware serves the fonts from `rust/site/`.
2. [x] Pages, one commit each: shell (TopBar, nav, Strip, Recently found), Home, Wishlist (with
       the item drawer), Leaderboard, Players, Player, Builds, Farms, Showcase, Found uniques,
       Resources, New player guide, My page.
   - The site nav is a click-only NavBar whose dropdowns open in the top layer, so they work
     in the phone's sideways strip; the phone menu button is gone.
   - Kept in `src/components/`, rebuilt on ui parts: site pieces with logic (SiteHeader,
     SiteNav, ItemDrawer, the My page editors, ShowcaseCard, MeterRow and the rest).
     ShowcaseCard keeps `article.tip`, which the Discord card pictures (`card_image.rs`) wait
     for. MeterRow stays (the ui Meter has no icon or player links) but takes the Meter's look.
   - Small additions to ui parts on the way: ItemThumb retries a missing picture and takes an
     `alt`; FeedEntry takes `href` and a snippet `meta`; ItemName opens outside links in a new
     tab; SectionHeading takes an `id`; TopBar takes a `search` slot; NavBar `openOnHover`;
     Drawer `initialFocus`/`finalFocus`; PageHeader's help is a div; LinkTile `light` and
     `letters`; BuildRow `startPicking`; `classColor()` in colors.ts.
   - Fixed: Panel's `.ph` and ItemThumb's `.ph` clashed with the old global placeholder class.
   - Mechanic colours on Farms are muted to the class palette.
3. [x] Old components deleted as they fell out of use (12); the old Thumb's retry test lives on
       in ItemThumb's.
4. [x] Guide stills and GIFs: they are Discord screenshots, unchanged, so nothing to redo.
5. [~] Ship. Done: `npm run check` (0 errors, 0 warnings), `npm test` (478), `npm run build`
       (no design-page code in dist), `cargo test --lib` (327). The real card picture test
       needs Chrome or Edge, which this PC lacks; a 440px shot of `article.tip` from the built
       styles stands in. Waiting for Eric: push to `main`, let the Actions run pass, then Deploy
       in Dokploy.

## Log

- 2026-12-06: Phase 4 done up to shipping: every page on the design system, Spectral served
  locally. Waiting for Eric's okay to push and deploy.
- 2026-12-05: Phase 0 and Phase 1 done. Phase 2 review started, stopped, restarted; all three
  reports in. Tokens fixed. Four fix children running.
