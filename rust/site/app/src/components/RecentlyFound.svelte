<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import FoundEntry from './FoundEntry.svelte';

  /** The column shows this many; the Found uniques view shows them all. */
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
  <h2 class="sec" id="found-h">Recently found</h2>
  <ol>
    {#if app.status === 'loading'}
      <li class="fempty">Loading&hellip;</li>
    {:else if app.status === 'ready'}
      {#each recent as entry (entry.key)}
        <FoundEntry found={entry.found} />
      {:else}
        <li class="fempty">Nothing found yet. Paste a unique in #found-uniques on Discord when you get one.</li>
      {/each}
      {#if recent.length}
        <li class="fempty"><a href="#found-all">See all found uniques</a></li>
      {/if}
    {/if}
  </ol>
</aside>

<style>
  aside.found { grid-area: found; min-width: 0; padding: 20px 32px 32px; border-top: 1px solid var(--line); }
  :global(body[data-page="home"]) aside.found { display: none; }
  h2.sec { margin: 0 0 14px; }
  ol { list-style: none; margin: 0; padding: 0; display: grid; gap: 14px; }
  .fempty { color: var(--muted); font-size: 13px; }
  .fempty a { color: var(--muted); text-decoration: none; }
  .fempty a:hover { color: var(--fg); text-decoration: underline; }
  @media (min-width: 1100px) {
    aside.found { padding: 28px 24px; border-top: 0; border-left: 1px solid var(--line); }
  }
  @media (max-width: 767px) {
    aside.found { padding: 20px max(16px, env(safe-area-inset-right, 0px)) 32px max(16px, env(safe-area-inset-left, 0px)); }
    .fempty a { display: flex; align-items: center; min-height: 44px; }
  }
</style>
