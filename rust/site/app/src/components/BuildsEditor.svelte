<script lang="ts">
  import { onMount } from 'svelte';
  import { ApiError } from '../lib/api';
  import { useApp } from '../lib/app-state.svelte';
  import { onNewData } from '../lib/follow.svelte';
  import { changeBuilds, getBuilds, type BuildChange, type BuildsAnswer, type MyBuild } from '../lib/builds';
  import { ascLabel, classIcon } from '../lib/classes';
  import type { LeagueData } from '../lib/data';
  import { currentBuild } from '../lib/players';
  import BuildRow from '../ui/BuildRow.svelte';
  import Button from '../ui/Button.svelte';
  import { classColor } from '../ui/colors';
  import EmptyState from '../ui/EmptyState.svelte';
  import Notice from '../ui/Notice.svelte';
  import TextField from '../ui/TextField.svelte';
  import ViewStatus from './ViewStatus.svelte';

  interface Props {
    data: LeagueData;
    // How many builds there are, once they have loaded.
    oncount: (count: number) => void;
  }
  let { data, oncount }: Props = $props();

  const app = useApp();
  let items = $state.raw<MyBuild[] | null>(null);
  let busy = $state(false);
  let failed = $state('');
  let message = $state('');
  let link = $state('');
  let name = $state('');
  // A build just added, whose build-enabling uniques get picked at once.
  let added = $state<number | null>(null);

  // The one that sets their colour: their pick, else their newest.
  const current = $derived(currentBuild((items ?? []).map((b) => b.entry)));

  function show(answer: BuildsAnswer) {
    items = answer.items;
    oncount(answer.items.length);
  }

  async function explain(error: unknown) {
    failed = error instanceof ApiError ? error.message : 'Something went wrong. Please try again.';
    // The sign-in has ended, so let the page say so.
    if (error instanceof ApiError && error.status === 401) await app.fetchMe();
  }

  async function load() {
    failed = '';
    try {
      show(await getBuilds());
    } catch (error) {
      await explain(error);
    }
  }

  async function change(what: BuildChange): Promise<boolean> {
    if (busy) return false;
    busy = true;
    failed = '';
    message = '';
    try {
      const answer = await changeBuilds(what);
      show(answer);
      message = answer.note;
      app.changed();
      added = answer.added ?? null;
      return true;
    } catch (error) {
      await explain(error);
      // The builds may have changed in Discord, so show them as they are now.
      if (error instanceof ApiError && error.status === 409 && what.action !== 'add') await getBuilds().then(show, () => {});
      return false;
    } finally {
      busy = false;
    }
  }

  async function add(event: SubmitEvent) {
    event.preventDefault();
    if (link.trim() && (await change({ action: 'add', link: link.trim(), name: name.trim() }))) {
      link = '';
      name = '';
    }
  }

  // New data means something changed, perhaps in Discord.
  onNewData(app, async () => {
    if (busy || !items) return;
    const before = items;
    const answer = await getBuilds().catch(() => null);
    // A change made while waiting is newer than this answer.
    if (answer && !busy && items === before) show(answer);
  });

  onMount(() => void load());
</script>

<!-- The page's security policy stops forms being sent; this one is only handled here. -->
<form class="add" onsubmit={add}>
  <span class="link"><TextField label="Build link or code" hideLabel placeholder="Paste a pobb.in, poe.ninja or pastebin link, or a PoB code" value={link} onchange={(v) => (link = v)} /></span>
  <span class="name"><TextField label="Build name" hideLabel placeholder="Name (optional)" value={name} onchange={(v) => (name = v)} /></span>
  <Button variant="primary" type="submit" disabled={busy || !link.trim()}>Add build</Button>
</form>

<div role="status">
  {#if message}<div class="note"><Notice>{message}</Notice></div>{/if}
</div>
{#if failed}<div class="note"><Notice tone="danger" live>{failed}</Notice></div>{/if}

{#if !items}
  {#if failed}
    <Button onclick={load}>Try again</Button>
  {:else}
    <ViewStatus loading="Loading your builds" />
  {/if}
{:else}
  <ul class="builds" role="list">
    {#each items as build (build.key)}
      {@const b = build.entry}
      <li>
        <BuildRow
          name={b.name}
          ascendancy={ascLabel(b)}
          uniqueCount={build.uniques.length}
          classIcon={classIcon(data, b.cls)}
          color={classColor(b.cls)}
          link={b.link ?? undefined}
          playing={b.playing}
          implicitCurrent={b === current}
          uniques={build.uniques.map((u) => ({ value: u.name, label: u.name }))}
          needed={build.uniques.filter((u) => u.core).map((u) => u.name)}
          {busy}
          startPicking={build.key === added}
          onsetplaying={() => change({ action: 'playing', id: build.key })}
          onsaveneeded={(names) => change({ action: 'core', id: build.key, names })}
          onremove={() => change({ action: 'remove', id: build.key })}
        />
      </li>
    {:else}
      <li><EmptyState text="You have no builds yet." /></li>
    {/each}
  </ul>
{/if}

<style>
  .add { display: flex; flex-wrap: wrap; gap: var(--s-2); margin-bottom: var(--s-3); }
  .add > span { display: flex; min-width: 0; }
  .add > span :global(.ui-field) { flex: 1; }
  .link { flex: 1 1 300px; }
  .name { flex: 0 1 200px; }
  .note { margin-bottom: var(--s-3); }
  .builds { display: grid; gap: var(--s-2); margin: 0; padding: 0; list-style: none; }
  @media (max-width: 767px) {
    .link, .name { flex: 1 0 100%; }
    .add :global([data-ui="button"]) { flex: 1; }
  }
</style>
