<script lang="ts">
  import { onMount } from 'svelte';
  import { ApiError } from '../lib/api';
  import { useApp } from '../lib/app-state.svelte';
  import { onNewData } from '../lib/follow.svelte';
  import { waitForPictures } from '../lib/pictures';
  import { slotLabel, slotRank } from '../lib/slots';
  import { changeWishlist, getWishlist, suggest, type Action, type Answer, type Wish } from '../lib/wishlist';
  import SegmentSwitch from './SegmentSwitch.svelte';
  import Thumb from './Thumb.svelte';
  import ViewStatus from './ViewStatus.svelte';

  interface Props {
    /** How many uniques are on the list, once it has loaded. */
    oncount: (count: number) => void;
  }
  let { oncount }: Props = $props();

  const app = useApp();
  let items = $state.raw<Wish[] | null>(null);
  let busy = $state(false);
  let failed = $state('');
  let message = $state('');
  /** The change that would take back the last one. */
  let undo = $state.raw<{ action: Action; name: string } | null>(null);
  let typed = $state('');
  let names = $state.raw<string[]>([]);
  let tier = $state('core');
  const tiers = [
    { value: 'core', label: 'Build-enabling' },
    { value: 'nice', label: 'Nice to have' },
  ];

  const sorted = $derived.by(() => {
    const order = app.data?.slotOrder ?? [];
    return [...(items ?? [])].sort((a, b) => slotRank(order, a.slot) - slotRank(order, b.slot) || a.name.localeCompare(b.name));
  });

  function show(answer: Answer) {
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
      show(await getWishlist());
    } catch (error) {
      await explain(error);
    }
  }

  async function change(action: Action, name: string, core = false, back: Action | null = null): Promise<boolean> {
    if (busy) return false;
    busy = true;
    failed = '';
    message = '';
    undo = null;
    try {
      const answer = await changeWishlist(action, name, core);
      pictures.reset();
      show(answer);
      message = answer.note;
      app.changed();
      undo = back ? { action: back, name } : null;
      return true;
    } catch (error) {
      await explain(error);
      // The list may have changed in Discord, so show it as it is now.
      if (error instanceof ApiError && error.status === 409) await getWishlist().then(show, () => {});
      return false;
    } finally {
      busy = false;
    }
  }

  let waiting: ReturnType<typeof setTimeout> | undefined;
  function lookUp(value: string) {
    typed = value;
    clearTimeout(waiting);
    if (!value.trim()) return;
    waiting = setTimeout(async () => {
      const found = await suggest(value).catch(() => []);
      // An older answer mustn't replace the suggestions for what's typed now.
      if (value === typed) names = found;
    }, 200);
  }

  async function add(event: SubmitEvent) {
    event.preventDefault();
    if (typed.trim() && (await change('add', typed.trim(), tier === 'core'))) typed = '';
  }

  const from = (w: Wish): string =>
    [w.added ? 'added by name' : '', w.builds.length ? `from ${w.builds.join(', ')}` : ''].filter(Boolean).join(', ');

  const pictures = waitForPictures();
  // Runs again each time the list changes, including after each ask.
  $effect(() =>
    pictures.next(!!items?.some((w) => !w.img), async () => {
      const before = items;
      const answer = await getWishlist().catch(() => null);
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
    const answer = await getWishlist().catch(() => null);
    // A change made while waiting is newer than this answer.
    if (answer && !busy && items === before) show(answer);
  });

  onMount(() => {
    void load();
    return () => clearTimeout(waiting);
  });
</script>

<!-- The page's security policy stops forms being sent; this one is only handled here. -->
<form class="add" onsubmit={add}>
  <input
    type="text"
    aria-label="Unique to add"
    placeholder="Search for a unique to add"
    list="unique-names"
    autocomplete="off"
    maxlength="60"
    value={typed}
    oninput={(e) => lookUp(e.currentTarget.value)}
  />
  <datalist id="unique-names">
    {#each names as name (name)}<option value={name}></option>{/each}
  </datalist>
  <SegmentSwitch label="Priority for the new unique" items={tiers} value={tier} onchange={(v) => { if (v) tier = v; }} />
  <button type="submit" class="main" disabled={busy || !typed.trim()}>Add</button>
</form>

<div role="status">
  {#if message}
    <div class="note">
      <span>{message}</span>
      {#if undo}
        {@const back = undo}
        <button type="button" disabled={busy} onclick={() => change(back.action, back.name)}>Undo</button>
      {/if}
    </div>
  {/if}
</div>
{#if failed}<div class="note bad" role="alert">{failed}</div>{/if}

{#if !items}
  {#if failed}
    <button type="button" onclick={load}>Try again</button>
  {:else}
    <ViewStatus loading="Loading your wishlist" />
  {/if}
{:else}
  <ul>
    {#each sorted as wish (wish.name)}
      <li>
        <Thumb src={wish.img} />
        <div class="what">
          <b>{wish.name}{#if wish.remaining > 1}&nbsp;&times;{wish.remaining}{/if}</b>
          <small>{slotLabel(wish.slot)}{#if from(wish)}, {from(wish)}{/if}</small>
        </div>
        <SegmentSwitch
          label={`Priority for ${wish.name}`}
          items={tiers}
          value={wish.core ? 'core' : 'nice'}
          disabled={busy}
          onchange={(v) => { if (v && v !== (wish.core ? 'core' : 'nice')) void change('priority', wish.name, v === 'core'); }}
        />
        <button type="button" disabled={busy} aria-label={`Mark ${wish.name} found`} onclick={() => change('found', wish.name, false, 'unfound')}>Mark found</button>
        <button type="button" class="remove" disabled={busy} aria-label={`Remove ${wish.name}`} onclick={() => change('remove', wish.name, false, 'restore')}>Remove</button>
      </li>
    {:else}
      <li class="none">Your wishlist is empty.</li>
    {/each}
  </ul>
{/if}

<style>
  .add { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-bottom: 12px; }
  input { flex: 1 1 220px; min-width: 0; height: 36px; padding: 0 12px; background: var(--panel-2); border: 1px solid var(--line-2); border-radius: 8px; color: var(--fg); font: inherit; }
  button { min-height: 36px; padding: 0 12px; background: var(--panel-2); border: 1px solid var(--line-2); border-radius: 8px; color: var(--fg); font: inherit; white-space: nowrap; cursor: pointer; }
  button:disabled { opacity: .5; cursor: default; }
  button.main { background: var(--unique); border-color: var(--unique); color: #161008; font-weight: 700; }
  button.remove { color: var(--bad); }
  .note { display: flex; align-items: center; justify-content: space-between; gap: 12px; margin-bottom: 12px; padding: 8px 12px; border: 1px solid var(--ok); border-radius: 8px; }
  .note.bad { border-color: var(--bad); }
  ul { margin: 0; padding: 0; list-style: none; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  li { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; padding: 10px 12px; }
  li + li { border-top: 1px solid var(--line); }
  li > :global(img), li > :global(.ph) { width: 36px; height: 36px; object-fit: contain; }
  .what { flex: 1 1 180px; min-width: 0; overflow-wrap: anywhere; }
  .what b { display: block; color: var(--unique); }
  .what small { color: var(--muted); }
  .none { justify-content: center; color: var(--muted); }
  @media (max-width: 767px) {
    input { height: 46px; font-size: 16px; }
    button { min-height: 44px; }
    .add > :global(.seg), li > :global(.seg) { flex: 1 0 100%; }
    .add .main { flex: 1; }
    li > button { flex: 1; }
  }
</style>
