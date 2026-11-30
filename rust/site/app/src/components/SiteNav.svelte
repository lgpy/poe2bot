<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import NavIcon, { type IconName } from './NavIcon.svelte';
  import type { Page, Route, Tab } from '../lib/route.svelte';

  interface Props {
    route: Route;
  }
  let { route }: Props = $props();

  const app = useApp();

  type Link = { href: string; label: string; icon: IconName } & ({ tab: Tab } | { page: Page });
  /** A group with `menu` is a dropdown; the others' links sit in the bar. */
  const groups: { name: string; icon?: IconName; menu: boolean; links: Link[] }[] = [
    {
      name: 'Main',
      menu: false,
      links: [
        { href: '#home', label: 'Home', icon: 'home', page: 'home' },
        { href: '#wanted', label: 'Wishlist', icon: 'heart', tab: 'wanted' },
      ],
    },
    {
      name: 'League',
      icon: 'league',
      menu: true,
      links: [
        { href: '#leaderboard', label: 'Leaderboard', icon: 'trophy', tab: 'leaderboard' },
        { href: '#players', label: 'Players', icon: 'user', tab: 'players' },
        { href: '#builds', label: 'Builds', icon: 'hammer', tab: 'builds' },
        { href: '#farms', label: 'Farms', icon: 'map', tab: 'farms' },
      ],
    },
    {
      name: 'Loot',
      icon: 'gem',
      menu: true,
      links: [
        { href: '#found-all', label: 'Found uniques', icon: 'sparkles', tab: 'found-all' },
        { href: '#showcase', label: 'Showcase', icon: 'photo', tab: 'showcase' },
      ],
    },
    {
      name: 'Help',
      icon: 'help',
      menu: true,
      links: [
        { href: '#guide', label: 'New Player', icon: 'compass', page: 'guide' },
        { href: '#resources', label: 'Resources', icon: 'link', page: 'resources' },
      ],
    },
  ];
  // "My page" is only there for someone signed in.
  const mine: Link = { href: '#me', label: 'My page', icon: 'user', tab: 'me' };
  const shownGroups = $derived(
    app.me?.signedIn ? groups.map((g) => (g.name === 'Main' ? { ...g, links: [...g.links, mine] } : g)) : groups,
  );
  const isCurrent = (link: Link) => ('tab' in link ? link.tab === route.tab : link.page === route.page);

  /** The dropdown that is open, by group name. */
  let open = $state<string | null>(null);
  $effect(() => {
    void route;
    open = null;
  });
  function follow() {
    open = null;
    app.menuOpen = false;
  }

  let nav: HTMLElement;
  // On a phone the nav strip scrolls sideways: keep the current link visible.
  $effect(() => {
    void route;
    const link = nav.querySelector('[aria-current="page"]');
    if (!link) return;
    const at = link.getBoundingClientRect();
    const box = nav.getBoundingClientRect();
    if (at.left < box.left || at.right > box.right) nav.scrollLeft += at.left - box.left - 16;
  });
</script>

<svelte:window
  onclick={(e) => {
    if (open !== null && !(e.target instanceof Element && e.target.closest('#site-nav .group'))) open = null;
  }}
  onkeydown={(e) => {
    if (e.key !== 'Escape' || open === null) return;
    nav.querySelector<HTMLElement>('[aria-expanded="true"]')?.focus();
    open = null;
  }}
/>

{#snippet item(link: Link)}
  <!-- The click closes the menus even when the hash doesn't change. -->
  <a href={link.href} aria-current={isCurrent(link) ? 'page' : undefined} onclick={follow}>
    <NavIcon name={link.icon} />
    {link.label}
  </a>
{/snippet}

<nav class="side" id="site-nav" aria-label="Site" bind:this={nav}>
  {#each shownGroups as group (group.name)}
    {#if group.menu}
      {@const id = `nav-${group.name.toLowerCase()}`}
      <div
        class="group"
        onfocusout={(e) => {
          // Safari gives no relatedTarget for a clicked link, so only a real move elsewhere closes.
          if (open === group.name && e.relatedTarget instanceof Node && !e.currentTarget.contains(e.relatedTarget)) open = null;
        }}
      >
        <span class="grp">{group.name}</span>
        <button
          type="button"
          class="toggle"
          class:active={group.links.some(isCurrent)}
          aria-expanded={open === group.name}
          aria-controls={id}
          onclick={() => (open = open === group.name ? null : group.name)}
        >
          {#if group.icon}<NavIcon name={group.icon} />{/if}
          {group.name}
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" aria-hidden="true"><path d="M6 9l6 6 6-6"/></svg>
        </button>
        <div class="menu" class:open={open === group.name} {id}>
          {#each group.links as link (link.href)}{@render item(link)}{/each}
        </div>
      </div>
    {:else}
      {#each group.links as link (link.href)}{@render item(link)}{/each}
    {/if}
  {/each}
</nav>

<style>
  nav.side { display: flex; flex-wrap: wrap; align-items: center; gap: 2px; min-width: 0; }
  .grp { display: none; }
  a, .toggle { display: flex; align-items: center; gap: 6px; padding: 7px 10px; border-radius: 6px; color: var(--muted); font-weight: 700; text-decoration: none; white-space: nowrap; }
  .toggle { background: transparent; border: 0; font: inherit; font-weight: 700; cursor: pointer; }
  a:hover, .toggle:hover, .toggle[aria-expanded="true"] { color: var(--fg); }
  a[aria-current="page"], .toggle.active { background: var(--raised); color: #fff; }
  .group { position: relative; }
  .menu { display: none; position: absolute; top: calc(100% + 6px); left: 0; z-index: 1; min-width: 180px; flex-direction: column; gap: 2px; padding: 4px; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; }
  .menu.open { display: flex; }
  .menu a:hover { background: var(--raised); }

  /* Until it fits beside the logo and search, the nav has a row of its own. */
  @media (max-width: 1439px) {
    nav.side { order: 8; width: 100%; }
  }
  @media (max-width: 767px) {
    nav.side { flex-wrap: nowrap; gap: 6px; overflow-x: auto; scrollbar-width: none; }
    a { flex: none; min-height: 44px; padding: 0 12px; }
    /* No dropdowns on a phone: every link sits in the strip, or under its heading in the menu. */
    .group, .menu, .menu.open { display: contents; }
    .toggle { display: none; }
    :global(body.menu-open) nav.side { flex-direction: column; align-items: stretch; gap: 2px; max-height: calc(100dvh - 140px); overflow-y: auto; }
    :global(body.menu-open) .grp { display: block; padding: 8px 12px; font-size: 12px; font-weight: 600; color: var(--faint); }
  }
</style>
