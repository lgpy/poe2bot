<script lang="ts">
  import { Field, FieldLabel } from '@ui-sdk/svelte/field';
  import { Slider, SliderControl, SliderIndicator, SliderThumb, SliderTrack, SliderValue } from '@ui-sdk/svelte/slider';

  interface Props {
    label: string;
    value: number;
    onchange: (value: number) => void;
    min?: number;
    max?: number;
    step?: number;
    format?: (value: number) => string;
    disabled?: boolean;
    name?: string;
  }
  let { label, value, onchange, min = 0, max = 100, step = 1, format = String, disabled = false, name }: Props = $props();
</script>

<Field class="sl" {disabled}>
  <Slider {value} {min} {max} {step} {disabled} {name} {format} onValueChange={(next) => onchange(Number(next))}>
    <FieldLabel>{label}</FieldLabel>
    <SliderControl>
      <SliderTrack>
        <SliderIndicator />
        <SliderThumb />
      </SliderTrack>
    </SliderControl>
    <SliderValue aria-label={label} />
  </Slider>
</Field>

<style>
  :global(.sl[data-disabled]) { opacity: .45; }
  :global(.sl [data-slot="slider"]) { display: flex; align-items: center; gap: var(--s-3); min-width: 0; }
  :global(.sl [data-slot="field-label"]) { flex: none; color: var(--parchment); font: var(--t-sm) var(--font-display); letter-spacing: var(--track); }
  :global(.sl [data-slot="slider-control"]) { flex: 1; min-width: 80px; height: 34px; display: flex; align-items: center; }
  :global(.sl [data-slot="slider-track"]) { width: 100%; height: 2px; background: var(--edge); }
  :global(.sl [data-slot="slider-indicator"]) { background: var(--gold-hi); }
  :global(.sl [data-slot="slider-thumb"]) { width: 10px; height: 10px; background: var(--gold-hi); border: 1px solid var(--bg); transform: rotate(45deg); }
  :global(.sl [data-slot="slider-thumb"]:has(:focus-visible)) { outline: 1px solid var(--gold-hi); outline-offset: 2px; }
  :global(.sl [data-slot="slider-value"]) { flex: none; min-width: 3ch; color: var(--gold-hi); font-variant-numeric: tabular-nums; text-align: right; }
</style>
