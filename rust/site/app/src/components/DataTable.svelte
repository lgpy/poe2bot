<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    heads: string[];
    /** Each kind has its own minimum width and phone layout. */
    kind: 'btable' | 'ptable' | 'ntable' | 'ftable' | 'ltable';
    /** The table has a heading row per slot instead of a Slot column. */
    grouped?: boolean;
    /** The body rows, as <tr> elements. */
    children: Snippet;
  }
  let { heads, kind, grouped = false, children }: Props = $props();
</script>

<div class={['tbox', kind, grouped && 'grouped']}>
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

  /* Leaderboard: rank and level stay narrow. */
  .ltable :global(td.n), .ltable :global(td.l) { width: 1%; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .ltable :global(td.l), .ltable thead th:last-child { text-align: right; }

  /* Found uniques: the full list. */
  .ftable :global(.cell) { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .ftable :global(.cell img), .ftable :global(.cell .ph) { width: 32px; height: 32px; flex: none; object-fit: contain; }
  .ftable :global(time) { color: var(--muted); font-variant-numeric: tabular-nums; white-space: nowrap; }

  /* Nice to have: the whole row opens the item; the name is the keyboard button. */
  .ntable table { min-width: 520px; }
  .ntable tbody :global(tr) { cursor: pointer; }
  .ntable :global(td) { padding-block: 8px; }
  .ntable :global(.cell) { display: flex; align-items: center; gap: 12px; min-width: 0; }
  .ntable :global(.cell img) { width: 32px; height: 32px; flex: none; object-fit: contain; }
  .ntable :global(.rowopen) { padding: 4px 0; background: none; border: 0; color: var(--unique); font: inherit; font-weight: 500; text-align: left; cursor: pointer; }

  .ntable tbody :global(tr.slotrow) { cursor: default; background: var(--panel); }
  .ntable :global(tr.slotrow th) { text-align: left; padding: 7px 14px; border-bottom: 1px solid var(--raised); color: var(--muted); font-size: 12px; font-weight: 600; letter-spacing: .06em; text-transform: uppercase; }

  @media (max-width: 767px) {
    th, .tbox :global(td) { padding-inline: 12px; }
    .btable :global(td a), .ftable :global(td a) { display: inline-flex; align-items: center; min-height: 44px; min-width: 44px; }
    .ftable :global(td) { padding: 4px 8px; height: 52px; }
    .ftable th { padding-inline: 8px; }
    .ftable :global(time) { white-space: normal; font-size: 12px; }
    .btable :global(td) { padding-block: 4px; height: 52px; }

    /* All five columns fit a phone: long names wrap. */
    .ltable th, .ltable :global(td) { padding: 6px 5px; height: 52px; font-size: 12px; overflow-wrap: anywhere; }
    .ltable thead th { height: auto; }
    .ltable thead th:last-child { white-space: nowrap; }
    .ltable :global(td a) { display: inline-flex; align-items: center; min-height: 44px; }

    /* Rows become tappable: picture, name, then "slot . wanted by", and a chevron. */
    .ntable table, .ntable tbody { display: block; min-width: 0; }
    .ntable thead { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); }
    .ntable tbody :global(tr) { display: grid; grid-template-columns: 32px auto minmax(0, 1fr) 16px; grid-template-rows: auto auto; column-gap: 12px; align-content: center; min-height: 58px; padding: 8px 12px; border-bottom: 1px solid var(--raised); }
    .ntable tbody :global(tr:last-child) { border-bottom: 0; }
    .ntable tbody :global(td) { display: block; padding: 0; border: 0; min-width: 0; }
    .ntable tbody :global(td.u), .ntable :global(.u .cell) { display: contents; }
    .ntable :global(.u img), .ntable :global(.u .ph) { grid-column: 1; grid-row: 1 / 3; align-self: center; }
    .ntable :global(.rowopen) { grid-column: 2 / 4; grid-row: 1; padding: 0; }
    .ntable tbody :global(td.s) { grid-column: 2; grid-row: 2; color: var(--muted); font-size: 12px; white-space: nowrap; }
    .ntable tbody :global(td.w) { grid-column: 3; grid-row: 2; margin-left: -8px; color: var(--muted); font-size: 12px; overflow-wrap: anywhere; }
    .ntable tbody :global(td.w)::before { content: "\00B7  "; white-space: pre; }
    .ntable tbody :global(tr)::after { content: "\203A"; grid-column: 4; grid-row: 1 / 3; align-self: center; color: var(--faint); font-size: 22px; line-height: 1; }
    .ntable :global(td a) { pointer-events: none; }

    .ntable tbody :global(tr.slotrow) { display: block; min-height: 0; padding: 0; }
    .ntable tbody :global(tr.slotrow)::after { content: none; }
    .ntable :global(tr.slotrow th) { display: block; padding: 8px 12px; border: 0; }
    .grouped tbody :global(td.w) { grid-column: 2 / 4; margin-left: 0; }
    .grouped tbody :global(td.w)::before { content: none; }
  }
</style>
