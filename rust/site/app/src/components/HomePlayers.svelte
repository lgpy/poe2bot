<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import { playerHref } from '../lib/data';
  import { homePlayers } from '../lib/home';
  import { classColor } from '../ui/colors';
  import PlayerRow from '../ui/PlayerRow.svelte';

  const app = useApp();
  const players = $derived(app.data ? homePlayers(app.data) : []);
</script>

<ul role="list">
  {#if app.status === 'loading'}
    <li class="none">Loading&hellip;</li>
  {:else if app.data}
    {#each players as player (player.id)}
      <li>
        <PlayerRow
          variant="list"
          name={player.name}
          subtitle={player.label}
          rank={player.rank}
          level={player.level}
          href={playerHref(player.id) ?? '#players'}
          avatar={app.data.avatars.get(player.id) ?? null}
          color={classColor(player.cls)}
        />
      </li>
    {:else}
      <li class="none">No players yet.</li>
    {/each}
  {/if}
</ul>

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  /* Each row sits alone in its item, so the engraved divider goes on every row after the first. */
  li + li :global(.prow.list) { border-top-color: #2a1f14; box-shadow: inset 0 1px 0 rgba(236, 217, 166, .04); }
  .none { padding: var(--s-2) var(--s-1); color: var(--muted); font-size: var(--t-sm); }
</style>
