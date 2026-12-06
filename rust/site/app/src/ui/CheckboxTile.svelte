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
  /* A glass plate; ticked, a lit gold frame with a warm glow from below. */
  .tile { display: flex; align-items: center; gap: var(--s-2); min-width: 0; min-height: 44px; padding: var(--s-1) var(--s-3); background: var(--grain), var(--glass); border: 1px solid; border-color: #a5815a var(--edge) #6e5434 var(--edge); border-radius: var(--radius); box-shadow: 0 0 0 1px #050403, var(--bevel); cursor: pointer; }
  .tile:hover:not(.off), .tile.on { border-color: var(--gold-hi) var(--gold) #8a6a3e var(--gold); }
  .tile.on { background: radial-gradient(ellipse 80% 120% at 50% 100%, rgba(220, 194, 138, .1), transparent 70%), var(--grain), var(--glass); }
  .tile.off { opacity: .45; cursor: default; }
  .tile :global([data-slot="checkbox"]) { display: inline-grid; place-items: center; width: 18px; height: 18px; flex: none; padding: 0; background: linear-gradient(180deg, #040404, #0d0b09); border: 1px solid; border-color: #5a4329 var(--edge) #a5815a var(--edge); box-shadow: inset 0 1px 3px rgba(0, 0, 0, .9); color: var(--gold-hi); cursor: inherit; }
  .tile :global([data-slot="checkbox"][data-checked]) { border-color: var(--gold-hi) var(--gold) #8a6a3e var(--gold); box-shadow: inset 0 1px 3px rgba(0, 0, 0, .9), 0 0 6px rgba(220, 194, 138, .25); }
  .tile :global([data-slot="checkbox-indicator"] svg) { filter: drop-shadow(0 1px 0 #000); }
  .tile :global([data-slot="checkbox-indicator"]) { display: inline-flex; }
  .ic { display: inline-flex; flex: none; }
  .ic :global(img), .ic :global(svg) { width: 24px; height: 24px; object-fit: contain; }
  .tx { min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
</style>
