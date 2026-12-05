<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import { playerHref } from '../lib/data';
  import { homePlayers } from '../lib/home';
  import PlayerAvatar from './PlayerAvatar.svelte';

  const app = useApp();
  const players = $derived(app.data ? homePlayers(app.data) : []);
</script>

<ul>
  {#if app.status === 'loading'}
    <li class="none">Loading&hellip;</li>
  {:else if app.data}
    {#each players as player (player.id)}
      <li>
        <a class={['person', player.rank !== null && player.rank <= 3 && 'top']} href={playerHref(player.id) ?? '#players'}>
          <span class="rank">{player.rank ?? '\u{2013}'}</span>
          {#if app.data.avatars.has(player.id)}
            <PlayerAvatar src={app.data.avatars.get(player.id)} size={30} />
          {:else}
            <span class="letter" aria-hidden="true">{player.name.charAt(0).toUpperCase()}</span>
          {/if}
          <span class="who"><b>{player.name}</b><span class="cls">{player.label}</span></span>
          {#if player.level !== null}
            <span class="level"><span class="said">Lv</span> {player.level}</span>
          {/if}
        </a>
      </li>
    {:else}
      <li class="none">No players yet.</li>
    {/each}
  {/if}
</ul>

<style>
  /* Styled like an in-game panel: warm text, thin dividers, gold for the top three. */
  ul { list-style: none; margin: 0; padding: 0; }
  li + li { border-top: 1px solid #1a1814; }
  .person { display: flex; align-items: center; gap: 10px; padding: 7px 4px; color: #e8dcc4; text-decoration: none; }
  .person:hover { background: #15130f; }
  .person :global(.avatar), .letter { border: 1px solid #3a3226; }
  .top :global(.avatar), .top .letter { border-color: #8a7347; }
  .letter { display: grid; place-items: center; flex: none; width: 30px; height: 30px; box-sizing: border-box; border-radius: 50%; background: #1a1814; color: #8f8676; font-size: 13px; font-weight: 600; }
  .rank { flex: none; width: 18px; text-align: right; color: #6f6a60; font: 16px 'Fontin SmallCaps', var(--font-display), sans-serif; font-variant-numeric: tabular-nums; }
  .top .rank { color: #c8a96a; }
  .who { flex: 1; min-width: 0; overflow-wrap: anywhere; line-height: 1.25; }
  .who b { display: block; font-weight: 500; }
  .cls { display: block; font-size: 12px; color: #8f8676; }
  .level { flex: none; font: 17px 'Fontin SmallCaps', var(--font-display), sans-serif; font-variant-numeric: tabular-nums; }
  /* Read aloud, not shown: the number alone says it on screen. */
  .said { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  .none { padding: 7px 4px; color: #8f8676; font-size: 13px; }
</style>
