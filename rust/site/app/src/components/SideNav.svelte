<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import type { Page, Route, Tab } from '../lib/route.svelte';

  interface Props {
    route: Route;
  }
  let { route }: Props = $props();

  const app = useApp();

  type Link = { href: string; label: string } & ({ tab: Tab } | { page: Page });
  const groups: { name: string; links: Link[] }[] = [
    {
      name: 'League',
      links: [
        { href: '#home', label: 'Home', page: 'home' },
        { href: '#wanted', label: 'Wishlist', tab: 'wanted' },
        { href: '#builds', label: 'Builds', tab: 'builds' },
        { href: '#farms', label: 'Farms', tab: 'farms' },
        { href: '#players', label: 'Players', tab: 'players' },
        { href: '#showcase', label: 'Showcase', tab: 'showcase' },
        { href: '#found-all', label: 'Found uniques', tab: 'found-all' },
      ],
    },
    {
      name: 'Help',
      links: [
        { href: '#guide', label: 'New player tips', page: 'guide' },
        { href: '#resources', label: 'Resources', page: 'resources' },
      ],
    },
  ];
  const isCurrent = (link: Link) => ('tab' in link ? link.tab === route.tab : link.page === route.page);

  let nav: HTMLElement;
  // On a phone the nav strip scrolls sideways: keep the current link visible.
  $effect(() => {
    void route;
    void app.status; // the Wishlist count arrives with the data and widens the strip
    const link = nav.querySelector('[aria-current="page"]');
    if (!link) return;
    const at = link.getBoundingClientRect();
    const box = nav.getBoundingClientRect();
    if (at.left < box.left || at.right > box.right) nav.scrollLeft += at.left - box.left - 16;
  });
</script>

<nav class="side" id="site-nav" aria-label="Site" bind:this={nav}>
  {#each groups as group (group.name)}
    <span class="grp">{group.name}</span>
    {#each group.links as link (link.href)}
      <!-- The click closes the phone menu even when the hash doesn't change. -->
      <a href={link.href} aria-current={isCurrent(link) ? 'page' : undefined} onclick={() => (app.menuOpen = false)}>
        {link.label}
        {#if link.href === '#wanted' && app.data}<span class="num">{app.data.items.length}</span>{/if}
      </a>
    {/each}
  {/each}
</nav>

<style>
  nav.side { grid-area: nav; display: flex; flex-direction: column; gap: 2px; padding: 20px 12px; border-right: 1px solid var(--line); }
  .grp { padding: 8px 12px; font-size: 11px; font-weight: 600; letter-spacing: .08em; text-transform: uppercase; color: var(--faint); }
  a + .grp { padding-top: 20px; }
  a { display: flex; align-items: center; justify-content: space-between; gap: 6px; padding: 9px 12px; border-radius: 6px; color: var(--muted); text-decoration: none; white-space: nowrap; }
  a:hover { color: var(--fg); }
  a[aria-current="page"] { background: var(--raised); color: #fff; font-weight: 600; }
  .num { font-family: var(--font-display); font-weight: 600; font-variant-numeric: tabular-nums; }
  a[aria-current="page"] .num { color: var(--unique); }

  @media (max-width: 767px) {
    nav.side { flex-direction: row; gap: 6px; padding: 8px max(16px, env(safe-area-inset-right, 0px)) 8px max(16px, env(safe-area-inset-left, 0px)); overflow-x: auto; border-right: 0; border-bottom: 1px solid var(--line); scrollbar-width: none; }
    .grp { display: none; }
    a { flex: none; min-height: 44px; padding: 0 12px; }
    :global(body.menu-open) nav.side { flex-direction: column; gap: 2px; overflow: visible; }
    :global(body.menu-open) .grp { display: block; }
  }
</style>
