<script lang="ts">
  import { Meter, MeterIndicator, MeterTrack } from '@ui-sdk/svelte/meter';
  import type { Snippet } from 'svelte';
  import { plural } from '../lib/text';

  interface Props {
    name: string;
    count: number;
    // The biggest count in the panel, which fills the whole bar.
    max: number;
    unit: string;
    // The class that sets --cc, this row's colour.
    accent?: string;
    icon: Snippet;
    // The line under the name.
    sub: Snippet;
  }
  let { name, count, max, unit, accent = '', icon, sub }: Props = $props();
</script>

<div class={['mrow', accent]}>
  {@render icon()}
  <span class="mname"><b>{name}</b><span>{@render sub()}</span></span>
  <!-- The meter wraps only the bar: a meter's children are hidden from screen readers. -->
  <Meter value={count} {max} aria-label={name} format={(n: number) => plural(n, unit)}>
    <MeterTrack>
      <MeterIndicator />
    </MeterTrack>
  </Meter>
  <span class="mcount">{count}<small>{count === 1 ? unit : `${unit}s`}</small></span>
</div>

<style>
  .mrow { --mc: var(--cc, var(--gold)); display: grid; grid-template-columns: 36px minmax(110px, 190px) minmax(60px, 1fr) 78px; gap: 14px; align-items: center; padding: var(--s-3) 0; }
  /* Engraved dividers, as in a DataTable. */
  .mrow:global(+ .mrow) { border-top: 1px solid #2a1f14; box-shadow: inset 0 1px 0 rgba(236, 217, 166, .04); }
  .mrow > :global(img), .mrow > :global(.ui-th) { width: 36px; height: 36px; object-fit: contain; }
  .mname { display: flex; flex-direction: column; gap: 1px; min-width: 0; overflow-wrap: anywhere; }
  .mname b { color: color-mix(in srgb, var(--mc) 50%, var(--fg)); font: 400 var(--t-md) var(--font-display); letter-spacing: var(--track); text-shadow: 0 1px 0 #000; }
  .mname span { color: var(--muted); font-size: var(--t-sm); }
  .mname :global(a) { color: var(--muted); }
  .mname :global(a:hover) { color: var(--parchment); }
  .mrow :global([data-slot="meter"]) { min-width: 0; }
  /* A sunk channel with a cast-metal fill in the row's colour, as for the ui Meter. */
  .mrow :global([data-slot="meter-track"]) { display: block; height: 8px; overflow: hidden; background: linear-gradient(180deg, #030303, #12100d); border: 1px solid; border-color: #2a1f14 #4e3a24 var(--edge) #4e3a24; box-shadow: inset 0 1px 3px rgba(0, 0, 0, .9); }
  .mrow :global([data-slot="meter-indicator"]) { display: block; height: 100%; background: linear-gradient(180deg, color-mix(in srgb, var(--mc) 55%, #fff), var(--mc) 45%, color-mix(in srgb, var(--mc) 55%, #000)); box-shadow: 0 0 6px color-mix(in srgb, var(--mc) 40%, transparent); }
  .mcount { text-align: right; color: var(--gold-hi); font: 400 var(--t-lg) var(--font-display); font-variant-numeric: tabular-nums; text-shadow: 0 1px 0 #000; }
  .mcount small { margin-left: 4px; color: var(--muted); font: 400 var(--t-xs) var(--font-body); text-shadow: none; }
  @media (max-width: 767px) {
    .mrow { grid-template-columns: 36px minmax(0, 1fr) auto; gap: 4px 12px; }
    .mrow > :global(:first-child) { grid-row: 1 / 3; }
    .mrow :global([data-slot="meter"]) { grid-column: 2 / 4; grid-row: 2; }
    .mcount { grid-column: 3; grid-row: 1; }
    .mname :global(a) { display: inline-flex; align-items: center; min-height: 44px; }
  }
</style>
