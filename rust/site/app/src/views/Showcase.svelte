<script lang="ts">
  import FilterSelect from '../components/FilterSelect.svelte';
  import SearchField from '../components/SearchField.svelte';
  import SegmentSwitch from '../components/SegmentSwitch.svelte';
  import ShowcaseCard from '../components/ShowcaseCard.svelte';
  import ViewHead from '../components/ViewHead.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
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
  <ViewHead title="Showcase">
    {#snippet help()}The league's best crafts and drops, newest first. <span class="more-help">Copy an item in game with Ctrl+C and paste it in <code>#showcase</code> on Discord, with a note if you like. <code>/showcase remove</code> takes it down.</span>{/snippet}
    {#snippet filters()}
      <SearchField label="Search" placeholder="Item, base or mod, e.g. evasion" value={app.showcaseQuery} disabled={!data} onchange={(v) => (app.showcaseQuery = v)} />
      <SegmentSwitch label="How it was got" items={sources} value={app.showcaseSource} disabled={!data} onchange={(v) => (app.showcaseSource = v)} />
      <SegmentSwitch label="Rarity" items={rarities} value={app.showcaseRarity} disabled={!data} onchange={(v) => (app.showcaseRarity = v)} />
      <FilterSelect label="Slot" items={slotOptions} value={app.showcaseSlot} disabled={!data} onchange={(v) => (app.showcaseSlot = v)} />
      <FilterSelect label="Player" items={playerOptions} value={app.showcasePlayer} disabled={!data} onchange={(v) => (app.showcasePlayer = v)} />
    {/snippet}
  </ViewHead>

  {#if !data}
    <ViewStatus loading="Loading the showcase" />
  {:else}
    <div class="sgrid">
      {#each shown as { key, row } (key)}
        <ShowcaseCard {data} entry={row} />
      {:else}
        <div class="empty">{data.showcase.length ? 'No showcased items match these filters.' : 'Nothing showcased yet. Use /showcase add in Discord to post your best craft or drop.'}</div>
      {/each}
    </div>
  {/if}
</section>

<style>
  .sgrid { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 12px; align-items: start; }
  .empty { grid-column: 1 / -1; }
</style>
