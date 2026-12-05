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
  .tt { --rc: var(--unique); min-width: 0; max-width: 420px; background: #050505; border: 1px solid color-mix(in srgb, var(--rc) 55%, #000); border-radius: var(--radius); text-align: center; font: var(--t-sm)/1.4 var(--font-display); }
  .rare { --rc: var(--rare); }
  .magic { --rc: var(--magic); }
  .normal { --rc: var(--normal); }
  header { padding: var(--s-2) var(--s-4); background: color-mix(in srgb, var(--rc) 14%, #000); border-bottom: 1px solid color-mix(in srgb, var(--rc) 40%, #000); color: var(--rc); font-size: var(--t-lg); line-height: 1.2; }
  .tt-head { padding: var(--s-2) var(--s-4); background: var(--panel); border-bottom: 1px solid var(--line-2); text-align: left; font: var(--t-sm)/1.4 var(--font-body); }
  .art { display: grid; place-items: center; padding: var(--s-3); }
  .sec { padding: var(--s-2) var(--s-4); }
  .sec :global(p) { margin: 0; color: #9a9a9a; }
  .sec :global(p b) { color: #e8e8e8; font-weight: 400; }
  .sec :global(p.mod) { color: var(--magic); }
  .sec :global(p.implicit) { color: var(--mana-hi); }
  .sec :global(p.flavour) { color: var(--unique); font-style: italic; }
  .tt :global(.tt-sep) { width: 70%; height: 1px; margin: 0 auto; background: linear-gradient(90deg, transparent, color-mix(in srgb, var(--rc) 50%, #000), transparent); }
</style>
