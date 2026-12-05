<script lang="ts">
  import type { Snippet } from 'svelte';
  import { Separator } from '@ui-sdk/svelte/separator';
  import type { Rarity } from './colors';
  import ItemName from './ItemName.svelte';
  import ItemThumb from './ItemThumb.svelte';

  interface Props {
    name: string;
    base?: string;
    img: string | null;
    rarity?: Rarity;
    slot?: string;
    layout?: 'row' | 'tooltip';
    showSlot?: boolean;
    onopen?: () => void;
    children?: Snippet;
  }
  let { name, base, img, rarity = 'unique', slot, layout = 'tooltip', showSlot = true, onopen, children }: Props = $props();
</script>

{#snippet naming()}
  <span class="nm"><ItemName {name} {rarity} onclick={onopen} /></span>
  {#if base}<span class="base">{base}</span>{/if}
{/snippet}

<article class={['ic', layout, rarity, { open: !!onopen }]}>
  {#if layout === 'row'}<ItemThumb src={img} />{/if}
  {#if layout === 'tooltip'}<div class="hd">{@render naming()}</div>{/if}
  <div class="bd">
    {#if layout === 'row'}{@render naming()}{/if}
    {#if layout === 'tooltip'}
      {#if showSlot && slot}<span class="slot">{slot}</span>{/if}
      <div class="art"><ItemThumb src={img} size="lg" /></div>
      <Separator decorative class="ic-sep" />
    {/if}
    {#if children}<div class="who">{@render children()}</div>{/if}
  </div>
</article>

<style>
  .ic { position: relative; display: flex; min-width: 0; background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius); }
  .row { align-items: center; gap: var(--s-4); padding: var(--s-3); }
  .open { border-color: var(--edge); }
  .open:hover { border-color: var(--gold); background: var(--panel-2); }
  /* The name's button covers the card, so the chips are lifted above it. */
  .open .nm :global(button)::after { content: ""; position: absolute; inset: 0; }
  .bd { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .nm { font-size: var(--t-lg); }
  .nm :global(.ui-name) { font-size: inherit; }
  .base { color: var(--muted); font-size: var(--t-sm); font-style: italic; }
  .who { position: relative; z-index: 1; display: flex; flex-wrap: wrap; gap: var(--s-1); }
  .row .who { margin-top: var(--s-1); }

  .tooltip { --rc: var(--unique); flex-direction: column; overflow: hidden; background: var(--well); border-color: color-mix(in srgb, var(--rc) 55%, var(--line)); }
  .tooltip.rare { --rc: var(--rare); }
  .tooltip.magic { --rc: var(--magic); }
  .tooltip.normal { --rc: var(--normal); }
  .hd { padding: var(--s-2) var(--s-4); text-align: center; background: color-mix(in srgb, var(--rc) 14%, var(--well)); border-bottom: 1px solid color-mix(in srgb, var(--rc) 40%, var(--well)); }
  .hd .nm, .hd .base { display: block; }
  .tooltip .bd { align-items: center; gap: var(--s-2); padding: var(--s-3) var(--s-4) var(--s-4); text-align: center; }
  .slot { color: var(--muted); font-size: var(--t-sm); }
  .art { display: grid; place-items: center; }
  .tooltip :global(.ic-sep) { width: 70%; height: 1px; margin: 0 auto; background: linear-gradient(90deg, transparent, color-mix(in srgb, var(--rc) 45%, transparent), transparent); }
  .tooltip .who { justify-content: center; }
</style>
