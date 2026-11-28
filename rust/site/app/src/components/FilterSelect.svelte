<script lang="ts">
  import { Select, SelectContent, SelectItem, SelectLabel, SelectTrigger, SelectValue } from '@ui-sdk/svelte/select';

  interface Props {
    label: string;
    items: { value: string; label: string }[];
    value: string;
    onchange: (value: string) => void;
    disabled?: boolean;
  }
  let { label, items, value, onchange, disabled = false }: Props = $props();
</script>

<Select {items} {value} {disabled} onValueChange={(next) => onchange(String(next ?? ''))}>
  <div class="field">
    <SelectLabel>{label}</SelectLabel>
    <SelectTrigger>
      <!-- Like a native select, the box is as wide as its longest option. -->
      <span class="sizer">
        <SelectValue />
        {#each items as item (item.value)}<span aria-hidden="true" data-label={item.label}></span>{/each}
      </span>
      <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
    </SelectTrigger>
  </div>
  <SelectContent align="end" sideOffset={5} collisionPadding={8}>
    {#each items as item (item.value)}
      <SelectItem value={item.value}>{item.label}</SelectItem>
    {/each}
  </SelectContent>
</Select>

<style>
  .field :global([data-slot="select-trigger"]) { flex: 1; min-width: 0; height: 100%; display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 0 12px 0 5px; background: transparent; border: 0; outline: none; color: var(--fg); font: inherit; text-align: left; cursor: pointer; }
  .field :global([data-slot="select-trigger"]:disabled) { cursor: default; }
  .field svg { flex: none; color: var(--muted); }
  .sizer { display: grid; min-width: 0; max-width: 180px; }
  .sizer > :global(*) { grid-area: 1 / 1; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .sizer > [data-label] { visibility: hidden; height: 0; }
  .sizer > [data-label]::after { content: attr(data-label); }

  @media (max-width: 767px) {
    .field :global([data-slot="select-trigger"]) { font-size: 16px; }
    .sizer { max-width: none; }
  }
</style>
