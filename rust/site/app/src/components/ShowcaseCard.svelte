<script lang="ts">
  import { ccClass, classIcon } from '../lib/classes';
  import { nameOf, playerHref, type LeagueData, type Mod, type Showcased } from '../lib/data';
  import { keyed } from '../lib/keys';
  import { currentBuild } from '../lib/players';
  import { labelTerms, modTerms, terms, type Part } from '../lib/terms';
  import { useApp } from '../lib/app-state.svelte';
  import { singular } from '../lib/text';
  import { whisperTarget, whisperText } from '../lib/whisper';
  import ClassSigil from './ClassSigil.svelte';
  import CopyButton from './CopyButton.svelte';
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
    const current = currentBuild(builds);
    const main = current?.cls ?? '';
    // Their pick names its own ascendancy; otherwise any they have in that class.
    const asc = current?.playing ? current.asc : builds.find((b) => b.cls === main && b.asc)?.asc;
    return { icon: classIcon(data, main), cc: ccClass(main), asc: asc || main };
  });
  const app = useApp();
  // The poster's character to whisper in game; not on your own cards.
  const mine = $derived(app?.me?.signedIn === true && app.me.player === entry.id);
  const target = $derived(mine ? '' : whisperTarget(data, entry.id));
  const hasRequirements = $derived(!!entry.requires || entry.ilvl !== null || !!entry.sockets);
  // The game lists a granted skill on its own, above the other modifiers.
  const isGrant = (m: Mod) => m.text.startsWith('Grants Skill: ');
  const grants = $derived([...entry.implicits, ...entry.mods].filter(isGrant));
  const implicits = $derived(entry.implicits.filter((m) => !isGrant(m)));
  const mods = $derived(entry.mods.filter((m) => !isGrant(m)));
  const day = (ms: number) => new Date(ms).toLocaleDateString(undefined, { day: 'numeric', month: 'short' });
</script>

<!-- Kept on one line: any space between the pieces would show up in the item's text. -->
{#snippet marked(parts: Part[])}{#each parts as part, i (i)}{#if part.term}<span class="kw">{part.text}</span>{:else}{part.text}{/if}{/each}{/snippet}

{#snippet modLines(mods: Mod[])}
  {#each keyed(mods, (m) => `${m.kind}|${m.text}`) as { key, row } (key)}
    {@const tag = [
      row.tier !== null ? `T${row.tier}` : '',
      row.kind === 'fractured' || row.kind === 'desecrated' ? row.kind.toUpperCase() : '',
    ]
      .filter(Boolean)
      .join(' ')}
    <div class={['m', row.kind]}>{@render marked(modTerms(row.text, row.marked))}{#if tag}<span class="t">{tag}</span>{/if}</div>
  {/each}
{/snippet}

<!-- The poster in the site's look, then the item as the game shows it. -->
<article class={['tip', entry.rarity]}>
  <div class={['poster', poster.cc && ['tinted', poster.cc]]}>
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
    {#if target}
      <span class="whisper" title="Copies a whisper to {target} to paste in game">
        <CopyButton text={whisperText(target)} what="whisper to {target}" label="Whisper" />
      </span>
    {/if}
  </div>
  <div class="item">
    <div class="hd">
      <div class="nm">{entry.name}</div>
      {#if entry.base && entry.base !== entry.name}<div class="bs">{entry.base}</div>{/if}
    </div>
    <div class="art"><Thumb src={entry.img} /></div>
    <!-- As in game: close lines, with a small gap around the skill, modifiers and footer text. -->
    <div class="bd">
      <div class="block">
        <div class="p">{singular(entry.cls)}</div>
        {#each keyed(entry.props, (p) => p.name) as { key, row } (key)}
          <div class="p">{@render marked(labelTerms(row.name))}: <b class={{ aug: row.aug }}>{row.value}</b></div>
        {/each}
      </div>
      {#if hasRequirements}
        <div class="block">
          {#if entry.requires}
            <div class="p">Requires: <b class={{ aug: entry.reqAug }}>{@render marked(terms(entry.requires))}</b></div>
          {/if}
          {#if entry.ilvl !== null || entry.sockets}
            <div class="p">
              {#if entry.ilvl !== null}Item Level: <b>{entry.ilvl}</b>{/if}{#if entry.ilvl !== null && entry.sockets}{'\u{a0} \u{b7} \u{a0}'}{/if}{#if entry.sockets}Sockets: <b>{entry.sockets}</b>{/if}
            </div>
          {/if}
        </div>
      {/if}
      {#if implicits.length}
        <div class="block">{@render modLines(implicits)}</div>
      {/if}
      {#if grants.length}
        <div class="sep"></div>
        <div class="block">
          {#each keyed(grants, (m) => m.text) as { key, row } (key)}
            <div class="grant">Grants Skill: <b>{@render marked(terms(row.text.slice('Grants Skill: '.length)))}</b></div>
          {/each}
        </div>
      {/if}
      {#if mods.length}
        <div class="sep"></div>
        <div class="block">{@render modLines(mods)}</div>
      {/if}
      {#if entry.flavour}
        <div class="sep"></div>
        <div class="fl">{entry.flavour}</div>
      {/if}
      {#if entry.corrupted}
        <div class="sep"></div>
        <div class="cr"><span class="kw">Corrupted</span></div>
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
  /* A soft wash of the poster's class colour (--cc, from global.css). */
  .poster.tinted { background: color-mix(in srgb, var(--cc) 22%, var(--panel)); border-bottom-color: color-mix(in srgb, var(--cc) 45%, var(--line)); }
  .poster.tinted .psub { color: color-mix(in srgb, var(--cc) 45%, var(--fg)); }
  .poster.tinted :global(.sigil) { box-shadow: 0 0 0 1px var(--cc); }
  .pwho { display: flex; flex-direction: column; min-width: 0; }
  .pnm { color: var(--fg); font-weight: 600; text-decoration: none; overflow-wrap: anywhere; }
  .pnm:hover { text-decoration: underline; }
  .psub { color: var(--muted); font-size: 12px; }
  .whisper { margin-left: auto; display: flex; }
  .whisper :global(button) { min-height: 30px; padding: 0 10px; font-size: 13px; }
  /* The item itself keeps the game's look: black box, rarity name, mod colours. */
  .item { background: var(--well); font-family: 'Fontin SmallCaps', var(--font-display), sans-serif; font-synthesis: style; letter-spacing: 0.2px; }
  .hd { padding: 10px 14px 8px; text-align: center; border-bottom: 1px solid var(--line); }
  .nm { font-size: 20px; line-height: 1.2; color: var(--rc); overflow-wrap: anywhere; }
  .bs { font-size: 20px; line-height: 1.2; color: var(--rc); }
  .art { display: grid; place-items: center; padding: 12px 0 2px; }
  .art :global(img) { max-height: 110px; max-width: 120px; }
  .art :global(.ph) { width: 64px; height: 64px; }
  .bd { padding: 4px 14px 12px; text-align: center; font-size: 16px; line-height: 1.3; overflow-wrap: anywhere; }
  .sep { height: 5px; }
  .p, .grant { color: #7f7f7f; }
  .p b, .grant b { color: #fff; font-weight: 400; }
  .p b.aug { color: #8888ff; }
  .m { color: #8888ff; }
  .t { margin-left: 5px; font: 500 10px var(--font-mono); letter-spacing: 0; color: var(--faint); vertical-align: 1px; white-space: nowrap; }
  .m.fractured { color: #a29162; }
  .m.desecrated .t { color: #c2643e; }
  .m.rune, .m.enchant { color: #9ad1e3; }
  .cr { color: #d20000; }
  /* The game's underline: thin, a little below the text and dimmer than it. */
  .kw { text-decoration: underline 1px color-mix(in srgb, currentColor 55%, transparent); text-underline-offset: 3px; text-decoration-skip-ink: none; }
  .fl { color: #a38d6d; font-style: italic; white-space: pre-line; }
  .note { padding: 10px 12px; border-top: 1px solid var(--line); color: var(--muted); font-size: 13px; overflow-wrap: anywhere; }
  @media (max-width: 767px) {
    .pnm { display: inline-flex; align-items: center; min-height: 44px; }
  }
</style>
