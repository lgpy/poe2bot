<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Rarity } from './colors';
  import ItemName from './ItemName.svelte';
  import ItemThumb from './ItemThumb.svelte';

  interface Props {
    name: string;
    img: string | null;
    rarity?: Rarity;
    meta: string | Snippet;
    href?: string;
    onopen?: () => void;
  }
  let { name, img, rarity = 'unique', meta, href, onopen }: Props = $props();
</script>

<li class="fe">
  <ItemThumb src={img} size="sm" />
  <span class="tx">{#if href}<ItemName {name} {rarity} {href} />{:else}<ItemName {name} {rarity} onclick={onopen} />{/if}<small>{#if typeof meta === 'string'}{meta}{:else}{@render meta()}{/if}</small></span>
</li>

<style>
  .fe { display: flex; align-items: center; gap: var(--s-3); min-width: 0; list-style: none; }
  .tx { display: grid; min-width: 0; line-height: 1.35; }
  small { color: var(--muted); font-size: var(--t-sm); }
</style>
