<script lang="ts">
  import { boxes, GRID, PRIORITY_NAMES, sections, SLOT_LINES, SLOT_NAMES, STYLES, type GearMod, type SlotId, type Style } from '../lib/gear';

  let style = $state<Style>('attack');
  let picked = $state<SlotId>('weapon');
  const shown = $derived(sections(style, picked));
  const percent = (n: number, of: number) => `${(n / of) * 100}%`;
</script>

<svg width="0" height="0" style="position:absolute" aria-hidden="true">
  <symbol id="chevrons-1" viewBox="0 0 14 16"><g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="1.5,6.5 7,1.2 12.5,6.5" /><polyline points="3,10.4 7,6.4 11,10.4" /><polyline points="4.5,14.4 7,11.8 9.5,14.4" /></g></symbol>
  <symbol id="chevrons-2" viewBox="0 0 14 16"><g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="1.5,8.5 7,3.2 12.5,8.5" /><polyline points="3,12.4 7,8.4 11,12.4" /></g></symbol>
  <symbol id="chevrons-3" viewBox="0 0 14 16"><g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="1.5,10.5 7,5.2 12.5,10.5" /></g></symbol>
</svg>

{#snippet modList(mods: GearMod[])}
  <ul>
    {#each mods as mod (mod.text)}
      <li class="gmod">
        <svg class="chev" viewBox="0 0 14 16" role="img" aria-label={PRIORITY_NAMES[mod.priority]}><use href="#chevrons-{mod.priority}" /></svg>
        <div><b>{mod.text}</b><span>{mod.why}</span></div>
      </li>
    {/each}
  </ul>
{/snippet}

<p class="campaign"><b>Campaign gearing only.</b> This advice is to get you through the story. Once you reach maps, follow your build guide's gear instead.</p>

<div class="styles" role="group" aria-label="Gear by play style">
  {#each STYLES as s (s.id)}
    <button type="button" aria-pressed={style === s.id} onclick={() => (style = s.id)}>{s.name}</button>
  {/each}
</div>

<div class="gear">
  <div class="split">
    <div class="left">
      <div class="inv" style="aspect-ratio: {GRID.w} / {GRID.h}">
        {#each boxes(style) as b (b.key)}
          <button
            type="button"
            class="slot"
            style:left={percent(b.x, GRID.w)}
            style:top={percent(b.y, GRID.h)}
            style:width={percent(b.w, GRID.w)}
            style:height={percent(b.h, GRID.h)}
            aria-pressed={picked === b.slot}
            aria-label={SLOT_NAMES[b.slot]}
            title={SLOT_NAMES[b.slot]}
            onclick={() => (picked = b.slot)}
          >
            <img src="img/guide/gear-{b.art}.png" alt="">
          </button>
        {/each}
      </div>
    </div>
    <div class="right">
      <div class="panel" aria-live="polite">
        <h2>{SLOT_NAMES[picked]}</h2>
        <div class="body">
          {#if SLOT_LINES[picked]}
            <ul>
              {#each SLOT_LINES[picked] as line (line)}
                <li class="gline">{line}</li>
              {/each}
            </ul>
          {:else}
            {#each shown as section (section.title)}
              <h3>{section.title}</h3>
              {@render modList(section.mods)}
            {:else}
              <p class="none">Advice for this slot is coming soon.</p>
            {/each}
          {/if}
        </div>
      </div>
    </div>
  </div>
</div>

<style>
  button { font: inherit; cursor: pointer; }
  /* A notice lit from above, like the ui Notice. */
  .campaign { position: relative; margin: 0 0 var(--s-4); padding: var(--s-3) var(--s-4); text-align: center; color: var(--muted); background: radial-gradient(ellipse 60% 100% at 50% 0%, rgba(220, 194, 138, .08), transparent 70%), var(--grain), var(--glass); border: 1px solid; border-color: transparent #4e3a24 #3a2a18 #4e3a24; box-shadow: 0 0 0 1px #050403; }
  .campaign::before { content: ''; position: absolute; left: 0; right: 0; top: 0; height: 2px; background: var(--rule-gold); }
  .campaign b { color: var(--parchment); font-weight: 600; }
  /* Play styles: metal plates like the secondary Button; the picked one gold and glowing. */
  .styles { display: flex; flex-wrap: wrap; justify-content: center; gap: var(--s-2); margin-bottom: var(--s-4); }
  .styles button { min-width: 200px; min-height: var(--control-h); padding: 0 var(--s-4); background: linear-gradient(180deg, #2a241c, #15120f); border: 1px solid; border-color: #a5815a var(--edge) #5a4329 var(--edge); box-shadow: 0 0 0 1px #050403, var(--bevel); color: var(--muted); font: var(--t-md) var(--font-display); letter-spacing: var(--track-wide); text-shadow: 0 1px 0 #000; }
  .styles button:hover { color: var(--parchment); border-color: var(--gold-hi) var(--gold) #8a6a3e var(--gold); }
  .styles button[aria-pressed="true"] { color: var(--gold-hi); border-color: var(--gold-hi) var(--gold) #8a6a3e var(--gold); box-shadow: 0 0 0 1px #050403, var(--bevel), 0 0 12px rgba(220, 194, 138, .2); }
  /* The column's own width decides when the panel drops under the inventory. */
  .gear { flex: 1; display: flex; flex-direction: column; container-type: inline-size; }
  .split { flex: 1; display: grid; grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr); gap: var(--s-5); }
  .inv { position: relative; width: 100%; max-width: 600px; margin: 0 auto; }
  /* Each slot is a sunk well; the picked one gets a gold edge and glow. */
  .slot { position: absolute; display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr); padding: 3px; background: radial-gradient(circle at 50% 45%, rgba(220, 194, 138, .06), transparent 65%), linear-gradient(180deg, #030303, #0a0908); border: 1px solid; border-color: #2a1f14 #3a2a18 #4e3a24 #3a2a18; box-shadow: inset 0 2px 6px rgba(0, 0, 0, .9); }
  .slot:hover { border-color: #5a4329 var(--edge) #a5815a var(--edge); }
  .slot[aria-pressed="true"] { border-color: var(--gold-hi) var(--gold) #8a6a3e var(--gold); box-shadow: inset 0 2px 6px rgba(0, 0, 0, .9), 0 0 12px rgba(220, 194, 138, .3); }
  .slot img { width: 100%; height: 100%; object-fit: contain; }
  /* The advice: a glass panel with a title band, like the drawer's. */
  .panel { overflow: hidden; background: var(--grain), var(--glass); border: 1px solid; border-color: #6e5434 #4e3a24 #3a2a18 #4e3a24; box-shadow: 0 0 0 1px #050403, var(--bevel); }
  h2 { margin: 0; padding: var(--s-2) var(--s-4); background: linear-gradient(180deg, #2a241c, #16130f); border-bottom: 1px solid; border-image: var(--rule-gold) 1; color: var(--gold-hi); font: 400 var(--t-xl)/1.3 var(--font-display); letter-spacing: .08em; text-shadow: 0 1px 0 #000; }
  .body { padding: 0 var(--s-4) var(--s-2); }
  h3 { margin: var(--s-4) 0 var(--s-1); color: var(--parchment); font: 400 var(--t-sm)/1.4 var(--font-display); letter-spacing: var(--track-wide); text-shadow: 0 1px 0 #000; }
  ul { margin: 0; padding: 0; list-style: none; }
  .gmod { display: flex; gap: var(--s-3); padding: var(--s-2) 0; border-top: 1px solid #2a1f14; }
  .gline { padding: var(--s-3) 0; font-weight: 600; }
  .gline + .gline { border-top: 1px solid #2a1f14; }
  .gmod b { display: block; font-weight: 600; }
  .gmod span { display: block; color: var(--muted); font-size: var(--t-sm); }
  .chev { width: 14px; height: 16px; flex: none; margin-top: 3px; color: var(--gold-hi); }
  .none { margin: 0; padding: var(--s-4) 0 var(--s-2); color: var(--faint); font-style: italic; }
  @container (max-width: 719px) {
    .split { grid-template-columns: minmax(0, 1fr); align-content: start; }
  }
  @media (max-width: 767px) {
    .styles button { flex: 1; min-width: 0; min-height: 44px; padding: 0 6px; font-size: var(--t-sm); letter-spacing: var(--track); }
    .slot { padding: 2px; }
  }
</style>
