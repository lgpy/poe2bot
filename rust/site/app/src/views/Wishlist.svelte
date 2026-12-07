<script lang="ts">
  import FilterPanel from '../components/FilterPanel.svelte';
  import ItemGrid from '../components/ItemGrid.svelte';
  import ItemTable from '../components/ItemTable.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import Code from '../ui/Code.svelte';
  import Combobox from '../ui/Combobox.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
  import PageHeader from '../ui/PageHeader.svelte';
  import SectionHeading from '../ui/SectionHeading.svelte';
  import SegmentedControl from '../ui/SegmentedControl.svelte';
  import Select from '../ui/Select.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import type { Item } from '../lib/data';
  import { bySlot, slotLabel, slotRank } from '../lib/slots';

  const app = useApp();
  const data = $derived(app.data);

  const tiers = [
    { value: 'all', label: 'All' },
    { value: 'core', label: 'Build-enabling' },
    { value: 'nice', label: 'Nice to have' },
  ];
  const slotOptions = $derived.by(() => {
    const order = data?.slotOrder ?? [];
    const slots = [...new Set((data?.items ?? []).map((i) => i.slot))].sort(
      (a, b) => slotRank(order, a) - slotRank(order, b) || a.localeCompare(b),
    );
    return [{ value: '', label: 'All' }, ...slots.map((s) => ({ value: s, label: slotLabel(s) }))];
  });
  const playerOptions = $derived([
    { value: '', label: 'All' },
    ...(data?.players ?? []).map((p) => ({ value: p.id, label: p.name })),
  ]);
  const filterSummary = $derived.by(() => {
    const parts = [
      app.wishlistTier === 'all' ? '' : tiers.find((t) => t.value === app.wishlistTier)?.label,
      app.wishlistSlot ? slotLabel(app.wishlistSlot) : '',
      app.wishlistPlayer ? playerOptions.find((p) => p.value === app.wishlistPlayer)?.label : '',
    ].filter(Boolean);
    return parts.length ? parts.join(' \u{b7} ') : 'No filters';
  });

  // The top bar's search, then the filters here.
  const matching = $derived.by(() => {
    const q = app.search.trim().toLowerCase();
    return (data?.items ?? []).filter(
      (i) =>
        (!app.wishlistSlot || i.slot === app.wishlistSlot) &&
        (!app.wishlistPlayer || i.wanters.some((w) => w.id === app.wishlistPlayer)) &&
        (!q || `${i.item} ${i.base} ${i.cls} ${i.wanters.map((w) => w.p).join(' ')}`.toLowerCase().includes(q)),
    );
  });

  // By slot, then the most wanted first.
  const inOrder = (items: Item[]): Item[] => {
    const slots = bySlot(data?.slotOrder ?? []);
    return [...items].sort((a, b) => slots(a, b) || b.wanters.length - a.wanters.length || a.item.localeCompare(b.item));
  };
  const core = $derived(inOrder(matching.filter((i) => i.core)));
  const nice = $derived(inOrder(matching.filter((i) => !i.core)));
  const coreSlots = $derived(
    [...new Set(core.map((i) => i.slot))].map((slot) => ({ slot, items: core.filter((i) => i.slot === slot) })),
  );
</script>

<section>
  <PageHeader title="Wishlist">
    {#snippet help()}Found one? Paste in <Code>#found-uniques</Code>.{/snippet}
    {#snippet actions()}
      <FilterPanel summary={filterSummary}>
        <SegmentedControl label="Tier" items={tiers} value={app.wishlistTier} disabled={!data} onchange={(v) => (app.wishlistTier = v ?? 'all')} />
        <Select label="Slot" items={slotOptions} value={app.wishlistSlot} disabled={!data} onchange={(v) => (app.wishlistSlot = v ?? '')} />
        <Combobox label="Player" items={playerOptions} value={app.wishlistPlayer} disabled={!data} empty="No player matches that." onchange={(v) => (app.wishlistPlayer = v ?? '')} />
      </FilterPanel>
    {/snippet}
  </PageHeader>

  {#if !data}
    <ViewStatus loading="Loading the league board" />
  {:else}
    {#if app.wishlistTier !== 'nice'}
      <SectionHeading text="Build-enabling" count={core.length} tone="core" />
      {#each coreSlots as group (group.slot)}
        <SectionHeading text={slotLabel(group.slot)} level={3} />
        <ItemGrid items={group.items} showSlot={false} />
      {:else}
        <EmptyState text={data.items.length ? 'No matches.' : 'None yet.'} />
      {/each}
    {/if}
    {#if app.wishlistTier !== 'core'}
      <SectionHeading text="Nice to have" count={nice.length} tone="nice" />
      {#if nice.length}
        <ItemTable items={nice} grouped />
      {:else}
        <EmptyState text={data.items.length ? 'No matches.' : 'None yet. Use /build add.'} />
      {/if}
    {/if}
  {/if}
</section>
