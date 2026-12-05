<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    variant?: 'plain' | 'focal';
    padding?: 'none' | 'sm' | 'md' | 'lg';
    title?: string;
    titleAlign?: 'start' | 'center';
    level?: 2 | 3;
    children: Snippet;
  }
  let { variant = 'plain', padding = 'md', title, titleAlign = 'start', level = 2, children }: Props = $props();
</script>

<div class={['panel', variant, `p-${padding}`]}>
  {#if title}
    {#if level === 2}<h2 class="ph" class:ta-center={titleAlign === 'center'}>{title}</h2>{:else}<h3 class="ph" class:ta-center={titleAlign === 'center'}>{title}</h3>{/if}
  {/if}
  <div class="pb">{@render children()}</div>
</div>

<style>
  .panel { min-width: 0; background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius); }
  .focal { background: var(--panel-2); border-color: var(--bronze); }
  .ph { margin: 0; padding: var(--s-2) var(--s-4); border-bottom: 1px solid var(--line); background: rgba(0, 0, 0, .3); color: var(--gold-hi); font: 400 var(--t-md) var(--font-display); letter-spacing: var(--track-wide); }
  /* border-image paints only the 1px bottom edge, so the rule fades at both ends without a pseudo-element. */
  .ta-center { padding: var(--s-1) var(--s-4) var(--s-2); border-bottom: 1px solid; border-image: linear-gradient(90deg, transparent, var(--bronze), transparent) 1; background: none; color: var(--gold-hi); font: 400 var(--t-xl)/1.2 var(--font-display); letter-spacing: var(--track); text-align: center; }
  h3.ta-center { font-size: var(--t-lg); }
  .p-sm .pb { padding: var(--s-3); }
  .p-md .pb { padding: var(--s-4) var(--s-5); }
  .p-lg .pb { padding: var(--s-5) var(--s-6); }
  @media (max-width: 767px) { .p-lg .pb, .p-md .pb { padding: var(--s-4); } }
</style>
