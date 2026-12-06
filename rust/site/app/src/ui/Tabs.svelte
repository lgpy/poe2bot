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
  /* A glass panel in a quiet bronze frame; the tab row a sunk channel; the open tab marked like
     the open page in the nav (soft glow, a rule fading both ways, a cast-gold diamond). */
  :global(.ui-tabs) { background: var(--grain), var(--glass); border: 1px solid; border-color: #6e5434 #4e3a24 #3a2a18 #4e3a24; border-radius: var(--radius); box-shadow: 0 0 0 1px #050403, var(--bevel); }
  :global(.ui-tabs [data-slot='tabs-list']) { display: flex; overflow-x: auto; scrollbar-width: none; border-bottom: 1px solid #3a2a18; background: var(--grain), linear-gradient(180deg, #040404, #0a0908); box-shadow: inset 0 2px 4px rgba(0, 0, 0, .8), 0 1px 0 rgba(236, 217, 166, .05); }
  :global(.ui-tabs [data-slot='tabs-tab']) { position: relative; text-shadow: 0 1px 0 #000; flex: none; min-height: 44px; padding: 0 var(--s-5); background: transparent; border: 0; color: var(--muted); font: var(--t-md) var(--font-display); letter-spacing: var(--track); cursor: pointer; }
  :global(.ui-tabs [data-slot='tabs-tab']:hover) { color: var(--parchment); text-shadow: 0 1px 0 #000, 0 0 10px rgba(220, 194, 138, .25); }
  :global(.ui-tabs [data-slot='tabs-tab'][data-selected]) { color: var(--gold-hi); text-shadow: 0 1px 0 #000, 0 0 12px rgba(220, 194, 138, .3); background: radial-gradient(ellipse 60% 70% at 50% 100%, rgba(220, 194, 138, .13), transparent 70%); }
  :global(.ui-tabs [data-slot='tabs-tab'][data-selected]::after) { content: ""; position: absolute; left: 0; right: 0; bottom: 3px; height: 1px; background: var(--rule-gold); box-shadow: 0 1px 0 #000; }
  :global(.ui-tabs [data-slot='tabs-tab'][data-selected]::before) { content: ""; position: absolute; z-index: 1; left: calc(50% - 3px); bottom: 0; width: 6px; height: 6px; transform: rotate(45deg); background: var(--metal-gold); box-shadow: 0 0 0 1px #050403, 0 0 6px rgba(220, 194, 138, .4); }
  :global(.ui-tabs [data-slot='tabs-tab']:focus-visible) { outline-offset: -2px; }
  :global(.ui-tabs [data-slot='tabs-panel']) { padding: var(--s-5); }
  @media (max-width: 767px) {
    :global(.ui-tabs [data-slot='tabs-tab']) { flex: 1 0 auto; padding: 0 var(--s-3); }
    :global(.ui-tabs [data-slot='tabs-panel']) { padding: var(--s-4); }
  }
</style>
