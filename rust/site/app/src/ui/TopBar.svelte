<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    brand: Snippet;
    nav: Snippet;
    end?: Snippet;
  }
  let { brand, nav, end }: Props = $props();
</script>

<header class="tb">
  <div class="brand">{@render brand()}</div>
  <div class="nav">{@render nav()}</div>
  {#if end}<div class="end">{@render end()}</div>{/if}
</header>

<style>
  .tb { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-3) var(--s-5); padding: var(--s-3) var(--s-5); background: var(--bg); border-bottom: 1px solid var(--bronze); }
  .brand { display: flex; align-items: center; gap: var(--s-3); }
  .nav { display: flex; flex-wrap: wrap; align-items: center; flex: 1; min-width: 0; }
  .end { display: flex; align-items: center; gap: var(--s-3); }
  @media (max-width: 1100px) { .nav { order: 3; flex-basis: 100%; } }
  @media (max-width: 767px) {
    .tb { padding: var(--s-2) var(--s-4); }
    .nav { flex-wrap: nowrap; overflow-x: auto; scrollbar-width: none; }
  }
</style>
