<script lang="ts">
  import { onMount } from 'svelte';
  import Strip from '../ui/Strip.svelte';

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

<Strip>
  {#if left > 0}
    1.0 launches in <span class="strip-value">{time}</span>
  {:else}
    1.0 is live! <a href={PATCH_NOTES_URL} target="_blank" rel="noopener noreferrer">Patch notes</a>
  {/if}
</Strip>

<style>
  a { color: var(--gold-hi); }
</style>
