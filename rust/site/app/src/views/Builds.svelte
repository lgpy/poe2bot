<script lang="ts">
  import AscCell from '../components/AscCell.svelte';
  import BuildLink from '../components/BuildLink.svelte';
  import ClassSigil from '../components/ClassSigil.svelte';
  import DataTable from '../components/DataTable.svelte';
  import FilterSelect from '../components/FilterSelect.svelte';
  import MeterPanel from '../components/MeterPanel.svelte';
  import MeterRow from '../components/MeterRow.svelte';
  import PlayerLink from '../components/PlayerLink.svelte';
  import ViewHead from '../components/ViewHead.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { ccClass, NO_ASC, UNKNOWN_CLASS } from '../lib/classes';
  import { keyed } from '../lib/keys';
  import { plural } from '../lib/text';

  const app = useApp();
  const data = $derived(app.data);

  const options = $derived([
    { value: '', label: 'All' },
    ...(data?.classes ?? []).map((c) => ({ value: c.name, label: c.name })),
  ]);

  // One group per class, plus one for builds whose class the bot doesn't list.
  const groups = $derived.by(() => {
    if (!data) return [];
    const known = new Set(data.classes.map((c) => c.name));
    const all = data.classes.map((c) => ({
      name: c.name,
      icon: c.icon,
      letter: c.name[0]!.toUpperCase(),
      builds: data.builds.filter((b) => b.cls === c.name),
    }));
    const unknown = data.builds.filter((b) => !known.has(b.cls));
    if (unknown.length) all.push({ name: UNKNOWN_CLASS, icon: null, letter: '?', builds: unknown });
    return all.map((g) => ({
      ...g,
      ascendancies: [...new Set(g.builds.map((b) => b.asc || NO_ASC))].sort((a, b) => a.localeCompare(b)).join(', '),
    }));
  });
  const used = $derived(
    groups.filter((g) => g.builds.length).sort((a, b) => b.builds.length - a.builds.length || a.name.localeCompare(b.name)),
  );
  const nobody = $derived(groups.filter((g) => !g.builds.length).map((g) => g.name).sort((a, b) => a.localeCompare(b)));
  const max = $derived(Math.max(1, ...used.map((g) => g.builds.length)));

  const shown = $derived(
    keyed(
      (data?.builds ?? [])
        .filter((b) => !app.buildsClass || b.cls === app.buildsClass)
        .sort((a, b) => a.p.localeCompare(b.p) || a.name.localeCompare(b.name)),
      (b) => `${b.id}|${b.name}`,
    ),
  );

  const summary = $derived.by(() => {
    if (!data) return 'What the league is playing.';
    if (!data.builds.length) return 'No builds yet.';
    return `${plural(data.builds.length, 'build')} from ${plural(new Set(data.builds.map((b) => b.id)).size, 'player')}.`;
  });
</script>

<section>
  <ViewHead title="Builds">
    {#snippet help()}{summary} Add yours with <code>/build add</code> in Discord.{/snippet}
    {#snippet filters()}
      <FilterSelect label="Class" items={options} value={app.buildsClass} disabled={!data} onchange={(v) => (app.buildsClass = v)} />
    {/snippet}
  </ViewHead>

  <h2 class="sec">Class popularity</h2>
  {#if data}
    <MeterPanel {nobody}>
      {#each used as group (group.name)}
        <MeterRow name={group.name} count={group.builds.length} {max} unit="build" accent={ccClass(group.name)}>
          {#snippet icon()}<ClassSigil icon={group.icon} letter={group.letter} />{/snippet}
          {#snippet sub()}{group.ascendancies}{/snippet}
        </MeterRow>
      {/each}
    </MeterPanel>
  {/if}

  <h2 class="sec">Who plays what</h2>
  {#if !data}
    <ViewStatus loading="Loading builds" />
  {:else if shown.length}
    <DataTable kind="btable" heads={['Player', 'Build', 'Ascendancy', 'Guide']}>
      {#each shown as { key, row } (key)}
        <tr>
          <td class="strong"><PlayerLink id={row.id} name={row.p} /></td>
          <td>{row.name}</td>
          <td><AscCell {data} build={row} /></td>
          <td><BuildLink build={row} /></td>
        </tr>
      {/each}
    </DataTable>
  {:else if data.builds.length}
    <div class="empty">Nobody is playing {app.buildsClass} yet.</div>
  {:else}
    <div class="empty">No builds yet. Add one in Discord with /build add.</div>
  {/if}
</section>

<style>
  /* The class colour rings the sigil too. */
  section :global([class*=" cc-"] > .sigil) { box-shadow: 0 0 0 1px var(--cc); }
</style>
