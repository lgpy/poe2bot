<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    heads: { key: string; label: string; end?: boolean }[];
    caption?: string;
    minWidth?: number;
    children: Snippet;
  }
  let { heads, caption, minWidth = 520, children }: Props = $props();
</script>

<div class="tb">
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
</style>
