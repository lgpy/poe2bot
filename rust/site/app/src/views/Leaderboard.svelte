<script lang="ts">
  import ClassTag from '../components/ClassTag.svelte';
  import PlayerLink from '../components/PlayerLink.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { classIcon } from '../lib/classes';
  import { keyed } from '../lib/keys';
  import Avatar from '../ui/Avatar.svelte';
  import Code from '../ui/Code.svelte';
  import { classColor } from '../ui/colors';
  import DataTable from '../ui/DataTable.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
  import PageHeader from '../ui/PageHeader.svelte';

  const app = useApp();
  const data = $derived(app.data);
  const rows = $derived(data ? keyed(data.ladder, (r) => r.character) : []);
  const heads = [
    { key: 'rank', label: '#' },
    { key: 'discord', label: 'Discord' },
    { key: 'character', label: 'Character' },
    { key: 'class', label: 'Class' },
    { key: 'level', label: 'Level', end: true },
  ];

  const day = (ms: number) =>
    new Date(ms).toLocaleString(undefined, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
</script>

<section>
  <PageHeader title="Leaderboard">
    {#snippet help()}Use <Code>/account link</Code> to show your Discord name.{/snippet}
  </PageHeader>

  {#if !data}
    <ViewStatus loading="Loading the leaderboard" />
  {:else if !data.ladder.length}
    <EmptyState text="No characters on the ladder yet." />
  {:else}
    {#if data.ladderChangedAt !== null}
      <p class="changed">
        Last change <time datetime={new Date(data.ladderChangedAt).toISOString()}>{day(data.ladderChangedAt)}</time>
      </p>
    {/if}
    <div class="ltable">
      <DataTable {heads} minWidth={0}>
        {#each rows as { key, row }, i (key)}
          {@const color = classColor(row.cls)}
          <tr class={{ top: i < 3 }} style:--cc={color ?? 'var(--edge)'}>
            <td class="n">{i + 1}</td>
            <td>
              {#if row.discord}
                <span class="who">
                  <Avatar src={data.avatars.get(row.id) ?? null} name={row.discord} size={28} {color} decorative />
                  <b><PlayerLink id={row.id} name={row.discord} /></b>
                </span>
              {:else}
                <span class="unlinked">Not linked</span>
              {/if}
            </td>
            <td>{row.character}</td>
            <td><ClassTag cls={row.cls} text={row.asc || row.cls} icon={classIcon(data, row.cls)} /></td>
            <td class="end l">{row.level}</td>
          </tr>
        {/each}
      </DataTable>
    </div>
  {/if}
</section>

<style>
  .changed { margin: 0 0 var(--s-2); text-align: right; color: var(--faint); font-size: var(--t-xs); }
  .who { display: flex; align-items: center; gap: var(--s-3); min-width: 0; }
  .who b { font-weight: 600; }
  .who :global(a) { color: var(--fg); text-decoration: none; }
  .who :global(a:hover) { color: var(--gold-hi); text-decoration: underline; text-underline-offset: 3px; }
  .unlinked { color: var(--faint); font-style: italic; }
  /* Rank and level stay narrow; the rank sits on a cast bar in the class colour, like PlayerRow. */
  .ltable :global(td.n), .ltable :global(td.l) { width: 1%; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .ltable :global(td.n) {
    color: var(--muted); font: var(--t-md) var(--font-display); text-align: center; text-shadow: 0 1px 0 #000;
    background: linear-gradient(180deg, color-mix(in srgb, var(--cc) 70%, #fff), var(--cc) 35%, color-mix(in srgb, var(--cc) 55%, #000)) 0 0 / 3px 100% no-repeat, radial-gradient(ellipse 90% 120% at 0% 50%, color-mix(in srgb, var(--cc) 16%, transparent), transparent 75%);
  }
  .ltable :global(tr.top td.n) { color: var(--gold-hi); text-shadow: 0 1px 0 #000, 0 0 8px rgba(220, 194, 138, .45); }
  .ltable :global(td.l) { color: var(--gold-hi); font: var(--t-lg) var(--font-display); background: var(--metal-gold) 0 50% / 100% 1.2em; -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent; }
  @media (max-width: 767px) {
    /* All five columns fit a phone: long names wrap. */
    .ltable :global(:is(th, td)) { padding: 6px 5px; height: 52px; font-size: var(--t-xs); overflow-wrap: anywhere; }
    .ltable :global(th) { height: auto; }
    .ltable :global(td a) { display: inline-flex; align-items: center; min-height: 44px; }
    /* The name sits under the picture, so it gets the whole column. */
    .who { flex-direction: column; align-items: flex-start; gap: 0; }
  }
</style>
