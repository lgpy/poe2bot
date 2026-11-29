<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import type { Item } from '../lib/data';
  import { slotLabel } from '../lib/slots';
  import Thumb from './Thumb.svelte';
  import WanterNames from './WanterNames.svelte';

  interface Props {
    item: Item;
  }
  let { item }: Props = $props();

  const app = useApp();
</script>

<!-- The name button's overlay makes the whole card clickable; player links sit above it. -->
<article class="card">
  <div class="slotbox"><Thumb src={item.img} /></div>
  <div class="body">
    <button type="button" class="open" onclick={() => app.openDetails(item.idx)}><span class="iname">{item.item}</span></button>
    <div class="ibase">{item.base ? `${item.base} \u{b7} ` : ''}{slotLabel(item.slot)}</div>
    <div class="who"><span class="sr">{'Wanted by '}</span><WanterNames wanters={item.wanters} /></div>
  </div>
</article>

<style>
  .card { position: relative; display: flex; align-items: center; gap: 16px; min-width: 0; padding: 14px; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  .card:hover { border-color: var(--line-2); background: var(--panel-2); }
  .open { all: unset; cursor: pointer; display: block; }
  .open::after { content: ""; position: absolute; inset: 0; border-radius: 10px; }
  .open:focus-visible { outline: none; }
  .open:focus-visible::after { outline: 2px solid var(--unique); outline-offset: 2px; }
  .body { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .slotbox { width: 72px; height: 72px; flex: none; display: grid; place-items: center; border-radius: 8px; background: var(--well); }
  .slotbox :global(img) { max-width: 60px; max-height: 64px; object-fit: contain; }
  .iname { display: block; color: var(--unique); font-weight: 600; font-size: 16px; line-height: 1.3; overflow-wrap: anywhere; }
  .ibase { color: var(--muted); font-size: 13px; }
  .who { margin-top: 4px; font-size: 13px; overflow-wrap: anywhere; }
  .who :global(a) { position: relative; z-index: 1; }
  .who :global(a.plink), .who :global(.name) { font-weight: 700; }
  @media (max-width: 767px) {
    .card { gap: 14px; padding: 12px; }
    .slotbox { width: 64px; height: 64px; }
    .slotbox :global(img) { max-width: 52px; max-height: 56px; }
    /* The whole card is one tap target; player links live in the drawer. */
    .who :global(a) { pointer-events: none; }
  }
</style>
