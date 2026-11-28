<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import { nameOf } from '../lib/data';
  import { playerKnown, type Page, type Route } from '../lib/route.svelte';
  import { plural } from '../lib/text';

  // Phase 1 stand-in: each view's title, help line, loading and error states. Phase 2 replaces
  // it with one component per view.
  interface Props {
    route: Route;
  }
  let { route }: Props = $props();

  const app = useApp();
  const data = $derived(app.data);
  // A board route always has a tab, so 'board' itself is never a view.
  const view = $derived(route.player !== null ? 'player' : (route.tab ?? (route.page as Exclude<Page, 'board'>)));

  const titles = {
    home: 'Welcome to Fat Ark',
    wanted: 'Wishlist',
    builds: 'Builds',
    farms: 'Farms',
    players: 'Players',
    showcase: 'Showcase',
    'found-all': 'Found uniques',
    guide: 'New player tips',
    resources: 'Resources',
  };
  const loading = {
    wanted: 'Loading the league board',
    builds: 'Loading builds',
    farms: 'Loading farms',
    players: 'Loading players',
    showcase: 'Loading the showcase',
    'found-all': 'Loading found uniques',
    player: 'Loading player',
  };

  const title = $derived.by(() => {
    if (view !== 'player') return titles[view];
    if (!data || route.player === null) return '';
    return playerKnown(data, route.player) ? nameOf(data, route.player) : 'Player not found';
  });
  const waiting = $derived(view in loading ? loading[view as keyof typeof loading] : null);

  const wanted = $derived.by(() => {
    if (!data) return 'Uniques the league still needs.';
    if (!data.items.length) return 'Nobody needs a unique right now.';
    const wanting = new Set(data.items.flatMap((i) => i.wanters.map((w) => w.id))).size;
    return `${plural(data.items.length, 'unique')} wanted by ${plural(wanting, 'player')}.`;
  });
  const builds = $derived.by(() => {
    if (!data) return 'What the league is playing.';
    if (!data.builds.length) return 'No builds yet.';
    return `${plural(data.builds.length, 'build')} from ${plural(new Set(data.builds.map((b) => b.id)).size, 'player')}.`;
  });
  const players = $derived.by(() => {
    if (!data) return 'Everyone on the board.';
    return data.everyone.length ? `${plural(data.everyone.length, 'player')} on the board.` : 'No players yet.';
  });
  const found = $derived.by(() => {
    if (!data?.found.length) return 'Every unique the league has found.';
    return `${plural(data.found.length, 'unique')} found by ${plural(new Set(data.found.map((f) => f.id)).size, 'player')}.`;
  });
</script>

<section>
  {#if title}
    <div class="vhead">
      <div>
        <h1>{title}</h1>
        {#if view === 'home'}
          <p class="help">New to the game or a seasoned exile, start here. Learn the basics, pick a build, and see what the league is playing, chasing and finding.</p>
        {:else if view === 'wanted'}
          <p class="help">{wanted} <span class="more-help">Found one? Paste it in <code>#found-uniques</code> on Discord and it comes off your wishlist.</span></p>
        {:else if view === 'builds'}
          <p class="help">{builds} Add yours with <code>/build add</code> in Discord.</p>
        {:else if view === 'farms'}
          <p class="help">What the league is farming. Pick yours with <code>/farming</code> in Discord.</p>
        {:else if view === 'players'}
          <p class="help">{players} Pick a name to see their builds and what they still need.</p>
        {:else if view === 'showcase'}
          <p class="help">The league's best crafts and drops, newest first. <span class="more-help">Copy an item in game with Ctrl+C and paste it in <code>#showcase</code> on Discord, with a note if you like. <code>/showcase remove</code> takes it down.</span></p>
        {:else if view === 'found-all'}
          <p class="help">{found} Paste yours in <code>#found-uniques</code> on Discord.</p>
        {:else if view === 'guide'}
          <p class="help">Path of Exile 2: a quick start guide for new players.</p>
        {:else if view === 'resources'}
          <p class="help">Useful tools and links.</p>
        {/if}
      </div>
    </div>
  {/if}

  {#if waiting && app.status === 'loading'}
    <div class="empty state" role="status"><span class="spinner" aria-hidden="true"></span>{waiting}&hellip;</div>
  {:else if waiting && app.status === 'error'}
    <div class="empty state error" role="alert"><b>Couldn't load the league board</b><span>{app.error} Try refreshing the page in a minute.</span></div>
  {/if}
</section>
