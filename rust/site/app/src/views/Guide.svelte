<script lang="ts">
  import { Tabs, TabsList, TabsPanel, TabsTab } from '@ui-sdk/svelte/tabs';
  import GearGuide from '../components/GearGuide.svelte';
  import ViewHead from '../components/ViewHead.svelte';
  import { GUIDE_PARTS, type GuidePart } from '../lib/route.svelte';

  interface Props {
    /** The part named in the address, if any. */
    part: GuidePart | null;
    /** The player picked another part's tab. */
    onpart: (part: GuidePart) => void;
  }
  let { part, onpart }: Props = $props();
  const shown = $derived(part ?? GUIDE_PARTS[0]);

  const names: Record<GuidePart, string> = {
    builds: 'Beginner builds',
    gear: 'Gear',
    tips: 'Tips',
  };
</script>

<section class="guide">
  <ViewHead title="New Player" />

  <Tabs class="boxtabs" value={shown} onValueChange={(next) => onpart(next as GuidePart)}>
    <TabsList aria-label="Guide pages">
      {#each GUIDE_PARTS as p (p)}
        <TabsTab value={p}>{names[p]}</TabsTab>
      {/each}
    </TabsList>
    <TabsPanel value="builds">
      <p class="about">Beginner builds are coming soon.</p>
    </TabsPanel>
    <TabsPanel value="gear">
      {#if shown === 'gear'}
        <GearGuide />
      {/if}
    </TabsPanel>
    <TabsPanel value="tips">
      {#if shown === 'tips'}
        <p class="about">Quick habits that save you trouble in the campaign.</p>
        <ul class="gtips">
          <li><strong>Permanent buffs:</strong> grab them all. <a href="https://maxroll.gg/poe2/getting-started/permanent-stats-from-campaign" target="_blank" rel="noopener noreferrer">Maxroll list</a></li>
          <li><strong>Vendors:</strong> check for upgrades. Build guides have search regexes.</li>
          <li><strong>Flasks:</strong> upgrade as you go.</li>
          <li><strong>Rares:</strong> identify before selling.</li>
          <li><strong>League rewards:</strong> grab the optional ones. <a href="https://mobalytics.gg/poe-2/guides/league-mechanic-campaign-reward-cheat-sheet" target="_blank" rel="noopener noreferrer">Mobalytics list</a></li>
        </ul>
      {/if}
    </TabsPanel>
  </Tabs>
</section>

<style>
  /* The guide's box fills the page: the full column, down to the foot of the window. */
  :global(body[data-page="guide"] main) { display: flex; flex-direction: column; }
  .guide { flex: 1; display: flex; flex-direction: column; }
  .guide > :global(.boxtabs) { flex: 1; display: flex; flex-direction: column; }
  .guide > :global(.boxtabs > [data-slot="tabs-panel"]) { flex: 1; display: flex; flex-direction: column; }
  .about { margin: 0; padding: 14px 20px; border-bottom: 1px solid var(--line); color: var(--muted); }
  /* The three parts spread across the box; the open one stands up as its heading. */
  .guide > :global(.boxtabs > [data-slot="tabs-list"]) { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); align-items: end; gap: 10px; padding: 14px 18px 0; border-bottom: 1px solid var(--line); }
  .guide > :global(.boxtabs > [data-slot="tabs-list"] > [data-slot="tabs-tab"]) { justify-self: center; min-height: 44px; padding: 0 18px; font-size: 15px; }
  .guide > :global(.boxtabs > [data-slot="tabs-list"] > [data-slot="tabs-tab"][aria-selected="true"]) { min-width: min(162px, 100%); min-height: 52px; border: 1px solid var(--line); border-bottom: 2px solid var(--unique); border-radius: 10px 10px 0 0; font: 700 22px/1.4 var(--font-title); }
  .gtips { list-style: none; margin: 0; padding: 0; }
  .gtips li { padding: 14px 20px; }
  .gtips li + li { border-top: 1px solid var(--line); }
  @media (max-width: 767px) {
    .guide > :global(.boxtabs > [data-slot="tabs-list"]) { grid-template-columns: repeat(3, auto); gap: 4px; padding-inline: 8px; }
    .guide > :global(.boxtabs > [data-slot="tabs-list"] > [data-slot="tabs-tab"]) { padding: 0 8px; font-size: 14px; }
    .guide > :global(.boxtabs > [data-slot="tabs-list"] > [data-slot="tabs-tab"][aria-selected="true"]) { min-width: 0; padding-inline: 18px; font-size: 17px; }
  }
</style>
