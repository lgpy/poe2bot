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
  :global(.nav-link) { position: relative; display: inline-flex; align-items: center; gap: var(--s-2); min-height: 36px; padding: 0 var(--s-3); color: var(--muted); font: var(--t-md) var(--font-display); letter-spacing: var(--track); text-decoration: none; white-space: nowrap; text-shadow: 0 1px 0 #000; }
  :global(.nav-link:hover) { color: var(--parchment); text-shadow: 0 1px 0 #000, 0 0 10px rgba(220, 194, 138, .25); }
  /* The open page: gold text in a soft glow, over a rule that fades at both ends with a small
     cast-gold diamond at its centre (the section headings' diamond). NavMenu shares this. */
  :global(.nav-link[data-current]) { color: var(--gold-hi); text-shadow: 0 1px 0 #000, 0 0 12px rgba(220, 194, 138, .3); background: radial-gradient(ellipse 60% 70% at 50% 100%, rgba(220, 194, 138, .13), transparent 70%); }
  :global(.nav-link[data-current]::after) { content: ""; position: absolute; left: 0; right: 0; bottom: 3px; height: 1px; background: var(--rule-gold); box-shadow: 0 1px 0 #000; }
  :global(.nav-link[data-current]::before) { content: ""; position: absolute; z-index: 1; left: calc(50% - 3px); bottom: 0; width: 6px; height: 6px; transform: rotate(45deg); background: var(--metal-gold); box-shadow: 0 0 0 1px #050403, 0 0 6px rgba(220, 194, 138, .4); }
  @media (max-width: 767px) { :global(.nav-link) { min-height: 44px; } }
</style>
