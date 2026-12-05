<script lang="ts">
  import { Field, FieldLabel } from '@ui-sdk/svelte/field';
  import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@ui-sdk/svelte/select';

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

<Field class="ui-field sel" {disabled}>
  <FieldLabel>{label}</FieldLabel>
  <Select {items} {value} {disabled} {name} onValueChange={(next) => onchange(next)}>
    <SelectTrigger>
      <!-- As wide as its longest option, like a native select. -->
      <span class="sizer">
        <SelectValue />
        {#each items as item (item.value)}<span aria-hidden="true" data-label={item.label}></span>{/each}
      </span>
      <svg class="chev" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
    </SelectTrigger>
    <SelectContent align="start" sideOffset={4} collisionPadding={8}>
      {#each items as item (item.value)}<SelectItem value={item.value}>{item.label}</SelectItem>{/each}
    </SelectContent>
  </Select>
</Field>

<style>
  :global(.sel [data-slot="select-trigger"]) { flex: 1; min-width: 0; height: 100%; display: flex; align-items: center; justify-content: space-between; gap: var(--s-2); padding: 0 var(--s-3) 0 var(--s-2); background: transparent; border: 0; outline: none; color: var(--fg); font: inherit; text-align: left; cursor: pointer; }
  :global(.sel [data-slot="select-trigger"][data-disabled]) { cursor: default; }
  .sizer { display: grid; min-width: 0; max-width: 200px; }
  .sizer > :global(*) { grid-area: 1 / 1; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .sizer > [data-label] { visibility: hidden; height: 0; }
  .sizer > [data-label]::after { content: attr(data-label); }
  .chev { flex: none; color: var(--muted); }
  @media (max-width: 767px) {
    .sizer { max-width: none; }
    :global(.sel [data-slot="select-trigger"]) { font-size: 16px; }
  }
</style>
