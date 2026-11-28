<script lang="ts">
  import { onMount, tick } from 'svelte';
  import LaunchStrip from './components/LaunchStrip.svelte';
  import ItemDrawer from './components/ItemDrawer.svelte';
  import RecentlyFound from './components/RecentlyFound.svelte';
  import SideNav from './components/SideNav.svelte';
  import TopBar from './components/TopBar.svelte';
  import Updated from './components/Updated.svelte';
  import { AppState, provideApp } from './lib/app-state.svelte';
  import { Router, titleFor, type Route } from './lib/route.svelte';
  import Builds from './views/Builds.svelte';
  import EmptyView from './views/EmptyView.svelte';
  import FoundUniques from './views/FoundUniques.svelte';
  import Guide from './views/Guide.svelte';
  import Home from './views/Home.svelte';
  import Farms from './views/Farms.svelte';
  import Player from './views/Player.svelte';
  import Players from './views/Players.svelte';
  import Showcase from './views/Showcase.svelte';
  import Wishlist from './views/Wishlist.svelte';

  const app = provideApp(new AppState());
  const router = new Router((route, moved) => void arrive(route, moved));
  let main: HTMLElement;

  async function arrive(route: Route, moved: boolean) {
    app.menuOpen = false;
    app.closeDetails(false);
    if (route.tab !== 'wanted') app.searchOpen = false;
    await tick();
    const part = route.guidePart ? document.getElementById(`g-${route.guidePart}`) : null;
    if (part) part.scrollIntoView({ block: 'start' });
    else if (moved || route.player !== null) window.scrollTo(0, 0);
    if (moved) focusView(part);
  }

  // Focus the view's heading, so keyboard and screen reader users land on it.
  function focusView(part: HTMLElement | null = null) {
    const view = part ?? main.querySelector('section');
    const target = view?.querySelector<HTMLElement>('h1, h2') ?? view;
    if (!(target instanceof HTMLElement)) return;
    target.setAttribute('tabindex', '-1');
    target.focus({ preventScroll: true });
  }

  // The top bar's search is the Wishlist search: typing in it from another view goes there.
  function showWishlist() {
    if (app.status === 'ready') router.replaceView('#wanted');
  }

  $effect(() => {
    const title = titleFor(router.current, app.data);
    if (title !== null) document.title = title;
  });
  $effect(() => {
    document.body.dataset.state = app.status;
    document.body.dataset.page = router.current.page;
    document.body.classList.toggle('menu-open', app.menuOpen);
    document.body.classList.toggle('search-open', app.searchOpen);
  });

  onMount(() => {
    const unlisten = router.listen();
    const timer = setInterval(() => (app.now = Date.now()), 60 * 1000);
    void app.fetchData().then(() => {
      if (app.status === 'ready') void arrive(router.current, false);
    });
    void arrive(router.current, false);
    return () => {
      unlisten();
      clearInterval(timer);
    };
  });
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === 'Escape') app.menuOpen = false;
  }}
/>

<TopBar onsearch={showWishlist} />
<LaunchStrip />

<div class="shell">
  <SideNav route={router.current} />
  <main bind:this={main}>
    <Updated phone />
    {#if router.current.page === 'home'}
      <Home />
    {:else if router.current.page === 'guide'}
      <Guide part={router.current.guidePart} />
    {:else if router.current.tab === 'wanted'}
      <Wishlist />
    {:else if router.current.player !== null}
      <Player id={router.current.player} />
    {:else if router.current.tab === 'players'}
      <Players />
    {:else if router.current.tab === 'showcase'}
      <Showcase />
    {:else if router.current.tab === 'found-all'}
      <FoundUniques />
    {:else if router.current.tab === 'farms'}
      <Farms />
    {:else if router.current.tab === 'builds'}
      <Builds />
    {:else}
      <EmptyView route={router.current} />
    {/if}
    <footer class="note">This board comes from the league's Discord bot and updates within a minute of any change. Item data and pictures: <a href="https://www.poe2wiki.net" target="_blank" rel="noopener noreferrer">poe2wiki.net</a>.</footer>
  </main>
  <RecentlyFound />
</div>

<ItemDrawer
  onsamepage={async () => {
    await tick();
    focusView();
  }}
/>
