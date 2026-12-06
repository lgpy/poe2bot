<script lang="ts">
  import { onMount } from 'svelte';
  import { ApiError } from '../lib/api';
  import { useApp } from '../lib/app-state.svelte';
  import { onNewData } from '../lib/follow.svelte';
  import { waitForPictures } from '../lib/pictures';
  import { slotLabel, slotRank } from '../lib/slots';
  import { changeWishlist, getWishlist, suggest, type Action, type Answer, type Wish } from '../lib/wishlist';
  import Button from '../ui/Button.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
  import ItemName from '../ui/ItemName.svelte';
  import ItemThumb from '../ui/ItemThumb.svelte';
  import Notice from '../ui/Notice.svelte';
  import SegmentedControl from '../ui/SegmentedControl.svelte';
  import ViewStatus from './ViewStatus.svelte';

  interface Props {
    // How many uniques are on the list, once it has loaded.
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
    class="well"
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
  <SegmentedControl label="Priority for the new unique" items={tiers} value={tier} onchange={(v) => { if (v) tier = v; }} />
  <Button variant="primary" type="submit" disabled={busy || !typed.trim()}>Add</Button>
</form>

<div role="status">
  {#if message}
    <div class="note">
      <Notice>
        <span class="said">
          <span>{message}</span>
          {#if undo}
            {@const back = undo}
            <Button size="sm" disabled={busy} onclick={() => change(back.action, back.name)}>Undo</Button>
          {/if}
        </span>
      </Notice>
    </div>
  {/if}
</div>
{#if failed}<div class="note"><Notice tone="danger" live>{failed}</Notice></div>{/if}

{#if !items}
  {#if failed}
    <Button onclick={load}>Try again</Button>
  {:else}
    <ViewStatus loading="Loading your wishlist" />
  {/if}
{:else}
  <ul class="wishes" role="list">
    {#each sorted as wish (wish.name)}
      <li>
        <ItemThumb src={wish.img} size="sm" />
        <div class="what">
          <b><ItemName name={wish.name} />{#if wish.remaining > 1}&nbsp;&times;{wish.remaining}{/if}</b>
          <small>{slotLabel(wish.slot)}{#if from(wish)}, {from(wish)}{/if}</small>
        </div>
        <SegmentedControl
          label={`Priority for ${wish.name}`}
          items={tiers}
          value={wish.core ? 'core' : 'nice'}
          disabled={busy}
          onchange={(v) => { if (v && v !== (wish.core ? 'core' : 'nice')) void change('priority', wish.name, v === 'core'); }}
        />
        <Button size="sm" disabled={busy} aria-label={`Mark ${wish.name} found`} onclick={() => change('found', wish.name, false, 'unfound')}>Mark found</Button>
        <Button size="sm" variant="ghost" disabled={busy} aria-label={`Remove ${wish.name}`} onclick={() => change('remove', wish.name, false, 'restore')}>Remove</Button>
      </li>
    {:else}
      <li class="none"><EmptyState text="Your wishlist is empty." /></li>
    {/each}
  </ul>
{/if}

<style>
  .add { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-2); margin-bottom: var(--s-3); }
  /* The sunk well of the ui fields. */
  .well {
    flex: 1 1 220px; min-width: 0; height: var(--control-h); padding: 0 var(--s-3); color: var(--fg); font: inherit;
    background: var(--grain), linear-gradient(180deg, #040404, #0a0908); border: 1px solid; border-color: #5a4329 var(--edge) #a5815a var(--edge); border-radius: var(--radius);
    box-shadow: inset 0 2px 4px rgba(0, 0, 0, .85), 0 1px 0 rgba(236, 217, 166, .06);
  }
  .well::placeholder { color: var(--faint); }
  .well:focus { outline: 1px solid var(--gold-hi); outline-offset: 1px; border-color: var(--gold) var(--gold) var(--gold-hi) var(--gold); }
  .note { margin-bottom: var(--s-3); }
  .said { display: flex; align-items: center; justify-content: space-between; gap: var(--s-3); }
  /* A glass panel with engraved dividers, like a table. */
  .wishes { margin: 0; padding: 0; list-style: none; background: var(--grain), var(--glass); border: 1px solid; border-color: #6e5434 #4e3a24 #3a2a18 #4e3a24; box-shadow: 0 0 0 1px #050403, var(--bevel); }
  li { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-3); padding: var(--s-2) var(--s-3); }
  li + li { border-top: 1px solid #2a1f14; box-shadow: inset 0 1px 0 rgba(236, 217, 166, .04); }
  .what { flex: 1 1 180px; min-width: 0; overflow-wrap: anywhere; }
  .what b { display: block; font-weight: 400; color: var(--unique); }
  .what small { color: var(--muted); }
  .none { display: block; padding: 0; }
  .none :global(.es) { border: 0; }
  @media (max-width: 767px) {
    .well { height: 46px; font-size: 16px; }
    .add > :global(.seg), li > :global(.seg) { flex: 1 0 100%; }
    .add > :global([data-ui="button"]), li > :global([data-ui="button"]) { flex: 1; }
  }
</style>
