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
  /* The sunk well from .ui-field. The picked segment is marked like the open page in the nav:
     gold text with a soft glow rising from the bottom, no plate. */
  :global(.seg) { display: inline-flex; height: var(--control-h); background: var(--grain), linear-gradient(180deg, #040404, #0a0908); border: 1px solid; border-color: #5a4329 var(--edge) #a5815a var(--edge); border-radius: var(--radius); box-shadow: inset 0 2px 4px rgba(0, 0, 0, .85), 0 1px 0 rgba(236, 217, 166, .06); }
  :global(.seg[data-disabled]) { opacity: .45; }
  :global(.seg [data-slot="segmented-control-item"]) { flex: 1 1 auto; padding: 0 var(--s-4); background: transparent; border: 0; color: var(--muted); font: var(--t-sm) var(--font-display); letter-spacing: var(--track); white-space: nowrap; cursor: pointer; text-shadow: 0 1px 0 #000; }
  :global(.seg [data-slot="segmented-control-item"] ~ [data-slot="segmented-control-item"]) { border-left: 1px solid #2a1f14; box-shadow: inset 1px 0 0 rgba(236, 217, 166, .05); }
  :global(.seg [data-slot="segmented-control-item"]:hover:not([data-disabled])) { color: var(--parchment); }
  :global(.seg [data-slot="segmented-control-item"][data-checked]) { background: radial-gradient(ellipse 70% 80% at 50% 100%, rgba(220, 194, 138, .16), transparent 75%); color: var(--gold-hi); text-shadow: 0 1px 0 #000, 0 0 12px rgba(220, 194, 138, .35); }
  :global(.seg [data-slot="segmented-control-item"][data-disabled]) { cursor: default; color: var(--muted); }
  :global(.seg [data-slot="segmented-control-item"]:focus-visible) { outline-offset: -2px; }
  @media (max-width: 767px) {
    :global(.seg) { display: flex; height: 44px; }
    :global(.seg [data-slot="segmented-control-item"]) { padding: 0 var(--s-2); }
  }
</style>
