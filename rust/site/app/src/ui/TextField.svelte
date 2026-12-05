<script lang="ts">
  import { Field, FieldLabel } from '@ui-sdk/svelte/field';
  import { Input, InputGroup } from '@ui-sdk/svelte/input';
  import type { Snippet } from 'svelte';

  interface Props {
    label: string;
    value: string;
    onchange: (value: string) => void;
    placeholder?: string;
    type?: 'text' | 'search';
    kbd?: string;
    keyshortcut?: string;
    icon?: Snippet;
    hideLabel?: boolean;
    disabled?: boolean;
    name?: string;
  }
  let { label, value, onchange, placeholder, type = 'text', kbd, keyshortcut = kbd, icon, hideLabel = false, disabled = false, name }: Props = $props();
</script>

<Field class="ui-field tf{icon && !hideLabel ? ' both' : ''}" {disabled}>
  {#if icon}<span class="ic" aria-hidden="true">{@render icon()}</span>{/if}
  <FieldLabel class={hideLabel ? 'sr' : undefined}>{label}</FieldLabel>
  <InputGroup>
    <Input {type} {placeholder} {value} {name} aria-keyshortcuts={keyshortcut} onValueChange={(next) => onchange(next)} />
    {#if kbd}<kbd aria-hidden="true">{kbd}</kbd>{/if}
  </InputGroup>
</Field>

<style>
  .ic { display: inline-flex; padding-left: var(--s-3); color: var(--muted); }
  :global(.tf.both [data-slot="field-label"]) { padding-left: var(--s-2); }
  :global(.tf [data-slot="input-group"]) { display: flex; flex: 1; align-items: center; min-width: 0; height: 100%; }
  kbd { margin-right: var(--s-2); padding: 0 6px; border: 1px solid var(--edge); color: var(--muted); font: var(--t-xs) var(--font-mono); }
</style>
