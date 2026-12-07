<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import { LEFT, playerHref, type Found } from '../lib/data';
  import { relTime } from '../lib/text';
  import FeedEntry from '../ui/FeedEntry.svelte';

  interface Props {
    found: Found;
  }
  let { found }: Props = $props();

  const app = useApp();
  const who = $derived(app.data?.names.get(found.id) ?? LEFT);
  const href = $derived(playerHref(found.id));
</script>

<!-- A find in a feed: the unique (linking to the wiki), then who found it and when. -->
{#snippet meta()}
  {#if href}<a class="plink" {href}>{who}</a>{:else}{who}{/if}{#if found.at !== null}{' \u{b7} '}<time datetime={new Date(found.at).toISOString()} title={new Date(found.at).toLocaleString()}>{relTime(found.at, app.now)}</time>{/if}
{/snippet}

<FeedEntry name={found.name} img={found.img} href={found.wiki ?? undefined} {meta} />

<style>
  .plink { color: var(--muted); }
  .plink:hover { color: var(--parchment); }
  @media (max-width: 767px) {
    /* A bigger tap area without making the name wider or the line taller. */
    .plink { position: relative; }
    .plink::after { content: ""; position: absolute; inset: -12px -10px; }
  }
</style>
