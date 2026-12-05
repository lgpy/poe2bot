<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    detail?: string;
    action?: Snippet;
    live?: boolean;
  }
  let { title, detail, action, live = false }: Props = $props();
</script>

<div class="er" role={live ? 'alert' : undefined}>
  <b>{title}</b>
  {#if detail}<span>{detail}</span>{/if}
  {#if action}<div class="ac">{@render action()}</div>{/if}
</div>

<style>
  .er { display: grid; justify-items: center; gap: var(--s-1); padding: var(--s-6) var(--s-4); background: var(--bad-tint); border: 1px solid var(--bad); border-radius: var(--radius); text-align: center; }
  b { color: var(--bad-text); font: 400 var(--t-lg) var(--font-display); letter-spacing: var(--track); }
  span { color: var(--muted); font-size: var(--t-sm); }
  .ac { margin-top: var(--s-2); }
</style>
