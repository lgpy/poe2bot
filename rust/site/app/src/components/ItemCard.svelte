<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import type { Item } from '../lib/data';
  import { slotLabel } from '../lib/slots';
  import ItemCard from '../ui/ItemCard.svelte';
  import WanterNames from './WanterNames.svelte';

  interface Props {
    item: Item;
    // Off where the cards already sit under a slot heading.
    showSlot?: boolean;
  }
  let { item, showSlot = true }: Props = $props();

  const app = useApp();
</script>

<!-- A wished-for unique, styled like the game's tooltip; the whole card opens its details. -->
<div class="wish">
  <ItemCard name={item.item} base={item.base || undefined} img={item.img} slot={slotLabel(item.slot)} {showSlot} onopen={() => app.openDetails(item.idx)}>
    <span class="sr">{'Wanted by '}</span><WanterNames wanters={item.wanters} />
  </ItemCard>
</div>

<style>
  .wish { display: contents; }
  @media (max-width: 767px) {
    /* The whole card is one tap target; player links live in the drawer. */
    .wish :global(.who a) { pointer-events: none; }
  }
</style>
