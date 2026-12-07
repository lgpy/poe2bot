<script lang="ts">
  import BuildLink from '../components/BuildLink.svelte';
  import ClassTag from '../components/ClassTag.svelte';
  import ItemGrid from '../components/ItemGrid.svelte';
  import ItemTable from '../components/ItemTable.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { ascLabel, classIcon } from '../lib/classes';
  import Avatar from '../ui/Avatar.svelte';
  import { classColor } from '../ui/colors';
  import DataTable from '../ui/DataTable.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
  import ErrorState from '../ui/ErrorState.svelte';
  import ItemThumb from '../ui/ItemThumb.svelte';
  import PageHeader from '../ui/PageHeader.svelte';
  import SectionHeading from '../ui/SectionHeading.svelte';
  import StatLine from '../ui/StatLine.svelte';
  import TextLink from '../ui/TextLink.svelte';
  import type { Item } from '../lib/data';
  import { keyed } from '../lib/keys';
  import { playerInfo, statsOf } from '../lib/players';
  import { playerKnown } from '../lib/route.svelte';
  import { bySlot } from '../lib/slots';

  interface Props {
    /** The key from the address, which may name nobody. */
    id: string;
  }
  let { id }: Props = $props();

  const app = useApp();
  const data = $derived(app.data);
  const info = $derived(data && playerKnown(data, id) ? playerInfo(data, id) : null);

  const inOrder = (items: Item[]): Item[] => {
    const slots = bySlot(data?.slotOrder ?? []);
    return [...items].sort((a, b) => slots(a, b) || a.item.localeCompare(b.item));
  };
</script>

<section>
  {#if !data}
    <ViewStatus loading="Loading player" />
  {:else if !info}
    <div class="back"><TextLink href="#players" kind="back">All players</TextLink></div>
    {#snippet seeAll()}<TextLink href="#players">See all players</TextLink>{/snippet}
    <ErrorState title="Player not found" action={seeAll} live />
  {:else}
    <div class="phead" style:--cc={classColor(info.mainClass) ?? 'var(--edge)'}>
      <PageHeader title={info.name}>
        {#snippet back()}<TextLink href="#players" kind="back">All players</TextLink>{/snippet}
        {#snippet help()}
          {#if info.classes.length}<span class="pcls">{info.classes.join(', ')}</span>{/if}
          <StatLine stats={statsOf(info)} />
        {/snippet}
      </PageHeader>
      {#if data.avatars.has(info.id) || info.mainClass}
        <span class="pic"><Avatar src={data.avatars.get(info.id) ?? null} name={info.name} size={64} color={classColor(info.mainClass)} decorative /></span>
      {/if}
    </div>

    <SectionHeading text="Builds" count={info.builds.length} />
    {#if info.builds.length}
      <div class="ptable">
        <DataTable heads={[{ key: 'build', label: 'Build' }, { key: 'asc', label: 'Ascendancy' }, { key: 'guide', label: 'Guide' }]} stack>
          {#each keyed(info.builds, (b) => b.name) as { key, row } (key)}
            <tr>
              <td class="strong title">{row.name}</td>
              <td class="sub"><ClassTag cls={row.cls} text={ascLabel(row)} icon={classIcon(data, row.cls)} /></td>
              <td class="trail"><BuildLink build={row} /></td>
            </tr>
          {/each}
        </DataTable>
      </div>
    {:else}
      <EmptyState text="None yet." />
    {/if}

    <SectionHeading text="Still needs: build-enabling" count={info.core.length} tone="core" />
    {#if info.core.length}
      <ItemGrid items={inOrder(info.core)} />
    {:else}
      <EmptyState text="None." />
    {/if}

    <SectionHeading text="Still needs: nice to have" count={info.nice.length} tone="nice" />
    {#if info.nice.length}
      <ItemTable items={inOrder(info.nice)} />
    {:else}
      <EmptyState text="None." />
    {/if}

    <SectionHeading text="Farming" count={info.farms.length} />
    {#if info.farms.length}
      <ul class="mechs" role="list">
        {#each info.farms as mech (mech.name)}
          <li class="mech"><ItemThumb src={mech.icon} size="sm" />{mech.name}</li>
        {/each}
      </ul>
    {:else}
      <EmptyState text="None." />
    {/if}
  {/if}
</section>

<style>
  .back { margin-bottom: var(--s-3); }
  /* The player's picture sits at the header's end, ringed in their class colour. */
  .phead { position: relative; }
  .phead :global(.phd) { padding-right: 88px; }
  .pic { position: absolute; right: 0; bottom: var(--s-4); }
  .pcls { display: block; margin-bottom: var(--s-1); color: color-mix(in srgb, var(--cc) 40%, var(--muted)); font-style: normal; overflow-wrap: anywhere; }
  .phead :global(.st) { font-style: normal; }
  .ptable :global(td.strong) { font-weight: 600; }
  .mechs { display: flex; flex-wrap: wrap; gap: var(--s-2); margin: 0; padding: 0; list-style: none; }
  /* Small glass plates, as for the item rows. */
  .mech { display: inline-flex; align-items: center; gap: var(--s-2); padding: var(--s-1) var(--s-4) var(--s-1) var(--s-2); background: var(--grain), var(--glass); border: 1px solid; border-color: #6e5434 #4e3a24 #3a2a18 #4e3a24; box-shadow: 0 0 0 1px #050403, var(--bevel); font: var(--t-md) var(--font-display); letter-spacing: var(--track); color: var(--parchment); }
  @media (max-width: 767px) {
    .phead :global(.phd) { padding-right: 0; }
    .pic { display: none; }
  }
</style>
