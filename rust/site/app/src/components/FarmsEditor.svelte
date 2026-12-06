<script lang="ts">
  import { onMount } from 'svelte';
  import { ApiError } from '../lib/api';
  import { useApp } from '../lib/app-state.svelte';
  import { onNewData } from '../lib/follow.svelte';
  import type { IconEntry } from '../lib/data';
  import { changeFarm, getFarms } from '../lib/farms';
  import Button from '../ui/Button.svelte';
  import ItemThumb from '../ui/ItemThumb.svelte';
  import Notice from '../ui/Notice.svelte';
  import SectionHeading from '../ui/SectionHeading.svelte';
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

<SectionHeading text="Farming" />
{#if failed}<div class="note"><Notice tone="danger" live>{failed}</Notice></div>{/if}

{#if !farms}
  {#if failed}
    <Button onclick={load}>Try again</Button>
  {:else}
    <ViewStatus loading="Loading your farms" />
  {/if}
{:else}
  <div class="picks">
    {#each mechanics as mech (mech.name)}
      <label>
        <input type="checkbox" checked={farms.includes(mech.name)} disabled={busy} onchange={(e) => change(mech.name, e.currentTarget)} />
        <ItemThumb src={mech.icon} size="sm" />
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
  .picks { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(210px, 100%), 1fr)); gap: var(--s-2); }
  /* Glass tiles like the ui CheckboxTile; a ticked one gets a gold edge and a glow. */
  label { display: flex; align-items: center; gap: var(--s-3); min-width: 0; min-height: 44px; padding: var(--s-1) var(--s-3); background: var(--grain), var(--glass); border: 1px solid; border-color: #6e5434 #4e3a24 #3a2a18 #4e3a24; box-shadow: 0 0 0 1px #050403, var(--bevel); color: var(--muted); font: var(--t-md) var(--font-display); letter-spacing: var(--track); cursor: pointer; }
  label:hover { color: var(--parchment); }
  label:has(input:checked) { border-color: var(--gold-hi) var(--gold) #8a6a3e var(--gold); background: radial-gradient(ellipse 60% 120% at 0% 50%, rgba(220, 194, 138, .1), transparent 70%), var(--grain), var(--glass); color: var(--gold-hi); }
  label:has(input:disabled) { cursor: default; }
  input { accent-color: var(--gold); }
  .note { margin-bottom: var(--s-3); }
  .said { margin-top: var(--s-2); color: var(--muted); font-size: var(--t-sm); font-style: italic; }
</style>
