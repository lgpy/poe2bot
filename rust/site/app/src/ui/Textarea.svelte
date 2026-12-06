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
  :global(.ta [data-slot="field-label"]) { color: var(--parchment); font: var(--t-sm) var(--font-display); letter-spacing: var(--track); text-shadow: 0 1px 0 #000; }
  /* The sunk well from .ui-field in tokens.css. */
  :global(.ta [data-slot="textarea"]) {
    width: 100%; padding: var(--s-2) var(--s-3); color: var(--fg); font: inherit; resize: vertical;
    background: var(--grain), linear-gradient(180deg, #040404, #0a0908); border: 1px solid; border-color: #5a4329 var(--edge) #a5815a var(--edge); border-radius: var(--radius);
    box-shadow: inset 0 2px 4px rgba(0, 0, 0, .85), 0 1px 0 rgba(236, 217, 166, .06);
  }
  :global(.ta [data-slot="textarea"]:hover) { border-color: #5a4329 var(--edge) var(--gold) var(--edge); }
  :global(.ta [data-slot="textarea"]:focus) { outline: 1px solid var(--gold-hi); outline-offset: 1px; border-color: var(--gold) var(--gold) var(--gold-hi) var(--gold); box-shadow: inset 0 2px 4px rgba(0, 0, 0, .85), inset 0 -10px 16px -10px rgba(220, 194, 138, .22); }
  :global(.ta [data-slot="textarea"]::placeholder) { color: var(--faint); }
  :global(.ta.mono [data-slot="textarea"]) { font: var(--t-sm)/1.5 var(--font-mono); }
  :global(.ta [data-slot="field-description"]) { color: var(--muted); font-size: var(--t-sm); }
</style>
