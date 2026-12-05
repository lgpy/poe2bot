<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    children: Snippet;
  }
  let { children }: Props = $props();
</script>

<!-- VoiceOver drops a list role from a list-style: none list unless it is asked for. -->
<ul class="fl" role="list">{@render children()}</ul>

<style>
  .fl { display: grid; gap: var(--s-3); margin: 0; padding: 0; list-style: none; }
</style>
