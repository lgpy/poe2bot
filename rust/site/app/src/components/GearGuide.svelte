<script lang="ts">
  import { boxes, GRID, PRIORITY_NAMES, sections, SLOT_LINES, SLOT_NAMES, STYLES, type GearMod, type SlotId, type Style } from '../lib/gear';

  let style = $state<Style>('attack');
  let picked = $state<SlotId>('weapon');
  const shown = $derived(sections(style, picked));
  const hasTop = (slot: SlotId) => sections(style, slot).some((s) => s.mods.some((m) => m.priority === 1));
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
            aria-label={SLOT_NAMES[b.slot] + (hasTop(b.slot) ? ', has a top priority mod' : '')}
            title={SLOT_NAMES[b.slot]}
            onclick={() => (picked = b.slot)}
          >
            <img src="img/guide/gear-{b.art}.png" alt="">
            {#if hasTop(b.slot)}<i class="dot"></i>{/if}
          </button>
        {/each}
      </div>
      <p class="key"><i class="dot"></i>Has a top priority mod. Click a slot to see what to look for.</p>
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
  .styles { display: flex; flex-wrap: wrap; justify-content: center; gap: 10px; padding: 12px; border-bottom: 1px solid var(--line); }
  .styles button { min-width: 200px; min-height: 40px; padding: 0 18px; font-size: 15px; color: var(--muted); background: transparent; border: 1px solid var(--line-2); border-radius: 8px; }
  .styles button:hover { color: var(--fg); }
  .styles button[aria-pressed="true"] { color: #fff; font-weight: 600; background: var(--raised); border-color: var(--unique); }
  /* The column's own width decides when the panel drops under the inventory. */
  .gear { flex: 1; display: flex; flex-direction: column; container-type: inline-size; }
  .split { flex: 1; display: grid; grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr); }
  .left { padding: 20px 14px; }
  .inv { position: relative; width: 100%; max-width: 600px; margin: 0 auto; }
  .slot { position: absolute; display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr); padding: 3px; background: var(--well); border: 1px solid var(--line-2); border-radius: 8px; }
  .slot:hover { background: var(--panel-2); border-color: var(--faint); }
  .slot[aria-pressed="true"] { background: var(--raised); border: 2px solid var(--unique); }
  .slot img { width: 100%; height: 100%; object-fit: contain; }
  .dot { width: 7px; height: 7px; flex: none; border-radius: 50%; background: var(--ok); }
  .slot .dot { position: absolute; top: 6px; right: 6px; }
  .key { display: flex; align-items: center; justify-content: center; gap: 8px; margin: 16px 0 0; color: var(--faint); font-size: 13px; }
  .right { padding: 20px; border-left: 1px solid var(--line); }
  .panel { overflow: hidden; border: 1px solid var(--line); border-radius: 10px; }
  h2 { margin: 0; padding: 11px 18px; background: var(--panel-2); border-bottom: 1px solid var(--line); font: 700 22px/1.3 var(--font-title); }
  .body { padding: 0 18px 8px; }
  h3 { margin: 16px 0 4px; font: 600 13px/1.4 var(--font-body); letter-spacing: .06em; text-transform: uppercase; color: var(--muted); }
  ul { margin: 0; padding: 0; list-style: none; }
  .gmod { display: flex; gap: 10px; padding: 9px 0; border-top: 1px solid var(--line); }
  .gline { padding: 11px 0; font-size: 15px; font-weight: 600; }
  .gline + .gline { border-top: 1px solid var(--line); }
  .gmod b { display: block; font-size: 15px; font-weight: 600; }
  .gmod span { display: block; color: var(--muted); font-size: 13px; }
  .chev { width: 14px; height: 16px; flex: none; margin-top: 3px; color: var(--ok); }
  .none { margin: 0; padding: 14px 0 6px; color: var(--faint); }
  @container (max-width: 719px) {
    .split { grid-template-columns: minmax(0, 1fr); align-content: start; }
    .right { padding: 12px; border-left: 0; border-top: 1px solid var(--line); }
    .left { padding: 14px 6px; }
  }
  @media (max-width: 767px) {
    .styles button { flex: 1; min-width: 0; min-height: 44px; padding: 0 6px; font-size: 13px; }
    .slot { padding: 2px; border-radius: 5px; }
    .slot .dot { top: 3px; right: 3px; }
  }
</style>
