<script lang="ts">
  import { NavigationMenuContent, NavigationMenuItem, NavigationMenuLink, NavigationMenuTrigger } from '@ui-sdk/svelte/navigation-menu';
  import type { Snippet } from 'svelte';

  interface Props {
    label: string;
    items: { href: string; label: string; current?: boolean }[];
    icon?: Snippet;
  }
  let { label, items, icon }: Props = $props();

  const current = $derived(items.some((item) => item.current));
</script>

<NavigationMenuItem data-current={current || undefined}>
  <NavigationMenuTrigger class="nav-group">
    {#if icon}<span class="ic">{@render icon()}</span>{/if}
    {label}
    <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
  </NavigationMenuTrigger>
  <NavigationMenuContent class="nav-panel">
    <ul>
      {#each items as item (item.href)}
        <li><NavigationMenuLink href={item.href} current={item.current}>{item.label}</NavigationMenuLink></li>
      {/each}
    </ul>
  </NavigationMenuContent>
</NavigationMenuItem>

<style>
  :global(.nav-group) { display: inline-flex; align-items: center; gap: var(--s-2); min-height: 36px; padding: 0 var(--s-3); background: transparent; border: 0; color: var(--muted); font: var(--t-md) var(--font-display); letter-spacing: var(--track); cursor: pointer; white-space: nowrap; }
  :global(.nav-group:hover), :global(.nav-group[data-open]) { color: var(--parchment); }
  :global([data-slot='navigation-menu-item'][data-current] .nav-group) { color: var(--gold-hi); box-shadow: inset 0 -1px 0 var(--gold); }
  :global(.nav-panel) {
    min-width: var(--anchor-width); max-height: min(var(--available-height, 520px), 520px); padding: var(--s-1);
    overflow-y: auto; background: var(--well); border: 1px solid var(--edge); border-radius: var(--radius);
    box-shadow: var(--shadow-pop); font: var(--t-md)/1.5 var(--font-body);
  }
  :global(.nav-panel ul) { margin: 0; padding: 0; list-style: none; }
  :global(.nav-panel [data-slot='navigation-menu-link']) { display: flex; align-items: center; gap: var(--s-2); min-height: 32px; padding: var(--s-1) var(--s-3); color: var(--muted); text-decoration: none; white-space: nowrap; }
  :global(.nav-panel [data-slot='navigation-menu-link']:hover) { background: var(--raised); color: var(--parchment); }
  :global(.nav-panel [data-slot='navigation-menu-link'][data-current]) { color: var(--gold-hi); }
  .ic { display: inline-flex; }
  @media (max-width: 767px) { :global(.nav-group) { min-height: 44px; } }
</style>
