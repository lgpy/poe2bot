<script lang="ts">
  import type { Snippet } from 'svelte';
  import { useApp } from '../lib/app-state.svelte';
  import type { Page, Route, Tab } from '../lib/route.svelte';
  import NavBar from '../ui/NavBar.svelte';
  import NavLink from '../ui/NavLink.svelte';
  import NavMenu from '../ui/NavMenu.svelte';
  import NavIcon, { type IconName } from './NavIcon.svelte';

  interface Props {
    route: Route;
  }
  let { route }: Props = $props();

  const app = useApp();

  type Link = { href: string; label: string } & ({ tab: Tab } | { page: Page });
  const isCurrent = (link: Link) => ('tab' in link ? link.tab === route.tab : link.page === route.page);

  const main: (Link & { icon: IconName })[] = [
    { href: '#home', label: 'Home', icon: 'home', page: 'home' },
    { href: '#wanted', label: 'Wishlist', icon: 'heart', tab: 'wanted' },
  ];
  // "My page" is only there for someone signed in.
  const mine: Link & { icon: IconName } = { href: '#me', label: 'My page', icon: 'user', tab: 'me' };
  const shownMain = $derived(app.me?.signedIn ? [...main, mine] : main);

  const menus: { name: string; icon: IconName; links: Link[] }[] = [
    {
      name: 'League',
      icon: 'league',
      links: [
        { href: '#leaderboard', label: 'Leaderboard', tab: 'leaderboard' },
        { href: '#players', label: 'Players', tab: 'players' },
        { href: '#builds', label: 'Builds', tab: 'builds' },
        { href: '#farms', label: 'Farms', tab: 'farms' },
      ],
    },
    {
      name: 'Loot',
      icon: 'gem',
      links: [
        { href: '#found-all', label: 'Found uniques', tab: 'found-all' },
        { href: '#showcase', label: 'Showcase', tab: 'showcase' },
      ],
    },
    {
      name: 'Help',
      icon: 'help',
      links: [
        { href: '#guide', label: 'New Player', page: 'guide' },
        { href: '#resources', label: 'Resources', page: 'resources' },
      ],
    },
  ];

  const icons: Partial<Record<IconName, Snippet>> = { home, heart, user, league, gem, help };

  let box: HTMLElement;
  // On a phone the nav scrolls sideways: keep the current link or menu in view.
  $effect(() => {
    void route;
    const at = box.querySelector('[data-current]');
    const list = box.querySelector('[data-slot="navigation-menu-list"]');
    if (!at || !list) return;
    const a = at.getBoundingClientRect();
    const b = list.getBoundingClientRect();
    if (a.left < b.left || a.right > b.right) list.scrollLeft += a.left - b.left - 16;
  });
</script>

{#snippet home()}<NavIcon name="home" />{/snippet}
{#snippet heart()}<NavIcon name="heart" />{/snippet}
{#snippet user()}<NavIcon name="user" />{/snippet}
{#snippet league()}<NavIcon name="league" />{/snippet}
{#snippet gem()}<NavIcon name="gem" />{/snippet}
{#snippet help()}<NavIcon name="help" />{/snippet}

<div class="site-nav" bind:this={box}>
  <NavBar label="Site" openOnHover={false}>
    {#each shownMain as link (link.href)}
      <NavLink href={link.href} current={isCurrent(link)} icon={icons[link.icon]}>{link.label}</NavLink>
    {/each}
    {#each menus as menu (menu.name)}
      <NavMenu
        label={menu.name}
        icon={icons[menu.icon]}
        items={menu.links.map((link) => ({ href: link.href, label: link.label, current: isCurrent(link) }))}
      />
    {/each}
  </NavBar>
</div>

<style>
  .site-nav { display: contents; }
</style>
