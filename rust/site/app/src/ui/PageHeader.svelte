<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    help?: Snippet;
    back?: Snippet;
    actions?: Snippet;
    level?: 1 | 2;
  }
  let { title, help, back, actions, level = 1 }: Props = $props();
</script>

<header class="phd">
  <div class="tx">
    {#if back}<div class="back">{@render back()}</div>{/if}
    {#if level === 1}<h1 class="hd">{title}</h1>{:else}<h2 class="hd">{title}</h2>{/if}
    {#if help}<p class="help">{@render help()}</p>{/if}
  </div>
  {#if actions}<div class="act">{@render actions()}</div>{/if}
</header>

<style>
  .phd { display: flex; flex-wrap: wrap; align-items: flex-end; justify-content: space-between; gap: var(--s-4); margin-bottom: var(--s-6); }
  .tx { flex: 1 1 280px; min-width: 0; }
  .back { margin-bottom: var(--s-2); }
  .hd { margin: 0; color: var(--gold-hi); font: 400 var(--t-2xl)/1.15 var(--font-display); letter-spacing: var(--track); overflow-wrap: anywhere; text-wrap: balance; }
  .help { margin: var(--s-2) 0 0; max-width: 70ch; color: var(--muted); font-style: italic; }
  .act { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-2); }
  @media (max-width: 767px) {
    .phd { flex-direction: column; align-items: stretch; margin-bottom: var(--s-5); }
    .hd { font-size: 28px; }
    .act > :global(*) { flex: 1 1 100%; }
  }
</style>
