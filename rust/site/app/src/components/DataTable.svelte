<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    heads: string[];
    /** The width below which the table scrolls sideways inside its box. */
    kind: 'btable' | 'ptable';
    /** The body rows, as <tr> elements. */
    children: Snippet;
  }
  let { heads, kind, children }: Props = $props();
</script>

<div class={['tbox', kind]}>
  <table>
    <thead>
      <tr>{#each heads as head (head)}<th scope="col">{head}</th>{/each}</tr>
    </thead>
    <tbody>{@render children()}</tbody>
  </table>
</div>

<style>
  .tbox { position: relative; border: 1px solid var(--line); border-radius: 10px; overflow-x: auto; }
  table { width: 100%; border-collapse: collapse; }
  th, .tbox :global(td) { text-align: left; padding: 10px 14px; border-bottom: 1px solid var(--raised); vertical-align: middle; }
  thead th { padding-block: 9px; color: var(--faint); font-size: 12px; font-weight: 500; border-bottom-color: var(--line); }
  tbody :global(tr:last-child td) { border-bottom: 0; }
  tbody :global(tr:hover) { background: var(--panel); }
  .tbox :global(.strong) { font-weight: 600; }
  .btable table { min-width: 620px; }
  @media (max-width: 767px) {
    th, .tbox :global(td) { padding-inline: 12px; }
    .btable :global(td a) { display: inline-flex; align-items: center; min-height: 44px; min-width: 44px; }
    .btable :global(td) { padding-block: 4px; height: 52px; }
  }
</style>
