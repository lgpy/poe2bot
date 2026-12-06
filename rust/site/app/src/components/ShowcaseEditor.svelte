<script lang="ts">
  import { onMount } from 'svelte';
  import { ApiError } from '../lib/api';
  import { useApp } from '../lib/app-state.svelte';
  import { onNewData } from '../lib/follow.svelte';
  import { waitForPictures } from '../lib/pictures';
  import type { LeagueData, Showcased } from '../lib/data';
  import { changeShowcase, getShowcase, previewItem, type Mine, type ShowcaseAnswer, type ShowcaseChange } from '../lib/showcase';
  import Button from '../ui/Button.svelte';
  import ConfirmInline from '../ui/ConfirmInline.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
  import Notice from '../ui/Notice.svelte';
  import SectionHeading from '../ui/SectionHeading.svelte';
  import SegmentedControl from '../ui/SegmentedControl.svelte';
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
  {#if message}<div class="msg"><Notice>{message}</Notice></div>{/if}
</div>
{#if failed}<div class="msg"><Notice tone="danger" live>{failed}</Notice></div>{/if}

<SectionHeading text="Add an item" />
<div class="adding">
  <div class="fields">
    <textarea
      class="well"
      aria-label="Item text"
      placeholder="Hover the item in game, press Ctrl+C, then paste it here"
      rows="10"
      maxlength="4000"
      value={text}
      oninput={(e) => paste(e.currentTarget.value)}
    ></textarea>
    {#if unreadable}<Notice tone="danger" live>{unreadable}</Notice>{/if}
    <input class="well" type="text" aria-label="Note" placeholder="Add a note (optional)" maxlength="200" bind:value={note} />
    <SegmentedControl label="How you got it" items={sources} value={source} onchange={(v) => { if (v) { source = v; picked = true; } }} />
    <label class="post"><input type="checkbox" bind:checked={post} /> Also post it in #showcase</label>
    <div class="row">
      <Button variant="primary" disabled={busy || !preview} onclick={add}>Add to showcase</Button>
      <Button disabled={busy || !text} onclick={clear}>Clear</Button>
    </div>
  </div>
  {#if preview}
    <div aria-label="Preview" role="group"><ShowcaseCard {data} entry={{ ...preview, source: source === 'dropped' ? 'dropped' : 'crafted', note: note.trim() }} /></div>
  {/if}
</div>

<SectionHeading text="My items" />
{#if !items}
  {#if failed}
    <Button onclick={loadMine}>Try again</Button>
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
            <input class="well" type="text" aria-label={`Note for ${entry.name}`} maxlength="200" bind:value={draft} />
            <Button variant="primary" size="sm" disabled={busy} onclick={() => change({ action: 'note', id: key, note: draft })}>Save</Button>
            <Button size="sm" onclick={() => (editing = null)}>Cancel</Button>
          </div>
          <small>A post already in Discord keeps its old note.</small>
        {:else if removing === key}
          <ConfirmInline
            message={`Remove ${entry.name}? Its Discord post is deleted too.`}
            label={`Confirm removing ${entry.name}`}
            confirmLabel="Remove item"
            {busy}
            onkeep={() => (removing = null)}
            onconfirm={() => change({ action: 'remove', id: key })}
          />
        {:else}
          <div class="row">
            <Button size="sm" aria-label={`Edit note for ${entry.name}`} onclick={() => { editing = key; draft = entry.note; removing = null; }}>Edit note</Button>
            <Button size="sm" variant="ghost" aria-label={`Remove ${entry.name}`} onclick={() => { removing = key; editing = null; }}>Remove</Button>
          </div>
        {/if}
      </div>
    {:else}
      <div class="none"><EmptyState text="None yet." /></div>
    {/each}
  </div>
{/if}

<style>
  .adding { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(340px, 100%), 1fr)); gap: var(--s-4); align-items: start; }
  .fields { display: flex; flex-direction: column; gap: var(--s-3); align-items: stretch; }
  /* The sunk well of the ui fields. */
  .well {
    min-width: 0; padding: var(--s-2) var(--s-3); color: var(--fg); font: inherit;
    background: var(--grain), linear-gradient(180deg, #040404, #0a0908); border: 1px solid; border-color: #5a4329 var(--edge) #a5815a var(--edge); border-radius: var(--radius);
    box-shadow: inset 0 2px 4px rgba(0, 0, 0, .85), 0 1px 0 rgba(236, 217, 166, .06);
  }
  .well::placeholder { color: var(--faint); }
  .well:focus { outline: 1px solid var(--gold-hi); outline-offset: 1px; border-color: var(--gold) var(--gold) var(--gold-hi) var(--gold); }
  textarea.well { font: var(--t-xs)/1.5 var(--font-mono); resize: vertical; }
  .fields > :global(.seg) { align-self: flex-start; }
  .post { display: inline-flex; align-items: center; gap: var(--s-2); color: var(--muted); }
  .post input { accent-color: var(--gold); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-2); }
  .row .well { flex: 1 1 180px; }
  .msg { margin-bottom: var(--s-3); }
  .sgrid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(440px, 100%), 1fr)); gap: var(--s-3); align-items: start; }
  .none { grid-column: 1 / -1; }
  .mine { display: flex; flex-direction: column; gap: var(--s-2); min-width: 0; }
  small { color: var(--muted); }
  @media (max-width: 767px) {
    .well { font-size: 16px; }
    .post { min-height: 44px; }
    .row > :global([data-ui="button"]) { flex: 1; }
  }
</style>
