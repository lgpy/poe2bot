<script lang="ts">
  import { playerHref, type Wanter } from '../lib/data';
  import { keyed } from '../lib/keys';

  interface Props {
    wanters: Wanter[];
  }
  let { wanters }: Props = $props();

  const sorted = $derived(
    keyed(
      [...wanters].sort((a, b) => a.p.localeCompare(b.p)),
      (w) => w.id,
    ),
  );
</script>

{#snippet name(w: Wanter)}<span class="name">{w.p}{w.rem > 1 ? ` \u{d7}${w.rem}` : ''}</span>{/snippet}

{#each sorted as { key, row }, i (key)}{i ? ', ' : ''}{@const href = playerHref(row.id)}{#if href}<a class="plink" {href}>{@render name(row)}</a>{:else}{@render name(row)}{/if}{/each}
