<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import { classAt } from '../lib/classes';
  import { playerHref, type Wanter } from '../lib/data';
  import { keyed } from '../lib/keys';
  import { classColor } from '../ui/colors';
  import PlayerChip from '../ui/PlayerChip.svelte';

  interface Props {
    wanters: Wanter[];
    plain?: boolean;
  }
  let { wanters, plain = false }: Props = $props();

  const app = useApp();
  const sorted = $derived(
    keyed(
      [...wanters].sort((a, b) => a.p.localeCompare(b.p)),
      (w) => w.id,
    ),
  );
</script>

{#each sorted as { key, row }, i (key)}{i ? (plain ? ', ' : ' ') : ''}{@const cls = app.data ? classAt(app.data, row.id, null) : ''}<PlayerChip
    name="{row.p}{row.rem > 1 ? ` \u{d7}${row.rem}` : ''}"
    {plain}
    color={classColor(cls)}
    href={playerHref(row.id) ?? undefined}
  />{/each}
