<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    brand: Snippet;
    nav: Snippet;
    search?: Snippet;
    end?: Snippet;
  }
  let { brand, nav, search, end }: Props = $props();
</script>

<header class="tb">
  <div class="brand">{@render brand()}</div>
  <div class="nav">{@render nav()}</div>
  {#if search}<div class="search">{@render search()}</div>{/if}
  {#if end}<div class="end">{@render end()}</div>{/if}
</header>

<style>
  /* An iron plate with grain, an engraved gold rule along its foot (a black line under it). */
  .tb {
    position: relative; z-index: 1; display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-3) var(--s-5); padding: var(--s-3) var(--s-5);
    background: var(--grain), linear-gradient(180deg, #1c1915, #0e0d0c); border-bottom: 2px solid; border-image: var(--rule-gold) 1;
    box-shadow: inset 0 1px 0 rgba(236, 217, 166, .06), 0 1px 0 #000, 0 6px 16px rgba(0, 0, 0, .5);
  }
  .brand { display: flex; align-items: center; gap: var(--s-3); }
  .nav { display: flex; flex-wrap: wrap; align-items: center; flex: 1; min-width: 0; }
  .search { display: flex; min-width: 0; }
  .end { display: flex; align-items: center; gap: var(--s-3); }
  /* Until it fits beside the brand and the end, the nav has a row of its own. */
  @media (max-width: 1439px) { .nav { order: 3; flex-basis: 100%; } .brand { flex: 1; } }
  /* On a phone the search box takes a row of its own, under the nav. */
  @media (max-width: 767px) {
    .tb { padding: var(--s-2) var(--s-4); }
    .search { order: 4; flex-basis: 100%; }
    .search:empty { display: none; }
    .nav { flex-wrap: nowrap; overflow-x: auto; scrollbar-width: none; }
  }
</style>
