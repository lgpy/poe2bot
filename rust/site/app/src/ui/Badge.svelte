<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    tone?: 'default' | 'gold' | 'danger';
    children: Snippet;
  }
  let { tone = 'default', children }: Props = $props();
</script>

<span class={['bdg', tone]}>{@render children()}</span>

<style>
  .bdg { display: inline-flex; align-items: center; padding: 0 var(--s-2); border: 1px solid var(--line-2); border-radius: var(--radius); color: var(--muted); font: var(--t-xs)/1.7 var(--font-display); letter-spacing: var(--track); white-space: nowrap; }
  .gold { background: color-mix(in srgb, var(--gold) 12%, transparent); border-color: var(--gold); color: var(--gold-hi); }
  .danger { background: var(--bad-tint); border-color: var(--bad); color: var(--bad-text); }
</style>
