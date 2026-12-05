<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    children: Snippet;
  }
  let { children }: Props = $props();
</script>

<code class="cd">{@render children()}</code>

<style>
  .cd { padding: 0 5px; background: var(--well); border: 1px solid var(--edge); border-radius: var(--radius); color: var(--parchment); font: .87em var(--font-mono); font-style: normal; }
</style>
