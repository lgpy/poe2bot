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
  /* Lit from above: a gold rule along the top edge and a faint warm glow falling from it, over
     glass and grain in a quiet bronze frame. The gold rail stays with focal panels. */
  .co {
    position: relative; display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--s-4); padding: var(--s-5);
    background: radial-gradient(ellipse 70% 90% at 50% 0%, rgba(220, 194, 138, .09), transparent 70%), var(--grain), var(--glass);
    border: 1px solid; border-color: transparent #4e3a24 #3a2a18 #4e3a24; border-radius: var(--radius); box-shadow: 0 0 0 1px #050403, var(--bevel);
  }
  .co::before { content: ""; position: absolute; left: -1px; right: -1px; top: -1px; height: 2px; background: var(--rule-gold); box-shadow: 0 1px 0 #000; }
  .tx { min-width: 0; }
  /* Engraved like the page title: gold metal clipped to the letters, sized to one line. */
  .tt {
    margin: 0; font: 400 var(--t-xl)/1.2 var(--font-display); letter-spacing: .08em;
    color: var(--gold-hi); background: var(--metal-gold-text) 0 0 / 100% 1.2em; -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent;
    filter: drop-shadow(0 -1px 0 rgba(0, 0, 0, .9)) drop-shadow(0 1px 0 rgba(236, 217, 166, .18));
  }
  p { margin: var(--s-1) 0 0; color: var(--muted); }
  @media (max-width: 767px) { .ac, .ac > :global(*) { width: 100%; } }
</style>
