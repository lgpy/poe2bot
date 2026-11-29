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
          {#if app.data.avatars.has(player.id)}
            <PlayerAvatar src={app.data.avatars.get(player.id)} size={42} />
          {:else}
            <span class="letter" aria-hidden="true">{player.name.charAt(0).toUpperCase()}</span>
          {/if}
          <span class="who"><b>{player.name}</b><span class="cls">{player.label}</span></span>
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
  .person { display: flex; align-items: center; gap: 12px; padding: 10px 12px; border-radius: 8px; color: var(--fg); text-decoration: none; background: color-mix(in srgb, var(--cc, var(--faint)) 10%, transparent); box-shadow: inset 3px 0 0 color-mix(in srgb, var(--cc, var(--faint)) 70%, transparent); }
  .person:hover { background: color-mix(in srgb, var(--cc, var(--faint)) 18%, transparent); }
  .person :global(.avatar) { border: 2px solid color-mix(in srgb, var(--cc, var(--faint)) 60%, transparent); }
  .letter { display: grid; place-items: center; flex: none; width: 42px; height: 42px; border-radius: 50%; background: var(--well); border: 2px solid color-mix(in srgb, var(--cc, var(--faint)) 60%, transparent); font-weight: 600; }
  .who { min-width: 0; overflow-wrap: anywhere; }
  b { display: block; }
  .cls { display: block; font-size: 13px; color: color-mix(in srgb, var(--cc, var(--muted)) 75%, var(--fg)); }
  .none { color: var(--muted); font-size: 13px; }
</style>
