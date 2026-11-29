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
        { href: '#leaderboard', label: 'Leaderboard', tab: 'leaderboard' },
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
        { href: '#guide', label: 'New Player', page: 'guide' },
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
  nav.side { display: flex; flex-wrap: wrap; align-items: center; gap: 2px; min-width: 0; }
  .grp { display: none; }
  a { display: flex; align-items: center; justify-content: space-between; gap: 6px; padding: 7px 10px; border-radius: 6px; color: var(--muted); text-decoration: none; white-space: nowrap; }
  a:hover { color: var(--fg); }
  a[aria-current="page"] { background: var(--raised); color: #fff; font-weight: 600; }
  .num { font-family: var(--font-display); font-weight: 600; font-variant-numeric: tabular-nums; }
  a[aria-current="page"] .num { color: var(--unique); }

  /* Until it fits beside the logo and search, the nav has a row of its own. */
  @media (max-width: 1439px) {
    nav.side { order: 8; width: 100%; }
  }
  @media (max-width: 767px) {
    nav.side { flex-wrap: nowrap; gap: 6px; overflow-x: auto; scrollbar-width: none; }
    a { flex: none; min-height: 44px; padding: 0 12px; }
    :global(body.menu-open) nav.side { flex-direction: column; align-items: stretch; gap: 2px; max-height: calc(100dvh - 140px); overflow-y: auto; }
    :global(body.menu-open) .grp { display: block; padding: 8px 12px; font-size: 12px; font-weight: 600; color: var(--faint); }
  }
</style>
