<script lang="ts">
  import DataTable from '../components/DataTable.svelte';
  import FilterSelect from '../components/FilterSelect.svelte';
  import FoundName from '../components/FoundName.svelte';
  import PlayerLink from '../components/PlayerLink.svelte';
  import SearchField from '../components/SearchField.svelte';
  import Thumb from '../components/Thumb.svelte';
  import ViewHead from '../components/ViewHead.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { nameOf } from '../lib/data';
  import { keyed } from '../lib/keys';
  import { plural } from '../lib/text';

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

  const summary = $derived(
    data?.found.length
      ? `${plural(data.found.length, 'unique')} found by ${plural(finders.length, 'player')}.`
      : 'Every unique the league has found.',
  );

  const day = (ms: number) => new Date(ms).toLocaleDateString(undefined, { day: 'numeric', month: 'short', year: 'numeric' });
</script>

<section>
  <ViewHead title="Found uniques">
    {#snippet help()}{summary} Paste yours in <code>#found-uniques</code> on Discord.{/snippet}
    {#snippet filters()}
      <SearchField label="Search" placeholder="Unique or player" value={app.foundQuery} disabled={!data} onchange={(v) => (app.foundQuery = v)} />
      <FilterSelect label="Player" items={options} value={app.foundPlayer} disabled={!data} onchange={(v) => (app.foundPlayer = v)} />
    {/snippet}
  </ViewHead>

  {#if !data}
    <ViewStatus loading="Loading found uniques" />
  {:else if !data.found.length}
    <div class="empty">Nothing found yet. Paste a unique in #found-uniques on Discord when you get one.</div>
  {:else if !rows.length}
    <div class="empty">No found uniques match these filters.</div>
  {:else}
    <DataTable kind="ftable" heads={['Unique', 'Found by', 'When']}>
      {#each rows as { key, row } (key)}
        <tr>
          <td><span class="cell"><Thumb src={row.img} /><FoundName found={row} /></span></td>
          <td><PlayerLink id={row.id} name={nameOf(data, row.id)} /></td>
          <td>
            {#if row.at !== null}
              <time datetime={new Date(row.at).toISOString()} title={new Date(row.at).toLocaleString()}>{day(row.at)}</time>
            {/if}
          </td>
        </tr>
      {/each}
    </DataTable>
  {/if}
</section>
