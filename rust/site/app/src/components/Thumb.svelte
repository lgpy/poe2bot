<script lang="ts">
  interface Props {
    /** A path that has been through safePath(). */
    src: string | null;
  }
  let { src }: Props = $props();

  let failed = $state<string | null>(null);
</script>

{#if src && failed !== src}
  <img {src} alt="" loading="lazy" onerror={() => (failed = src)}>
{:else}
  <span class="ph" aria-hidden="true"></span>
{/if}
