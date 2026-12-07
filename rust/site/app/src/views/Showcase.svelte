<script lang="ts">
  import FilterPanel from '../components/FilterPanel.svelte';
  import ShowcaseCard from '../components/ShowcaseCard.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import Code from '../ui/Code.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
  import PageHeader from '../ui/PageHeader.svelte';
  import SegmentedControl from '../ui/SegmentedControl.svelte';
  import Select from '../ui/Select.svelte';
  import TextField from '../ui/TextField.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { nameOf } from '../lib/data';
  import { keyed } from '../lib/keys';
  import { slotLabel, slotRank } from '../lib/slots';

  const app = useApp();
  const data = $derived(app.data);

  const sources = [
    { value: '', label: 'All' },
    { value: 'crafted', label: 'Crafted' },
    { value: 'dropped', label: 'Dropped' },
  ];
  const rarities = [
    { value: '', label: 'All' },
    { value: 'rare', label: 'Rare' },
    { value: 'unique', label: 'Unique' },
    { value: 'magic', label: 'Magic' },
  ];
  const slotOptions = $derived.by(() => {
    const order = data?.slotOrder ?? [];
    const slots = [...new Set((data?.showcase ?? []).map((s) => s.slot))].sort(
      (a, b) => slotRank(order, a) - slotRank(order, b) || a.localeCompare(b),
    );
    return [{ value: '', label: 'All' }, ...slots.map((s) => ({ value: s, label: slotLabel(s) }))];
  });
  const playerOptions = $derived.by(() => {
    if (!data) return [{ value: '', label: 'All' }];
    const posters = [...new Set(data.showcase.map((s) => s.id))]
      .map((id) => ({ value: id, label: nameOf(data, id) }))
      .sort((a, b) => a.label.localeCompare(b.label));
    return [{ value: '', label: 'All' }, ...posters];
  });

  const filterSummary = $derived.by(() => {
    const parts = [
      app.showcaseSource ? sources.find((s) => s.value === app.showcaseSource)?.label : '',
      app.showcaseRarity ? rarities.find((r) => r.value === app.showcaseRarity)?.label : '',
      app.showcaseSlot ? slotLabel(app.showcaseSlot) : '',
      app.showcasePlayer ? playerOptions.find((p) => p.value === app.showcasePlayer)?.label : '',
    ].filter(Boolean);
    return parts.length ? parts.join(' \u{b7} ') : 'No filters';
  });

  const shown = $derived.by(() => {
    if (!data) return [];
    const q = app.showcaseQuery.trim().toLowerCase();
    // Keyed before filtering, so a card keeps its key while the filters change.
    return keyed(data.showcase, (s) => `${s.id}|${s.name}|${s.at}`).filter(({ row: s }) => {
      if (app.showcaseSource && s.source !== app.showcaseSource) return false;
      if (app.showcaseRarity && s.rarity !== app.showcaseRarity) return false;
      if (app.showcaseSlot && s.slot !== app.showcaseSlot) return false;
      if (app.showcasePlayer && s.id !== app.showcasePlayer) return false;
      if (!q) return true;
      const words = [s.name, s.base, s.cls, s.note, nameOf(data, s.id), ...[...s.mods, ...s.implicits].map((m) => m.text)];
      return words.join(' ').toLowerCase().includes(q);
    });
  });
</script>

<section>
  <PageHeader title="Showcase">
    {#snippet help()}Paste items in <Code>#showcase</Code>.{/snippet}
    {#snippet actions()}
      <div class="find"><TextField type="search" label="Search" placeholder="Item or mod" value={app.showcaseQuery} disabled={!data} onchange={(v) => (app.showcaseQuery = v)} /></div>
      <FilterPanel summary={filterSummary}>
        <SegmentedControl label="How it was got" items={sources} value={app.showcaseSource} disabled={!data} onchange={(v) => (app.showcaseSource = v ?? '')} />
        <SegmentedControl label="Rarity" items={rarities} value={app.showcaseRarity} disabled={!data} onchange={(v) => (app.showcaseRarity = v ?? '')} />
        <Select label="Slot" items={slotOptions} value={app.showcaseSlot} disabled={!data} onchange={(v) => (app.showcaseSlot = v ?? '')} />
        <Select label="Player" items={playerOptions} value={app.showcasePlayer} disabled={!data} onchange={(v) => (app.showcasePlayer = v ?? '')} />
      </FilterPanel>
    {/snippet}
  </PageHeader>

  {#if !data}
    <ViewStatus loading="Loading the showcase" />
  {:else}
    <div class="sgrid">
      {#each shown as { key, row } (key)}
        <ShowcaseCard {data} entry={row} />
      {:else}
        <div class="none"><EmptyState text={data.showcase.length ? 'No matches.' : 'None yet. Use /showcase add.'} /></div>
      {/each}
    </div>
  {/if}
</section>

<style>
  /* Cards stretch to their row's height, so a short card leaves no hole under it. */
  .sgrid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(440px, 100%), 1fr)); gap: var(--s-3); }
  .none { grid-column: 1 / -1; }
  .find { display: flex; flex: 1 1 220px; }
  .find :global(.ui-field) { flex: 1; }
</style>
