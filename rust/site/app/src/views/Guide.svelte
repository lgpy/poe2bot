<script lang="ts">
  import { Tabs, TabsList, TabsPanel, TabsTab } from '@ui-sdk/svelte/tabs';
  import DataTable from '../components/DataTable.svelte';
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
  // Priority 1 shows three chevrons, priority 2 shows two, priority 3 shows one.
  const priorityName = { 1: 'Top priority', 2: 'Second priority', 3: 'Third priority' } as const;
  type GearRow = { slot: string; mods: { text: string; priority: keyof typeof priorityName }[] };

  const boots: GearRow = { slot: 'Boots', mods: [{ text: 'Movement speed', priority: 1 }] };
  const anyGear: GearRow = { slot: 'Any gear', mods: [{ text: 'Additional life', priority: 1 }, { text: 'Resistances', priority: 2 }] };

  const attackGear: GearRow[] = [
    { slot: 'Weapons', mods: [{ text: 'Flat additional damage', priority: 1 }, { text: '% increased Physical Damage', priority: 2 }, { text: 'Attack speed', priority: 3 }] },
    { slot: 'Gloves', mods: [{ text: 'Flat additional damage', priority: 1 }, { text: 'Attack speed', priority: 3 }] },
    { slot: 'Rings', mods: [{ text: 'Flat additional damage', priority: 1 }] },
    boots,
    anyGear,
  ];
  const spellGear: GearRow[] = [
    { slot: 'Wands, staves', mods: [{ text: '+ Level of Spell Skills', priority: 1 }, { text: '% increased Spell Damage', priority: 2 }, { text: 'Gain as extra elemental damage', priority: 3 }, { text: 'Cast speed', priority: 3 }] },
    { slot: 'Off hand', mods: [{ text: '+ Level of Spell Skills', priority: 1 }, { text: '% increased Spell Damage', priority: 2 }] },
    { slot: 'Rings', mods: [{ text: 'Cast speed', priority: 3 }] },
    boots,
    anyGear,
  ];

  const gearTabs = [
    { id: 'attack', name: 'Attack builds', rows: attackGear },
    { id: 'spell', name: 'Spellcasting builds', rows: spellGear },
  ];
  let gearTab = $state(gearTabs[0]!.id);
</script>

<section class="guide">
  <svg width="0" height="0" style="position:absolute" aria-hidden="true">
    <symbol id="chevrons-1" viewBox="0 0 14 16"><g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="1.5,6.5 7,1.2 12.5,6.5" /><polyline points="3,10.4 7,6.4 11,10.4" /><polyline points="4.5,14.4 7,11.8 9.5,14.4" /></g></symbol>
    <symbol id="chevrons-2" viewBox="0 0 14 16"><g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="1.5,8.5 7,3.2 12.5,8.5" /><polyline points="3,12.4 7,8.4 11,12.4" /></g></symbol>
    <symbol id="chevrons-3" viewBox="0 0 14 16"><g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="1.5,10.5 7,5.2 12.5,10.5" /></g></symbol>
  </svg>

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
        <p class="about">What to look for on each slot. More arrows means higher priority.</p>
        <Tabs class="pilltabs" value={gearTab} onValueChange={(next) => (gearTab = String(next))}>
          <TabsList aria-label="Gear by play style">
            {#each gearTabs as tab (tab.id)}
              <TabsTab value={tab.id}>{tab.name}</TabsTab>
            {/each}
          </TabsList>
          {#each gearTabs as tab (tab.id)}
            <TabsPanel value={tab.id}>
              {#if gearTab === tab.id}
                <DataTable kind="gtable" heads={['Slot', 'Look for']}>
                  {#each tab.rows as row (row.slot)}
                    <tr>
                      <td class="slot">{row.slot}</td>
                      <td>
                        {#each row.mods as mod (mod.text)}
                          <div class="gmod">
                            <span>{mod.text}</span>
                            <svg class="chev" viewBox="0 0 14 16" role="img" aria-label={priorityName[mod.priority]}><use href="#chevrons-{mod.priority}" /></svg>
                          </div>
                        {/each}
                      </td>
                    </tr>
                  {/each}
                </DataTable>
              {/if}
            </TabsPanel>
          {/each}
        </Tabs>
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
  .guide > :global(.boxtabs) { flex: 1; }
  .about { margin: 0; padding: 14px 20px; border-bottom: 1px solid var(--line); color: var(--muted); }
  .guide :global(.pilltabs [data-slot="tabs-list"]) { display: flex; flex-wrap: wrap; gap: 6px; padding: 14px 20px; background: transparent; }
  .guide :global(.pilltabs [data-slot="tabs-tab"]) { min-height: 36px; padding: 0 12px; background: transparent; border: 1px solid var(--line-2); border-radius: 8px; color: var(--muted); font: inherit; cursor: pointer; }
  .guide :global(.pilltabs [data-slot="tabs-tab"]:hover) { color: var(--fg); }
  .guide :global(.pilltabs [data-slot="tabs-tab"][aria-selected="true"]) { background: var(--raised); color: #fff; font-weight: 600; }
  /* The tab box already draws the border around the table. */
  .guide :global(.gtable) { border: 0; border-radius: 0; }
  .guide :global(.gtable tbody td) { vertical-align: top; }
  .guide :global(.gtable tbody td.slot) { width: 40%; font-weight: 600; }
  .gmod { display: flex; align-items: center; gap: 8px; }
  .gmod + .gmod { margin-top: 6px; }
  .chev { height: 1em; width: auto; flex: none; color: var(--ok); }
  .gtips { list-style: none; margin: 0; padding: 0; }
  .gtips li { padding: 14px 20px; }
  .gtips li + li { border-top: 1px solid var(--line); }
  @media (max-width: 767px) {
    .guide :global(.pilltabs [data-slot="tabs-tab"]) { min-height: 44px; }
    .guide :global(.gtable thead) { display: none; }
    .guide :global(.gtable tbody tr) { display: grid; padding-block: 10px; border-bottom: 1px solid var(--raised); }
    .guide :global(.gtable tbody tr:last-child) { border-bottom: 0; }
    .guide :global(.gtable tbody td), .guide :global(.gtable tbody td.slot) { width: auto; padding-block: 3px; border: 0; }
  }
</style>
