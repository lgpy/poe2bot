<script lang="ts">
  import { untrack } from 'svelte';
  import { useApp } from '../lib/app-state.svelte';
  import type { Item } from '../lib/data';
  import { keyed } from '../lib/keys';
  import { slotLabel } from '../lib/slots';
  import DataTable from '../ui/DataTable.svelte';
  import Drawer from '../ui/Drawer.svelte';
  import ItemThumb from '../ui/ItemThumb.svelte';
  import TextLink from '../ui/TextLink.svelte';
  import PlayerLink from './PlayerLink.svelte';

  interface Props {
    // A link to the page already showing: nothing else will move focus to it.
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

  // A link into the site closes the drawer, and focus belongs to wherever it goes.
  function followed(e: MouseEvent) {
    const href = e.target instanceof Element ? e.target.closest('a')?.getAttribute('href') : null;
    if (!href?.startsWith('#')) return;
    app.closeDetails(false);
    if (href === location.hash) onsamepage();
  }

  const heads = [
    { key: 'who', label: 'Wanted by' },
    { key: 'qty', label: 'Qty', end: true },
    { key: 'tier', label: 'Tier' },
  ];
</script>

<!-- Focus starts on Close, the drawer's first button. -->
<Drawer
  open={open !== null}
  onclose={() => app.closeDetails(true)}
  title={shown?.item ?? ''}
  titleTone="unique"
  initialFocus='.ui-drw [data-ui="button"]'
  finalFocus={app.returnFocus ? undefined : 'none'}
>
  {#if shown}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions (it only watches the links inside, which have their own keyboard behaviour) -->
    <div onclick={followed}>
      <div class="hero"><ItemThumb src={shown.img} size="lg" alt={shown.item} lazy={false} /></div>
      <dl>
        <dt>Base</dt>
        <dd>{shown.base || '\u{2014}'}</dd>
        <dt>Class</dt>
        <dd>{shown.cls || '\u{2014}'}</dd>
        <dt>Slot</dt>
        <dd>{slotLabel(shown.slot)}</dd>
      </dl>
      <DataTable {heads} minWidth={0}>
        {#each keyed(shown.wanters, (w) => w.id) as { key, row } (key)}
          <tr>
            <td><PlayerLink id={row.id} name={row.p} /></td>
            <td class="end">{row.rem}</td>
            <td><span class={['tier', row.core ? 'c' : 'n']}>{row.core ? 'Build-enabling' : 'Nice to have'}</span></td>
          </tr>
        {/each}
      </DataTable>
      {#if shown.wiki}
        <p class="wiki"><TextLink href={shown.wiki} kind="external">Open on poe2wiki.net</TextLink></p>
      {/if}
    </div>
  {/if}
</Drawer>

<style>
  .hero { margin-bottom: var(--s-4); }
  .hero :global(.ui-th) { width: 100%; height: 180px; }
  dl { display: grid; grid-template-columns: auto 1fr; gap: var(--s-1) var(--s-4); margin: 0 0 var(--s-4); }
  dt { color: var(--parchment); font: var(--t-sm)/1.7 var(--font-display); letter-spacing: var(--track); }
  dd { margin: 0; }
  td { overflow-wrap: anywhere; }
  .tier { font-size: var(--t-sm); white-space: nowrap; }
  .tier.c { color: var(--core); }
  .tier.n { color: var(--nice); }
  .wiki { margin: var(--s-4) 0 0; }
  @media (max-width: 767px) {
    td :global(a) { display: inline-flex; align-items: center; min-height: 44px; min-width: 44px; }
  }
</style>
