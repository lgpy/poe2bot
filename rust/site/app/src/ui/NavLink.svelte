<script lang="ts">
  import { NavigationMenuItem, NavigationMenuLink, NavigationMenuLinkIcon } from '@ui-sdk/svelte/navigation-menu';
  import type { Snippet } from 'svelte';

  interface Props {
    href: string;
    current?: boolean;
    icon?: Snippet;
    children: Snippet;
  }
  let { href, current = false, icon, children }: Props = $props();
</script>

<NavigationMenuItem>
  <NavigationMenuLink {href} {current} class="nav-link">
    {#if icon}<NavigationMenuLinkIcon>{@render icon()}</NavigationMenuLinkIcon>{/if}
    {@render children()}
  </NavigationMenuLink>
</NavigationMenuItem>

<style>
  :global(.nav-link) { display: inline-flex; align-items: center; gap: var(--s-2); min-height: 36px; padding: 0 var(--s-3); color: var(--muted); font: var(--t-md) var(--font-display); letter-spacing: var(--track); text-decoration: none; white-space: nowrap; }
  :global(.nav-link:hover) { color: var(--parchment); }
  :global(.nav-link[data-current]) { color: var(--gold-hi); box-shadow: inset 0 -1px 0 var(--gold); }
  @media (max-width: 767px) { :global(.nav-link) { min-height: 44px; } }
</style>
