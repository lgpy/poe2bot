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
  /* Row cards are glass plates in a quiet bronze frame. */
  .row { background: var(--grain), var(--glass); border-color: #6e5434 #4e3a24 #3a2a18 #4e3a24; box-shadow: 0 0 0 1px #050403, var(--bevel); }
  .row.open:hover { border-color: var(--gold-hi) var(--gold) #8a6a3e var(--gold); }
  /* The name's button covers the card, so the chips are lifted above it. */
  .open .nm :global(button)::after { content: ""; position: absolute; inset: 0; }
  .bd { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .nm { font-size: var(--t-lg); }
  .nm :global(.ui-name) { font-size: inherit; }
  .base { color: var(--muted); font-size: var(--t-sm); font-style: italic; }
  .who { position: relative; z-index: 1; display: flex; flex-wrap: wrap; gap: var(--s-1); }
  .row .who { margin-top: var(--s-1); }

  /* The in-game tooltip: a rarity frame with a black hairline outside, the header glowing
     faintly in the rarity colour from the top. An open card lights up in its colour on hover. */
  .tooltip { --rc: var(--unique); flex-direction: column; overflow: hidden; background: var(--grain), linear-gradient(180deg, #0a0908, #050505); border-color: color-mix(in srgb, var(--rc) 60%, #000); box-shadow: 0 0 0 1px #050403, inset 0 0 0 1px rgba(0, 0, 0, .8); }
  .tooltip.open:hover { border-color: color-mix(in srgb, var(--rc) 90%, #000); box-shadow: 0 0 0 1px #050403, 0 0 18px color-mix(in srgb, var(--rc) 28%, transparent); }
  .tooltip.rare { --rc: var(--rare); }
  .tooltip.magic { --rc: var(--magic); }
  .tooltip.normal { --rc: var(--normal); }
  .hd { padding: var(--s-2) var(--s-4); text-align: center; border-bottom: 1px solid color-mix(in srgb, var(--rc) 50%, #000); background: radial-gradient(ellipse 70% 120% at 50% 0%, color-mix(in srgb, var(--rc) 22%, transparent), transparent 75%), linear-gradient(180deg, color-mix(in srgb, var(--rc) 16%, #0a0908), color-mix(in srgb, var(--rc) 6%, #050505)); box-shadow: inset 0 1px 0 color-mix(in srgb, var(--rc) 30%, transparent), 0 1px 0 #000; }
  .hd .nm, .hd .base { display: block; }
  /* A name that wraps keeps the header's centring (ItemName left-aligns by default). */
  .hd .nm :global(.ui-name) { text-align: center; }
  .tooltip .bd { align-items: center; gap: var(--s-2); padding: var(--s-3) var(--s-4) var(--s-4); text-align: center; }
  .slot { color: var(--muted); font-size: var(--t-sm); }
  .art { display: grid; place-items: center; }
  .tooltip :global(.ic-sep) { position: relative; width: 70%; height: 1px; margin: 0 auto; background: linear-gradient(90deg, transparent, color-mix(in srgb, var(--rc) 45%, transparent), transparent); }
  /* A small diamond in the rarity colour at the separator's centre. */
  .tooltip :global(.ic-sep::after) { content: ""; position: absolute; left: calc(50% - 3px); top: -3px; width: 5px; height: 5px; transform: rotate(45deg); background: color-mix(in srgb, var(--rc) 80%, #000); box-shadow: 0 0 0 1px #050403; }
  .tooltip .who { justify-content: center; }
</style>
