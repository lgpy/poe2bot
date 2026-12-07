<script lang="ts">
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { playerHref } from '../lib/data';
  import { playerInfo, statsOf } from '../lib/players';
  import { classIcon } from '../lib/classes';
  import { classColor } from '../ui/colors';
  import EmptyState from '../ui/EmptyState.svelte';
  import PageHeader from '../ui/PageHeader.svelte';
  import PlayerCard from '../ui/PlayerCard.svelte';
  import TextField from '../ui/TextField.svelte';

  const app = useApp();
  const data = $derived(app.data);

  const cards = $derived.by(() => {
    if (!data) return [];
    const q = app.playersQuery.trim().toLowerCase();
    return data.everyone
      .filter((p) => !q || p.name.toLowerCase().includes(q))
      .map((p) => {
        const info = playerInfo(data, p.id);
        const avatar = data.avatars.get(p.id) ?? null;
        return { info, avatar, href: playerHref(p.id) ?? undefined };
      });
  });
</script>

<section>
  <PageHeader title="Players">
    {#snippet actions()}
      <div class="find"><TextField type="search" label="Search" placeholder="Player name" value={app.playersQuery} disabled={!data} onchange={(v) => (app.playersQuery = v)} /></div>
    {/snippet}
  </PageHeader>

  {#if !data}
    <ViewStatus loading="Loading players" />
  {:else}
    <div class="pcards">
      {#each cards as { info, avatar, href } (info.id)}
        <!-- A player without a proper key has no page, so their card isn't a link. -->
        <PlayerCard
          name={info.name}
          subtitle={info.classes.length ? info.classes.join(', ') : 'No builds yet'}
          icon={classIcon(data, info.mainClass)}
          {href}
          {avatar}
          color={classColor(info.mainClass)}
          stats={statsOf(info)}
          headingLevel={2}
        />
      {:else}
        <div class="none"><EmptyState text={data.everyone.length ? 'No matches.' : 'None yet. Use /build add.'} /></div>
      {/each}
    </div>
  {/if}
</section>

<style>
  /* Wide enough for the longest "Class . Ascendancy" beside a picture. */
  .pcards { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(340px, 100%), 1fr)); gap: var(--s-3); }
  .none { grid-column: 1 / -1; }
  .find { display: flex; width: 280px; }
  .find :global(.ui-field) { flex: 1; }
  @media (max-width: 767px) { .find { width: 100%; } }
</style>
