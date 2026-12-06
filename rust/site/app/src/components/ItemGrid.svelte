<script lang="ts">
  import type { Item } from '../lib/data';
  import CardGrid from '../ui/CardGrid.svelte';
  import ItemCard from './ItemCard.svelte';

  interface Props {
    items: Item[];
    // Off where the grid already sits under a slot heading.
    showSlot?: boolean;
  }
  let { items, showSlot = true }: Props = $props();
</script>

<CardGrid>
  {#each items as item (item.idx)}
    <ItemCard {item} {showSlot} />
  {/each}
</CardGrid>
