<script lang="ts">
  import BuildLink from '../components/BuildLink.svelte';
  import ClassChart from '../components/ClassChart.svelte';
  import ClassTag from '../components/ClassTag.svelte';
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

  <SectionHeading text="Builds" />
  {#if !data}
    <ViewStatus loading="Loading builds" />
  {:else if shown.length}
    <div class="btable">
      <DataTable heads={[{ key: 'player', label: 'Player' }, { key: 'build', label: 'Build' }, { key: 'asc', label: 'Ascendancy' }, { key: 'guide', label: 'Guide' }]} minWidth={620} stack>
        {#each shown as { key, row } (key)}
          <tr>
            <td class="sub">
              <span class="who"><Avatar src={data.avatars.get(row.id) ?? null} name={row.p} size={26} color={classColor(row.cls)} decorative /><b><PlayerLink id={row.id} name={row.p} /></b></span>
            </td>
            <td class="title">{row.name}</td>
            <td class="sub"><ClassTag cls={row.cls} text={ascLabel(row)} icon={classIcon(data, row.cls)} /></td>
            <td class="trail"><BuildLink build={row} /></td>
          </tr>
        {/each}
      </DataTable>
    </div>
  {:else if data.builds.length}
    <EmptyState text="No {app.buildsClass} builds yet." />
  {:else}
    <EmptyState text="None yet. Use /build add." />
  {/if}

  {#if data}
    <SectionHeading text="Classes" />
    <ClassChart
      rows={used.map((g) => ({ name: g.name, icon: g.icon, letter: g.letter, count: g.builds.length, sub: g.ascendancies }))}
      {nobody}
      unit="build"
      accent={ccClass}
    />
  {/if}
</section>

<style>
  .who { display: flex; align-items: center; gap: var(--s-3); }
  .who b { font-weight: 600; }
  .who :global(a) { color: var(--fg); text-decoration: none; }
  .who :global(a:hover) { color: var(--gold-hi); text-decoration: underline; text-underline-offset: 3px; }
  @media (max-width: 767px) {
    /* The build's name is the row's title, so the player moves to the second line: the picture
       to the left of both lines, and the name's link covers the row. */
    .btable :global(td.sub:has(.who)), .who { display: contents; }
    .who :global(.ui-av) { --size: 40px !important; grid-column: 2; grid-row: 1 / 3; margin-left: var(--s-3); }
    .who b { grid-column: 3; grid-row: 2; align-self: start; padding: 0 0 9px var(--s-3); font-size: var(--t-sm); font-weight: 400; white-space: nowrap; }
    .who :global(a) { position: static !important; color: var(--muted); }
    .who :global(a)::after { content: ""; position: absolute; inset: 0; }
    .btable :global(td.trail a) { min-width: 44px; justify-content: flex-end; }
  }
</style>
