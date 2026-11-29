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
        <div class="gtips">
          <ul class="big">
            <li><strong>Weapon upgrades</strong><span>The most important upgrade.</span><p class="mods">Adds 12 to 21 Physical Damage<br />Adds 8 to 15 Fire Damage to Attacks</p></li>
            <li><strong>Movement speed</strong><span>Very important on boots.</span><p class="mods">15% increased Movement Speed</p></li>
          </ul>
          <ul class="lists">
            <li><div><strong>Permanent buffs</strong><span>Grab them all.</span></div><a href="https://maxroll.gg/poe2/getting-started/permanent-stats-from-campaign" target="_blank" rel="noopener noreferrer">Maxroll list</a></li>
            <li><div><strong>League rewards</strong><span>Grab the optional ones.</span></div><a href="https://mobalytics.gg/poe-2/guides/league-mechanic-campaign-reward-cheat-sheet" target="_blank" rel="noopener noreferrer">Mobalytics list</a></li>
          </ul>
          <ul class="habits">
            <li><strong><img src="img/guide/exalted-orb.png" alt="" width="28" height="28" />Crafting currency</strong><span>Pick up all that drops.</span></li>
            <li><strong>Vendors</strong><span>Check for upgrades. Build guides have search regexes.</span></li>
            <li><strong><img class="flask" src="img/guide/gear-lifeflask.png" alt="" />Flasks</strong><span>Upgrade as you go.</span></li>
            <li><strong>Rare items</strong><span>Identify before selling.</span></li>
          </ul>
          <p class="xp"><strong>XP:</strong> kill <strong class="magic">magic packs</strong> first. You can skip normal and <span class="rare">rare</span> monsters.</p>
        </div>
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
  .guide > :global(.boxtabs > [data-slot="tabs-list"] > [data-slot="tabs-tab"]) { justify-self: center; min-height: 44px; padding: 0 18px; font-size: 15px; }
  .guide > :global(.boxtabs > [data-slot="tabs-list"] > [data-slot="tabs-tab"][aria-selected="true"]) { min-width: min(162px, 100%); min-height: 52px; border: 1px solid var(--line); border-bottom: 2px solid var(--unique); border-radius: 10px 10px 0 0; font: 700 22px/1.4 var(--font-title); }
  ul { list-style: none; margin: 0; padding: 0; }
  li span { display: block; color: var(--muted); }
  .big, .lists { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 1px; background: var(--line); border-bottom: 1px solid var(--line); }
  .big li, .lists li { background: var(--panel); }
  .big li { padding: 18px 20px; border-top: 3px solid var(--unique); }
  .big strong { font: 700 20px/1.4 var(--font-title); }
  /* Example item lines, in the showcase cards' font and mod colour. A shared height keeps the pair level. */
  .big li { display: flex; flex-direction: column; }
  .mods { flex: 1; display: grid; place-content: center; margin: 12px 0 0; padding: 8px 12px; min-height: 58px; border-radius: 6px; background: var(--well); color: #8888ff; font: 16px/1.3 'Fontin SmallCaps', var(--font-display), sans-serif; letter-spacing: 0.2px; text-align: center; }
  .xp { margin: 0; padding: 12px 20px; border-bottom: 1px solid var(--line); text-align: center; }
  .magic { color: #8888ff; }
  .rare { color: #ffff77; }
  .lists li { display: flex; justify-content: space-between; align-items: center; gap: 12px; padding: 12px 20px; }
  .lists a { flex: none; padding: 7px 14px; border: 1px solid var(--line-2); border-radius: 8px; text-decoration: none; }
  .lists a:hover { background: var(--raised); }
  .habits { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; padding: 18px 20px; border-bottom: 1px solid var(--line); text-align: center; }
  .vhead { margin: 0; padding: 20px 20px 12px; font: 700 18px/1.4 var(--font-title); }
  .videos { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; padding: 0 20px 20px; }
  .videos a { display: block; height: 100%; padding-bottom: 12px; border: 1px solid var(--line); border-radius: 10px; overflow: hidden; color: var(--fg); text-decoration: none; }
  .videos a:hover { border-color: var(--unique); }
  .videos strong, .videos .by { display: block; padding: 0 14px; }
  .videos .by { color: var(--muted); }
  .habits img { margin: -6px 4px -6px 0; vertical-align: middle; }
  .habits img.flask { width: auto; height: 28px; }
  /* The play button is drawn in CSS over each video's saved thumbnail. */
  .thumb { position: relative; display: block; margin-bottom: 10px; }
  .thumb img { display: block; width: 100%; height: auto; }
  .play { position: absolute; top: 50%; left: 50%; translate: -50% -50%; display: grid; place-items: center; width: 56px; height: 40px; border-radius: 10px; background: rgb(0 0 0 / .72); }
  .play::after { content: ''; border-block: 9px solid transparent; border-left: 15px solid var(--unique); }
  @media (max-width: 767px) {
    .big, .lists, .videos { grid-template-columns: minmax(0, 1fr); }
    .habits { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .guide > :global(.boxtabs > [data-slot="tabs-list"]) { grid-template-columns: repeat(3, auto); gap: 4px; padding-inline: 8px; }
    .guide > :global(.boxtabs > [data-slot="tabs-list"] > [data-slot="tabs-tab"]) { padding: 0 8px; font-size: 14px; }
    .guide > :global(.boxtabs > [data-slot="tabs-list"] > [data-slot="tabs-tab"][aria-selected="true"]) { min-width: 0; padding-inline: 18px; font-size: 17px; }
  }
</style>
