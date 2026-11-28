<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import { LEFT, playerHref, type Found } from '../lib/data';
  import { relTime } from '../lib/text';
  import Thumb from './Thumb.svelte';

  interface Props {
    found: Found;
  }
  let { found }: Props = $props();

  const app = useApp();
  const who = $derived(app.data?.names.get(found.id) ?? LEFT);
  const href = $derived(playerHref(found.id));
</script>

<li>
  <Thumb src={found.img} />
  <div>
    {#if found.wiki}
      <a class="fn" href={found.wiki} target="_blank" rel="noopener noreferrer">{found.name}</a>
    {:else}
      <span class="fn">{found.name}</span>
    {/if}
    <span class="fm">
      {#if href}<a class="plink" {href}>{who}</a>{:else}{who}{/if}{#if found.at !== null}{' \u{b7} '}<time datetime={new Date(found.at).toISOString()} title={new Date(found.at).toLocaleString()}>{relTime(found.at, app.now)}</time>{/if}
    </span>
  </div>
</li>

<style>
  li { display: grid; grid-template-columns: 36px minmax(0, 1fr); gap: 12px; align-items: center; }
  li :global(img), li :global(.ph) { width: 36px; height: 36px; object-fit: contain; }
  .fm { display: block; color: var(--muted); font-size: 12px; }
  @media (max-width: 767px) {
    .fm a { display: inline-flex; align-items: center; min-height: 44px; min-width: 44px; }
    a.fn { display: flex; align-items: center; min-height: 44px; }
  }
</style>
