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
  .tb { overflow-x: auto; background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius); }
  table { width: 100%; border-collapse: collapse; }
  .tb :global(:is(th, td)) { padding: var(--s-2) var(--s-4); border-bottom: 1px solid var(--line); text-align: left; vertical-align: middle; }
  th { background: rgba(0, 0, 0, .3); color: var(--parchment); font: 400 var(--t-sm) var(--font-display); letter-spacing: var(--track-wide); white-space: nowrap; }
  .end, .tb :global(td.end) { text-align: right; font-variant-numeric: tabular-nums; }
  .tb :global(tbody tr:last-child > *) { border-bottom: 0; }
  /* The first link or button in a .cell covers the cell; the rest stay above it and take their own clicks. */
  .tb :global(td:has(.cell > :is(a, button))) { position: relative; cursor: pointer; }
  .tb :global(td:has(.cell > :is(a, button)):hover) { background: var(--panel-2); }
  .tb :global(td .cell > :is(a, button):not(:is(a, button) ~ :is(a, button))::after) { content: ""; position: absolute; inset: 0; }
  .tb :global(td .cell > :is(a, button) ~ *) { position: relative; z-index: 1; }
  .tb :global(tbody tr.group th) { text-align: left; padding-top: var(--s-3); background: rgba(0, 0, 0, .2); color: var(--muted); font: var(--t-sm) var(--font-display); letter-spacing: var(--track); }
  .tb :global(td .cell) { display: flex; align-items: center; gap: var(--s-3); min-width: 0; }
  .tb :global(td.muted) { color: var(--muted); }
</style>
