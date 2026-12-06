<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    children: Snippet;
  }
  let { children }: Props = $props();
</script>

<code class="cd">{@render children()}</code>

<style>
  .cd { padding: 0 5px; background: linear-gradient(180deg, #040404, #0d0b09); box-shadow: inset 0 1px 2px rgba(0, 0, 0, .8); border: 1px solid var(--edge); border-radius: var(--radius); color: var(--parchment); font: .87em var(--font-mono); font-style: normal; }
</style>
