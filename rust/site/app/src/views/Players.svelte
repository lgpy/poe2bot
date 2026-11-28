<script lang="ts">
  import ClassSigil from '../components/ClassSigil.svelte';
  import PlayerCounts from '../components/PlayerCounts.svelte';
  import SearchField from '../components/SearchField.svelte';
  import ViewHead from '../components/ViewHead.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { classIcon } from '../lib/classes';
  import { playerHref } from '../lib/data';
  import { playerInfo } from '../lib/players';
  import { plural } from '../lib/text';

  const app = useApp();
  const data = $derived(app.data);

  const cards = $derived.by(() => {
    if (!data) return [];
    const q = app.playersQuery.trim().toLowerCase();
    return data.everyone
      .filter((p) => !q || p.name.toLowerCase().includes(q))
      .map((p) => {
        const info = playerInfo(data, p.id);
        return { info, icon: classIcon(data, info.mainClass), href: playerHref(p.id) };
      });
  });

  const summary = $derived.by(() => {
    if (!data) return 'Everyone on the board.';
    return data.everyone.length ? `${plural(data.everyone.length, 'player')} on the board.` : 'No players yet.';
  });
</script>

<section>
  <ViewHead title="Players">
    {#snippet help()}{summary} Pick a name to see their builds and what they still need.{/snippet}
    {#snippet filters()}
      <SearchField label="Search" placeholder="Player name" value={app.playersQuery} disabled={!data} onchange={(v) => (app.playersQuery = v)} />
    {/snippet}
  </ViewHead>

  {#if !data}
    <ViewStatus loading="Loading players" />
  {:else}
    <div class="pcards">
      {#each cards as { info, icon, href } (info.id)}
        <!-- A player without a proper key has no page, so their card isn't a link. -->
        <svelte:element this={href ? 'a' : 'div'} class="pcard" {href}>
          {#if icon}
            <span class="pbadge"><ClassSigil {icon} letter={info.mainClass.charAt(0)} label={info.mainClass} /></span>
          {/if}
          <div class="pname">{info.name}</div>
          {#if info.classes.length}
            <div class="pcls">{info.classes.join(', ')}</div>
          {:else}
            <div class="pcls">No builds yet</div>
          {/if}
          <PlayerCounts {info} />
        </svelte:element>
      {:else}
        <div class="empty">{data.everyone.length ? 'No player matches that name.' : 'No players yet. Add a build in Discord with /build add.'}</div>
      {/each}
    </div>
  {/if}
</section>

<style>
  .pcards { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 12px; }
  .empty { grid-column: 1 / -1; }
  .pcard { position: relative; display: block; min-width: 0; padding: 14px 16px; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; color: inherit; text-decoration: none; }
  a.pcard:hover { background: var(--panel-2); border-color: var(--line-2); }
  .pname { padding-right: 40px; font-weight: 600; font-size: 16px; overflow-wrap: anywhere; }
  .pcls { padding-right: 40px; color: var(--muted); font-size: 13px; overflow-wrap: anywhere; }
  .pbadge { position: absolute; top: 12px; right: 12px; display: flex; }
</style>
