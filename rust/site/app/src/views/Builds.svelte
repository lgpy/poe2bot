<script lang="ts">
  import BuildLink from '../components/BuildLink.svelte';
  import ClassSigil from '../components/ClassSigil.svelte';
  import ClassTag from '../components/ClassTag.svelte';
  import MeterPanel from '../components/MeterPanel.svelte';
  import MeterRow from '../components/MeterRow.svelte';
  import PlayerLink from '../components/PlayerLink.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { ascLabel, ccClass, classIcon, NO_ASC, UNKNOWN_CLASS } from '../lib/classes';
  import Avatar from '../ui/Avatar.svelte';
  import Code from '../ui/Code.svelte';
  import { classColor } from '../ui/colors';
  import DataTable from '../ui/DataTable.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
  import PageHeader from '../ui/PageHeader.svelte';
  import SectionHeading from '../ui/SectionHeading.svelte';
  import Select from '../ui/Select.svelte';
  import { keyed } from '../lib/keys';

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
</script>

<section>
  <PageHeader title="Builds">
    {#snippet help()}Add with <Code>/build add</Code>.{/snippet}
    {#snippet actions()}
      <Select label="Class" items={options} value={app.buildsClass} disabled={!data} onchange={(v) => (app.buildsClass = v ?? '')} />
    {/snippet}
  </PageHeader>

  <SectionHeading text="Classes" />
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

  <SectionHeading text="Builds" />
  {#if !data}
    <ViewStatus loading="Loading builds" />
  {:else if shown.length}
    <div class="btable">
      <DataTable heads={[{ key: 'player', label: 'Player' }, { key: 'build', label: 'Build' }, { key: 'asc', label: 'Ascendancy' }, { key: 'guide', label: 'Guide' }]} minWidth={620}>
        {#each shown as { key, row } (key)}
          <tr>
            <td>
              <span class="who"><Avatar src={data.avatars.get(row.id) ?? null} name={row.p} size={26} color={classColor(row.cls)} decorative /><b><PlayerLink id={row.id} name={row.p} /></b></span>
            </td>
            <td>{row.name}</td>
            <td><ClassTag cls={row.cls} text={ascLabel(row)} icon={classIcon(data, row.cls)} /></td>
            <td><BuildLink build={row} /></td>
          </tr>
        {/each}
      </DataTable>
    </div>
  {:else if data.builds.length}
    <EmptyState text="No {app.buildsClass} builds yet." />
  {:else}
    <EmptyState text="None yet. Use /build add." />
  {/if}
</section>

<style>
  .who { display: flex; align-items: center; gap: var(--s-3); }
  .who b { font-weight: 600; }
  .who :global(a) { color: var(--fg); text-decoration: none; }
  .who :global(a:hover) { color: var(--gold-hi); text-decoration: underline; text-underline-offset: 3px; }
  @media (max-width: 767px) {
    .btable :global(td) { padding-block: 4px; height: 52px; }
    .btable :global(td a) { display: inline-flex; align-items: center; min-height: 44px; min-width: 44px; }
  }
</style>
