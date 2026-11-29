<script lang="ts">
  import DataTable from '../components/DataTable.svelte';
  import PlayerAvatar from '../components/PlayerAvatar.svelte';
  import PlayerLink from '../components/PlayerLink.svelte';
  import Thumb from '../components/Thumb.svelte';
  import ViewHead from '../components/ViewHead.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { ccClass, classIcon } from '../lib/classes';
  import { keyed } from '../lib/keys';

  const app = useApp();
  const data = $derived(app.data);
  const rows = $derived(data ? keyed(data.ladder, (r) => r.character) : []);

  const day = (ms: number) =>
    new Date(ms).toLocaleString(undefined, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
</script>

<section>
  <ViewHead title="Leaderboard">
    {#snippet help()}
      Use <code>/account link</code> to show your Discord name.
    {/snippet}
  </ViewHead>

  {#if !data}
    <ViewStatus loading="Loading the leaderboard" />
  {:else if !data.ladder.length}
    <div class="empty">No characters on the ladder yet.</div>
  {:else}
    {#if data.ladderChangedAt !== null}
      <p class="changed">
        Last change <time datetime={new Date(data.ladderChangedAt).toISOString()}>{day(data.ladderChangedAt)}</time>
      </p>
    {/if}
    <DataTable kind="ltable" heads={['#', 'Discord', 'Character', 'Class', 'Level']}>
      {#each rows as { key, row }, i (key)}
        {@const icon = classIcon(data, row.cls)}
        <tr class={ccClass(row.cls)}>
          <td class="n">{i + 1}</td>
          <td>
            {#if row.discord}
              <span class="who">
                <PlayerAvatar src={data.avatars.get(row.id)} />
                <span class="strong"><PlayerLink id={row.id} name={row.discord} /></span>
              </span>
            {:else}
              <span class="unlinked">Not linked</span>
            {/if}
          </td>
          <td>{row.character}</td>
          <td>
            <span class="cls">
              {#if icon}<Thumb src={icon} lazy={false} />{/if}
              <span class="asc">{row.asc || row.cls}</span>
            </span>
          </td>
          <td class="l">{row.level}</td>
        </tr>
      {/each}
    </DataTable>
  {/if}
</section>

<style>
  .who, .cls { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .unlinked { color: var(--faint); }
  .changed { margin: 0 0 6px; text-align: right; color: var(--faint); font-size: 12px; }
  .cls > :global(img) { width: 18px; height: 18px; flex: none; object-fit: contain; }
  .asc { color: var(--cc, var(--muted)); }
  /* The class sits in a badge tinted with its colour. */
  .cls { display: inline-flex; gap: 6px; padding: 2px 9px; border-radius: 6px; border: 1px solid color-mix(in srgb, var(--cc, var(--muted)) 40%, transparent); background: color-mix(in srgb, var(--cc, var(--muted)) 15%, transparent); }
  /* A ring in the class colour round a linked player's picture. */
  .who :global(.avatar) { box-shadow: 0 0 0 2px var(--cc, var(--line-2)); }
  .who { padding-left: 2px; }
  /* A stripe in the class colour, fading across the rank. */
  /* It stays in the first cell: some browsers repeat a gradient set on the whole row. */
  section :global(tr[class*="cc-"] > td:first-child) {
    background: linear-gradient(to right, color-mix(in srgb, var(--cc) 34%, transparent), transparent);
    box-shadow: inset 3px 0 0 var(--cc);
  }
  @media (max-width: 767px) {
    .cls { gap: 5px; padding: 2px 5px; }
    /* The name sits under the picture, so it gets the whole column. */
    .who { flex-direction: column; align-items: flex-start; gap: 0; }
    /* Class names break between words only. */
    .asc { overflow-wrap: normal; }
    /* The class name alone says it where room is tight. */
    .cls > :global(img) { display: none; }
  }
</style>
