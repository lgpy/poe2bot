<script lang="ts">
  import PlayerLink from '../components/PlayerLink.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import Avatar from '../ui/Avatar.svelte';
  import Code from '../ui/Code.svelte';
  import { classColor } from '../ui/colors';
  import DataTable from '../ui/DataTable.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
  import ItemName from '../ui/ItemName.svelte';
  import ItemThumb from '../ui/ItemThumb.svelte';
  import PageHeader from '../ui/PageHeader.svelte';
  import Select from '../ui/Select.svelte';
  import TextField from '../ui/TextField.svelte';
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
  <PageHeader title="Found uniques">
    {#snippet help()}Paste in <Code>#found-uniques</Code>.{/snippet}
    {#snippet actions()}
      <div class="find"><TextField type="search" label="Search" placeholder="Unique or player" value={app.foundQuery} disabled={!data} onchange={(v) => (app.foundQuery = v)} /></div>
      <Select label="Player" items={options} value={app.foundPlayer} disabled={!data} onchange={(v) => (app.foundPlayer = v ?? '')} />
    {/snippet}
  </PageHeader>

  {#if !data}
    <ViewStatus loading="Loading found uniques" />
  {:else if !data.found.length}
    <EmptyState text="None yet. Paste in #found-uniques." />
  {:else if !rows.length}
    <EmptyState text="No matches." />
  {:else}
    <div class="ftable">
      <DataTable heads={[{ key: 'unique', label: 'Unique' }, { key: 'who', label: 'Found by' }, { key: 'when', label: 'When' }]}>
        {#each rows as { key, row } (key)}
          {@const cls = classAt(data, row.id, row.at)}
          <tr class={ccClass(cls)} title={cls || undefined}>
            <td><span class="item"><ItemThumb src={row.img} size="sm" />{#if row.wiki}<ItemName name={row.name} href={row.wiki} />{:else}<ItemName name={row.name} />{/if}</span></td>
            <td><span class="finder"><Avatar src={data.avatars.get(row.id) ?? null} name={nameOf(data, row.id)} size={26} color={classColor(cls)} decorative /><PlayerLink id={row.id} name={nameOf(data, row.id)} /></span></td>
            <td>
              {#if row.at !== null}
                <time datetime={new Date(row.at).toISOString()} title={new Date(row.at).toLocaleString()}>{when(row.at)}</time>
              {/if}
            </td>
          </tr>
        {/each}
      </DataTable>
    </div>
  {/if}
</section>

<style>
  .find { display: flex; flex: 1 1 220px; }
  .find :global(.ui-field) { flex: 1; }
  .item, .finder { display: flex; align-items: center; gap: var(--s-3); min-width: 0; }
  .finder :global(a) { color: var(--fg); text-decoration: none; }
  .finder :global(a:hover) { color: var(--gold-hi); text-decoration: underline; text-underline-offset: 3px; }
  time { color: var(--muted); font-variant-numeric: tabular-nums; white-space: nowrap; }
  /* A row takes the colour of the class its finder was playing: a cast bar down its first cell. */
  .ftable :global(tr[class*="cc-"] > td:first-child) {
    background: linear-gradient(180deg, color-mix(in srgb, var(--cc) 70%, #fff), var(--cc) 35%, color-mix(in srgb, var(--cc) 55%, #000)) 0 0 / 3px 100% no-repeat, radial-gradient(ellipse 50% 120% at 0% 50%, color-mix(in srgb, var(--cc) 14%, transparent), transparent 75%);
  }
  @media (max-width: 767px) {
    .finder { gap: 6px; }
    .ftable :global(td) { padding: 4px 8px; height: 52px; }
    .ftable :global(th) { padding-inline: 8px; }
    .ftable :global(td a) { display: inline-flex; align-items: center; min-height: 44px; min-width: 44px; }
    time { white-space: normal; font-size: var(--t-xs); }
  }
</style>
