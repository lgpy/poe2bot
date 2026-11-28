<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import type { Item } from '../lib/data';
  import { slotLabel } from '../lib/slots';
  import DataTable from './DataTable.svelte';
  import Thumb from './Thumb.svelte';
  import WanterNames from './WanterNames.svelte';

  interface Props {
    items: Item[];
    /** Each slot gets its own heading row instead of a Slot column; `items` must be in slot order. */
    grouped?: boolean;
  }
  let { items, grouped = false }: Props = $props();

  const app = useApp();
  const heads = $derived(grouped ? ['Unique', 'Wanted by'] : ['Unique', 'Slot', 'Wanted by']);

  // A press anywhere on a row opens the item; focus goes to its button, to come back to later.
  function pressRow(e: MouseEvent & { currentTarget: HTMLTableRowElement }, item: Item) {
    if (e.target instanceof Element && e.target.closest('a')) return;
    e.currentTarget.querySelector('button')?.focus({ preventScroll: true });
    app.openDetails(item.idx);
  }
</script>

<DataTable kind="ntable" {grouped} {heads}>
  {#each items as item, i (item.idx)}
    {#if grouped && item.slot !== items[i - 1]?.slot}
      <tr class="slotrow"><th colspan={heads.length} scope="colgroup">{slotLabel(item.slot)}</th></tr>
    {/if}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions (the name button is the keyboard path) -->
    <tr onclick={(e) => pressRow(e, item)}>
      <td class="u"><span class="cell"><Thumb src={item.img} small /><button type="button" class="rowopen">{item.item}</button></span></td>
      {#if !grouped}<td class="s">{slotLabel(item.slot)}</td>{/if}
      <td class="w"><WanterNames wanters={item.wanters} /></td>
    </tr>
  {/each}
</DataTable>
