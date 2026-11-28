<script lang="ts">
  import { Drawer, DrawerBackdrop, DrawerClose, DrawerContent, DrawerTitle } from '@ui-sdk/svelte/drawer';
  import { untrack } from 'svelte';
  import { useApp } from '../lib/app-state.svelte';
  import type { Item } from '../lib/data';
  import { keyed } from '../lib/keys';
  import { slotLabel } from '../lib/slots';
  import PlayerLink from './PlayerLink.svelte';

  interface Props {
    /** A link to the page already showing: nothing else will move focus to it. */
    onsamepage: () => void;
  }
  let { onsamepage }: Props = $props();

  const app = useApp();
  const open = $derived(app.openItem === null ? null : (app.data?.items[app.openItem] ?? null));
  // The item stays on show while the drawer slides away.
  let shown = $state.raw<Item | null>(null);
  $effect.pre(() => {
    if (open && open !== untrack(() => shown)) shown = open;
  });

  let failed = $state<string | null>(null);

  // A link into the site closes the drawer, and focus belongs to wherever it goes.
  function followed(e: MouseEvent) {
    const href = e.target instanceof Element ? e.target.closest('a')?.getAttribute('href') : null;
    if (!href?.startsWith('#')) return;
    app.closeDetails(false);
    if (href === location.hash) onsamepage();
  }
</script>

<!-- A function binding: in ui-sdk beta.17, a controlled `open` computed from other state opens
     the drawer only once. -->
<Drawer
  side="right"
  bind:open={
    () => open !== null,
    (next) => {
      if (!next) app.closeDetails(true);
    }
  }
>
  <DrawerBackdrop />
  <DrawerContent class="drawer" initialFocus=".drawer .close" finalFocus={app.returnFocus ? undefined : 'none'}>
    {#if shown}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions (it only watches the links inside, which have their own keyboard behaviour) -->
      <div onclick={followed}>
        <DrawerClose class="close">Close</DrawerClose>
        <div class="hero">
          {#if shown.img && failed !== shown.img}
            {@const src = shown.img}
            <img {src} alt={shown.item} onerror={() => (failed = src)}>
          {:else}
            <span class="ph lg" aria-hidden="true"></span>
          {/if}
        </div>
        <DrawerTitle>{shown.item}</DrawerTitle>
        <dl>
          <dt>Base</dt>
          <dd>{shown.base || '\u{2014}'}</dd>
          <dt>Class</dt>
          <dd>{shown.cls || '\u{2014}'}</dd>
          <dt>Slot</dt>
          <dd>{slotLabel(shown.slot)}</dd>
        </dl>
        <table>
          <thead>
            <tr><th>Wanted by</th><th>Qty</th><th>Tier</th></tr>
          </thead>
          <tbody>
            {#each keyed(shown.wanters, (w) => w.id) as { key, row } (key)}
              <tr>
                <td><PlayerLink id={row.id} name={row.p} /></td>
                <td>{row.rem}</td>
                <td><span class={['tier', row.core ? 'c' : 'n']}>{row.core ? 'Build-enabling' : 'Nice to have'}</span></td>
              </tr>
            {/each}
          </tbody>
        </table>
        {#if shown.wiki}
          <p><a href={shown.wiki} target="_blank" rel="noopener noreferrer">Open on poe2wiki.net</a></p>
        {/if}
      </div>
    {/if}
  </DrawerContent>
</Drawer>

<style>
  :global([data-slot="drawer-backdrop"]) { background: rgba(0, 0, 0, .6); }
  :global(.drawer) {
    width: min(420px, 100%); height: 100%; max-height: none; margin: 0; overflow-y: auto;
    background: var(--panel); border: 0; border-left: 1px solid var(--line); color: var(--fg); font: 14px/1.5 var(--font-body);
    padding: calc(env(safe-area-inset-top, 0px) + 20px) max(20px, env(safe-area-inset-right, 0px)) calc(env(safe-area-inset-bottom, 0px) + 20px) 20px;
  }
  :global(.drawer .close) { float: right; min-width: 44px; height: 36px; padding: 0 14px; background: var(--panel-2); border: 1px solid var(--line-2); border-radius: 8px; color: var(--fg); font: inherit; cursor: pointer; }
  .hero { clear: both; display: grid; place-items: center; height: 180px; margin: 20px 0 16px; background: var(--well); border-radius: 10px; }
  .hero img { max-height: 160px; max-width: 90%; }
  .hero .ph.lg { width: 110px; height: 110px; }
  :global(.drawer [data-slot="drawer-title"]) { margin: 0; font: 700 22px/1.25 var(--font-display); color: var(--unique); overflow-wrap: anywhere; }
  dl { display: grid; grid-template-columns: auto 1fr; gap: 4px 14px; margin: 14px 0; }
  dt { color: var(--muted); }
  dd { margin: 0; }
  table { width: 100%; border-collapse: collapse; }
  th, td { text-align: left; padding: 8px 4px; border-bottom: 1px solid var(--line); }
  th { color: var(--faint); font-size: 12px; font-weight: 500; }
  td { overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
  .tier { font-size: 12px; font-weight: 600; white-space: nowrap; }
  .tier.c { color: var(--core); }
  .tier.n { color: var(--nice); }
  @media (max-width: 767px) {
    :global(.drawer .close) { height: 44px; }
    td :global(a) { display: inline-flex; align-items: center; min-height: 44px; min-width: 44px; }
  }
</style>
