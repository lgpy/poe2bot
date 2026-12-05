<script lang="ts">
  import { Avatar, AvatarFallback, AvatarImage } from '@ui-sdk/svelte/avatar';

  interface Props {
    src: string | null;
    size?: 'sm' | 'md' | 'lg';
    lazy?: boolean;
  }
  let { src, size = 'md', lazy = true }: Props = $props();
</script>

<Avatar class="ui-th {size}" aria-hidden="true">
  {#if src}<AvatarImage {src} alt="" loading={lazy ? 'lazy' : undefined} />{/if}
  <AvatarFallback><span class="ph"></span></AvatarFallback>
</Avatar>

<style>
  :global(.ui-th) { display: inline-grid; place-items: center; flex: none; background: var(--well); border: 1px solid var(--line); border-radius: var(--radius); }
  :global(.ui-th.sm) { width: 32px; height: 32px; border: 0; background: transparent; }
  :global(.ui-th.md) { width: 72px; height: 72px; }
  :global(.ui-th.lg) { width: 112px; height: 112px; }
  :global(.ui-th img) { max-width: 85%; max-height: 90%; object-fit: contain; }
  :global(.ui-th [data-slot="avatar-fallback"]) { display: grid; place-items: center; width: 100%; height: 100%; }
  .ph { width: 60%; height: 60%; border: 1px dashed var(--line-2); background: repeating-linear-gradient(45deg, transparent 0 5px, rgba(184, 151, 90, .05) 5px 10px); }
  :global(.ui-th.sm) .ph { width: 100%; height: 100%; }
</style>
