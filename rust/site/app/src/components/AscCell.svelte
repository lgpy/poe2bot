<script lang="ts">
  import { ascLabel, ccClass, classIcon } from '../lib/classes';
  import type { Build, LeagueData } from '../lib/data';
  import Thumb from './Thumb.svelte';

  interface Props {
    data: LeagueData;
    build: Build;
  }
  let { data, build }: Props = $props();

  const icon = $derived(classIcon(data, build.cls));
</script>

<!-- A build's class picture and ascendancy, in the class colour. -->
<span class={['cell', ccClass(build.cls)]}>
  {#if icon}<Thumb src={icon} lazy={false} />{/if}
  <span class="asc">{ascLabel(build)}</span>
</span>

<style>
  .cell { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .cell > :global(img) { width: 22px; height: 22px; flex: none; object-fit: contain; }
  .asc { color: var(--cc, var(--muted)); }
</style>
