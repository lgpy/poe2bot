<script lang="ts">
  import { plural } from '../lib/text';
  import ClassSigil from './ClassSigil.svelte';

  export interface ClassCount {
    name: string;
    icon: string | null;
    letter: string;
    count: number;
    // The ascendancies played, under the class name.
    sub: string;
  }

  interface Props {
    rows: ClassCount[];
    nobody: string[];
    unit: string;
    // Sets --cc, the class's colour.
    accent: (name: string) => string;
  }
  let { rows, nobody, unit, accent }: Props = $props();
  const max = $derived(Math.max(1, ...rows.map((r) => r.count)));
</script>

<!-- One column per class played, taller for more builds. -->
<div class="panel">
  <ul class="chart" role="list">
    {#each rows as row (row.name)}
      <li class={['col', accent(row.name)]}>
        <span class="val">{plural(row.count, unit)}</span>
        <span class="plot" aria-hidden="true">
          <span class="bar" style:height="{Math.max(5, (row.count / max) * 100)}%"></span>
        </span>
        <span class="who">
          <ClassSigil icon={row.icon} letter={row.letter} />
          <b>{row.name}</b>
          <span class="sub">{row.sub}</span>
        </span>
      </li>
    {/each}
  </ul>
  {#if nobody.length}
    <p class="nobody">Nobody yet: {nobody.join(', ')}</p>
  {/if}
</div>

<style>
  .panel { min-width: 0; padding: var(--s-4) var(--s-4) var(--s-2); background: var(--grain), var(--glass); border: 1px solid; border-color: #6e5434 #4e3a24 #3a2a18 #4e3a24; box-shadow: 0 0 0 1px #050403, var(--bevel); }
  .chart { display: grid; grid-template-columns: repeat(auto-fill, minmax(112px, 148px)); justify-content: start; gap: var(--s-5) var(--s-4); margin: 0; padding: 0; list-style: none; }
  .col { display: grid; justify-items: center; gap: var(--s-2); min-width: 0; text-align: center; }
  .val { color: var(--gold-hi); font: 400 var(--t-md) var(--font-display); letter-spacing: var(--track); font-variant-numeric: tabular-nums; text-shadow: 0 1px 0 #000; }
  /* The baseline is the graph's floor; the bar grows from it in the class colour. */
  .plot { display: flex; align-items: flex-end; justify-content: center; width: 100%; height: 120px; border-bottom: 1px solid #5a4329; box-shadow: 0 1px 0 rgba(236, 217, 166, .08); background: linear-gradient(180deg, transparent 65%, rgba(0, 0, 0, .35)); }
  .bar {
    width: min(56px, 72%); min-height: 5px;
    background: linear-gradient(180deg, color-mix(in srgb, var(--cc, var(--gold)) 55%, #fff), var(--cc, var(--gold)) 45%, color-mix(in srgb, var(--cc, var(--gold)) 55%, #000));
    border: 1px solid; border-color: color-mix(in srgb, var(--cc, var(--gold)) 65%, #fff) color-mix(in srgb, var(--cc, var(--gold)) 60%, #000) color-mix(in srgb, var(--cc, var(--gold)) 40%, #000);
    box-shadow: 0 0 0 1px #050403, 0 0 10px color-mix(in srgb, var(--cc, var(--gold)) 30%, transparent);
  }
  .who { display: grid; justify-items: center; gap: 2px; min-width: 0; }
  .who :global(.sigil) { width: 30px; height: 30px; margin-bottom: var(--s-1); }
  .who :global(.sigil img) { width: 25px; height: 25px; }
  .who b { color: color-mix(in srgb, var(--cc, var(--gold)) 50%, var(--fg)); font: 400 var(--t-sm) var(--font-display); letter-spacing: var(--track); text-shadow: 0 1px 0 #000; }
  .sub { color: var(--muted); font-size: var(--t-xs); overflow-wrap: anywhere; }
  .nobody { margin: var(--s-4) 0 0; padding: var(--s-3) 0 var(--s-2); border-top: 1px solid #2a1f14; box-shadow: inset 0 1px 0 rgba(236, 217, 166, .04); color: var(--faint); font-size: var(--t-sm); font-style: italic; }
  @media (max-width: 767px) {
    .panel { padding: var(--s-3) var(--s-3) var(--s-1); }
    .chart { grid-template-columns: repeat(auto-fill, minmax(92px, 1fr)); gap: var(--s-4) var(--s-3); }
    .plot { height: 90px; }
  }
</style>
