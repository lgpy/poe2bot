<script lang="ts">
  import { onMount } from 'svelte';
  import { ApiError } from '../lib/api';
  import { useApp } from '../lib/app-state.svelte';
  import { onNewData } from '../lib/follow.svelte';
  import type { IconEntry } from '../lib/data';
  import { changeFarm, getFarms } from '../lib/farms';
  import Thumb from './Thumb.svelte';
  import ViewStatus from './ViewStatus.svelte';

  interface Props {
    /** Every farm there is to pick, with its icon. */
    mechanics: IconEntry[];
  }
  let { mechanics }: Props = $props();

  const app = useApp();
  let farms = $state.raw<string[] | null>(null);
  let busy = $state(false);
  let failed = $state('');
  let message = $state('');

  async function explain(error: unknown) {
    failed = error instanceof ApiError ? error.message : 'Something went wrong. Please try again.';
    // The sign-in has ended, so let the page say so.
    if (error instanceof ApiError && error.status === 401) await app.fetchMe();
  }

  async function load() {
    failed = '';
    try {
      farms = (await getFarms()).farms;
    } catch (error) {
      await explain(error);
    }
  }

  async function change(mechanic: string, box: HTMLInputElement) {
    const farming = box.checked;
    busy = true;
    failed = '';
    message = '';
    try {
      const answer = await changeFarm(mechanic, farming);
      farms = answer.farms;
      message = answer.note;
      app.changed();
    } catch (error) {
      // Not saved, so put the tick back.
      box.checked = !farming;
      await explain(error);
    } finally {
      busy = false;
    }
  }

  // New data means something changed, perhaps in Discord.
  onNewData(app, async () => {
    if (busy || !farms) return;
    const before = farms;
    const answer = await getFarms().catch(() => null);
    // A change made while waiting is newer than this answer.
    if (answer && !busy && farms === before) farms = answer.farms;
  });

  onMount(() => void load());
</script>

<h2>Farming</h2>
<p>Tick what you&rsquo;re farming now. Untick it when you stop.</p>
{#if failed}<div class="note bad" role="alert">{failed}</div>{/if}

{#if !farms}
  {#if failed}
    <button type="button" onclick={load}>Try again</button>
  {:else}
    <ViewStatus loading="Loading your farms" />
  {/if}
{:else}
  <div class="picks">
    {#each mechanics as mech (mech.name)}
      <label>
        <input type="checkbox" checked={farms.includes(mech.name)} disabled={busy} onchange={(e) => change(mech.name, e.currentTarget)} />
        <Thumb src={mech.icon} />
        <span>{mech.name}</span>
      </label>
    {/each}
  </div>
{/if}
<!-- Below the boxes, so saying so doesn't move them. -->
<div role="status">
  {#if message}<div class="said">{message}</div>{/if}
</div>

<style>
  h2 { margin: 0 0 4px; font: 700 17px var(--font-display); }
  p { margin: 0 0 10px; color: var(--muted); }
  .picks { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(210px, 100%), 1fr)); gap: 8px; }
  label { display: flex; align-items: center; gap: 10px; min-width: 0; min-height: 44px; padding: 6px 12px; background: var(--panel-2); border: 1px solid var(--line-2); border-radius: 8px; cursor: pointer; }
  label:has(input:checked) { border-color: var(--unique); background: color-mix(in srgb, var(--unique) 12%, var(--panel-2)); }
  label:has(input:disabled) { cursor: default; }
  input { accent-color: var(--unique); }
  label > :global(img), label > :global(.ph) { width: 28px; height: 28px; flex: none; object-fit: contain; }
  button { min-height: 36px; padding: 0 12px; background: var(--panel-2); border: 1px solid var(--line-2); border-radius: 8px; color: var(--fg); font: inherit; cursor: pointer; }
  .note { margin-bottom: 12px; padding: 8px 12px; border: 1px solid var(--bad); border-radius: 8px; }
  .said { margin-top: 10px; color: var(--muted); }
</style>
