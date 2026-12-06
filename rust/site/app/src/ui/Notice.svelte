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
  /* Lit from above like a Callout: a gold line along the top edge (crimson for danger) and a
     faint glow falling from it. */
  .nt {
    position: relative; display: flex; flex-wrap: wrap; gap: var(--s-1) var(--s-2); padding: var(--s-3) var(--s-4); font-size: var(--t-sm);
    background: radial-gradient(ellipse 60% 120% at 50% 0%, rgba(220, 194, 138, .07), transparent 70%), var(--grain), var(--glass);
    border: 1px solid; border-color: transparent #4e3a24 #3a2a18 #4e3a24; border-radius: var(--radius); box-shadow: 0 0 0 1px #050403, var(--bevel);
  }
  .nt::before { content: ""; position: absolute; left: -1px; right: -1px; top: -1px; height: 2px; background: var(--rule-gold); }
  b { color: var(--gold-hi); font: 400 var(--t-md) var(--font-display); letter-spacing: var(--track); }
  .bd { min-width: 0; color: var(--fg); }
  .danger { background: radial-gradient(ellipse 60% 120% at 50% 0%, rgba(192, 66, 63, .12), transparent 70%), var(--grain), linear-gradient(180deg, #1e0f10, #120909); border-color: transparent #6a1518 #4e1012 #6a1518; }
  .danger::before { background: linear-gradient(90deg, transparent, var(--crimson) 20%, var(--crimson-hi) 50%, var(--crimson) 80%, transparent); }
  .danger b { color: var(--bad-text); }
</style>
