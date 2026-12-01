<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import type { Item } from '../lib/data';
  import { slotLabel } from '../lib/slots';
  import Thumb from './Thumb.svelte';
  import WanterNames from './WanterNames.svelte';

  interface Props {
    item: Item;
    /** Off where the cards already sit under a slot heading. */
    showSlot?: boolean;
  }
  let { item, showSlot = true }: Props = $props();

  const app = useApp();
</script>

<!-- Styled like the game's unique tooltip. The name button's overlay makes the whole card
     clickable; player links sit above it. -->
<article class="card">
  <div class="head">
    <button type="button" class="open" onclick={() => app.openDetails(item.idx)}><span class="iname">{item.item}</span></button>
    {#if item.base}<div class="ibase">{item.base}</div>{/if}
  </div>
  <div class="body">
    {#if showSlot}<div class="islot">{slotLabel(item.slot)}</div>{/if}
    <div class="art"><Thumb src={item.img} /></div>
    <div class="sep" aria-hidden="true"></div>
    <div class="who"><span class="sr">{'Wanted by '}</span><WanterNames wanters={item.wanters} /></div>
  </div>
</article>

<style>
  .card {
    --edge: #9a5a2a;
    --tip: #d27a34;
    position: relative; display: flex; flex-direction: column; min-width: 0; overflow: hidden;
    background: #0f1216; border: 1px solid var(--edge); border-radius: 6px;
  }
  .card:hover { border-color: var(--unique); box-shadow: 0 0 12px rgb(232 129 58 / 18%); }
  .head { padding: 9px 14px 8px; text-align: center; background: #2b1b12; border-bottom: 1px solid var(--edge); }
  .open { all: unset; cursor: pointer; display: block; width: 100%; text-align: center; }
  .open::after { content: ""; position: absolute; inset: 0; border-radius: 6px; }
  .open:focus-visible { outline: none; }
  .open:focus-visible::after { outline: 2px solid var(--unique); outline-offset: 2px; }
  .iname, .ibase { display: block; color: var(--tip); font-weight: 700; font-size: 17px; line-height: 1.25; overflow-wrap: anywhere; }
  .body { display: flex; flex-direction: column; align-items: center; padding: 14px 14px 14px; }
  .islot { margin-bottom: 10px; color: var(--muted); font-size: 15px; }
  .art { display: grid; place-items: center; min-height: 90px; }
  .art :global(img) { max-width: 110px; max-height: 120px; object-fit: contain; }
  .art :global(.ph) { width: 90px; height: 90px; }
  .sep { width: 70%; height: 1px; margin: 10px 0; background: linear-gradient(90deg, transparent, rgb(210 122 52 / 45%), transparent); }
  .who { display: flex; flex-wrap: wrap; justify-content: center; gap: 4px; font-size: 13px; overflow-wrap: anywhere; }
  .who :global(a) { position: relative; z-index: 1; }
  .who :global(a.plink), .who :global(.name) { font-weight: 700; }
  @media (max-width: 767px) {
    .art { min-height: 72px; }
    .art :global(img) { max-width: 88px; max-height: 96px; }
    /* The whole card is one tap target; player links live in the drawer. */
    .who :global(a) { pointer-events: none; }
  }
</style>
