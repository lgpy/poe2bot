<script lang="ts">
  interface Props {
    /** A path that has been through safePath(). */
    src: string | null;
    lazy?: boolean;
  }
  let { src, lazy = true }: Props = $props();

  let failed = $state<string | null>(null);
</script>

{#if src && failed !== src}
  <img {src} alt="" loading={lazy ? 'lazy' : undefined} onerror={() => (failed = src)}>
{:else}
  <span class="ph" aria-hidden="true"></span>
{/if}
