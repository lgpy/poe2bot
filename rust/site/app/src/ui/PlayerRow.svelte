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
  {#if level !== null}<span class="lv"><small>Level</small><b>{level}</b></span>{/if}
{/snippet}

{#if href}
  <a class={['prow', variant, top && 'top']} {href} style:--cc={color ?? 'var(--edge)'}>{@render body()}</a>
{:else}
  <div class={['prow', variant, top && 'top']} style:--cc={color ?? 'var(--edge)'}>{@render body()}</div>
{/if}

<style>
  .prow { display: flex; align-items: center; gap: var(--s-3); min-width: 0; padding: var(--s-2) var(--s-3); border: 1px solid transparent; border-left: 2px solid var(--cc); border-radius: var(--radius); background: var(--panel); color: var(--fg); text-decoration: none; }
  a.prow:hover { background: var(--panel-2); border-color: var(--line); border-left-color: var(--cc); }
  /* Each compact row draws the divider above itself, so a list needs no wrapper rule. */
  .list { padding: var(--s-2) var(--s-1); border: 0; border-top: 1px solid var(--line); border-radius: 0; background: transparent; }
  .list:first-child { border-top-color: transparent; }
  a.list:hover { border-color: transparent; border-top-color: var(--line); }
  a.list:first-child:hover { border-top-color: transparent; }
  .list .who span { color: var(--muted); }
  .rk { flex: none; width: 2ch; color: var(--muted); font: var(--t-sm) var(--font-display); text-align: center; font-variant-numeric: tabular-nums; }
  .top .rk { color: var(--gold-hi); }
  .who { display: grid; flex: 1; min-width: 0; line-height: 1.35; }
  .who b { font-weight: 600; overflow-wrap: anywhere; }
  .who span { color: color-mix(in srgb, var(--cc) 40%, var(--muted)); font-size: var(--t-sm); }
  .lv { display: grid; justify-items: end; flex: none; line-height: 1.1; }
  .lv small { color: var(--muted); font: var(--t-xs) var(--font-display); letter-spacing: var(--track); }
  .lv b { color: var(--gold-hi); font: 400 var(--t-lg) var(--font-display); }
</style>
