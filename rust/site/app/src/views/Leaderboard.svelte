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
      <DataTable {heads} minWidth={0} stack>
        {#each rows as { key, row }, i (key)}
          {@const color = classColor(row.cls)}
          <tr class={{ top: i < 3 }}>
            <td class="n lead">{i + 1}</td>
            <td class="title">
              {#if row.discord}
                <span class="who">
                  <Avatar src={data.avatars.get(row.id) ?? null} name={row.discord} size={28} {color} decorative />
                  <b><PlayerLink id={row.id} name={row.discord} /></b>
                </span>
              {:else}
                <span class="who"><span class="nopic" aria-hidden="true"></span><span class="unlinked">Not linked</span></span>
              {/if}
            </td>
            <td class="sub">{row.character}</td>
            <td class="sub"><ClassTag cls={row.cls} text={row.asc || row.cls} icon={classIcon(data, row.cls)} /></td>
            <td class="end l trail"><span>{row.level}</span></td>
          </tr>
        {/each}
      </DataTable>
    </div>
  {/if}
</section>

<style>
  .changed { margin: 0 auto var(--s-2); text-align: right; color: var(--faint); font-size: var(--t-xs); }
  .who { display: flex; align-items: center; gap: var(--s-3); min-width: 0; }
  .who b { font-weight: 600; }
  .who :global(a) { color: var(--fg); text-decoration: none; }
  .who :global(a:hover) { color: var(--gold-hi); text-decoration: underline; text-underline-offset: 3px; }
  .unlinked { color: var(--faint); font-style: italic; }
  /* Rank and level stay narrow. */
  .ltable :global(td.n), .ltable :global(td.l) { width: 1%; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .ltable :global(td.n) {
    color: var(--muted); font: var(--t-md) var(--font-display); text-align: center; text-shadow: 0 1px 0 #000;
  }
  .ltable :global(tr.top td.n) { color: var(--gold-hi); text-shadow: 0 1px 0 #000, 0 0 8px rgba(220, 194, 138, .45); }
  .ltable :global(td.l) { font: var(--t-lg) var(--font-display); }
  .ltable :global(td.l span) { color: var(--gold-hi); background: var(--metal-gold-text) 0 50% / 100% 1.2em; -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent; }
  /* The level sits near the name: the table stops growing on a wide screen. */
  .changed, .ltable { max-width: 1120px; margin-inline: auto; }
  /* The top three: a faint gold wash, gold names, and larger figures on a taller row. */
  .ltable :global(tr.top td:not(.n)) { background: linear-gradient(180deg, rgba(220, 194, 138, .075), rgba(220, 194, 138, .03)); }
  .ltable :global(tr.top .who a) { color: var(--gold-hi); }
  @media (min-width: 768px) {
    .ltable :global(tr.top td) { padding-block: 14px; }
    .ltable :global(tr.top td.n) { font-size: var(--t-xl); }
    .ltable :global(tr.top .who b) { font-size: 17px; }
    .ltable :global(tr.top td.l) { font-size: 24px; }
  }
  .nopic { display: none; }
  @media (max-width: 767px) {
    .ltable :global(td.n), .ltable :global(td.l) { width: auto; }
    .ltable :global(tr.top td:not(.n)) { background: none; }
    .ltable :global(tr.top) { background: linear-gradient(180deg, rgba(220, 194, 138, .075), rgba(220, 194, 138, .03)); }
    .ltable :global(td.l) { font-size: var(--t-xl); }
    .ltable :global(.ui-av) { --size: 40px !important; }
    /* A row without a Discord name keeps the picture's place, as an empty well. */
    .nopic { display: block; width: 40px; height: 40px; background: var(--well); border: 1px solid #3a2a18; box-shadow: var(--bevel-sunk); }
  }
</style>
