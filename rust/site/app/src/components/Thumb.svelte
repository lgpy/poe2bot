<script lang="ts">
  import { ASK_AGAIN_MS, MOST_ASKS } from '../lib/pictures';

  interface Props {
    /** A path that has been through safePath(). */
    src: string | null;
    lazy?: boolean;
    /** The placeholder matches the 32px table pictures. */
    small?: boolean;
  }
  let { src, lazy = true, small = false }: Props = $props();

  let failed = $state<string | null>(null);
  let tried = { src: '', times: 0 };

  // The bot can have a new picture before the published site does, so try again for a while.
  $effect(() => {
    if (!src || failed !== src) return;
    if (tried.src !== src) tried = { src, times: 0 };
    if (tried.times >= MOST_ASKS) return;
    const timer = setTimeout(() => {
      tried.times += 1;
      failed = null;
    }, ASK_AGAIN_MS);
    return () => clearTimeout(timer);
  });
</script>

{#if src && failed !== src}
  <img {src} alt="" loading={lazy ? 'lazy' : undefined} onerror={() => (failed = src)}>
{:else}
  <span class={['ph', small && 'sm']} aria-hidden="true"></span>
{/if}
