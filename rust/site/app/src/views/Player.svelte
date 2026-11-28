<script lang="ts">
  import AscCell from '../components/AscCell.svelte';
  import BuildLink from '../components/BuildLink.svelte';
  import ClassSigil from '../components/ClassSigil.svelte';
  import DataTable from '../components/DataTable.svelte';
  import ItemGrid from '../components/ItemGrid.svelte';
  import ItemTable from '../components/ItemTable.svelte';
  import PlayerAvatar from '../components/PlayerAvatar.svelte';
  import PlayerCounts from '../components/PlayerCounts.svelte';
  import SectionLabel from '../components/SectionLabel.svelte';
  import Thumb from '../components/Thumb.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { classIcon } from '../lib/classes';
  import type { Item } from '../lib/data';
  import { keyed } from '../lib/keys';
  import { playerInfo } from '../lib/players';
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
    <a class="back" href="#players">&larr; All players</a>
    <div class="empty state error" role="alert"><b>Player not found</b><span><a href="#players">See all players</a></span></div>
  {:else}
    <a class="back" href="#players">&larr; All players</a>
    <header class="phead">
      {#if data.avatars.has(info.id)}
        <PlayerAvatar src={data.avatars.get(info.id)} size={56} />
      {:else if info.mainClass}
        {#key info.id}<ClassSigil icon={classIcon(data, info.mainClass)} letter={info.mainClass.charAt(0).toUpperCase()} />{/key}
      {/if}
      <div>
        <h1>{info.name}</h1>
        {#if info.classes.length}<div class="pcls">{info.classes.join(', ')}</div>{/if}
        <PlayerCounts {info} />
      </div>
    </header>

    <SectionLabel text="Builds" count={info.builds.length} />
    {#if info.builds.length}
      <DataTable kind="ptable" heads={['Build', 'Ascendancy', 'Guide']}>
        {#each keyed(info.builds, (b) => b.name) as { key, row } (key)}
          <tr>
            <td class="strong">{row.name}</td>
            <td><AscCell {data} build={row} /></td>
            <td><BuildLink build={row} /></td>
          </tr>
        {/each}
      </DataTable>
    {:else}
      <div class="empty">None yet.</div>
    {/if}

    <SectionLabel text="Still needs: build-enabling" count={info.core.length} tier="core" />
    {#if info.core.length}
      <ItemGrid items={inOrder(info.core)} />
    {:else}
      <div class="empty">None.</div>
    {/if}

    <SectionLabel text="Still needs: nice to have" count={info.nice.length} tier="nice" />
    {#if info.nice.length}
      <ItemTable items={inOrder(info.nice)} />
    {:else}
      <div class="empty">None.</div>
    {/if}

    <SectionLabel text="Farming" count={info.farms.length} />
    {#if info.farms.length}
      <div class="mechs">
        {#each info.farms as mech (mech.name)}
          <span class="mech"><Thumb src={mech.icon} />{mech.name}</span>
        {/each}
      </div>
    {:else}
      <div class="empty">None.</div>
    {/if}
  {/if}
</section>

<style>
  .back { display: inline-block; margin-bottom: 14px; color: var(--muted); text-decoration: none; }
  .back:hover { color: var(--fg); text-decoration: underline; }
  .phead { display: flex; align-items: center; gap: 16px; margin-bottom: 28px; }
  .phead > :global(.sigil) { width: 56px; height: 56px; font-size: 22px; }
  .phead > :global(.sigil img) { width: 46px; height: 46px; }
  .phead > div { min-width: 0; }
  .pcls { margin-top: 4px; color: var(--muted); overflow-wrap: anywhere; }
  .mechs { display: flex; flex-wrap: wrap; gap: 8px; }
  .mech { display: inline-flex; align-items: center; gap: 10px; padding: 8px 14px 8px 10px; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  .mech :global(img), .mech :global(.ph) { width: 28px; height: 28px; object-fit: contain; }
  @media (max-width: 767px) {
    .back { display: inline-flex; align-items: center; min-height: 44px; }
  }
</style>
