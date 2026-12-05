<script lang="ts">
  import { Checkbox, CheckboxIndicator, type CheckedState } from '@ui-sdk/svelte/checkbox';
  import type { Snippet } from 'svelte';

  type Shared = { disabled?: boolean; name?: string; children: Snippet };
  type Props =
    | (Shared & { value: string; checked?: never; onchange?: never })
    | (Shared & { checked: CheckedState; onchange: (checked: CheckedState) => void; value?: string });
  let { checked, onchange, value, disabled = false, name, children }: Props = $props();
</script>

<label class="cb{disabled ? ' off' : ''}">
  <Checkbox {checked} {value} {disabled} {name} onCheckedChange={(next) => onchange?.(next)}>
    <CheckboxIndicator>
      <svg class="tick" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" aria-hidden="true"><path d="M5 12l5 5L20 7" /></svg><svg class="dash" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" aria-hidden="true"><path d="M6 12h12" /></svg>
    </CheckboxIndicator>
  </Checkbox>
  <span>{@render children()}</span>
</label>

<style>
  .cb { display: inline-flex; align-items: center; gap: var(--s-2); min-height: 32px; cursor: pointer; }
  .cb.off { opacity: .45; cursor: default; }
  .cb :global([data-slot="checkbox"]) { display: inline-grid; place-items: center; width: 18px; height: 18px; flex: none; padding: 0; background: var(--well); border: 1px solid var(--edge); color: var(--gold-hi); cursor: inherit; }
  .cb:hover :global([data-slot="checkbox"]:not([data-disabled])) { border-color: var(--gold); }
  .cb :global([data-slot="checkbox"][data-checked]), .cb :global([data-slot="checkbox"][data-indeterminate]) { border-color: var(--gold); }
  .cb :global([data-slot="checkbox-indicator"]) { display: inline-flex; }
  .cb :global([data-slot="checkbox-indicator"] .dash), .cb :global([data-slot="checkbox-indicator"][data-indeterminate] .tick) { display: none; }
  .cb :global([data-slot="checkbox-indicator"][data-indeterminate] .dash) { display: block; }
</style>
