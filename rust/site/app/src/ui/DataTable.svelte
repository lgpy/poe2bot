<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    heads: { key: string; label: string; end?: boolean }[];
    caption?: string;
    minWidth?: number;
    // On a phone each row becomes two lines; the caller marks its cells (see the styles).
    stack?: boolean;
    children: Snippet;
  }
  let { heads, caption, minWidth = 520, stack = false, children }: Props = $props();
</script>

<div class="tb" data-stack={stack ? '' : undefined}>
  <table style:min-width="{minWidth}px">
    {#if caption}<caption class="sr">{caption}</caption>{/if}
    <thead><tr>{#each heads as h (h.key)}<th scope="col" class={{ end: h.end }}>{h.label}</th>{/each}</tr></thead>
    <tbody>{@render children()}</tbody>
  </table>
</div>

<style>
  /* A glass panel; rows split by engraved lines; the header a sunk channel like the tab row. */
  .tb { overflow-x: auto; background: var(--grain), var(--glass); border: 1px solid; border-color: #6e5434 #4e3a24 #3a2a18 #4e3a24; border-radius: var(--radius); box-shadow: 0 0 0 1px #050403, var(--bevel); }
  table { width: 100%; border-collapse: collapse; }
  .tb :global(:is(th, td)) { padding: var(--s-2) var(--s-4); border-bottom: 1px solid #2a1f14; box-shadow: inset 0 -1px 0 rgba(236, 217, 166, .03); text-align: left; vertical-align: middle; }
  th { background: var(--grain), linear-gradient(180deg, #040404, #0a0908); border-bottom-color: #3a2a18; box-shadow: inset 0 2px 4px rgba(0, 0, 0, .8); color: var(--parchment); font: 400 var(--t-sm) var(--font-display); letter-spacing: var(--track-wide); white-space: nowrap; text-shadow: 0 1px 0 #000; }
  .end, .tb :global(td.end) { text-align: right; font-variant-numeric: tabular-nums; }
  .tb :global(tbody tr:last-child > *) { border-bottom: 0; }
  /* The first link or button in a .cell covers the cell; the rest stay above it and take their own clicks. */
  .tb :global(td:has(.cell > :is(a, button))) { position: relative; cursor: pointer; }
  .tb :global(td:has(.cell > :is(a, button)):hover) { background: linear-gradient(90deg, rgba(220, 194, 138, .08), transparent 70%); }
  .tb :global(td .cell > :is(a, button):not(:is(a, button) ~ :is(a, button))::after) { content: ""; position: absolute; inset: 0; }
  .tb :global(td .cell > :is(a, button) ~ *) { position: relative; z-index: 1; }
  .tb :global(tbody tr.group th) { text-align: left; padding-top: var(--s-3); background: linear-gradient(90deg, rgba(0, 0, 0, .35), transparent); border-bottom-color: #3a2a18; box-shadow: inset 0 2px 4px rgba(0, 0, 0, .8); color: var(--muted); font: var(--t-sm) var(--font-display); letter-spacing: var(--track); text-shadow: 0 1px 0 #000; }
  .tb :global(td .cell) { display: flex; align-items: center; gap: var(--s-3); min-width: 0; }
  .tb :global(td.muted) { color: var(--muted); }

  /* A stacked table on a phone: each row is td.title over its td.sub cells (one or two), with
     td.lead and the title's picture (the first of two things in its span) on the left and
     td.trail on the right. The title's link covers the row. */
  @media (max-width: 767px) {
    .tb[data-stack] { overflow-x: visible; }
    .tb[data-stack] table, .tb[data-stack] tbody { display: block; min-width: 0 !important; }
    .tb[data-stack] thead { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); }
    .tb[data-stack] :global(tbody tr) { position: relative; display: grid; grid-template-columns: auto auto fit-content(60%) minmax(0, 1fr) auto; grid-template-rows: auto auto; align-items: center; min-height: 60px; padding-right: var(--s-3); border-bottom: 1px solid #2a1f14; box-shadow: inset 0 -1px 0 rgba(236, 217, 166, .03); }
    .tb[data-stack] :global(tbody tr:last-child) { border-bottom: 0; }
    .tb[data-stack] :global(tbody td) { display: block; min-width: 0; padding: 0; border: 0; box-shadow: none; }
    .tb[data-stack] :global(td.lead) { grid-column: 1; grid-row: 1 / 3; align-self: stretch; display: grid; place-items: center; min-width: 38px; }
    .tb[data-stack] :global(td.title), .tb[data-stack] :global(td.title > span:has(> :nth-child(2)) > :nth-child(n + 2)) { grid-column: 3 / 5; grid-row: 1; align-self: end; min-width: 0; padding: 9px 0 0 var(--s-3); font-size: 16px; overflow-wrap: anywhere; }
    .tb[data-stack] :global(td.title:has(> span > :nth-child(2))), .tb[data-stack] :global(td.title > span:has(> :nth-child(2))) { display: contents; }
    .tb[data-stack] :global(td.title > span:has(> :nth-child(2)) > :first-child) { grid-column: 2; grid-row: 1 / 3; margin-left: var(--s-3); }
    .tb[data-stack] :global(td.title a)::after { content: ""; position: absolute; inset: 0; }
    .tb[data-stack] :global(td:not(.title) :is(a, button)) { position: relative; z-index: 1; }
    .tb[data-stack] :global(td.sub) { grid-column: 3 / 5; grid-row: 2; align-self: start; padding: 0 0 9px var(--s-3); color: var(--muted); font-size: var(--t-sm); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .tb[data-stack] :global(td.sub:has(~ td.sub)) { grid-column: 3; }
    .tb[data-stack] :global(td.sub ~ td.sub) { grid-column: 4; padding-left: 0; }
    .tb[data-stack] :global(td.sub ~ td.sub:not(:empty))::before { content: "\00B7"; margin-inline: 6px; color: var(--faint); }
    .tb[data-stack] :global(td.trail) { grid-column: 5; grid-row: 1 / 3; padding-left: var(--s-3); text-align: right; }
    .tb[data-stack] :global(tbody tr.group) { display: block; min-height: 0; padding: 0; }
    .tb[data-stack] :global(tbody tr.group th) { display: block; }
  }
</style>
