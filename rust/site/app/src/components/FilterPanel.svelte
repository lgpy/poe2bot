<script lang="ts">
  import { Collapsible, CollapsiblePanel, CollapsibleTrigger } from '@ui-sdk/svelte/collapsible';
  import { onMount } from 'svelte';
  import type { Snippet } from 'svelte';

  interface Props {
    label?: string;
    // A short readout of the chosen filters, shown beside the button on a phone.
    summary?: string;
    children: Snippet;
  }
  let { label = 'Filters', summary, children }: Props = $props();

  const query = () => (typeof matchMedia === 'function' ? matchMedia('(max-width: 767px)') : null);
  let phone = $state(query()?.matches ?? false);

  onMount(() => {
    const media = query();
    if (!media) return;
    const sync = () => (phone = media.matches);
    sync();
    media.addEventListener?.('change', sync);
    return () => media.removeEventListener?.('change', sync);
  });
</script>

{#if phone}
  <div class="filters-phone">
    <Collapsible>
      <CollapsibleTrigger>
        <span>{label}</span>
        {#if summary}<span class="sum" aria-hidden="true">{summary}</span>{/if}
        <svg class="chev" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
      </CollapsibleTrigger>
      <CollapsiblePanel>
        <div class="panel-body">{@render children()}</div>
      </CollapsiblePanel>
    </Collapsible>
  </div>
{:else}
  <div class="filters-inline">{@render children()}</div>
{/if}

<style>
  /* On a wide screen the filters stay in the page header, as they always were. */
  .filters-inline { display: contents; }

  .filters-phone { width: 100%; }
  .filters-phone :global([data-slot='collapsible']) { display: grid; gap: var(--s-2); }
  .filters-phone :global([data-slot='collapsible-trigger']) {
    display: flex; align-items: center; gap: var(--s-3); width: 100%; min-height: 44px; padding: 0 var(--s-3);
    background: linear-gradient(180deg, #211b14, #0c0a08); border: 1px solid; border-color: #a5815a var(--edge) #6e5434 var(--edge);
    box-shadow: 0 0 0 1px #050403, var(--bevel); color: var(--gold-hi); font: var(--t-sm) var(--font-display); letter-spacing: var(--track);
    text-align: left; cursor: pointer;
  }
  .filters-phone :global([data-slot='collapsible-trigger']:hover), .filters-phone :global([data-slot='collapsible-trigger'][data-open]) {
    border-color: var(--gold-hi) var(--gold) #8a6a3e var(--gold);
    box-shadow: 0 0 0 1px #050403, var(--bevel), 0 0 10px rgba(220, 194, 138, .14);
  }
  .sum { flex: 1; min-width: 0; overflow: hidden; color: var(--muted); font: var(--t-xs) var(--font-body); letter-spacing: 0; text-overflow: ellipsis; white-space: nowrap; }
  .chev { flex: none; color: var(--muted); transition: transform .15s var(--ease); }
  .filters-phone :global([data-slot='collapsible-trigger'][data-open] .chev) { transform: rotate(180deg); }
  .filters-phone :global([data-slot='collapsible-panel']) { padding-top: var(--s-2); }
  .panel-body { display: grid; gap: var(--s-2); }
  .panel-body :global(.seg), .panel-body :global(.ui-field) { width: 100%; }
</style>
