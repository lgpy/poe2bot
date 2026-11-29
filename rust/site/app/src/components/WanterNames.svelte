<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import { classAt, ccClass } from '../lib/classes';
  import { playerHref, type Wanter } from '../lib/data';
  import { keyed } from '../lib/keys';

  interface Props {
    wanters: Wanter[];
  }
  let { wanters }: Props = $props();

  const app = useApp();
  const sorted = $derived(
    keyed(
      [...wanters].sort((a, b) => a.p.localeCompare(b.p)),
      (w) => w.id,
    ),
  );
</script>

<!-- Each name is a chip in the colour of the class on their newest build; grey without one. -->
{#snippet name(w: Wanter)}
  {@const cls = app.data ? classAt(app.data, w.id, null) : ''}
  <span class={['name', 'chip', ccClass(cls)]} title={cls || undefined}>{w.p}{w.rem > 1 ? ` \u{d7}${w.rem}` : ''}</span>
{/snippet}

{#each sorted as { key, row }, i (key)}{i ? ' ' : ''}{@const href = playerHref(row.id)}{#if href}<a class="plink" {href}>{@render name(row)}</a>{:else}{@render name(row)}{/if}{/each}

<style>
  .chip {
    display: inline-block; margin: 2px 0; padding: 1px 10px; border-radius: 99px; line-height: 1.5;
    border: 1px solid var(--cc, var(--line-2));
    background: color-mix(in srgb, var(--cc, var(--muted)) 18%, transparent);
    color: color-mix(in srgb, var(--cc, var(--fg)) 55%, #fff);
  }
  a.plink:hover { text-decoration: none; }
  a.plink:hover .chip { background: color-mix(in srgb, var(--cc, var(--muted)) 32%, transparent); }
</style>
