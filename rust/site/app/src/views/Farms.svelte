<script lang="ts">
  import MeterPanel from '../components/MeterPanel.svelte';
  import MeterRow from '../components/MeterRow.svelte';
  import PlayerLink from '../components/PlayerLink.svelte';
  import Thumb from '../components/Thumb.svelte';
  import ViewHead from '../components/ViewHead.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { nameOf } from '../lib/data';
  import { mechClass } from '../lib/text';

  const app = useApp();

  // Most farmed first; ties keep the bot's order.
  const rows = $derived.by(() => {
    const data = app.data;
    if (!data) return [];
    return data.mechanics
      .map((mech) => ({
        ...mech,
        who: [...new Set(data.farms.get(mech.name))]
          .map((id) => ({ id, name: nameOf(data, id) }))
          .sort((a, b) => a.name.localeCompare(b.name)),
      }))
      .sort((a, b) => b.who.length - a.who.length);
  });
  const used = $derived(rows.filter((r) => r.who.length));
  const nobody = $derived(rows.filter((r) => !r.who.length).map((r) => r.name));
  const max = $derived(Math.max(1, ...used.map((r) => r.who.length)));
</script>

<section>
  <ViewHead title="Farms">
    {#snippet help()}What the league is farming. Pick yours with <code>/farming</code> in Discord.{/snippet}
  </ViewHead>

  <h2 class="sec">Players per mechanic</h2>

  {#if !app.data}
    <ViewStatus loading="Loading farms" />
  {:else if !rows.length}
    <div class="empty">No mechanics listed.</div>
  {:else}
    <MeterPanel {nobody}>
      {#each used as row (row.name)}
        <MeterRow name={row.name} count={row.who.length} {max} unit="player" accent={mechClass(row.name)}>
          {#snippet icon()}<Thumb src={row.icon} />{/snippet}
          {#snippet sub()}{#each row.who as w, i (w.id)}{i ? ', ' : ''}<PlayerLink id={w.id} name={w.name} />{/each}{/snippet}
        </MeterRow>
      {/each}
    </MeterPanel>
  {/if}
</section>

<style>
  /* One colour per mechanic: the bar, the name, the count and the icon's glow. */
  section :global(.m-abyss) { --cc: #6fbf5a; }
  section :global(.m-ritual) { --cc: #e0503c; }
  section :global(.m-expedition) { --cc: #4f8fd9; }
  section :global(.m-breach) { --cc: #9b6ad8; }
  section :global(.m-delirium) { --cc: #d8dbe0; }
  section :global(.m-trial-of-the-sekhemas) { --cc: #d9a95a; }
  section :global(.m-trial-of-chaos) { --cc: #c23a6b; }
  section :global(.m-vaal-temple) { --cc: #9e2b25; }
  section :global([class*=" m-"] > img) { filter: drop-shadow(0 0 8px color-mix(in srgb, var(--cc) 55%, transparent)); }
  section :global([class*=" m-"] > .mcount) { color: color-mix(in srgb, var(--cc) 70%, var(--fg)); }
</style>
