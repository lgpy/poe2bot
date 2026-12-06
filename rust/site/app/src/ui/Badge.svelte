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
  /* Small plates; gold and danger lit from above. */
  .bdg { display: inline-flex; align-items: center; padding: 0 var(--s-2); border: 1px solid var(--line-2); border-radius: var(--radius); background: linear-gradient(180deg, #1c1915, #0d0b09); box-shadow: 0 0 0 1px #050403; text-shadow: 0 1px 0 #000; color: var(--muted); font: var(--t-xs)/1.7 var(--font-display); letter-spacing: var(--track); white-space: nowrap; }
  .gold { background: linear-gradient(180deg, rgba(220, 194, 138, .22), rgba(220, 194, 138, .06)); border-color: var(--gold-hi) var(--gold) #8a6a3e var(--gold); color: var(--gold-hi); }
  .danger { background: linear-gradient(180deg, rgba(192, 66, 63, .25), rgba(138, 28, 32, .08)); border-color: var(--bad); color: var(--bad-text); }
</style>
