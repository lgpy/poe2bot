<script lang="ts">
  import { CheckboxGroup as Group } from '@ui-sdk/svelte/checkbox';
  import Checkbox from './Checkbox.svelte';

  interface Props {
    legend: string;
    items: { value: string; label: string }[];
    value: string[];
    onchange: (value: string[]) => void;
    disabled?: boolean;
    name?: string;
  }
  let { legend, items, value, onchange, disabled = false, name }: Props = $props();
  const legendId = $props.id();
</script>

<div class="grp">
  <p class="legend" id={legendId}>{legend}</p>
  <Group {value} {disabled} {name} aria-labelledby={legendId} onValueChange={(next) => onchange(next)}>
    <div class="row">
      {#each items as item (item.value)}
        <Checkbox value={item.value} {disabled}>{item.label}</Checkbox>
      {/each}
    </div>
  </Group>
</div>

<style>
  .grp { display: grid; gap: var(--s-1); }
  .legend { margin: 0; color: var(--parchment); font: var(--t-sm) var(--font-display); letter-spacing: var(--track); text-shadow: 0 1px 0 #000; }
  .row { display: flex; flex-wrap: wrap; gap: var(--s-1) var(--s-4); }
</style>
