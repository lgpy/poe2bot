<script lang="ts">
  interface Props {
    /** A path that has been through safePath(). */
    src: string | null;
    lazy?: boolean;
    /** The placeholder matches the 32px table pictures. */
    small?: boolean;
  }
  let { src, lazy = true, small = false }: Props = $props();

  let failed = $state<string | null>(null);
</script>

{#if src && failed !== src}
  <img {src} alt="" loading={lazy ? 'lazy' : undefined} onerror={() => (failed = src)}>
{:else}
  <span class={['ph', small && 'sm']} aria-hidden="true"></span>
{/if}
