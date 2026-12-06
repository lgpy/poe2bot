<script lang="ts">
  import type { Snippet } from 'svelte';
  import { Separator } from '@ui-sdk/svelte/separator';
  import type { Rarity } from './colors';

  interface Props {
    name: string;
    base?: string;
    rarity?: Rarity;
    art?: Snippet;
    header?: Snippet;
    sections: { key: string; block: Snippet }[];
  }
  let { name, base, rarity = 'unique', art, header, sections }: Props = $props();
</script>

<article class="tt {rarity}">
  {#if header}<div class="tt-head">{@render header()}</div>{/if}
  <header>
    <div class="nm">{name}</div>
    {#if base && base !== name}<div class="bs">{base}</div>{/if}
  </header>
  {#if art}<div class="art">{@render art()}</div>{/if}
  {#each sections as section, i (section.key)}
    {#if i > 0}<Separator decorative class="tt-sep" />{/if}
    <div class="sec">{@render section.block()}</div>
  {/each}
</article>

<style>
  .tt { --rc: var(--unique); min-width: 0; max-width: 420px; border: 1px solid; border-radius: var(--radius); background: var(--grain), linear-gradient(180deg, #0a0908, #050505); border-color: color-mix(in srgb, var(--rc) 60%, #000); box-shadow: 0 0 0 1px #050403, inset 0 0 0 1px rgba(0, 0, 0, .8); text-align: center; font: var(--t-sm)/1.4 var(--font-display); }
  .rare { --rc: var(--rare); }
  .magic { --rc: var(--magic); }
  .normal { --rc: var(--normal); }
  /* Framed and lit like an ItemCard's header. */
  header { padding: var(--s-2) var(--s-4); border-bottom: 1px solid color-mix(in srgb, var(--rc) 50%, #000); background: radial-gradient(ellipse 70% 120% at 50% 0%, color-mix(in srgb, var(--rc) 22%, transparent), transparent 75%), linear-gradient(180deg, color-mix(in srgb, var(--rc) 16%, #0a0908), color-mix(in srgb, var(--rc) 6%, #050505)); box-shadow: inset 0 1px 0 color-mix(in srgb, var(--rc) 30%, transparent), 0 1px 0 #000; color: var(--rc); font-size: var(--t-lg); line-height: 1.2; }
  .tt-head { padding: var(--s-2) var(--s-4); background: var(--panel); border-bottom: 1px solid var(--line-2); text-align: left; font: var(--t-sm)/1.4 var(--font-body); }
  .art { display: grid; place-items: center; padding: var(--s-3); }
  .sec { padding: var(--s-2) var(--s-4); }
  .sec :global(p) { margin: 0; color: #9a9a9a; }
  .sec :global(p b) { color: #e8e8e8; font-weight: 400; }
  .sec :global(p.mod) { color: var(--magic); }
  .sec :global(p.implicit) { color: var(--mana-hi); }
  .sec :global(p.flavour) { color: var(--unique); font-style: italic; }
  .tt :global(.tt-sep) { position: relative; width: 70%; height: 1px; margin: 0 auto; background: linear-gradient(90deg, transparent, color-mix(in srgb, var(--rc) 50%, #000), transparent); }
  .tt :global(.tt-sep::after) { content: ""; position: absolute; left: calc(50% - 3px); top: -3px; width: 5px; height: 5px; transform: rotate(45deg); background: color-mix(in srgb, var(--rc) 80%, #000); box-shadow: 0 0 0 1px #050403; }
</style>
