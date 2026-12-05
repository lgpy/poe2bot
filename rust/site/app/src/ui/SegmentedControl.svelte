<script lang="ts">
  import { SegmentedControl, SegmentedControlItem } from '@ui-sdk/svelte/segmented-control';

  interface Props {
    label: string;
    items: { value: string; label: string }[];
    value: string | null;
    onchange: (value: string | null) => void;
    disabled?: boolean;
    name?: string;
  }
  let { label, items, value, onchange, disabled = false, name }: Props = $props();
</script>

<SegmentedControl class="seg" aria-label={label} {value} {disabled} {name} onValueChange={(next) => onchange(next)}>
  {#each items as item (item.value)}<SegmentedControlItem value={item.value}>{item.label}</SegmentedControlItem>{/each}
</SegmentedControl>

<style>
  :global(.seg) { display: inline-flex; height: var(--control-h); background: var(--well); border: 1px solid var(--edge); border-radius: var(--radius); }
  :global(.seg[data-disabled]) { opacity: .45; }
  :global(.seg [data-slot="segmented-control-item"]) { flex: 1 1 auto; padding: 0 var(--s-4); background: transparent; border: 0; color: var(--muted); font: var(--t-sm) var(--font-display); letter-spacing: var(--track); white-space: nowrap; cursor: pointer; }
  :global(.seg [data-slot="segmented-control-item"] ~ [data-slot="segmented-control-item"]) { border-left: 1px solid var(--line-2); }
  :global(.seg [data-slot="segmented-control-item"]:hover:not([data-disabled])) { color: var(--parchment); }
  :global(.seg [data-slot="segmented-control-item"][data-checked]) { background: var(--raised); box-shadow: inset 0 0 0 1px var(--edge); color: var(--gold-hi); }
  :global(.seg [data-slot="segmented-control-item"][data-disabled]) { cursor: default; color: var(--muted); }
  :global(.seg [data-slot="segmented-control-item"]:focus-visible) { outline-offset: -2px; }
  @media (max-width: 767px) {
    :global(.seg) { display: flex; height: 44px; }
    :global(.seg [data-slot="segmented-control-item"]) { padding: 0 var(--s-2); }
  }
</style>
