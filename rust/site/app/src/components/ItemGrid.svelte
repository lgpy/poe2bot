<script lang="ts">
  import type { Item } from '../lib/data';
  import ItemCard from './ItemCard.svelte';

  interface Props {
    items: Item[];
    /** Off where the grid already sits under a slot heading. */
    showSlot?: boolean;
  }
  let { items, showSlot = true }: Props = $props();
</script>

<div class="grid">
  {#each items as item (item.idx)}
    <ItemCard {item} {showSlot} />
  {/each}
</div>

<style>
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(230px, 100%), 1fr)); gap: 12px; }
  @media (max-width: 767px) {
    .grid { grid-template-columns: repeat(auto-fill, minmax(min(160px, 100%), 1fr)); gap: 10px; }
  }
</style>
