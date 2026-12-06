<script lang="ts">
  import { Button } from '@ui-sdk/svelte/button';
  import type { Rarity } from './colors';

  type Props = {
    name: string;
    rarity?: Rarity;
    size?: 'sm' | 'md' | 'lg';
  } & ({ href: string; onclick?: undefined } | { onclick?: (() => void) | undefined; href?: undefined });

  let { name, rarity = 'unique', size = 'md', onclick, href }: Props = $props();
  // Wiki links leave the site, so they open in a new tab.
  const external = $derived(href !== undefined && /^https?:/.test(href));
</script>

{#if href}
  <a class="ui-name {rarity} {size}" {href} target={external ? '_blank' : undefined} rel={external ? 'noopener noreferrer' : undefined}>{name}</a>
{:else if onclick}
  <Button class="ui-name {rarity} {size}" onclick={() => onclick?.()}>{name}</Button>
{:else}
  <span class="ui-name {rarity} {size}">{name}</span>
{/if}

<style>
  :global(.ui-name) { display: inline; padding: 0; background: none; border: 0; font: 400 var(--t-md)/1.25 var(--font-display); letter-spacing: .02em; text-align: left; text-decoration: none; overflow-wrap: anywhere; cursor: inherit; }
  :global(button.ui-name), :global(a.ui-name) { cursor: pointer; }
  :global(:is(button, a).ui-name:hover) { text-decoration: underline; text-underline-offset: 3px; }
  :global(.ui-name.sm) { font-size: var(--t-sm); }
  :global(.ui-name.lg) { font-size: var(--t-xl); }
  /* A faint glow of the name's own colour; normal items stay plain. */
  :global(.ui-name.unique) { color: var(--unique); text-shadow: 0 1px 0 #000, 0 0 10px rgba(200, 128, 60, .3); }
  :global(.ui-name.rare) { color: var(--rare); text-shadow: 0 1px 0 #000, 0 0 10px rgba(216, 196, 106, .25); }
  :global(.ui-name.magic) { color: var(--magic); text-shadow: 0 1px 0 #000, 0 0 10px rgba(138, 140, 240, .3); }
  :global(.ui-name.normal) { color: var(--normal); }
</style>
