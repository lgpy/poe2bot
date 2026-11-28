<script lang="ts">
  import type { Found } from '../lib/data';

  interface Props {
    found: Found;
  }
  let { found }: Props = $props();
</script>

{#if found.wiki}
  <a class="fn" href={found.wiki} target="_blank" rel="noopener noreferrer">{found.name}</a>
{:else}
  <span class="fn">{found.name}</span>
{/if}
