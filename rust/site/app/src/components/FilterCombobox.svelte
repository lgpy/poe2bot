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
    /** The first is the "everything" choice, with an empty value. */
    items: { value: string; label: string }[];
    value: string;
    onchange: (value: string) => void;
    disabled?: boolean;
  }
  let { label, items, value, onchange, disabled = false }: Props = $props();

  const labelOf = (v: string) => items.find((item) => item.value === v)?.label ?? '';
</script>

<!-- A dropdown you can type in, for lists that grow with the league. -->
<Combobox {value} {disabled} autoHighlight="selected" itemToLabel={labelOf} onValueChange={(next) => onchange(String(next ?? ''))}>
  <div class="field combo">
    <ComboboxLabel>{label}</ComboboxLabel>
    <!-- As wide as the longest option, like the dropdowns beside it. -->
    <span class="sizer">
      <ComboboxInput placeholder={items[0]?.label} autocomplete="off" size={1} />
      {#each items as item (item.value)}<span aria-hidden="true" data-label={item.label}></span>{/each}
    </span>
    <ComboboxTrigger aria-label="Show {label.toLowerCase()}s">
      <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
    </ComboboxTrigger>
  </div>
  <ComboboxContent align="start" sideOffset={5} collisionPadding={8}>
    <ComboboxEmpty>No {label.toLowerCase()} matches that.</ComboboxEmpty>
    <ComboboxList>
      {#each items as item (item.value)}
        <ComboboxItem value={item.value} label={item.label}>{item.label}</ComboboxItem>
      {/each}
    </ComboboxList>
  </ComboboxContent>
</Combobox>

<style>
  .sizer { display: grid; flex: 1; min-width: 0; max-width: 180px; height: 100%; align-items: center; padding-left: 5px; }
  .sizer > :global(*) { grid-area: 1 / 1; min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .sizer :global(input) { width: 100%; height: 100%; padding: 0; background: transparent; border: 0; outline: none; color: var(--fg); font: inherit; text-overflow: ellipsis; }
  .sizer :global(input::placeholder) { color: var(--fg); }
  .sizer > [data-label] { visibility: hidden; height: 0; }
  .sizer > [data-label]::after { content: attr(data-label); }
  .combo :global([data-slot="combobox-trigger"]) { flex: none; display: flex; align-items: center; justify-content: flex-end; align-self: stretch; width: 32px; margin-left: auto; padding: 0 12px 0 0; background: transparent; border: 0; color: var(--muted); cursor: pointer; }
  @media (max-width: 767px) {
    .sizer { max-width: none; }
    .sizer :global(input) { font-size: 16px; } /* stops iOS zooming on focus */
  }
</style>
