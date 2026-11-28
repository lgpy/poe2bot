<script lang="ts">
  import FoundEntry from '../components/FoundEntry.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { keyed } from '../lib/keys';

  /** The newest few; the Found uniques view shows them all. */
  const LATEST = 4;
  /** The Discord buttons stay hidden while this is empty. */
  const DISCORD_INVITE: string = '';
  const invite = /^https:\/\/discord\.(gg|com)\//.test(DISCORD_INVITE) ? DISCORD_INVITE : null;

  const app = useApp();
  const data = $derived(app.data);
  const latest = $derived(keyed((data?.found ?? []).slice(0, LATEST), (f) => `${f.id}|${f.name}|${f.at}`));
  // The only place with the summary counts.
  const stats = $derived(
    data
      ? [
          { label: 'build-enabling', n: data.items.filter((i) => i.core).length },
          { label: 'nice to have', n: data.items.filter((i) => !i.core).length },
          { label: 'players', n: data.players.length },
          { label: 'builds', n: data.builds.length },
          { label: 'items showcased', n: data.showcase.length },
        ]
      : [],
  );
</script>

<section>
  <h1>Welcome to Fat Ark</h1>
  <p class="lede">New to the game or a seasoned exile, start here. Learn the basics, pick a build, and see what the league is playing, chasing and finding.</p>
  <div class="cta-row">
    <a class="btn primary" href="#guide">New player? Start here</a>
    <a class="btn" href="#wanted">Open the Wishlist</a>
  </div>

  <ol class="steps">
    <li class="step">
      <span class="num" aria-hidden="true">1</span>
      <h2>Choose a Build</h2>
      <p>Start with a build that's friendly for new players, or see what the rest of the league is running.</p>
      <div class="links"><a href="#guide-builds">Beginner builds</a><a href="#builds">League builds</a></div>
    </li>
    <li class="step">
      <span class="num" aria-hidden="true">2</span>
      <h2>Learn the Basics</h2>
      <p>What gear to look for in the campaign, and tips that save you time on the way through.</p>
      <div class="links"><a href="#guide-gear">Gear to look for</a><a href="#guide-tips">Campaign tips</a></div>
    </li>
    <li class="step">
      <span class="num" aria-hidden="true">3</span>
      <h2>Meet the Team</h2>
      <p>See who's playing, what they're farming and the uniques they still need.</p>
      <div class="links">
        <a href="#players">Meet the players</a>
        {#if invite}<a href={invite} target="_blank" rel="noopener noreferrer">Join Discord</a>{/if}
      </div>
    </li>
  </ol>

  <section class="glance" aria-labelledby="glance-h">
    <div class="glance-head">
      <h2 class="sec" id="glance-h">The league right now</h2>
      <a class="more" href="#wanted">Open the Wishlist &rarr;</a>
    </div>
    <div class="stats">
      {#each stats as stat (stat.label)}
        <div class="stat"><b>{stat.n}</b><span>{stat.label}</span></div>
      {/each}
    </div>
    <h2 class="sec">Latest finds</h2>
    <ol class="latest">
      {#if app.status === 'loading'}
        <li class="fempty">Loading&hellip;</li>
      {:else if data}
        {#each latest as { key, row } (key)}
          <FoundEntry found={row} />
        {:else}
          <li class="fempty">Nothing found yet. Paste a unique in #found-uniques on Discord when you get one.</li>
        {/each}
      {/if}
    </ol>
  </section>

  {#if invite}
    <div class="join">
      <div>
        <h2>Join us on Discord</h2>
        <p>Add your builds with the bot, paste your finds and show off your best items. Everything on this site updates from there.</p>
      </div>
      <a class="btn primary" href={invite} target="_blank" rel="noopener noreferrer">Join Discord</a>
    </div>
  {/if}
</section>

<style>
  .lede { margin: 8px 0 0; color: var(--muted); max-width: 62ch; }
  .cta-row { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 18px; }
  .btn { display: inline-flex; align-items: center; justify-content: center; min-height: 40px; padding: 0 18px; border-radius: 8px; border: 1px solid var(--line-2); background: var(--panel-2); color: var(--fg); font-weight: 600; text-decoration: none; text-align: center; }
  .btn:hover { background: var(--raised); }
  .btn.primary { background: var(--fg); border-color: var(--fg); color: var(--bg); }
  .btn.primary:hover { background: #fff; }
  .steps { list-style: none; margin: 28px 0 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 12px; }
  .step { display: flex; flex-direction: column; padding: 16px 18px; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  .num { font: 700 22px var(--font-display); color: var(--faint); }
  .step h2 { margin: 6px 0 4px; font: 600 16px var(--font-body); }
  .step p { margin: 0 0 12px; color: var(--muted); }
  .links { margin-top: auto; display: flex; flex-wrap: wrap; gap: 4px 18px; }
  .links a, .more { display: inline-flex; align-items: center; min-height: 28px; font-weight: 600; text-decoration: none; }
  .links a:hover, .more:hover { text-decoration: underline; }
  .glance { margin-top: 28px; }
  .glance-head { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px; margin-bottom: 12px; }
  .glance-head h2.sec { margin: 0; }
  .stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(130px, 1fr)); gap: 8px; min-height: 36px; }
  .stat { display: flex; flex-direction: column; padding: 12px 14px; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  .stat b { font: 700 26px/1.2 var(--font-display); font-variant-numeric: tabular-nums; }
  .stat span { color: var(--muted); font-size: 12px; }
  .latest { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 8px; }
  .latest :global(li) { min-width: 0; padding: 10px 12px; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  .latest .fempty { color: var(--muted); }
  .join { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 16px; margin-top: 28px; padding: 18px; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  .join h2 { margin: 0; font: 700 18px var(--font-display); }
  .join p { margin: 4px 0 0; color: var(--muted); max-width: 58ch; }
  @media (max-width: 767px) {
    .links a, .more { min-height: 44px; }
    .btn { min-height: 44px; }
    .cta-row .btn { flex: 1 1 100%; }
  }
</style>
