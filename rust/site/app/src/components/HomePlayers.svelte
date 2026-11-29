<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import { ccClass } from '../lib/classes';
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
        <a class={['person', ccClass(player.cls)]} href={playerHref(player.id) ?? '#players'}>
          <span class="rank">{player.rank ?? '\u{2013}'}</span>
          {#if app.data.avatars.has(player.id)}
            <PlayerAvatar src={app.data.avatars.get(player.id)} size={36} />
          {:else}
            <span class="letter" aria-hidden="true">{player.name.charAt(0).toUpperCase()}</span>
          {/if}
          <span class="who"><b>{player.name}</b><span class="cls">{player.label}</span></span>
          {#if player.level !== null}
            <span class="level"><span>Lv</span> <b>{player.level}</b></span>
          {/if}
        </a>
      </li>
    {:else}
      <li class="none">No players yet.</li>
    {/each}
  {/if}
</ul>

<style>
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
  /* A light wash of the class colour (--cc, from global.css). */
  .person { display: flex; align-items: center; gap: 10px; padding: 10px 12px 10px 10px; border-radius: 8px; color: var(--fg); text-decoration: none; background: color-mix(in srgb, var(--cc, var(--faint)) 10%, transparent); box-shadow: inset 3px 0 0 color-mix(in srgb, var(--cc, var(--faint)) 70%, transparent); }
  .person:hover { background: color-mix(in srgb, var(--cc, var(--faint)) 18%, transparent); }
  .person :global(.avatar) { border: 2px solid color-mix(in srgb, var(--cc, var(--faint)) 60%, transparent); }
  .letter { display: grid; place-items: center; flex: none; width: 36px; height: 36px; border-radius: 50%; background: var(--well); border: 2px solid color-mix(in srgb, var(--cc, var(--faint)) 60%, transparent); font-weight: 600; }
  .rank { flex: none; width: 16px; text-align: center; color: var(--muted); font-size: 13px; }
  .who { flex: 1; min-width: 0; overflow-wrap: anywhere; line-height: 1.35; }
  .who b { display: block; }
  .level { flex: none; display: grid; justify-items: end; line-height: 1.15; }
  .level span { color: var(--muted); font-size: 11px; }
  .level b { font-size: 18px; }
  .cls { display: block; font-size: 13px; color: color-mix(in srgb, var(--cc, var(--muted)) 75%, var(--fg)); }
  .none { color: var(--muted); font-size: 13px; }
</style>
