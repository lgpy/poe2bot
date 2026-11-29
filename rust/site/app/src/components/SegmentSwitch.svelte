<script lang="ts">
  import { SegmentedControl, SegmentedControlItem } from '@ui-sdk/svelte/segmented-control';

  interface Props {
    label: string;
    items: { value: string; label: string }[];
    value: string;
    onchange: (value: string) => void;
    disabled?: boolean;
  }
  let { label, items, value, onchange, disabled = false }: Props = $props();
</script>

<!-- A row of choices, all on show. -->
<SegmentedControl class="seg" aria-label={label} {value} {disabled} onValueChange={(next) => onchange(String(next ?? ''))}>
  {#each items as item (item.value)}
    <SegmentedControlItem value={item.value}>{item.label}</SegmentedControlItem>
  {/each}
</SegmentedControl>

<style>
  :global(.seg) { display: flex; height: 36px; overflow: hidden; background: var(--panel-2); border: 1px solid var(--line-2); border-radius: 8px; }
  :global(.seg [data-slot="segmented-control-item"]) { flex: 1 1 auto; padding: 0 12px; background: transparent; border: 0; color: var(--muted); font: inherit; font-weight: 700; white-space: nowrap; cursor: pointer; }
  :global(.seg [data-slot="segmented-control-item"] ~ [data-slot="segmented-control-item"]) { border-left: 1px solid var(--line-2); }
  :global(.seg [data-slot="segmented-control-item"]:focus-visible) { outline-offset: -2px; }
  :global(.seg [data-slot="segmented-control-item"][data-checked]) { background: var(--raised); color: #fff; }
  :global(.seg [data-slot="segmented-control-item"][data-disabled]) { cursor: default; }
  @media (max-width: 767px) {
    :global(.seg) { height: 46px; grid-column: 1 / -1; }
    :global(.seg [data-slot="segmented-control-item"]) { padding: 0 6px; }
  }
</style>
