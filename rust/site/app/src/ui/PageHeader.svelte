<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    help?: Snippet;
    back?: Snippet;
    actions?: Snippet;
    level?: 1 | 2;
  }
  let { title, help, back, actions, level = 1 }: Props = $props();
</script>

<header class="phd">
  <div class="tx">
    {#if back}<div class="back">{@render back()}</div>{/if}
    {#if level === 1}<h1 class="hd">{title}</h1>{:else}<h2 class="hd">{title}</h2>{/if}
    {#if help}<div class="help">{@render help()}</div>{/if}
  </div>
  {#if actions}<div class="act">{@render actions()}</div>{/if}
</header>

<style>
  .phd { position: relative; display: flex; flex-wrap: wrap; align-items: flex-end; justify-content: space-between; gap: var(--s-4); margin-bottom: var(--s-6); padding-bottom: var(--s-3); }
  /* An engraved rule: a lit gold line over a dark cut, fading out to the right. */
  .phd::after {
    content: ""; position: absolute; left: 0; right: 0; bottom: 0; height: 2px;
    background: linear-gradient(90deg, var(--gold-hi), var(--gold) 30%, transparent) top / 100% 1px no-repeat,
      linear-gradient(90deg, #000, transparent) bottom / 100% 1px no-repeat;
  }
  .tx { flex: 1 1 280px; min-width: 0; }
  .back { margin-bottom: var(--s-2); }
  /* Gold metal fill clipped to the letters. Shadows go on filter: a text-shadow would show
     through the transparent glyphs. Dark above and a faint light edge below read as cut in.
     The gradient is sized to one line so a wrapped title gets it on every line. */
  .hd {
    margin: 0; font: 400 var(--t-2xl)/1.15 var(--font-display); letter-spacing: .09em;
    overflow-wrap: anywhere; text-wrap: balance;
    color: var(--gold-hi); background: var(--metal-gold) 0 0 / 100% 1.15em; -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent;
    filter: drop-shadow(0 -1px 0 rgba(0, 0, 0, .9)) drop-shadow(0 1px 0 rgba(236, 217, 166, .18)) drop-shadow(0 2px 6px rgba(0, 0, 0, .6));
  }
  .help { margin: var(--s-2) 0 0; max-width: 70ch; color: var(--muted); font-style: italic; }
  .act { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-2); }
  @media (max-width: 767px) {
    .phd { flex-direction: column; align-items: stretch; margin-bottom: var(--s-5); }
    .tx { flex: none; } /* in a column the 280px basis would become a height */
    .hd { font-size: 28px; }
    .act > :global(*) { flex: 1 1 100%; }
  }
</style>
