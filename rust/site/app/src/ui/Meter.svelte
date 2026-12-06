<script lang="ts">
  import { Meter, MeterIndicator, MeterLabel, MeterTrack, MeterValue } from '@ui-sdk/svelte/meter';

  interface Base {
    label: string;
    sublabel?: string;
    value: number;
    max: number;
    valueText: string;
  }
  type Props = Base & ({ tone?: 'gold' | 'life' | 'mana'; color?: undefined } | { tone: 'class'; color: string });
  let { label, sublabel, value, max, valueText, tone = 'gold', color }: Props = $props();

  // Class tints come from CLASS_COLORS at runtime, so only that tone takes a colour.
  const tint = $derived(tone === 'class' && color ? `--mc: ${color}` : undefined);
</script>

<Meter class="ui-meter" data-tone={tone} style={tint} {value} {max} format={() => valueText}>
  <MeterLabel class="ui-meter-label"><b>{label}</b>{#if sublabel}<span>{sublabel}</span>{/if}</MeterLabel>
  <MeterTrack class="ui-meter-track"><MeterIndicator class="ui-meter-indicator" /></MeterTrack>
  <MeterValue class="ui-meter-value" />
</Meter>

<style>
  :global(.ui-meter) { --mc: var(--gold); display: grid; grid-template-columns: minmax(120px, 200px) minmax(0, 1fr) auto; align-items: center; gap: var(--s-4); padding: var(--s-2) 0; }
  :global(.ui-meter[data-tone="life"]) { --mc: var(--crimson-hi); }
  :global(.ui-meter[data-tone="mana"]) { --mc: var(--mana); }
  :global(.ui-meter-label) { display: grid; min-width: 0; line-height: 1.3; }
  :global(.ui-meter-label b) { color: color-mix(in srgb, var(--mc) 50%, var(--fg)); font: 400 var(--t-md) var(--font-display); letter-spacing: var(--track); text-shadow: 0 1px 0 #000; }
  :global(.ui-meter-label span) { color: var(--muted); font-size: var(--t-sm); }
  /* A sunk channel (its lit bottom edge in --edge); the fill is cast metal in the meter's colour. */
  :global(.ui-meter-track) { height: 8px; background: linear-gradient(180deg, #030303, #12100d); border: 1px solid; border-color: #2a1f14 #4e3a24 var(--edge) #4e3a24; box-shadow: inset 0 1px 3px rgba(0, 0, 0, .9); }
  :global(.ui-meter-indicator) { height: 100%; background: linear-gradient(180deg, color-mix(in srgb, var(--mc) 55%, #fff), var(--mc) 45%, color-mix(in srgb, var(--mc) 55%, #000)); box-shadow: 0 0 6px color-mix(in srgb, var(--mc) 40%, transparent); }
  :global(.ui-meter-value) { color: var(--muted); font-size: var(--t-sm); font-variant-numeric: tabular-nums; white-space: nowrap; }
  @media (max-width: 767px) {
    :global(.ui-meter) { grid-template-columns: minmax(0, 1fr) auto; gap: var(--s-1) var(--s-3); }
    :global(.ui-meter-track) { grid-column: 1 / -1; grid-row: 2; }
  }
</style>
