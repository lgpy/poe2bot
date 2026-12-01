<script lang="ts">
  import { onMount } from 'svelte';
  import { ApiError } from '../lib/api';
  import { useApp } from '../lib/app-state.svelte';
  import { onNewData } from '../lib/follow.svelte';
  import { waitForPictures } from '../lib/pictures';
  import type { LeagueData, Showcased } from '../lib/data';
  import { changeShowcase, getShowcase, previewItem, type Mine, type ShowcaseAnswer, type ShowcaseChange } from '../lib/showcase';
  import SegmentSwitch from './SegmentSwitch.svelte';
  import ShowcaseCard from './ShowcaseCard.svelte';
  import ViewStatus from './ViewStatus.svelte';

  interface Props {
    data: LeagueData;
    /** How many items are showcased, once they have loaded. */
    oncount: (count: number) => void;
  }
  let { data, oncount }: Props = $props();

  const app = useApp();
  let items = $state.raw<Mine[] | null>(null);
  let busy = $state(false);
  let failed = $state('');
  let message = $state('');

  let text = $state('');
  let note = $state('');
  let source = $state('crafted');
  /** Once the player picks, a new preview doesn't guess over it. */
  let picked = $state(false);
  let post = $state(true);
  let preview = $state.raw<Showcased | null>(null);
  let unreadable = $state('');
  const sources = [
    { value: 'crafted', label: 'Crafted' },
    { value: 'dropped', label: 'Dropped' },
  ];

  /** The item whose note is being edited, or that is about to be removed. */
  let editing = $state<number | null>(null);
  let draft = $state('');
  let removing = $state<number | null>(null);

  function show(answer: ShowcaseAnswer) {
    items = answer.items;
    oncount(answer.items.length);
  }

  async function explain(error: unknown) {
    failed = error instanceof ApiError ? error.message : 'Something went wrong. Please try again.';
    // The sign-in has ended, so let the page say so.
    if (error instanceof ApiError && error.status === 401) await app.fetchMe();
  }

  async function loadMine() {
    failed = '';
    try {
      show(await getShowcase());
    } catch (error) {
      await explain(error);
    }
  }

  async function change(what: ShowcaseChange): Promise<boolean> {
    if (busy) return false;
    busy = true;
    failed = '';
    message = '';
    try {
      const answer = await changeShowcase(what);
      if (what.action === 'add') pictures.reset();
      show(answer);
      message = answer.note;
      app.changed();
      editing = null;
      removing = null;
      return true;
    } catch (error) {
      await explain(error);
      return false;
    } finally {
      busy = false;
    }
  }

  let waiting: ReturnType<typeof setTimeout> | undefined;
  function paste(value: string) {
    text = value;
    clearTimeout(waiting);
    preview = null;
    unreadable = '';
    if (!value.trim()) {
      picked = false;
      return;
    }
    waiting = setTimeout(async () => {
      try {
        const item = await previewItem(value);
        // An older answer mustn't replace what's in the box now.
        if (value !== text) return;
        preview = item;
        if (!picked && item.source !== 'found') source = item.source;
      } catch (error) {
        if (value !== text) return;
        if (error instanceof ApiError && error.status === 409) unreadable = error.message;
        else await explain(error);
      }
    }, 400);
  }

  function clear() {
    paste('');
    note = '';
  }

  async function add() {
    if (preview && (await change({ action: 'add', text, note, source, post }))) clear();
  }

  const pictures = waitForPictures();
  // Runs again each time the list changes, including after each ask.
  $effect(() =>
    pictures.next(!!items?.some((m) => !m.entry.img), async () => {
      const before = items;
      const answer = await getShowcase().catch(() => null);
      // A change made while waiting is newer than this answer.
      if (items !== before) return;
      if (answer) show(answer);
      else items = before && [...before];
    }),
  );

  // New data means something changed, perhaps in Discord.
  onNewData(app, async () => {
    if (busy || !items) return;
    const before = items;
    const answer = await getShowcase().catch(() => null);
    // A change made while waiting is newer than this answer.
    if (answer && !busy && items === before) show(answer);
  });

  onMount(() => {
    void loadMine();
    return () => clearTimeout(waiting);
  });
</script>

<div role="status">
  {#if message}<div class="msg">{message}</div>{/if}
</div>
{#if failed}<div class="msg bad" role="alert">{failed}</div>{/if}

<h2>Add an item</h2>
<div class="adding">
  <div class="fields">
    <textarea
      aria-label="Item text"
      placeholder="Hover the item in game, press Ctrl+C, then paste it here"
      rows="10"
      maxlength="4000"
      value={text}
      oninput={(e) => paste(e.currentTarget.value)}
    ></textarea>
    {#if unreadable}<div class="msg bad" role="alert">{unreadable}</div>{/if}
    <input type="text" aria-label="Note" placeholder="Add a note (optional)" maxlength="200" bind:value={note} />
    <SegmentSwitch label="How you got it" items={sources} value={source} onchange={(v) => { if (v) { source = v; picked = true; } }} />
    <label><input type="checkbox" bind:checked={post} /> Also post it in #showcase</label>
    <div class="row">
      <button type="button" class="main" disabled={busy || !preview} onclick={add}>Add to showcase</button>
      <button type="button" disabled={busy || !text} onclick={clear}>Clear</button>
    </div>
  </div>
  {#if preview}
    <div aria-label="Preview" role="group"><ShowcaseCard {data} entry={{ ...preview, source: source === 'dropped' ? 'dropped' : 'crafted', note: note.trim() }} /></div>
  {/if}
</div>

<h2>My items</h2>
{#if !items}
  {#if failed}
    <button type="button" onclick={loadMine}>Try again</button>
  {:else}
    <ViewStatus loading="Loading your showcase" />
  {/if}
{:else}
  <div class="sgrid">
    {#each items as { key, entry } (key)}
      <div class="mine">
        <ShowcaseCard {data} {entry} />
        {#if editing === key}
          <div class="row">
            <input type="text" aria-label={`Note for ${entry.name}`} maxlength="200" bind:value={draft} />
            <button type="button" class="main" disabled={busy} onclick={() => change({ action: 'note', id: key, note: draft })}>Save</button>
            <button type="button" onclick={() => (editing = null)}>Cancel</button>
          </div>
          <small>A post already in Discord keeps its old note.</small>
        {:else if removing === key}
          <div class="row" role="group" aria-label={`Confirm removing ${entry.name}`}>
            <span>Remove {entry.name}? Its Discord post is deleted too.</span>
            <button type="button" onclick={() => (removing = null)}>Keep it</button>
            <button type="button" class="remove" disabled={busy} onclick={() => change({ action: 'remove', id: key })}>Remove item</button>
          </div>
        {:else}
          <div class="row">
            <button type="button" aria-label={`Edit note for ${entry.name}`} onclick={() => { editing = key; draft = entry.note; removing = null; }}>Edit note</button>
            <button type="button" class="remove" aria-label={`Remove ${entry.name}`} onclick={() => { removing = key; editing = null; }}>Remove</button>
          </div>
        {/if}
      </div>
    {:else}
      <div class="empty">None yet.</div>
    {/each}
  </div>
{/if}

<style>
  h2 { margin: 20px 0 10px; font: 700 17px var(--font-display); }
  .adding { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(340px, 100%), 1fr)); gap: 16px; align-items: start; }
  .fields { display: flex; flex-direction: column; gap: 10px; align-items: stretch; }
  textarea, input[type="text"] { min-width: 0; padding: 8px 12px; background: var(--panel-2); border: 1px solid var(--line-2); border-radius: 8px; color: var(--fg); font: inherit; }
  textarea { font: 12px/1.5 var(--font-mono); resize: vertical; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .row input[type="text"] { flex: 1 1 180px; }
  button { min-height: 36px; padding: 0 12px; background: var(--panel-2); border: 1px solid var(--line-2); border-radius: 8px; color: var(--fg); font: inherit; white-space: nowrap; cursor: pointer; }
  button:disabled { opacity: .5; cursor: default; }
  button.main { background: var(--unique); border-color: var(--unique); color: #161008; font-weight: 700; }
  button.remove { color: var(--bad); }
  .msg { margin-bottom: 12px; padding: 8px 12px; border: 1px solid var(--ok); border-radius: 8px; }
  .msg.bad { margin: 0 0 4px; border-color: var(--bad); }
  .sgrid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(440px, 100%), 1fr)); gap: 12px; align-items: start; }
  .sgrid .empty { grid-column: 1 / -1; }
  .mine { display: flex; flex-direction: column; gap: 8px; min-width: 0; }
  small { color: var(--muted); }
  @media (max-width: 767px) {
    textarea, input[type="text"] { font-size: 16px; }
    button { min-height: 44px; }
    .row button { flex: 1; }
  }
</style>
