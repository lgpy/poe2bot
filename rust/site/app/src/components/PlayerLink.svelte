<script lang="ts">
  import { playerHref } from '../lib/data';

  interface Props {
    id: string;
    name: string;
  }
  let { id, name }: Props = $props();

  const href = $derived(playerHref(id));
</script>

{#if href}<a class="plink" {href}>{name}</a>{:else}{name}{/if}
