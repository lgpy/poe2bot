<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    children: Snippet;
  }
  let { children }: Props = $props();
</script>

<div class="strip">{@render children()}</div>

<style>
  /* A sunk black channel under the top bar; the value is engraved gold. */
  .strip { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: center; gap: var(--s-1) var(--s-3); padding: var(--s-2) var(--s-4); background: var(--grain), linear-gradient(180deg, #050505, #0b0a09); border-bottom: 1px solid #3a2a18; box-shadow: inset 0 2px 4px rgba(0, 0, 0, .8), 0 1px 0 #000; color: var(--muted); font: var(--t-sm) var(--font-display); letter-spacing: var(--track-wide); text-align: center; text-shadow: 0 1px 0 #000; }
  .strip :global(.strip-value) {
    font-size: var(--t-md); line-height: 1.2; font-variant-numeric: tabular-nums; text-shadow: none;
    color: var(--gold-hi); background: var(--metal-gold-text) 0 0 / 100% 1.2em; -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent; filter: drop-shadow(0 1px 0 #000);
  }
</style>
