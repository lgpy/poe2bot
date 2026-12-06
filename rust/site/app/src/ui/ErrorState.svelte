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
  /* A crimson frame on a dark red plate, like a danger Button. */
  .er { display: grid; justify-items: center; gap: var(--s-1); padding: var(--s-6) var(--s-4); background: var(--grain), linear-gradient(180deg, #2a1315, #160b0c); border: 1px solid; border-color: #b03a38 var(--crimson) #4e1012 var(--crimson); border-radius: var(--radius); box-shadow: 0 0 0 1px #050403, var(--bevel); text-align: center; }
  b { color: var(--bad-text); font: 400 var(--t-lg) var(--font-display); letter-spacing: var(--track); text-shadow: 0 1px 0 #000, 0 0 12px rgba(192, 66, 63, .35); }
  span { color: var(--muted); font-size: var(--t-sm); }
  .ac { margin-top: var(--s-2); }
</style>
