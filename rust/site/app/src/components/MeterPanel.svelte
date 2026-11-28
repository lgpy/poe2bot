<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    /** The meter rows. */
    children: Snippet;
    /** Names of whatever nobody uses; they share one muted line. */
    nobody: string[];
  }
  let { children, nobody }: Props = $props();
</script>

<div class="panel">
  {@render children()}
  {#if nobody.length}
    <p class="nobody">Nobody yet: {nobody.join(', ')}</p>
  {/if}
</div>

<style>
  .panel { min-width: 0; padding: 6px 16px; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  .nobody { margin: 0; padding: 12px 0 8px; color: var(--faint); font-size: 13px; }
  .panel > :global(.mrow + .nobody) { border-top: 1px solid var(--raised); }
  @media (max-width: 767px) {
    .panel { padding: 4px 12px; }
  }
</style>
