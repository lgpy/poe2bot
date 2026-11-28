<script lang="ts">
  import { Meter, MeterIndicator, MeterTrack } from '@ui-sdk/svelte/meter';
  import type { Snippet } from 'svelte';
  import { plural } from '../lib/text';

  interface Props {
    name: string;
    count: number;
    /** The biggest count in the panel, which fills the whole bar. */
    max: number;
    unit: string;
    /** The class that sets --cc, this row's colour. */
    accent?: string;
    icon: Snippet;
    /** The line under the name. */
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
  .mrow { display: grid; grid-template-columns: 36px minmax(110px, 190px) minmax(60px, 1fr) 78px; gap: 14px; align-items: center; padding: 10px 0; }
  .mrow:global(+ .mrow) { border-top: 1px solid var(--raised); }
  .mrow > :global(img), .mrow > :global(.ph) { width: 36px; height: 36px; object-fit: contain; }
  .mname { display: flex; flex-direction: column; gap: 1px; min-width: 0; overflow-wrap: anywhere; }
  .mname b { font-weight: 600; color: var(--cc, var(--fg)); }
  .mname span { color: var(--muted); font-size: 12px; }
  .mrow :global([data-slot="meter"]) { min-width: 0; }
  .mrow :global([data-slot="meter-track"]) { display: block; height: 8px; overflow: hidden; background: var(--raised); border-radius: 4px; }
  .mrow :global([data-slot="meter-indicator"]) { display: block; height: 100%; background: var(--cc, var(--unique)); border-radius: 4px; }
  .mcount { text-align: right; font: 600 15px var(--font-display); font-variant-numeric: tabular-nums; }
  .mcount small { margin-left: 4px; color: var(--muted); font: 400 12px var(--font-body); }
  @media (max-width: 767px) {
    .mrow { grid-template-columns: 36px minmax(0, 1fr) auto; gap: 4px 12px; }
    .mrow > :global(:first-child) { grid-row: 1 / 3; }
    .mrow :global([data-slot="meter"]) { grid-column: 2 / 4; grid-row: 2; }
    .mcount { grid-column: 3; grid-row: 1; }
    .mname :global(a) { display: inline-flex; align-items: center; min-height: 44px; }
  }
</style>
