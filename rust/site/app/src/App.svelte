<script lang="ts">
  import { onMount, tick } from 'svelte';
  import LaunchStrip from './components/LaunchStrip.svelte';
  import ItemDrawer from './components/ItemDrawer.svelte';
  import RecentlyFound from './components/RecentlyFound.svelte';
  import SiteNav from './components/SiteNav.svelte';
  import TopBar from './components/TopBar.svelte';
  import Updated from './components/Updated.svelte';
  import { AppState, provideApp, REFRESH_MS } from './lib/app-state.svelte';
  import { Router, titleFor, type Route } from './lib/route.svelte';
  import Builds from './views/Builds.svelte';
  import FoundUniques from './views/FoundUniques.svelte';
  import Guide from './views/Guide.svelte';
  import Home from './views/Home.svelte';
  import Leaderboard from './views/Leaderboard.svelte';
  import MyPage from './views/MyPage.svelte';
  import Farms from './views/Farms.svelte';
  import Player from './views/Player.svelte';
  import Players from './views/Players.svelte';
  import Resources from './views/Resources.svelte';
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
    if (moved || route.player !== null) window.scrollTo(0, 0);
    if (moved) focusView();
  }

  // Focus the view's heading, so keyboard and screen reader users land on it.
  function focusView() {
    const view = main.querySelector('section');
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
    const first = app.fetchData().then(() => {
      if (app.status === 'ready') void arrive(router.current, false);
    });
    void arrive(router.current, false);
    // A member's page then moves on to the bot's own, newer copy.
    void Promise.all([first, app.fetchMe()]).then(() => {
      if (app.me?.signedIn) void app.refresh();
    });
    // Hidden tabs don't ask; they catch up as soon as they're looked at again.
    const look = () => {
      if (document.visibilityState === 'visible') void app.refresh();
    };
    const checking = setInterval(look, REFRESH_MS);
    document.addEventListener('visibilitychange', look);
    return () => {
      unlisten();
      clearInterval(timer);
      clearInterval(checking);
      document.removeEventListener('visibilitychange', look);
      app.stopLooking();
    };
  });
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === 'Escape') app.menuOpen = false;
  }}
/>

<TopBar onsearch={showWishlist}>
  {#snippet nav()}<SiteNav route={router.current} />{/snippet}
</TopBar>
<LaunchStrip />

<div class="shell">
  <main bind:this={main}>
    <Updated phone />
    {#if router.current.page === 'home'}
      <Home />
    {:else if router.current.page === 'guide'}
      <Guide part={router.current.guidePart} onpart={(p) => router.replaceView(`#guide-${p}`)} />
    {:else if router.current.tab === 'me'}
      <MyPage />
    {:else if router.current.tab === 'signin-failed' || router.current.tab === 'signin-not-member'}
      <MyPage problem={router.current.tab} />
    {:else if router.current.tab === 'leaderboard'}
      <Leaderboard />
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
      <Resources />
    {/if}
    <footer class="note">Data: <a href="https://www.poe2wiki.net" target="_blank" rel="noopener noreferrer">poe2wiki.net</a></footer>
  </main>
  <RecentlyFound />
</div>

<ItemDrawer
  onsamepage={async () => {
    await tick();
    focusView();
  }}
/>
