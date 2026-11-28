<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import type { Item } from '../lib/data';
  import { slotLabel } from '../lib/slots';
  import DataTable from './DataTable.svelte';
  import Thumb from './Thumb.svelte';
  import WanterNames from './WanterNames.svelte';

  interface Props {
    items: Item[];
  }
  let { items }: Props = $props();

  const app = useApp();

  // A press anywhere on a row opens the item; focus goes to its button, to come back to later.
  function pressRow(e: MouseEvent & { currentTarget: HTMLTableRowElement }, item: Item) {
    if (e.target instanceof Element && e.target.closest('a')) return;
    e.currentTarget.querySelector('button')?.focus({ preventScroll: true });
    app.openItem = item.idx;
  }
</script>

<DataTable kind="ntable" heads={['Unique', 'Slot', 'Wanted by']}>
  {#each items as item (item.idx)}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions (the name button is the keyboard path) -->
    <tr onclick={(e) => pressRow(e, item)}>
      <td class="u"><span class="cell"><Thumb src={item.img} small /><button type="button" class="rowopen">{item.item}</button></span></td>
      <td class="s">{slotLabel(item.slot)}</td>
      <td class="w"><WanterNames wanters={item.wanters} /></td>
    </tr>
  {/each}
</DataTable>
