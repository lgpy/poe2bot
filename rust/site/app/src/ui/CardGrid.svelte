<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    min?: number;
    children: Snippet;
  }
  let { min = 230, children }: Props = $props();
</script>

<div class="cg" style="--cg-min: {min}px">{@render children()}</div>

<style>
  .cg { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(var(--cg-min), 100%), 1fr)); gap: var(--s-3); }
  /* A phone column stops at 160px, so two cards fit however wide the caller asked for. */
  @media (max-width: 767px) {
    .cg { grid-template-columns: repeat(auto-fill, minmax(min(var(--cg-min), 160px, 100%), 1fr)); }
  }
</style>
