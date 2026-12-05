<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    children: Snippet;
  }
  let { children }: Props = $props();
</script>

<div class="strip">{@render children()}</div>

<style>
  .strip { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: center; gap: var(--s-1) var(--s-3); padding: var(--s-2) var(--s-4); background: var(--well); border-bottom: 1px solid var(--line); color: var(--muted); font: var(--t-sm) var(--font-display); letter-spacing: var(--track-wide); text-align: center; }
  .strip :global(.strip-value) { color: var(--gold-hi); font-size: var(--t-md); font-variant-numeric: tabular-nums; }
</style>
