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
  /* A glass panel, as for the ui Panel. */
  .panel { min-width: 0; padding: var(--s-1) var(--s-4); background: var(--grain), var(--glass); border: 1px solid; border-color: #6e5434 #4e3a24 #3a2a18 #4e3a24; box-shadow: 0 0 0 1px #050403, var(--bevel); }
  .nobody { margin: 0; padding: var(--s-3) 0 var(--s-2); color: var(--faint); font-size: var(--t-sm); font-style: italic; }
  .panel > :global(.mrow + .nobody) { border-top: 1px solid #2a1f14; box-shadow: inset 0 1px 0 rgba(236, 217, 166, .04); }
  @media (max-width: 767px) {
    .panel { padding: var(--s-1) var(--s-3); }
  }
</style>
