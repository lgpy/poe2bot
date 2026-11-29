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

  const VIDEOS = [
    { id: 'F4AB0vAu8rY', art: 'video-beginner', title: 'Path of Exile 2 Beginner Guide', by: 'Lolcohol' },
    { id: 'nmJEmqBTIK8', art: 'video-act1', title: 'Explaining EVERYTHING in Path of Exile 2 - Act 1', by: 'Zizaran' },
  ];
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
        <p class="gkey"><span class="gear">Gear</span><span class="loot">Loot</span><span class="camp">Campaign</span></p>
        <ul class="gtips">
          <li class="hero gear">
            <img class="art" src="img/guide/gear-bow.png" alt="" />
            <strong>Weapon upgrades</strong>
            <p>The most important upgrade. High combined physical and elemental damage is usually best.</p>
            <p class="mods"><span>Physical Damage: <b>396-746</b></span><span>Elemental Damage: <b class="fire">52-98</b></span></p>
          </li>
          <li class="wide gear">
            <img class="art" src="img/guide/gear-boots.png" alt="" />
            <strong>Movement speed</strong>
            <p>Very important on boots.</p>
            <p class="mods"><b>15% increased Movement Speed</b></p>
          </li>
          <li class="gear">
            <img class="ic" src="img/guide/gear-lifeflask.png" alt="" />
            <strong>Flasks</strong>
            <p>Upgrade as you go.</p>
          </li>
          <li class="loot">
            <img class="ic" src="img/guide/exalted-orb.png" alt="" />
            <strong>Crafting currency</strong>
            <p>Various orbs drop that can be used to improve your items. Pick them all up.</p>
          </li>
          <li class="loot">
            <img class="ic" src="img/guide/gear-ring.png" alt="" />
            <strong>Rare items</strong>
            <p>Identify before selling.</p>
          </li>
          <li class="loot">
            <svg class="ic line" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 9l1-5h14l1 5M4 9h16M5 9v11h14V9M10 20v-6h4v6" /></svg>
            <strong>Vendors</strong>
            <p>Check for upgrades. Build guides have search regexes.</p>
          </li>
          <li class="wide loot">
            <svg class="ic line" viewBox="0 0 24 24" aria-hidden="true"><path d="M3 4h18l-7 8v7l-4 2v-9z" /></svg>
            <strong>Loot filter</strong>
            <p>Set one up before you start. Use your build's filter, or our private league filter (coming soon).</p>
          </li>
          <li class="camp">
            <svg class="ic line" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3l2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.9 1-6.1-4.4-4.3 6.1-.9z" /></svg>
            <strong>Permanent buffs</strong>
            <p>Grab them all.</p>
            <a href="https://maxroll.gg/poe2/getting-started/permanent-stats-from-campaign" target="_blank" rel="noopener noreferrer">Maxroll list</a>
          </li>
          <li class="camp">
            <svg class="ic line" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 11h16v10H4zM3 7h18v4H3zM12 7v14M12 7C9 7 7 6 7 4.5S10 2 12 7c2-5 5-4 5-2.5S15 7 12 7" /></svg>
            <strong>League rewards</strong>
            <p>Grab the optional ones.</p>
            <a href="https://mobalytics.gg/poe-2/guides/league-mechanic-campaign-reward-cheat-sheet" target="_blank" rel="noopener noreferrer">Mobalytics list</a>
          </li>
          <li class="wide camp">
            <svg class="ic line" viewBox="0 0 24 24" aria-hidden="true"><path d="M13 2L4 14h7l-1 8 10-13h-7z" /></svg>
            <strong>XP</strong>
            <p>Kill <b class="magic">magic packs</b> first. You can skip normal and <span class="rare">rare</span> monsters.</p>
          </li>
        </ul>
        <h2 class="vhead">Videos</h2>
        <ul class="videos">
          {#each VIDEOS as v (v.id)}
            <li>
              <a href="https://www.youtube.com/watch?v={v.id}" target="_blank" rel="noopener noreferrer">
                <span class="thumb"><img src="img/guide/{v.art}.png" alt="" width="640" height="360" /><span class="play" aria-hidden="true"></span></span>
                <strong>{v.title}</strong>
                <span class="by">{v.by} &middot; YouTube</span>
              </a>
            </li>
          {/each}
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
  .guide > :global(.boxtabs > [data-slot="tabs-list"] > [data-slot="tabs-tab"]) { justify-self: center; min-height: 44px; padding: 0 18px; font-size: 15px; font-weight: 700; }
  .guide > :global(.boxtabs > [data-slot="tabs-list"] > [data-slot="tabs-tab"][aria-selected="true"]) { min-width: min(162px, 100%); min-height: 52px; border: 1px solid var(--line); border-bottom: 2px solid var(--unique); border-radius: 10px 10px 0 0; font: 700 22px/1.4 var(--font-title); }
  ul { list-style: none; margin: 0; padding: 0; }
  /* The tips are tiles, coloured by topic as the key shows; a bigger tile is a more important
     tip. */
  .gear { --c: var(--unique); } .loot { --c: #d9b56a; } .camp { --c: #6fc276; }
  .gkey { display: flex; justify-content: center; gap: 20px; margin: 0; padding: 14px 16px 0; }
  .gkey span::before { content: ''; display: inline-block; width: 10px; height: 10px; margin-right: 6px; border-radius: 3px; background: var(--c); }
  .gtips { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; padding: 14px 16px 16px; border-bottom: 1px solid var(--line); }
  .gtips li { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px; padding: 16px; background: linear-gradient(color-mix(in srgb, var(--c) 13%, var(--panel-2)), var(--panel-2) 75%); border: 1px solid var(--line); border-top: 3px solid var(--c); border-radius: 10px; text-align: center; }
  .gtips .hero { grid-column: span 2; grid-row: span 2; }
  .gtips .wide { grid-column: span 2; }
  .gtips strong { color: var(--c); font: 700 16px/1.4 var(--font-title); }
  .gtips .hero > strong { font-size: 22px; }
  .gtips p { margin: 0; color: var(--muted); }
  .art { width: auto; height: 72px; object-fit: contain; }
  .hero .art { height: 150px; }
  .ic { width: auto; max-width: 44px; height: 36px; object-fit: contain; }
  .line { width: 36px; fill: none; stroke: var(--c); stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  /* Example item lines, in the showcase cards' font and mod colour. */
  .gtips .mods { align-self: stretch; display: flex; flex-direction: column; justify-content: center; padding: 8px 12px; border-radius: 6px; background: var(--well); color: #a7a7b4; font: 16px/1.35 'Fontin SmallCaps', var(--font-display), sans-serif; letter-spacing: 0.2px; }
  .mods b { color: #8888ff; font-weight: 400; }
  .mods b.fire { color: #e0553f; }
  .gtips p b.magic, .magic { color: #8888ff; }
  .rare { color: #ffff77; }
  .gtips a { padding: 6px 14px; border: 1px solid color-mix(in srgb, var(--c) 45%, #262a31); border-radius: 8px; color: var(--c); text-decoration: none; }
  .gtips a:hover { background: color-mix(in srgb, var(--c) 14%, transparent); }
  .vhead { margin: 0; padding: 20px 20px 12px; font: 700 18px/1.4 var(--font-title); }
  .videos { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; padding: 0 20px 20px; }
  .videos a { display: block; height: 100%; padding-bottom: 12px; border: 1px solid var(--line); border-radius: 10px; overflow: hidden; color: var(--fg); text-decoration: none; }
  .videos a:hover { border-color: var(--unique); }
  .videos strong, .videos .by { display: block; padding: 0 14px; }
  .videos .by { color: var(--muted); }
  /* The play button is drawn in CSS over each video's saved thumbnail. */
  .thumb { position: relative; display: block; margin-bottom: 10px; }
  .thumb img { display: block; width: 100%; height: auto; }
  .play { position: absolute; top: 50%; left: 50%; translate: -50% -50%; display: grid; place-items: center; width: 56px; height: 40px; border-radius: 10px; background: rgb(0 0 0 / .72); }
  .play::after { content: ''; border-block: 9px solid transparent; border-left: 15px solid var(--unique); }
  @media (max-width: 767px) {
    .videos { grid-template-columns: minmax(0, 1fr); }
    .gtips { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; padding: 12px; }
    .gtips li { padding: 12px 8px; }
    .guide > :global(.boxtabs > [data-slot="tabs-list"]) { grid-template-columns: repeat(3, auto); gap: 4px; padding-inline: 8px; }
    .guide > :global(.boxtabs > [data-slot="tabs-list"] > [data-slot="tabs-tab"]) { padding: 0 8px; font-size: 14px; }
    .guide > :global(.boxtabs > [data-slot="tabs-list"] > [data-slot="tabs-tab"][aria-selected="true"]) { min-width: 0; padding-inline: 18px; font-size: 17px; }
  }
</style>
