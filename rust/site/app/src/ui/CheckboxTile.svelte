<script lang="ts">
  import { Checkbox, CheckboxIndicator } from '@ui-sdk/svelte/checkbox';
  import type { Snippet } from 'svelte';

  interface Props {
    checked: boolean;
    onchange: (checked: boolean) => void;
    disabled?: boolean;
    name?: string;
    value?: string;
    icon?: Snippet;
    children: Snippet;
  }
  let { checked, onchange, disabled = false, name, value, icon, children }: Props = $props();
</script>

<label class="tile" class:on={checked} class:off={disabled}>
  <Checkbox {checked} {disabled} {name} {value} onCheckedChange={(next) => onchange(next === true)}>
    <CheckboxIndicator>
      <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" aria-hidden="true"><path d="M5 12l5 5L20 7" /></svg>
    </CheckboxIndicator>
  </Checkbox>
  {#if icon}<span class="ic" aria-hidden="true">{@render icon()}</span>{/if}
  <span class="tx">{@render children()}</span>
</label>

<style>
  .tile { display: flex; align-items: center; gap: var(--s-2); min-width: 0; min-height: 44px; padding: var(--s-1) var(--s-3); background: var(--panel-2); border: 1px solid var(--edge); border-radius: var(--radius); cursor: pointer; }
  .tile:hover:not(.off), .tile.on { border-color: var(--gold); }
  .tile.off { opacity: .45; cursor: default; }
  .tile :global([data-slot="checkbox"]) { display: inline-grid; place-items: center; width: 18px; height: 18px; flex: none; padding: 0; background: var(--well); border: 1px solid var(--edge); color: var(--gold-hi); cursor: inherit; }
  .tile :global([data-slot="checkbox"][data-checked]) { border-color: var(--gold); }
  .tile :global([data-slot="checkbox-indicator"]) { display: inline-flex; }
  .ic { display: inline-flex; flex: none; }
  .ic :global(img), .ic :global(svg) { width: 24px; height: 24px; object-fit: contain; }
  .tx { min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
</style>
