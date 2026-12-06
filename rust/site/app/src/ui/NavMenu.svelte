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
  :global(.nav-group) { position: relative; text-shadow: 0 1px 0 #000; display: inline-flex; align-items: center; gap: var(--s-2); min-height: 36px; padding: 0 var(--s-3); background: transparent; border: 0; color: var(--muted); font: var(--t-md) var(--font-display); letter-spacing: var(--track); cursor: pointer; white-space: nowrap; }
  :global(.nav-group:hover), :global(.nav-group[data-open]) { color: var(--parchment); text-shadow: 0 1px 0 #000, 0 0 10px rgba(220, 194, 138, .25); }
  /* Marked like a current NavLink. */
  :global([data-slot='navigation-menu-item'][data-current] .nav-group) { color: var(--gold-hi); text-shadow: 0 1px 0 #000, 0 0 12px rgba(220, 194, 138, .3); background: radial-gradient(ellipse 60% 70% at 50% 100%, rgba(220, 194, 138, .13), transparent 70%); }
  :global([data-slot='navigation-menu-item'][data-current] .nav-group::after) { content: ""; position: absolute; left: 0; right: 0; bottom: 3px; height: 1px; background: var(--rule-gold); box-shadow: 0 1px 0 #000; }
  :global([data-slot='navigation-menu-item'][data-current] .nav-group::before) { content: ""; position: absolute; z-index: 1; left: calc(50% - 3px); bottom: 0; width: 6px; height: 6px; transform: rotate(45deg); background: var(--metal-gold); box-shadow: 0 0 0 1px #050403, 0 0 6px rgba(220, 194, 138, .4); }
  /* Lit from above like a Callout. The gold line sits inside the edge: the panel scrolls, so
     anything outside its box is clipped. */
  :global(.nav-panel) {
    position: relative; min-width: var(--anchor-width); max-height: min(var(--available-height, 520px), 520px); padding: var(--s-1);
    overflow-y: auto; background: var(--grain), rgba(10, 9, 8, .97); border: 1px solid; border-color: transparent #4e3a24 #3a2a18 #4e3a24; border-radius: var(--radius);
    box-shadow: 0 0 0 1px #050403, var(--bevel), var(--shadow-pop); font: var(--t-md)/1.5 var(--font-body);
  }
  :global(.nav-panel::before) { content: ""; position: absolute; left: 0; right: 0; top: 0; height: 2px; background: var(--rule-gold); }
  :global(.nav-panel ul) { margin: 0; padding: 0; list-style: none; }
  :global(.nav-panel [data-slot='navigation-menu-link']) { display: flex; align-items: center; gap: var(--s-2); min-height: 32px; padding: var(--s-1) var(--s-3); color: var(--muted); text-decoration: none; white-space: nowrap; }
  :global(.nav-panel [data-slot='navigation-menu-link']:hover) { background: var(--raised); color: var(--parchment); }
  :global(.nav-panel [data-slot='navigation-menu-link'][data-current]) { color: var(--gold-hi); }
  .ic { display: inline-flex; }
  @media (max-width: 767px) { :global(.nav-group) { min-height: 44px; } }
</style>
