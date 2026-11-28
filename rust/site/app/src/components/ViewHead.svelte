<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    /** The line of help under the title. */
    help?: Snippet;
    filters?: Snippet;
  }
  let { title, help, filters }: Props = $props();
</script>

<div class="vhead">
  <div>
    <h1>{title}</h1>
    {#if help}<p class="help">{@render help()}</p>{/if}
  </div>
  {#if filters}
    <div class="filters">{@render filters()}</div>
  {/if}
</div>

<style>
  .filters { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  :global(body:not([data-state="ready"])) .filters { opacity: .45; pointer-events: none; }
  @media (max-width: 767px) {
    .filters { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); }
  }
</style>
