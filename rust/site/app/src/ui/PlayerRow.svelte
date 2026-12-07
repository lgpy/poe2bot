<script lang="ts">
  import Avatar from './Avatar.svelte';

  interface Props {
    name: string;
    subtitle?: string;
    rank?: number | null;
    level?: number | null;
    href?: string;
    avatar?: string | null;
    color?: string;
    variant?: 'card' | 'list';
    highlightTop?: boolean;
  }
  let {
    name,
    subtitle,
    rank = null,
    level = null,
    href,
    avatar = null,
    color,
    variant = 'card',
    highlightTop = true,
  }: Props = $props();
  const top = $derived(highlightTop && rank !== null && rank <= 3);
</script>

{#snippet body()}
  <span class="rk" aria-hidden="true">{rank ?? '\u{2013}'}</span>
  <span class="sr">{rank === null ? 'Unranked ' : `Rank ${rank} `}</span>
  <Avatar src={avatar} {name} color={top ? 'var(--gold)' : color} decorative />
  <span class="who"><b>{name}</b>{#if subtitle}<span>{subtitle}</span>{/if}</span>
  {#if level !== null}<span class="lv"><small>Level</small> <b>{level}</b></span>{/if}
{/snippet}

{#if href}
  <a class={['prow', variant, top && 'top']} {href} style:--cc={color ?? 'var(--edge)'}>{@render body()}</a>
{:else}
  <div class={['prow', variant, top && 'top']} style:--cc={color ?? 'var(--edge)'}>{@render body()}</div>
{/if}

<style>
  /* A glass plate with a cast bar in the class colour down the left. */
  .prow { display: flex; align-items: center; gap: var(--s-3); min-width: 0; padding: var(--s-2) var(--s-3) var(--s-2) calc(var(--s-3) + 3px); border-radius: var(--radius); color: var(--fg); text-decoration: none; border: 1px solid; border-color: #4e3a24 #3a2a18 #2a1f14 #050403; background: linear-gradient(180deg, color-mix(in srgb, var(--cc) 70%, #fff), var(--cc) 35%, color-mix(in srgb, var(--cc) 55%, #000)) 0 0 / 3px 100% no-repeat, var(--grain), var(--glass); box-shadow: 0 0 0 1px #050403, var(--bevel); }
  a.prow:hover { border-color: var(--gold-hi) var(--gold) #8a6a3e #050403; background: linear-gradient(180deg, color-mix(in srgb, var(--cc) 70%, #fff), var(--cc) 35%, color-mix(in srgb, var(--cc) 55%, #000)) 0 0 / 3px 100% no-repeat, radial-gradient(ellipse 45% 120% at 0% 50%, color-mix(in srgb, var(--cc) 16%, transparent), transparent 75%), var(--grain), var(--glass); }
  /* Each compact row draws the divider above itself, so a list needs no wrapper rule. */
  /* Engraved: a dark line with a faint lit line under it. */
  .list { padding: var(--s-2) var(--s-1); border: 0; border-top: 1px solid #2a1f14; border-radius: 0; background: transparent; box-shadow: inset 0 1px 0 rgba(236, 217, 166, .04); }
  .list:first-child { border-top-color: transparent; box-shadow: none; }
  a.list:hover { border-color: transparent; border-top-color: #2a1f14; background: radial-gradient(ellipse 45% 120% at 0% 50%, color-mix(in srgb, var(--cc) 14%, transparent), transparent 75%); }
  a.list:first-child:hover { border-top-color: transparent; }
  .list .who span { color: var(--muted); }
  /* Compact rows show the bare number; the word is still read aloud. */
  .list .lv small { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  .rk { flex: none; width: 2ch; color: var(--muted); font: var(--t-sm) var(--font-display); text-align: center; font-variant-numeric: tabular-nums; text-shadow: 0 1px 0 #000; }
  .top .rk { color: var(--gold-hi); text-shadow: 0 1px 0 #000, 0 0 8px rgba(220, 194, 138, .45); }
  .who { display: grid; flex: 1; min-width: 0; line-height: 1.35; }
  .who b { font-weight: 600; overflow-wrap: anywhere; text-shadow: 0 1px 0 #000; }
  .who span { color: color-mix(in srgb, var(--cc) 40%, var(--muted)); font-size: var(--t-sm); }
  .lv { display: grid; justify-items: end; flex: none; line-height: 1.1; }
  .lv small { color: var(--muted); font: var(--t-xs) var(--font-display); letter-spacing: var(--track); }
  .lv b { color: var(--gold-hi); font: 400 var(--t-lg) var(--font-display); background: var(--metal-gold-text) 0 0 / 100% 1.2em; -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent; line-height: 1.2; filter: drop-shadow(0 1px 0 #000); }
</style>
