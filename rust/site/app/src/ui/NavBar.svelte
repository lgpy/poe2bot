<script lang="ts">
  import { NavigationMenu, NavigationMenuList } from '@ui-sdk/svelte/navigation-menu';
  import type { Snippet } from 'svelte';

  interface Props {
    label?: string;
    openOnHover?: boolean;
    children: Snippet;
  }
  let { label = 'Site', openOnHover = true, children }: Props = $props();
</script>

<NavigationMenu class="navbar" aria-label={label} {openOnHover}>
  <NavigationMenuList>{@render children()}</NavigationMenuList>
</NavigationMenu>

<style>
  :global(.navbar) { display: flex; flex-wrap: wrap; align-items: center; flex: 1; min-width: 0; }
  :global(.navbar [data-slot='navigation-menu-list']) { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-1); margin: 0; padding: 0; list-style: none; }
  @media (max-width: 767px) {
    :global(.navbar [data-slot='navigation-menu-list']) { flex-wrap: nowrap; overflow-x: auto; scrollbar-width: none; }
  }
</style>
