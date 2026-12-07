<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import type { Item } from '../lib/data';
  import { slotLabel } from '../lib/slots';
  import DataTable from '../ui/DataTable.svelte';
  import ItemName from '../ui/ItemName.svelte';
  import ItemThumb from '../ui/ItemThumb.svelte';
  import WanterNames from './WanterNames.svelte';

  interface Props {
    items: Item[];
    // Each slot gets its own heading row instead of a Slot column; `items` must be in slot order.
    grouped?: boolean;
  }
  let { items, grouped = false }: Props = $props();

  const app = useApp();
  const heads = $derived([
    { key: 'unique', label: 'Unique' },
    ...(grouped ? [] : [{ key: 'slot', label: 'Slot' }]),
    { key: 'who', label: 'Wanted by' },
  ]);

  // A press anywhere on a row opens the item; focus goes to its button, to come back to later.
  function pressRow(e: MouseEvent & { currentTarget: HTMLTableRowElement }, item: Item) {
    if (e.target instanceof Element && e.target.closest('a, button')) return;
    e.currentTarget.querySelector('button')?.focus({ preventScroll: true });
    app.openDetails(item.idx);
  }
</script>

<div class={['ntable', grouped && 'grouped']}>
  <DataTable {heads}>
    {#each items as item, i (item.idx)}
      {#if grouped && item.slot !== items[i - 1]?.slot}
        <tr class="group"><th colspan={heads.length} scope="colgroup">{slotLabel(item.slot)}</th></tr>
      {/if}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions (the name button is the keyboard path) -->
      <tr class="item" onclick={(e) => pressRow(e, item)}>
        <td class="u"><span class="cell"><ItemThumb src={item.img} size="sm" /><ItemName name={item.item} onclick={() => app.openDetails(item.idx)} /></span></td>
        {#if !grouped}<td class="s muted">{slotLabel(item.slot)}</td>{/if}
        <td class="w"><WanterNames wanters={item.wanters} plain /></td>
      </tr>
    {/each}
  </DataTable>
</div>

<style>
  .ntable :global(tr.item) { cursor: pointer; }
  .ntable :global(tr.item:hover) { background: linear-gradient(90deg, rgba(220, 194, 138, .06), transparent 70%); }

  .ntable :global(td.w) { color: var(--muted); font-size: var(--t-md); }

  /* On a phone the rows become tappable: picture, name, then "slot . wanted by", and a chevron. */
  @media (max-width: 767px) {
    .ntable :global(table), .ntable :global(tbody) { display: block; min-width: 0 !important; }
    .ntable :global(thead) { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); }
    .ntable :global(tr.item) { display: grid; grid-template-columns: 32px auto minmax(0, 1fr) 16px; grid-template-rows: auto auto; column-gap: var(--s-3); align-content: center; min-height: 58px; padding: var(--s-2) var(--s-3); border-bottom: 1px solid #2a1f14; }
    .ntable :global(tr.item:last-child) { border-bottom: 0; }
    .ntable :global(tr.item td) { display: block; padding: 0; border: 0; min-width: 0; box-shadow: none; }
    /* The picture and name share the top line; the name spans the row. A td can't take
       display: contents (Chrome keeps it a table cell), so the cell itself is the grid. */
    .ntable :global(tr.item td.u) { display: grid; grid-column: 1 / -1; grid-row: 1; grid-template-columns: 32px minmax(0, 1fr); column-gap: var(--s-3); align-items: center; }
    .ntable :global(.u .cell) { display: contents; }
    .ntable :global(.u .ui-th) { grid-column: 1; grid-row: 1; align-self: center; }
    .ntable :global(.u .ui-name) { grid-column: 2; grid-row: 1; min-width: 0; }
    .ntable :global(td.s) { grid-column: 2; grid-row: 2; font-size: var(--t-xs); white-space: nowrap; }
    .ntable :global(td.w) { grid-column: 3; grid-row: 2; margin-left: calc(-1 * var(--s-2)); font-size: var(--t-sm); overflow-wrap: anywhere; }
    .ntable :global(td.w)::before { content: "\00B7  "; white-space: pre; }
    .ntable :global(tr.item)::after { content: "\203A"; grid-column: 4; grid-row: 1 / 3; align-self: center; color: var(--faint); font-size: 22px; line-height: 1; }
    .ntable :global(td a) { pointer-events: none; }
    .ntable :global(tr.group) { display: block; }
    .ntable :global(tr.group th) { display: block; padding: var(--s-2) var(--s-3); }
    .grouped :global(td.w) { grid-column: 2 / 4; margin-left: 0; }
    .grouped :global(td.w)::before { content: none; }
  }
</style>
