<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    text?: string;
    action?: Snippet;
    level?: 2 | 3;
  }
  let { title, text, action, level = 2 }: Props = $props();
</script>

<div class="co">
  <div class="tx">
    {#if level === 2}<h2 class="tt">{title}</h2>{:else}<h3 class="tt">{title}</h3>{/if}
    {#if text}<p>{text}</p>{/if}
  </div>
  {#if action}<div class="ac">{@render action()}</div>{/if}
</div>

<style>
  .co { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--s-4); padding: var(--s-5); background: var(--panel-2); border: 1px solid var(--bronze); border-radius: var(--radius); }
  .tx { min-width: 0; }
  .tt { margin: 0; color: var(--gold-hi); font: 400 var(--t-xl)/1.2 var(--font-display); letter-spacing: var(--track); }
  p { margin: var(--s-1) 0 0; color: var(--muted); }
  @media (max-width: 767px) { .ac, .ac > :global(*) { width: 100%; } }
</style>
