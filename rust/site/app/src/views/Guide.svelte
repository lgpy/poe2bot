<script lang="ts">
  import GearGuide from '../components/GearGuide.svelte';
  import { GUIDE_PARTS, type GuidePart } from '../lib/route.svelte';
  import PageHeader from '../ui/PageHeader.svelte';
  import SectionHeading from '../ui/SectionHeading.svelte';
  import Tabs from '../ui/Tabs.svelte';

  interface Props {
    // The part named in the address, if any.
    part: GuidePart | null;
    // The player picked another part's tab.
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

<section class="guide" class:fill={shown === 'gear'}>
  <PageHeader title="New Player" />

  <Tabs label="Guide pages" tabs={GUIDE_PARTS.map((p) => ({ value: p, label: names[p] }))} value={shown} onchange={(next) => onpart(next as GuidePart)} {panel} />
</section>

{#snippet panel(p: string)}
    {#if p === 'builds'}
      <p class="about">Beginner builds are coming soon.</p>
    {:else if p === 'gear'}
      {#if shown === 'gear'}
        <GearGuide />
      {/if}
    {:else}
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
        <SectionHeading text="Videos" />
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
    {/if}
{/snippet}

<style>
  /* The gear guide's box fills the page: the full column, down to the foot of the window.
     A tab with only a line or two keeps its box at the content's height. */
  :global(body[data-page="guide"] main) { display: flex; flex-direction: column; }
  .guide { flex: 1; display: flex; flex-direction: column; }
  .guide.fill > :global(.ui-tabs) { flex: 1; display: flex; flex-direction: column; }
  .guide.fill > :global(.ui-tabs > [data-slot="tabs-panel"]) { flex: 1; display: flex; flex-direction: column; }
  .about { margin: 0 0 var(--s-4); color: var(--muted); font-style: italic; }
  ul { list-style: none; margin: 0; padding: 0; }
  /* The tips are glass tiles lit from above in their topic's colour, as the key shows; a
     bigger tile is a more important tip. */
  .gear { --c: var(--unique); } .loot { --c: var(--gold-hi); } .camp { --c: var(--mana-hi); }
  .gkey { display: flex; justify-content: center; gap: var(--s-5); margin: 0 0 var(--s-4); color: var(--muted); font: var(--t-sm) var(--font-display); letter-spacing: var(--track); }
  .gkey span::before { content: ''; display: inline-block; width: 7px; height: 7px; margin-right: var(--s-2); transform: rotate(45deg); background: var(--c); box-shadow: 0 0 0 1px #050403; }
  .gtips { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: var(--s-3); }
  .gtips li {
    position: relative; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px; padding: var(--s-4); text-align: center;
    background: radial-gradient(ellipse 70% 60% at 50% 0%, color-mix(in srgb, var(--c) 12%, transparent), transparent 75%), var(--grain), var(--glass);
    border: 1px solid; border-color: #6e5434 #4e3a24 #3a2a18 #4e3a24; box-shadow: 0 0 0 1px #050403, var(--bevel);
  }
  .gtips li::before { content: ''; position: absolute; left: 0; right: 0; top: 0; height: 2px; background: linear-gradient(90deg, transparent, var(--c) 30%, var(--c) 70%, transparent); }
  .gtips .hero { grid-column: span 2; grid-row: span 2; }
  .gtips .wide { grid-column: span 2; }
  .gtips strong { color: color-mix(in srgb, var(--c) 70%, var(--fg)); font: 400 var(--t-lg)/1.3 var(--font-display); letter-spacing: var(--track); text-shadow: 0 1px 0 #000; }
  .gtips .hero > strong { font-size: var(--t-xl); }
  .gtips p { margin: 0; color: var(--muted); }
  .art { width: auto; height: 72px; object-fit: contain; }
  .hero .art { height: 150px; }
  .ic { width: auto; max-width: 44px; height: 36px; object-fit: contain; }
  .line { width: 36px; fill: none; stroke: var(--c); stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  /* Example item lines, in the showcase cards' font and mod colour, in a sunk well. */
  .gtips .mods { align-self: stretch; display: flex; flex-direction: column; justify-content: center; padding: var(--s-2) var(--s-3); background: linear-gradient(180deg, #040404, #0a0908); border: 1px solid; border-color: #2a1f14 #3a2a18 #4e3a24 #3a2a18; box-shadow: inset 0 2px 4px rgba(0, 0, 0, .85); color: #a7a7b4; font: 16px/1.35 'Fontin SmallCaps', var(--font-display), serif; letter-spacing: 0.2px; }
  .mods b { color: #8888ff; font-weight: 400; }
  .mods b.fire { color: #e0553f; }
  .gtips p b.magic, .magic { color: #8888ff; }
  .rare { color: #ffff77; }
  .gtips a { padding: 4px 12px; border: 1px solid; border-color: #a5815a var(--edge) #5a4329 var(--edge); background: linear-gradient(180deg, #2a241c, #15120f); box-shadow: 0 0 0 1px #050403, var(--bevel); color: var(--parchment); font: var(--t-sm) var(--font-display); letter-spacing: var(--track); text-decoration: none; }
  .gtips a:hover { border-color: var(--gold-hi) var(--gold) #8a6a3e var(--gold); color: var(--gold-hi); }
  .videos { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--s-3); }
  .videos a { display: block; height: 100%; padding-bottom: var(--s-3); overflow: hidden; background: var(--grain), var(--glass); border: 1px solid; border-color: #6e5434 #4e3a24 #3a2a18 #4e3a24; box-shadow: 0 0 0 1px #050403, var(--bevel); color: var(--fg); text-decoration: none; }
  .videos a:hover { border-color: var(--gold-hi) var(--gold) #8a6a3e var(--gold); }
  .videos strong, .videos .by { display: block; padding: 0 var(--s-3); }
  .videos strong { font-weight: 600; }
  .videos .by { color: var(--muted); font-size: var(--t-sm); }
  /* The play button is drawn in CSS over each video's saved thumbnail. */
  .thumb { position: relative; display: block; margin-bottom: var(--s-3); border-bottom: 1px solid #3a2a18; }
  .thumb img { display: block; width: 100%; height: auto; }
  .play { position: absolute; top: 50%; left: 50%; translate: -50% -50%; display: grid; place-items: center; width: 56px; height: 40px; border: 1px solid var(--gold); background: rgb(0 0 0 / .78); box-shadow: 0 0 0 1px #050403; }
  .play::after { content: ''; border-block: 9px solid transparent; border-left: 15px solid var(--gold-hi); }
  @media (max-width: 767px) {
    .videos { grid-template-columns: minmax(0, 1fr); }
    .gtips { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--s-2); }
    .gtips li { padding: var(--s-3) var(--s-2); }
  }
</style>
