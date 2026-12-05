<script lang="ts">
  import {
    Combobox,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxItem,
    ComboboxLabel,
    ComboboxList,
    ComboboxTrigger,
  } from '@ui-sdk/svelte/combobox';

  interface Props {
    label: string;
    items: { value: string; label: string }[];
    value: string | null;
    onchange: (value: string | null) => void;
    empty?: string;
    disabled?: boolean;
    name?: string;
  }
  let { label, items, value, onchange, empty = 'Nothing matches that.', disabled = false, name }: Props = $props();
  const labelOf = (v: unknown) => items.find((i) => i.value === v)?.label ?? '';
</script>

<Combobox {value} {disabled} {name} autoHighlight="selected" itemToLabel={labelOf} onValueChange={(next) => onchange(next)}>
  <div class="ui-field cbx">
    <ComboboxLabel>{label}</ComboboxLabel>
    <span class="sizer">
      <ComboboxInput placeholder="Search {label}…" autocomplete="off" size={1} />
      {#each items as item (item.value)}<span aria-hidden="true" data-label={item.label}></span>{/each}
    </span>
    <ComboboxTrigger aria-label="Show {label} options">
      <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
    </ComboboxTrigger>
  </div>
  <ComboboxContent align="start" sideOffset={4} collisionPadding={8}>
    <ComboboxEmpty>{empty}</ComboboxEmpty>
    <ComboboxList>
      {#each items as item (item.value)}<ComboboxItem value={item.value}>{item.label}</ComboboxItem>{/each}
    </ComboboxList>
  </ComboboxContent>
</Combobox>

<style>
  .sizer { display: grid; flex: 1; min-width: 0; max-width: 200px; height: 100%; align-items: center; }
  .sizer > :global(*) { grid-area: 1 / 1; min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .sizer > [data-label] { visibility: hidden; height: 0; padding: 0 var(--s-3) 0 var(--s-2); }
  .sizer > [data-label]::after { content: attr(data-label); }
  :global(.cbx [data-slot="combobox-trigger"]) { flex: none; display: flex; align-items: center; align-self: stretch; padding: 0 var(--s-3) 0 0; background: transparent; border: 0; color: var(--muted); cursor: pointer; }
  :global(.cbx [data-slot="combobox-trigger"][data-disabled]) { cursor: default; }
  @media (max-width: 767px) { .sizer { max-width: none; } }
</style>
