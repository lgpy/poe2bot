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
</script>

<section class="home">
  <div>
    <h1>Fat Ark</h1>
    <div class="cta-row">
      <a class="btn primary" href="#guide">New Player</a>
      <a class="btn" href="#wanted">Wishlist</a>
    </div>

    <ul class="steps">
      <li class="step">
        <h2>Builds</h2>
        <div class="links"><a href="#guide-builds">Beginner</a><a href="#builds">League</a></div>
      </li>
      <li class="step">
        <h2>Basics</h2>
        <div class="links"><a href="#guide-gear">Gear</a><a href="#guide-tips">Tips</a></div>
      </li>
      <li class="step">
        <h2>Team</h2>
        <div class="links">
          <a href="#players">Players</a>
          {#if invite}<a href={invite} target="_blank" rel="noopener noreferrer">Discord</a>{/if}
        </div>
      </li>
    </ul>

    {#if invite}
      <div class="join">
        <div>
          <h2>Join us on Discord</h2>
        </div>
        <a class="btn primary" href={invite} target="_blank" rel="noopener noreferrer">Join Discord</a>
      </div>
    {/if}
  </div>

  <div class="finds">
    <h2 class="sec">Latest finds</h2>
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
  </div>
</section>

<style>
  .cta-row { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 18px; }
  .btn { display: inline-flex; align-items: center; justify-content: center; min-height: 40px; padding: 0 18px; border-radius: 8px; border: 1px solid var(--line-2); background: var(--panel-2); color: var(--fg); font-weight: 600; text-decoration: none; text-align: center; }
  .btn:hover { background: var(--raised); }
  .btn.primary { background: var(--fg); border-color: var(--fg); color: var(--bg); }
  .btn.primary:hover { background: #fff; }
  .home { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.35fr); gap: 28px; align-items: start; }
  .steps { list-style: none; margin: 24px 0 0; padding: 0; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  .step { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 4px 18px; padding: 11px 18px; }
  .step + .step { border-top: 1px solid var(--line); }
  .step h2 { margin: 0; font: 600 15px var(--font-body); }
  .links { display: flex; flex-wrap: wrap; gap: 4px 18px; }
  .links a { display: inline-flex; align-items: center; min-height: 28px; font-weight: 600; text-decoration: none; }
  .links a:hover { text-decoration: underline; }
  .finds h2.sec { margin: 6px 0 12px; }
  .latest { list-style: none; margin: 0; padding: 0; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  .latest :global(li) { grid-template-columns: 64px minmax(0, 1fr); gap: 12px; min-width: 0; padding: 12px 16px; }
  .latest :global(li + li) { border-top: 1px solid var(--line); }
  .latest :global(li > img), .latest :global(li > .ph) { width: 64px; height: 64px; padding: 6px; background: var(--well); border-radius: 8px; }
  .latest .fempty { padding: 12px 16px; color: var(--muted); }
  .join { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 16px; margin-top: 28px; padding: 18px; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  .join h2 { margin: 0; font: 700 18px var(--font-display); }
  @media (max-width: 999px) {
    .home { grid-template-columns: minmax(0, 1fr); }
  }
  @media (max-width: 767px) {
    .links a { min-height: 44px; }
    .btn { min-height: 44px; }
    .cta-row .btn { flex: 1 1 100%; }
  }
</style>
