<script lang="ts">
  import { Field, FieldDescription, FieldLabel } from '@ui-sdk/svelte/field';
  import { Textarea } from '@ui-sdk/svelte/textarea';

  interface Props {
    label: string;
    value: string;
    onchange: (value: string) => void;
    placeholder?: string;
    rows?: number;
    mono?: boolean;
    hint?: string;
    disabled?: boolean;
    name?: string;
  }
  let { label, value, onchange, placeholder, rows = 6, mono = false, hint, disabled = false, name }: Props = $props();
</script>

<Field class="ta{mono ? ' mono' : ''}" {disabled}>
  <FieldLabel>{label}</FieldLabel>
  <Textarea {rows} {placeholder} {value} {disabled} {name} onValueChange={(next) => onchange(next)} />
  {#if hint}<FieldDescription>{hint}</FieldDescription>{/if}
</Field>

<style>
  :global(.ta) { display: grid; gap: var(--s-1); }
  :global(.ta[data-disabled]) { opacity: .45; }
  :global(.ta [data-slot="field-label"]) { color: var(--parchment); font: var(--t-sm) var(--font-display); letter-spacing: var(--track); }
  :global(.ta [data-slot="textarea"]) { width: 100%; padding: var(--s-2) var(--s-3); background: var(--well); border: 1px solid var(--edge); border-radius: var(--radius); color: var(--fg); font: inherit; resize: vertical; }
  :global(.ta [data-slot="textarea"]:hover) { border-color: var(--gold); }
  :global(.ta [data-slot="textarea"]:focus) { outline: 1px solid var(--gold-hi); outline-offset: 1px; }
  :global(.ta [data-slot="textarea"]::placeholder) { color: var(--faint); }
  :global(.ta.mono [data-slot="textarea"]) { font: var(--t-sm)/1.5 var(--font-mono); }
  :global(.ta [data-slot="field-description"]) { color: var(--muted); font-size: var(--t-sm); }
</style>
