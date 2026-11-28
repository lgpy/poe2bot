<script lang="ts">
  import { classIcon } from '../lib/classes';
  import { nameOf, playerHref, type LeagueData, type Mod, type Showcased } from '../lib/data';
  import { keyed } from '../lib/keys';
  import { mainClass } from '../lib/players';
  import { singular } from '../lib/text';
  import ClassSigil from './ClassSigil.svelte';
  import Thumb from './Thumb.svelte';

  interface Props {
    data: LeagueData;
    entry: Showcased;
  }
  let { data, entry }: Props = $props();

  const who = $derived(nameOf(data, entry.id));
  const href = $derived(playerHref(entry.id));
  // The poster leads the card: their main class, and the ascendancy they play in it.
  const poster = $derived.by(() => {
    const builds = data.builds.filter((b) => b.id === entry.id);
    const main = mainClass(builds);
    return { icon: classIcon(data, main), asc: builds.find((b) => b.cls === main && b.asc)?.asc || main };
  });
  const hasRequirements = $derived(!!entry.requires || entry.ilvl !== null || !!entry.sockets);
  const day = (ms: number) => new Date(ms).toLocaleDateString(undefined, { day: 'numeric', month: 'short' });
</script>

{#snippet modLines(mods: Mod[])}
  {#each keyed(mods, (m) => `${m.kind}|${m.text}`) as { key, row } (key)}
    {@const tag = [
      row.tier !== null ? `T${row.tier}` : '',
      row.kind === 'fractured' || row.kind === 'desecrated' ? row.kind.toUpperCase() : '',
    ]
      .filter(Boolean)
      .join(' ')}
    <div class={['m', row.kind]}>{row.text}{#if tag}<span class="t">{tag}</span>{/if}</div>
  {/each}
{/snippet}

<!-- The poster in the site's look, then the item as the game shows it. -->
<article class={['tip', entry.rarity]}>
  <div class="poster">
    <ClassSigil icon={poster.icon} letter={who.charAt(0).toUpperCase() || '?'} />
    <div class="pwho">
      {#if href}<a class="pnm" {href}>{who}</a>{:else}{who}{/if}
      <span class="psub">
        {poster.asc ? `${poster.asc} \u{b7} ` : ''}{entry.source}
        {#if entry.at !== null}
          <time datetime={new Date(entry.at).toISOString()} title={new Date(entry.at).toLocaleString()}>{day(entry.at)}</time>
        {/if}
      </span>
    </div>
  </div>
  <div class="item">
    <div class="hd">
      <div class="nm">{entry.name}</div>
      {#if entry.base && entry.base !== entry.name}<div class="bs">{entry.base}</div>{/if}
    </div>
    <div class="art"><Thumb src={entry.img} /></div>
    <!-- Each block after the first gets a rule above it. -->
    <div class="bd">
      <div class="block">
        <div class="p">{singular(entry.cls)}</div>
        {#each keyed(entry.props, (p) => p.name) as { key, row } (key)}
          <div class="p">{row.name}: <b class={{ aug: row.aug }}>{row.value}</b></div>
        {/each}
      </div>
      {#if hasRequirements}
        <div class="sep"></div>
        <div class="block">
          {#if entry.requires}
            <div class="p">Requires <b class={{ aug: entry.reqAug }}>{entry.requires}</b></div>
          {/if}
          {#if entry.ilvl !== null || entry.sockets}
            <div class="p">
              {#if entry.ilvl !== null}Item Level: <b>{entry.ilvl}</b>{/if}{#if entry.ilvl !== null && entry.sockets}{'\u{a0} \u{b7} \u{a0}'}{/if}{#if entry.sockets}Sockets: <b>{entry.sockets}</b>{/if}
            </div>
          {/if}
        </div>
      {/if}
      {#if entry.implicits.length}
        <div class="sep"></div>
        <div class="block">{@render modLines(entry.implicits)}</div>
      {/if}
      {#if entry.mods.length}
        <div class="sep"></div>
        <div class="block">{@render modLines(entry.mods)}</div>
      {/if}
      {#if entry.flavour}
        <div class="sep"></div>
        <div class="fl">{entry.flavour}</div>
      {/if}
      {#if entry.corrupted}
        <div class="sep"></div>
        <div class="cr">Corrupted</div>
      {/if}
    </div>
  </div>
  {#if entry.note}<div class="note">{entry.note}</div>{/if}
</article>

<style>
  .tip { --rc: #c8c8c8; min-width: 0; overflow: hidden; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  .tip.rare { --rc: #e2c060; }
  .tip.unique { --rc: var(--unique); }
  .tip.magic { --rc: #8888ff; }
  .poster { display: flex; align-items: center; gap: 10px; padding: 10px 12px; border-bottom: 1px solid var(--line); }
  .pwho { display: flex; flex-direction: column; min-width: 0; }
  .pnm { color: var(--fg); font-weight: 600; text-decoration: none; overflow-wrap: anywhere; }
  .pnm:hover { text-decoration: underline; }
  .psub { color: var(--muted); font-size: 12px; }
  /* The item itself keeps the game's look: black box, rarity name, mod colours. */
  .item { background: var(--well); }
  .hd { padding: 10px 14px 8px; text-align: center; border-bottom: 1px solid var(--line); }
  .nm { font: 700 17px/1.2 var(--font-display); color: var(--rc); overflow-wrap: anywhere; }
  .bs { font: 600 14px/1.3 var(--font-display); color: var(--rc); }
  .art { display: grid; place-items: center; padding: 12px 0 2px; }
  .art :global(img) { max-height: 110px; max-width: 120px; }
  .art :global(.ph) { width: 64px; height: 64px; }
  .bd { padding: 4px 14px 12px; text-align: center; font-size: 13px; line-height: 1.45; overflow-wrap: anywhere; }
  .sep { width: 70%; height: 1px; margin: 7px auto; background: linear-gradient(90deg, transparent, color-mix(in srgb, var(--rc) 60%, transparent), transparent); }
  .p { color: #7f7f7f; }
  .p b { color: #fff; font-weight: 500; }
  .p b.aug { color: #8888ff; }
  .m { color: #8888ff; }
  .t { margin-left: 5px; font: 500 10px var(--font-mono); color: var(--faint); vertical-align: 1px; white-space: nowrap; }
  .m.fractured { color: #a29162; }
  .m.desecrated .t { color: #c2643e; }
  .m.rune, .m.enchant { color: #9ad1e3; }
  .cr { color: #d20000; }
  .fl { color: #a38d6d; font-style: italic; white-space: pre-line; }
  .note { padding: 10px 12px; border-top: 1px solid var(--line); color: var(--muted); font-size: 13px; overflow-wrap: anywhere; }
  @media (max-width: 767px) {
    .pnm { display: inline-flex; align-items: center; min-height: 44px; }
  }
</style>
