<script lang="ts">
  import { Tabs, TabsList, TabsPanel, TabsTab } from '@ui-sdk/svelte/tabs';
  import type { Snippet } from 'svelte';

  interface Props {
    label: string;
    tabs: { value: string; label: string }[];
    value: string;
    onchange: (value: string) => void;
    panel: Snippet<[string]>;
  }
  let { label, tabs, value, onchange, panel }: Props = $props();
</script>

<Tabs
  class="ui-tabs"
  bind:value={() => value, (next) => { if (next !== null) onchange(next); }}
>
  <TabsList aria-label={label}>
    {#each tabs as t (t.value)}<TabsTab value={t.value}>{t.label}</TabsTab>{/each}
  </TabsList>
  {#each tabs as t (t.value)}
    <TabsPanel value={t.value}>{@render panel(t.value)}</TabsPanel>
  {/each}
</Tabs>

<style>
  :global(.ui-tabs) { background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius); }
  :global(.ui-tabs [data-slot='tabs-list']) { display: flex; overflow-x: auto; scrollbar-width: none; border-bottom: 1px solid var(--line); background: var(--well); }
  :global(.ui-tabs [data-slot='tabs-tab']) { flex: none; min-height: 44px; padding: 0 var(--s-5); background: transparent; border: 0; color: var(--muted); font: var(--t-md) var(--font-display); letter-spacing: var(--track); cursor: pointer; }
  :global(.ui-tabs [data-slot='tabs-tab']:hover) { color: var(--parchment); }
  :global(.ui-tabs [data-slot='tabs-tab'][data-selected]) { color: var(--gold-hi); box-shadow: inset 0 -1px 0 var(--gold); }
  :global(.ui-tabs [data-slot='tabs-tab']:focus-visible) { outline-offset: -2px; }
  :global(.ui-tabs [data-slot='tabs-panel']) { padding: var(--s-5); }
  @media (max-width: 767px) {
    :global(.ui-tabs [data-slot='tabs-tab']) { flex: 1 0 auto; padding: 0 var(--s-3); }
    :global(.ui-tabs [data-slot='tabs-panel']) { padding: var(--s-4); }
  }
</style>
