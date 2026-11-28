<script lang="ts">
  import { Field, FieldLabel } from '@ui-sdk/svelte/field';
  import { Input } from '@ui-sdk/svelte/input';

  interface Props {
    label: string;
    placeholder: string;
    value: string;
    onchange: (value: string) => void;
    disabled?: boolean;
  }
  let { label, placeholder, value, onchange, disabled = false }: Props = $props();
</script>

<Field class="field grow" {disabled}>
  <FieldLabel>{label}</FieldLabel>
  <Input type="search" {placeholder} {value} onValueChange={(next) => onchange(next)} />
</Field>
