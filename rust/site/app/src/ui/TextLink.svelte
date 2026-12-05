<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    href: string;
    kind?: 'more' | 'back' | 'external' | 'inline';
    children: Snippet;
  }
  let { href, kind = 'more', children }: Props = $props();
  const external = $derived(kind === 'external');
</script>

<a class={['tl', kind]} {href} target={external ? '_blank' : undefined} rel={external ? 'noopener noreferrer' : undefined}>
  {#if kind === 'back'}<span aria-hidden="true">&larr;</span>{/if}{@render children()}{#if external}<span aria-hidden="true">&nearr;</span><span class="sr">(opens in a new tab)</span>{/if}
</a>

<style>
  .tl { display: inline-flex; align-items: center; gap: var(--s-1); color: var(--gold); text-decoration: none; }
  .tl:hover { color: var(--gold-hi); text-decoration: underline; text-underline-offset: 3px; }
  .more, .back { min-height: 32px; font: var(--t-sm) var(--font-display); letter-spacing: var(--track-wide); }
  .inline { display: inline; color: var(--gold-hi); text-decoration: underline; text-decoration-color: var(--bronze); text-underline-offset: 3px; }
  @media (max-width: 767px) { .more, .back { min-height: 44px; } }
</style>
