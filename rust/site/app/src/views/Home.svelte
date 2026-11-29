<script lang="ts">
  import CommandDemos from '../components/CommandDemos.svelte';
  import CopyButton from '../components/CopyButton.svelte';
  import FoundEntry from '../components/FoundEntry.svelte';
  import HomePlayers from '../components/HomePlayers.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { JOIN_STEPS, LEAGUE_INVITE } from '../lib/home';
  import { keyed } from '../lib/keys';

  /** The newest few; the Found uniques view shows them all. */
  const LATEST = 8;

  const app = useApp();
  const data = $derived(app.data);
  const latest = $derived(keyed((data?.found ?? []).slice(0, LATEST), (f) => `${f.id}|${f.name}|${f.at}`));
</script>

<!-- The middle comes first in the page, so it's first when read aloud and on a narrow screen. -->
<section class="home">
  <div class="centre">
    <h1>Quick start</h1>
    <p class="sub">Everything you need to play with Fat Ark.</p>

    <div class="newbie">
      <div>
        <h2>New here? Start with this</h2>
        <p>Beginner builds, what gear to keep and tips.</p>
      </div>
      <a href="#guide">New player guide</a>
    </div>

    <h2 class="part">Join the private league</h2>
    <div class="invite"><code>{LEAGUE_INVITE}</code><CopyButton text={LEAGUE_INVITE} what="invite link" /></div>
    <ol class="steps">
      {#each JOIN_STEPS as step (step)}
        <li>{step}</li>
      {/each}
    </ol>

    <h2 class="part">Using the Discord bot</h2>
    <CommandDemos />
  </div>

  <aside class="rail players" aria-labelledby="home-players">
    <h2 id="home-players">Players</h2>
    <HomePlayers />
    <a class="all" href="#players">All players</a>
  </aside>

  <aside class="rail finds" aria-labelledby="home-finds">
    <h2 id="home-finds">Recently found uniques</h2>
    <ol class="latest">
      {#if app.status === 'loading'}
        <li class="fempty">Loading&hellip;</li>
      {:else if data}
        {#each latest as { key, row } (key)}
          <FoundEntry found={row} />
        {:else}
          <li class="fempty">None yet. Paste in #found-uniques.</li>
        {/each}
      {/if}
    </ol>
    <a class="all" href="#found-all">All found uniques</a>
  </aside>
</section>

<style>
  .home { --blue: #5cc3ff; display: grid; grid-template-columns: 260px minmax(0, 1fr) 300px; grid-template-areas: "players centre finds"; align-items: stretch; min-height: calc(100vh - var(--head, 67px) - 100px); }
  .centre { grid-area: centre; width: 100%; max-width: 860px; justify-self: center; padding: 36px 32px 48px; min-width: 0; }
  h1 { font-size: 34px; }
  .sub { margin: 6px 0 0; color: var(--muted); font-size: 17px; }
  .newbie { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 14px; margin-top: 26px; padding: 22px 24px; background: color-mix(in srgb, var(--blue) 13%, var(--bg)); border: 1px solid var(--blue); border-radius: 12px; }
  .newbie h2 { margin: 0; font: 700 21px var(--font-display); }
  .newbie p { margin: 4px 0 0; }
  .newbie a { display: inline-flex; align-items: center; justify-content: center; min-height: 44px; padding: 0 26px; background: var(--blue); border-radius: 8px; color: #04131f; font-weight: 700; text-decoration: none; }
  .newbie a:hover { background: #8ad4ff; }
  .part { margin: 40px 0 12px; font: 700 21px var(--font-display); }
  .invite { display: flex; align-items: center; gap: 12px; padding: 14px 16px 14px 20px; background: var(--panel); border: 1px solid var(--line); border-radius: 12px; }
  .invite code { flex: 1; min-width: 0; overflow-wrap: anywhere; color: #6fe0a8; font: 14px var(--font-mono); user-select: all; }
  .steps { margin: 14px 0 0; padding-left: 22px; color: var(--muted); }

  .rail { min-width: 0; padding: 28px 16px; }
  .rail h2 { margin: 0 0 14px; font: 700 17px var(--font-display); }
  .players { grid-area: players; border-right: 1px solid var(--line); }
  .finds { grid-area: finds; border-left: 1px solid var(--line); }
  .latest { list-style: none; margin: 0; padding: 0; display: grid; gap: 14px; }
  .latest :global(li) { grid-template-columns: 52px minmax(0, 1fr); }
  .latest :global(li > img), .latest :global(li > .ph) { width: 52px; height: 52px; padding: 5px; background: var(--well); border-radius: 8px; }
  .latest .fempty { color: var(--muted); font-size: 13px; }
  .all { display: inline-flex; align-items: center; min-height: 32px; margin-top: 12px; color: var(--blue); font-size: 13px; text-decoration: none; }
  .all:hover { text-decoration: underline; }

  @media (max-width: 1199px) {
    .home { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); grid-template-areas: "centre centre" "players finds"; min-height: 0; }
    .rail { border: 0; border-top: 1px solid var(--line); padding: 24px 32px; }
  }
  @media (max-width: 767px) {
    .home { grid-template-columns: minmax(0, 1fr); grid-template-areas: "centre" "players" "finds"; }
    .centre { padding: 20px 16px 28px; }
    h1 { font-size: 28px; }
    .newbie a { width: 100%; }
    .rail { padding: 20px 16px; }
    .all { min-height: 44px; }
  }
</style>
