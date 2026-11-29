<script lang="ts">
  import DataTable from '../components/DataTable.svelte';
  import FilterSelect from '../components/FilterSelect.svelte';
  import FoundName from '../components/FoundName.svelte';
  import PlayerAvatar from '../components/PlayerAvatar.svelte';
  import PlayerLink from '../components/PlayerLink.svelte';
  import SearchField from '../components/SearchField.svelte';
  import Thumb from '../components/Thumb.svelte';
  import ViewHead from '../components/ViewHead.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { classAt, ccClass } from '../lib/classes';
  import { nameOf } from '../lib/data';
  import { keyed } from '../lib/keys';

  const app = useApp();
  const data = $derived(app.data);

  // Whoever has found the most comes first.
  const finders = $derived.by(() => {
    if (!data) return [];
    const counts = new Map<string, number>();
    for (const f of data.found) counts.set(f.id, (counts.get(f.id) ?? 0) + 1);
    return [...counts]
      .map(([id, n]) => ({ id, name: nameOf(data, id), n }))
      .sort((a, b) => b.n - a.n || a.name.localeCompare(b.name));
  });
  const options = $derived([
    { value: '', label: 'All' },
    ...finders.map((p) => ({ value: p.id, label: `${p.name} (${p.n})` })),
  ]);

  const rows = $derived.by(() => {
    if (!data) return [];
    const q = app.foundQuery.trim().toLowerCase();
    // Keyed before filtering, so a row keeps its key while the filters change.
    return keyed(data.found, (f) => `${f.id}|${f.name}|${f.at}`).filter(
      ({ row }) =>
        (!app.foundPlayer || row.id === app.foundPlayer) &&
        (!q || `${row.name} ${nameOf(data, row.id)}`.toLowerCase().includes(q)),
    );
  });

  const when = (ms: number) =>
    new Date(ms).toLocaleString(undefined, { day: 'numeric', month: 'short', year: 'numeric', hour: '2-digit', minute: '2-digit' });
</script>

<section>
  <ViewHead title="Found uniques">
    {#snippet help()}Paste in <code>#found-uniques</code>.{/snippet}
    {#snippet filters()}
      <SearchField label="Search" placeholder="Unique or player" value={app.foundQuery} disabled={!data} onchange={(v) => (app.foundQuery = v)} />
      <FilterSelect label="Player" items={options} value={app.foundPlayer} disabled={!data} onchange={(v) => (app.foundPlayer = v)} />
    {/snippet}
  </ViewHead>

  {#if !data}
    <ViewStatus loading="Loading found uniques" />
  {:else if !data.found.length}
    <div class="empty">None yet. Paste in #found-uniques.</div>
  {:else if !rows.length}
    <div class="empty">No matches.</div>
  {:else}
    <DataTable kind="ftable" heads={['Unique', 'Found by', 'When']}>
      {#each rows as { key, row } (key)}
        {@const cls = classAt(data, row.id, row.at)}
        <tr class={ccClass(cls)} title={cls || undefined}>
          <td><span class="cell"><Thumb src={row.img} /><FoundName found={row} /></span></td>
          <td><span class="finder"><PlayerAvatar src={data.avatars.get(row.id)} /><PlayerLink id={row.id} name={nameOf(data, row.id)} /></span></td>
          <td>
            {#if row.at !== null}
              <time datetime={new Date(row.at).toISOString()} title={new Date(row.at).toLocaleString()}>{when(row.at)}</time>
            {/if}
          </td>
        </tr>
      {/each}
    </DataTable>
  {/if}
</section>

<style>
  .finder { display: flex; align-items: center; gap: 10px; }
  /* A row takes the colour of the class its finder was playing. */
  /* It fades out across the first cell: some browsers repeat a gradient set on the whole row. */
  section :global(tr[class*="cc-"] > td:first-child) {
    background: linear-gradient(to right, color-mix(in srgb, var(--cc) 28%, transparent), transparent);
    box-shadow: inset 3px 0 0 var(--cc);
  }
  @media (max-width: 767px) {
    .finder { gap: 6px; }
  }
</style>
