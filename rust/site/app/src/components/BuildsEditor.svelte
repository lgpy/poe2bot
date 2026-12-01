<script lang="ts">
  import { onMount } from 'svelte';
  import { ApiError } from '../lib/api';
  import { useApp } from '../lib/app-state.svelte';
  import { onNewData } from '../lib/follow.svelte';
  import { changeBuilds, getBuilds, type BuildChange, type BuildsAnswer, type MyBuild } from '../lib/builds';
  import { ascLabel, ccClass, classIcon } from '../lib/classes';
  import type { LeagueData } from '../lib/data';
  import { currentBuild } from '../lib/players';
  import BuildLink from './BuildLink.svelte';
  import ViewStatus from './ViewStatus.svelte';

  interface Props {
    data: LeagueData;
    /** How many builds there are, once they have loaded. */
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
  /** The build whose build-enabling uniques are being ticked, and what's ticked. */
  let picking = $state<number | null>(null);
  let ticked = $state<string[]>([]);
  let removing = $state<number | null>(null);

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

  function pick(build: MyBuild) {
    picking = build.key;
    ticked = build.uniques.filter((u) => u.core).map((u) => u.name);
    removing = null;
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
      picking = null;
      removing = null;
      const added = answer.items.find((b) => b.key === answer.added);
      if (added?.uniques.length) pick(added);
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

  const count = (n: number) => `${n} ${n === 1 ? 'unique' : 'uniques'}`;

  onMount(() => void load());
</script>

<!-- The page's security policy stops forms being sent; this one is only handled here. -->
<form class="add" onsubmit={add}>
  <input class="link" type="text" aria-label="Build link or code" placeholder="Paste a pobb.in, poe.ninja or pastebin link, or a PoB code" autocomplete="off" bind:value={link} />
  <input class="name" type="text" aria-label="Build name" placeholder="Name (optional)" autocomplete="off" maxlength="100" bind:value={name} />
  <button type="submit" class="main" disabled={busy || !link.trim()}>Add build</button>
</form>

<div role="status">
  {#if message}<div class="note">{message}</div>{/if}
</div>
{#if failed}<div class="note bad" role="alert">{failed}</div>{/if}

{#if !items}
  {#if failed}
    <button type="button" onclick={load}>Try again</button>
  {:else}
    <ViewStatus loading="Loading your builds" />
  {/if}
{:else}
  <ul>
    {#each items as build (build.key)}
      {@const b = build.entry}
      {@const icon = classIcon(data, b.cls)}
      <li class={ccClass(b.cls)}>
        <div class="line">
          {#if icon}<img src={icon} alt="" />{/if}
          <div class="what">
            <b>{b.name}</b>
            <small><span class="asc">{ascLabel(b)}</span>, {count(build.uniques.length)}</small>
          </div>
          {#if b.link}<BuildLink build={b} />{/if}
          {#if b.playing}
            <span class="now">Playing now</span>
          {:else}
            {#if b === current}<small>Newest, so it counts for now</small>{/if}
            <button type="button" disabled={busy} aria-label={`Set ${b.name} as playing`} onclick={() => change({ action: 'playing', id: build.key })}>Set as playing</button>
          {/if}
          {#if build.uniques.length}
            <button type="button" aria-label={`Edit build-enabling uniques for ${b.name}`} aria-expanded={picking === build.key} onclick={() => (picking === build.key ? (picking = null) : pick(build))}>Build-enabling</button>
          {/if}
          <button type="button" class="remove" aria-label={`Remove ${b.name}`} onclick={() => { removing = build.key; picking = null; }}>Remove</button>
        </div>
        {#if picking === build.key}
          <fieldset>
            <legend>Tick the uniques {b.name} needs to work (optional)</legend>
            {#each build.uniques as unique (unique.name)}
              <label><input type="checkbox" value={unique.name} bind:group={ticked} /> {unique.name}</label>
            {/each}
            <div class="row">
              <button type="button" class="main" disabled={busy} onclick={() => change({ action: 'core', id: build.key, names: [...ticked] })}>Save</button>
              <button type="button" onclick={() => (picking = null)}>Cancel</button>
            </div>
          </fieldset>
        {:else if removing === build.key}
          <div class="row confirm" role="group" aria-label={`Confirm removing ${b.name}`}>
            <span>Remove {b.name}? Its uniques leave your wishlist unless another build wants them.</span>
            <button type="button" onclick={() => (removing = null)}>Keep it</button>
            <button type="button" class="remove" disabled={busy} onclick={() => change({ action: 'remove', id: build.key })}>Remove build</button>
          </div>
        {/if}
      </li>
    {:else}
      <li class="none">You have no builds yet.</li>
    {/each}
  </ul>
{/if}

<style>
  .add { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 12px; }
  input[type="text"] { min-width: 0; height: 36px; padding: 0 12px; background: var(--panel-2); border: 1px solid var(--line-2); border-radius: 8px; color: var(--fg); font: inherit; }
  .link { flex: 1 1 300px; }
  .name { flex: 0 1 180px; }
  button { min-height: 36px; padding: 0 12px; background: var(--panel-2); border: 1px solid var(--line-2); border-radius: 8px; color: var(--fg); font: inherit; white-space: nowrap; cursor: pointer; }
  button:disabled { opacity: .5; cursor: default; }
  button.main { background: var(--unique); border-color: var(--unique); color: #161008; font-weight: 700; }
  button.remove { color: var(--bad); }
  .note { margin-bottom: 12px; padding: 8px 12px; border: 1px solid var(--ok); border-radius: 8px; }
  .note.bad { border-color: var(--bad); }
  ul { margin: 0; padding: 0; list-style: none; overflow: hidden; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  li { padding: 10px 12px; border-left: 3px solid var(--cc, var(--line-2)); }
  li + li { border-top: 1px solid var(--line); }
  .line, .row { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
  .line img { width: 28px; height: 28px; object-fit: contain; }
  .what { flex: 1 1 180px; min-width: 0; overflow-wrap: anywhere; }
  .what b { display: block; }
  small { color: var(--muted); }
  .asc { color: var(--cc, var(--muted)); }
  .now { display: inline-flex; align-items: center; min-height: 36px; padding: 0 12px; border: 1px solid var(--cc, var(--ok)); border-radius: 8px; background: color-mix(in srgb, var(--cc, var(--ok)) 18%, transparent); font-weight: 700; white-space: nowrap; }
  .now::before { content: "\2713"; margin-right: 6px; }
  fieldset { display: flex; flex-wrap: wrap; gap: 8px 16px; margin: 10px 0 0; padding: 10px 12px; border: 1px solid var(--line-2); border-radius: 8px; }
  legend { padding: 0 4px; color: var(--muted); }
  label { display: inline-flex; align-items: center; gap: 6px; }
  fieldset .row { flex-basis: 100%; }
  .confirm { margin-top: 10px; }
  .none { text-align: center; color: var(--muted); }
  @media (max-width: 767px) {
    input[type="text"] { height: 46px; font-size: 16px; }
    .link, .name { flex: 1 0 100%; }
    button { min-height: 44px; }
    .add button, .line > button, .row button { flex: 1; }
    label { min-height: 44px; }
  }
</style>
