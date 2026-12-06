<script lang="ts">
  import { Avatar, AvatarFallback, AvatarImage } from '@ui-sdk/svelte/avatar';
  import { ASK_AGAIN_MS, MOST_ASKS } from '../lib/pictures';

  interface Props {
    src: string | null;
    size?: 'sm' | 'md' | 'lg';
    lazy?: boolean;
    alt?: string;
  }
  let { src, size = 'md', lazy = true, alt }: Props = $props();

  // The bot can have a new picture before the published site does, so a failed one is asked for
  // again for a while. Each try mounts a fresh image.
  let tries = $state({ src: '', n: 0 });
  let timer: ReturnType<typeof setTimeout> | undefined;
  const attempt = $derived(tries.src === src ? tries.n : 0);
  function failed() {
    if (!src || attempt >= MOST_ASKS) return;
    const at = src;
    clearTimeout(timer);
    timer = setTimeout(() => (tries = { src: at, n: attempt + 1 }), ASK_AGAIN_MS);
  }
  $effect(() => () => clearTimeout(timer));
</script>

<Avatar class="ui-th {size}" aria-hidden={alt ? undefined : 'true'} onLoadingStatusChange={(status) => status === 'error' && failed()}>
  {#if src}{#key attempt}<AvatarImage {src} alt={alt ?? ''} loading={lazy ? 'lazy' : undefined} />{/key}{/if}
  <AvatarFallback><span class="blank"></span></AvatarFallback>
</Avatar>

<style>
  :global(.ui-th) { display: inline-grid; grid-template: 100% / 100%; place-items: center; flex: none; overflow: hidden; background: var(--well); border: 1px solid var(--line); border-radius: var(--radius); }
  /* A sunk well with a faint light behind the item. The small size sits in rows, bare. */
  :global(.ui-th:not(.sm)) { background: radial-gradient(circle at 50% 45%, rgba(220, 194, 138, .08), transparent 65%), linear-gradient(180deg, #030303, #0a0908); border-color: #2a1f14 #3a2a18 #4e3a24 #3a2a18; box-shadow: inset 0 2px 6px rgba(0, 0, 0, .9), 0 1px 0 rgba(236, 217, 166, .05); }
  :global(.ui-th.sm) { width: 32px; height: 32px; border: 0; background: transparent; }
  :global(.ui-th.md) { width: 72px; height: 72px; }
  :global(.ui-th.lg) { width: 112px; height: 112px; }
  :global(.ui-th img) { width: 85%; height: 90%; object-fit: contain; }
  :global(.ui-th [data-slot="avatar-fallback"]) { display: grid; place-items: center; width: 100%; height: 100%; }
  .blank { width: 60%; height: 60%; border: 1px dashed var(--line-2); background: repeating-linear-gradient(45deg, transparent 0 5px, rgba(184, 151, 90, .05) 5px 10px); }
  :global(.ui-th.sm) .blank { width: 100%; height: 100%; }
</style>
