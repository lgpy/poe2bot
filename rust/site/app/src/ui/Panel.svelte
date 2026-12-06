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
  /* Plain panels stay flat: see-through and grained, one dark line, no metal. */
  .panel { position: relative; min-width: 0; background: var(--grain), var(--glass); border: 1px solid var(--line); border-radius: var(--radius); }
  /* Focal panels get the metal rail and the bevel. */
  .focal { background: var(--grain), var(--glass-2); border: var(--rail-width) solid; border-color: var(--rail-color); box-shadow: var(--rail-shadow), var(--bevel); }
  .ph { margin: 0; padding: var(--s-2) var(--s-4); border-bottom: 1px solid var(--line-2); background: linear-gradient(180deg, rgba(236, 217, 166, .05), rgba(0, 0, 0, .35)); box-shadow: inset 0 1px 0 rgba(236, 217, 166, .08); color: var(--gold-hi); font: 400 var(--t-md) var(--font-display); letter-spacing: var(--track-wide); }
  /* border-image paints only the 1px bottom edge, so the rule fades out at both ends. */
  .ta-center { padding: var(--s-3) var(--s-4) var(--s-2); border-bottom: 1px solid; border-image: var(--rule-gold) 1; background: none; box-shadow: none; font: 400 var(--t-xl)/1.2 var(--font-display); letter-spacing: var(--track); text-align: center; text-shadow: 0 1px 0 #000, 0 0 12px rgba(220, 194, 138, .18); }
  h3.ta-center { font-size: var(--t-lg); }
  .p-sm .pb { padding: var(--s-3); }
  .p-md .pb { padding: var(--s-4) var(--s-5); }
  .p-lg .pb { padding: var(--s-5) var(--s-6); }
  @media (max-width: 767px) { .p-lg .pb, .p-md .pb { padding: var(--s-4); } }
</style>
