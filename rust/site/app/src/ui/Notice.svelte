<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    tone?: 'info' | 'danger';
    title?: string;
    live?: boolean;
    children: Snippet;
  }
  let { tone = 'info', title, live = false, children }: Props = $props();
  const liveRole = $derived(live ? (tone === 'danger' ? 'alert' : 'status') : undefined);
</script>

<div class={['nt', tone]} role={liveRole}>
  {#if title}<b>{title}</b>{/if}
  <div class="bd">{@render children()}</div>
</div>

<style>
  .nt { display: flex; flex-wrap: wrap; gap: var(--s-1) var(--s-2); padding: var(--s-3) var(--s-4); border: 1px solid var(--line-2); border-left: 2px solid var(--gold); border-radius: var(--radius); background: var(--panel); font-size: var(--t-sm); }
  b { color: var(--gold-hi); font: 400 var(--t-md) var(--font-display); letter-spacing: var(--track); }
  .bd { min-width: 0; color: var(--fg); }
  .danger { border-color: var(--bad); border-left-color: var(--bad); background: var(--bad-tint); }
  .danger b { color: var(--bad-text); }
</style>
