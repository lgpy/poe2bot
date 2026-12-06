<script lang="ts">
  import MeterPanel from '../components/MeterPanel.svelte';
  import MeterRow from '../components/MeterRow.svelte';
  import PlayerLink from '../components/PlayerLink.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import Code from '../ui/Code.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
  import ItemThumb from '../ui/ItemThumb.svelte';
  import PageHeader from '../ui/PageHeader.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { nameOf } from '../lib/data';
  import { mechClass } from '../lib/text';

  const app = useApp();

  // Most farmed first; ties keep the bot's order.
  const rows = $derived.by(() => {
    const data = app.data;
    if (!data) return [];
    return data.mechanics
      .map((mech) => ({
        ...mech,
        who: [...new Set(data.farms.get(mech.name))]
          .map((id) => ({ id, name: nameOf(data, id) }))
          .sort((a, b) => a.name.localeCompare(b.name)),
      }))
      .sort((a, b) => b.who.length - a.who.length);
  });
  const used = $derived(rows.filter((r) => r.who.length));
  const nobody = $derived(rows.filter((r) => !r.who.length).map((r) => r.name));
  const max = $derived(Math.max(1, ...used.map((r) => r.who.length)));
</script>

<section>
  <PageHeader title="Farms">
    {#snippet help()}Pick with <Code>/farming</Code>.{/snippet}
  </PageHeader>

  {#if !app.data}
    <ViewStatus loading="Loading farms" />
  {:else if !rows.length}
    <EmptyState text="None yet." />
  {:else}
    <MeterPanel {nobody}>
      {#each used as row (row.name)}
        <MeterRow name={row.name} count={row.who.length} {max} unit="player" accent={mechClass(row.name)}>
          {#snippet icon()}<ItemThumb src={row.icon} size="sm" />{/snippet}
          {#snippet sub()}{#each row.who as w, i (w.id)}{i ? ', ' : ''}<PlayerLink id={w.id} name={w.name} />{/each}{/snippet}
        </MeterRow>
      {/each}
    </MeterPanel>
  {/if}
</section>

<style>
  /* One colour per mechanic, muted like the class colours: the bar, the name, the count and the icon's glow. */
  section :global(.m-abyss) { --cc: #7d9160; }
  section :global(.m-ritual) { --cc: #a0574a; }
  section :global(.m-expedition) { --cc: #5f85a3; }
  section :global(.m-breach) { --cc: #8a72a6; }
  section :global(.m-delirium) { --cc: #b8b4aa; }
  section :global(.m-trial-of-the-sekhemas) { --cc: #a8955a; }
  section :global(.m-trial-of-chaos) { --cc: #9a6a80; }
  section :global(.m-vaal-temple) { --cc: #8a4a3a; }
  section :global([class*=" m-"] > .ui-th img) { filter: drop-shadow(0 0 8px color-mix(in srgb, var(--cc) 55%, transparent)); }
  section :global([class*=" m-"] > .mcount) { color: color-mix(in srgb, var(--cc) 70%, var(--fg)); }
</style>
