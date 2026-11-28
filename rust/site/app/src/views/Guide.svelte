<script lang="ts">
  import DataTable from '../components/DataTable.svelte';
  import ViewHead from '../components/ViewHead.svelte';
  import { GUIDE_PARTS, type GuidePart } from '../lib/route.svelte';

  interface Props {
    /** The part named in the address, if any. */
    part: GuidePart | null;
  }
  let { part }: Props = $props();

  const contents: Record<GuidePart, string> = {
    builds: 'Recommended builds',
    gear: 'Gear to look for',
    tips: 'Campaign tips',
  };
  // Priority 1 shows three chevrons, priority 2 shows two.
  const gear: { slot: string; mods: { text: string; priority: 1 | 2 }[] }[] = [
    { slot: 'Weapons (attack skill users)', mods: [{ text: 'Flat additional damage', priority: 1 }, { text: '% increased Physical Damage', priority: 2 }] },
    { slot: 'Gloves, rings (attack skill users)', mods: [{ text: 'Flat additional damage', priority: 1 }] },
    { slot: 'Wands, staves (spell skill users)', mods: [{ text: '+ Level of Spell Skills', priority: 1 }, { text: '% increased Spell Damage', priority: 2 }] },
    { slot: 'Boots', mods: [{ text: 'Movement speed', priority: 1 }] },
    { slot: 'Any gear', mods: [{ text: 'Additional life', priority: 1 }, { text: 'Resistances', priority: 2 }] },
  ];

  /** The part being read, highlighted in the "On this page" menu. */
  let reading = $state<GuidePart>(GUIDE_PARTS[0]);
  $effect(() => {
    if (part) reading = part;
  });

  function scrolled() {
    // A part counts as being read once its top is near the top of the window.
    let current: GuidePart = GUIDE_PARTS[0];
    for (const p of GUIDE_PARTS) {
      const top = document.getElementById(`g-${p}`)?.getBoundingClientRect().top;
      if (top !== undefined && top < 180) current = p;
    }
    // At the very bottom the last part can't reach the top: count it as read.
    if (innerHeight + scrollY >= document.documentElement.scrollHeight - 4) current = GUIDE_PARTS[GUIDE_PARTS.length - 1]!;
    reading = current;
  }
</script>

<svelte:window onscroll={scrolled} />

<section>
  <svg width="0" height="0" style="position:absolute" aria-hidden="true">
    <symbol id="chevrons-1" viewBox="0 0 14 16"><g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="1.5,6.5 7,1.2 12.5,6.5" /><polyline points="3,10.4 7,6.4 11,10.4" /><polyline points="4.5,14.4 7,11.8 9.5,14.4" /></g></symbol>
    <symbol id="chevrons-2" viewBox="0 0 14 16"><g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="1.5,8.5 7,3.2 12.5,8.5" /><polyline points="3,12.4 7,8.4 11,12.4" /></g></symbol>
  </svg>

  <ViewHead title="New player tips">
    {#snippet help()}Path of Exile 2: a quick start guide for new players.{/snippet}
  </ViewHead>

  <div class="glayout">
    <nav class="toc" aria-label="On this page">
      {#each GUIDE_PARTS as p (p)}
        <a href="#guide-{p}" class={{ on: reading === p }}>{contents[p]}</a>
      {/each}
    </nav>
    <div>
      <section class="gsec" id="g-builds">
        <h2 class="sec">Recommended builds for new players</h2>
      </section>
      <section class="gsec" id="g-gear">
        <h2 class="sec">Gear: key modifiers to look for in the campaign</h2>
        <DataTable kind="gtable" heads={['Slot', 'Modifier to look for']}>
          {#each gear as row (row.slot)}
            <tr>
              <td class="slot">{row.slot}</td>
              <td>
                {#each row.mods as mod (mod.text)}
                  <div class="gmod">
                    <span>{mod.text}</span>
                    <svg class="chev" viewBox="0 0 14 16" role="img" aria-label={mod.priority === 1 ? 'Top priority' : 'Second priority'}><use href="#chevrons-{mod.priority}" /></svg>
                  </div>
                {/each}
              </td>
            </tr>
          {/each}
        </DataTable>
      </section>
      <section class="gsec" id="g-tips">
        <h2 class="sec">Campaign tips</h2>
        <ul class="gtips">
          <li><strong>Grab every permanent buff.</strong> The campaign hands out permanent stat rewards along the way. <a href="https://maxroll.gg/poe2/getting-started/permanent-stats-from-campaign" target="_blank" rel="noopener noreferrer">See the full list on Maxroll</a>.</li>
          <li><strong>Check town vendors for upgrades.</strong> Most build guides include a regex you can paste into the vendor search to highlight the good items.</li>
          <li><strong>Keep your flasks current.</strong> Swap in a better life or mana flask as soon as you find one.</li>
          <li><strong>Identify rares before selling.</strong> Rare items fetch more from vendors once you've identified them with a Scroll of Wisdom.</li>
          <li><strong>Pick up optional league mechanic rewards.</strong> <a href="https://mobalytics.gg/poe-2/guides/league-mechanic-campaign-reward-cheat-sheet" target="_blank" rel="noopener noreferrer">See the league mechanic reward cheat sheet on Mobalytics</a>.</li>
        </ul>
      </section>
    </div>
  </div>
</section>

<style>
  .glayout { display: grid; gap: 20px; align-items: start; }
  .toc { display: flex; gap: 6px; overflow-x: auto; }
  .toc a { display: inline-flex; align-items: center; min-height: 36px; padding: 0 12px; border: 1px solid var(--line-2); border-radius: 8px; color: var(--muted); text-decoration: none; white-space: nowrap; }
  .toc a:hover { color: var(--fg); }
  .toc a.on { background: var(--raised); color: #fff; font-weight: 600; }
  .gsec { scroll-margin-top: 84px; }
  .gsec + .gsec { margin-top: 32px; }
  .gsec > h2.sec { margin-top: 0; }
  .gsec :global(.gtable tbody td) { vertical-align: top; }
  .gsec :global(.gtable tbody td.slot) { width: 40%; font-weight: 600; }
  .gmod { display: flex; align-items: center; gap: 8px; }
  .gmod + .gmod { margin-top: 6px; }
  .chev { height: 1em; width: auto; flex: none; color: var(--ok); }
  .gtips { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
  .gtips li { padding: 12px 16px; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  @media (min-width: 900px) and (max-width: 1099px), (min-width: 1300px) {
    .glayout { grid-template-columns: 180px minmax(0, 1fr); gap: 28px; }
    .toc { position: sticky; top: 88px; flex-direction: column; overflow: visible; }
    .toc a { white-space: normal; padding-block: 6px; }
  }
  @media (max-width: 767px) {
    .toc a { min-height: 44px; }
    .gsec :global(.gtable thead) { display: none; }
    .gsec :global(.gtable tbody tr) { display: grid; padding-block: 10px; border-bottom: 1px solid var(--raised); }
    .gsec :global(.gtable tbody tr:last-child) { border-bottom: 0; }
    .gsec :global(.gtable tbody td), .gsec :global(.gtable tbody td.slot) { width: auto; padding-block: 3px; border: 0; }
  }
</style>
