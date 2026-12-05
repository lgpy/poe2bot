<script lang="ts">
  import type { Rarity } from './colors';
  import ItemName from './ItemName.svelte';
  import ItemThumb from './ItemThumb.svelte';

  interface Props {
    name: string;
    img: string | null;
    rarity?: Rarity;
    meta: string;
    onopen?: () => void;
  }
  let { name, img, rarity = 'unique', meta, onopen }: Props = $props();
</script>

<li class="fe">
  <ItemThumb src={img} size="sm" />
  <span class="tx"><ItemName {name} {rarity} onclick={onopen} /><small>{meta}</small></span>
</li>

<style>
  .fe { display: flex; align-items: center; gap: var(--s-3); min-width: 0; list-style: none; }
  .tx { display: grid; min-width: 0; line-height: 1.35; }
  small { color: var(--muted); font-size: var(--t-sm); }
</style>
