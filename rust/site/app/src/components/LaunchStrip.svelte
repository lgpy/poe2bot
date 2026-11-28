<script lang="ts">
  import { onMount } from 'svelte';

  // Path of Exile 2 1.0: 11 December 2026 at 8 PM GMT (12 PM PST). Change this if it moves.
  const LAUNCH_AT = Date.UTC(2026, 11, 11, 20, 0, 0);
  const PATCH_NOTES_URL = 'https://www.pathofexile.com/forum/view-forum/patch-notes';

  let now = $state(Date.now());
  const left = $derived(LAUNCH_AT - now);
  const time = $derived.by(() => {
    const s = Math.floor(left / 1000);
    const days = Math.floor(s / 86400);
    const hours = Math.floor((s % 86400) / 3600);
    const minutes = Math.floor((s % 3600) / 60);
    return `${days}d ${hours}h ${minutes}m ${String(s % 60).padStart(2, '0')}s`;
  });

  onMount(() => {
    if (left <= 0) return;
    const timer = setInterval(() => {
      now = Date.now();
      // Once it's live the strip never changes again.
      if (LAUNCH_AT - now <= 0) clearInterval(timer);
    }, 1000);
    return () => clearInterval(timer);
  });
</script>

<div class="launch">
  <span class="muted">{left > 0 ? 'Path of Exile 2 1.0 launches in' : 'Path of Exile 2 1.0 is live!'}</span>
  <b class="launch-time">{left > 0 ? time : ''}</b>
  <span class="muted">
    {#if left <= 0}<a href={PATCH_NOTES_URL} target="_blank" rel="noopener noreferrer">Read the patch notes</a>{/if}
  </span>
</div>

<style>
  .launch { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: center; gap: 2px 10px; padding: 8px 16px; background: var(--panel); border-bottom: 1px solid var(--line); font-size: 13px; text-align: center; }
  .launch-time { font: 600 14px var(--font-display); font-variant-numeric: tabular-nums; }
  .muted { color: var(--muted); }
</style>
