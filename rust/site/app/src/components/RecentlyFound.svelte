<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import { LEFT, playerHref } from '../lib/data';
  import { relTime } from '../lib/text';
  import FeedEntry from '../ui/FeedEntry.svelte';
  import FeedList from '../ui/FeedList.svelte';
  import SectionHeading from '../ui/SectionHeading.svelte';
  import TextLink from '../ui/TextLink.svelte';

  // The column shows this many; the Found uniques view shows them all.
  const RECENT = 20;

  const app = useApp();
  // data.json has no id for a find, so who, what and when make the key; the count covers twins.
  const recent = $derived.by(() => {
    const seen = new Map<string, number>();
    return (app.data?.found ?? []).slice(0, RECENT).map((found) => {
      const id = `${found.id}|${found.name}|${found.at}`;
      const n = seen.get(id) ?? 0;
      seen.set(id, n + 1);
      return { key: `${id}|${n}`, found };
    });
  });
</script>

<aside class="found" aria-labelledby="found-h">
  <SectionHeading text="Recently found" id="found-h" />
  <FeedList>
    {#if app.status === 'loading'}
      <li class="fempty">Loading&hellip;</li>
    {:else if app.status === 'ready'}
      {#each recent as { key, found } (key)}
        {@const who = app.data?.names.get(found.id) ?? LEFT}
        {@const href = playerHref(found.id)}
        {#snippet meta()}
          {#if href}<a class="plink" {href}>{who}</a>{:else}{who}{/if}{#if found.at !== null}{' \u{b7} '}<time datetime={new Date(found.at).toISOString()} title={new Date(found.at).toLocaleString()}>{relTime(found.at, app.now)}</time>{/if}
        {/snippet}
        <FeedEntry name={found.name} img={found.img} href={found.wiki ?? undefined} {meta} />
      {:else}
        <li class="fempty">None yet. Paste in #found-uniques.</li>
      {/each}
      {#if recent.length}
        <li class="all"><TextLink href="#found-all">All found uniques</TextLink></li>
      {/if}
    {/if}
  </FeedList>
</aside>

<style>
  aside.found { grid-area: found; min-width: 0; padding: var(--s-5) var(--s-6) var(--s-6); border-top: 1px solid var(--line); }
  :global(body[data-page="home"]) aside.found { display: none; }
  aside.found :global(.sh) { margin-top: 0; }
  .fempty { color: var(--muted); font-size: var(--t-sm); }
  .plink { color: var(--muted); }
  .plink:hover { color: var(--parchment); }
  @media (min-width: 1100px) {
    aside.found { padding: var(--s-6) var(--s-5); border-top: 0; border-left: 1px solid var(--line); background: linear-gradient(90deg, rgba(0, 0, 0, .25), transparent 40%); }
  }
  @media (max-width: 767px) {
    aside.found { padding: var(--s-5) max(16px, env(safe-area-inset-right, 0px)) var(--s-6) max(16px, env(safe-area-inset-left, 0px)); }
    .plink { display: inline-flex; align-items: center; min-height: 44px; min-width: 44px; }
    .all :global(a) { min-height: 44px; }
  }
</style>
