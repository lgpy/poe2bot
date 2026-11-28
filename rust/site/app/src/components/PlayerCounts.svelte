<script lang="ts">
  import type { PlayerInfo } from '../lib/players';

  interface Props {
    info: PlayerInfo;
  }
  let { info }: Props = $props();
</script>

<div class="counts">
  <span><b>{info.builds.length}</b> {info.builds.length === 1 ? 'build' : 'builds'}</span>
  <span class="c"><b>{info.core.length}</b> build-enabling</span>
  <span class="n"><b>{info.nice.length}</b> nice to have</span>
  <span><b>{info.farms.length}</b> {info.farms.length === 1 ? 'farm' : 'farms'}</span>
</div>

<style>
  .counts { display: flex; flex-wrap: wrap; gap: 4px 12px; margin-top: 8px; color: var(--muted); font-size: 12px; }
  b { color: var(--fg); font: 600 14px var(--font-display); font-variant-numeric: tabular-nums; }
  .c b { color: var(--core); }
  .n b { color: var(--nice); }
</style>
