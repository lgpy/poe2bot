<script lang="ts">
  import FilterCombobox from '../components/FilterCombobox.svelte';
  import FilterSelect from '../components/FilterSelect.svelte';
  import ItemGrid from '../components/ItemGrid.svelte';
  import ItemTable from '../components/ItemTable.svelte';
  import SectionLabel from '../components/SectionLabel.svelte';
  import SegmentSwitch from '../components/SegmentSwitch.svelte';
  import ViewHead from '../components/ViewHead.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import type { Item } from '../lib/data';
  import { bySlot, slotLabel, slotRank } from '../lib/slots';
  import { plural } from '../lib/text';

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

  const summary = $derived.by(() => {
    if (!data) return 'Uniques the league still needs.';
    if (!data.items.length) return 'Nobody needs a unique right now.';
    const wanting = new Set(data.items.flatMap((i) => i.wanters.map((w) => w.id))).size;
    return `${plural(data.items.length, 'unique')} wanted by ${plural(wanting, 'player')}.`;
  });
</script>

<section>
  <ViewHead title="Wishlist">
    {#snippet help()}{summary} <span class="more-help">Found one? Paste it in <code>#found-uniques</code> on Discord and it comes off your wishlist.</span>{/snippet}
    {#snippet filters()}
      <SegmentSwitch label="Tier" items={tiers} value={app.wishlistTier} disabled={!data} onchange={(v) => (app.wishlistTier = v)} />
      <FilterSelect label="Slot" items={slotOptions} value={app.wishlistSlot} disabled={!data} onchange={(v) => (app.wishlistSlot = v)} />
      <FilterCombobox label="Player" items={playerOptions} value={app.wishlistPlayer} disabled={!data} onchange={(v) => (app.wishlistPlayer = v)} />
    {/snippet}
  </ViewHead>

  {#if !data}
    <ViewStatus loading="Loading the league board" />
  {:else}
    {#if app.wishlistTier !== 'nice'}
      <SectionLabel text="Build-enabling" count={core.length} tier="core" />
      {#each coreSlots as group (group.slot)}
        <h3 class="sub">{slotLabel(group.slot)}</h3>
        <ItemGrid items={group.items} />
      {:else}
        <div class="empty">{data.items.length ? 'No build-enabling items match these filters.' : 'Nobody needs a build-enabling unique right now.'}</div>
      {/each}
    {/if}
    {#if app.wishlistTier !== 'core'}
      <SectionLabel text="Nice to have" count={nice.length} tier="nice" />
      {#if nice.length}
        <ItemTable items={nice} grouped />
      {:else}
        <div class="empty">{data.items.length ? 'No nice-to-have items match these filters.' : 'Nothing on the list yet. Add a build in Discord with /build add.'}</div>
      {/if}
    {/if}
  {/if}
</section>

<style>
  .sub { margin: 18px 0 10px; font: 600 12px var(--font-body); letter-spacing: .06em; text-transform: uppercase; color: var(--faint); }
</style>
