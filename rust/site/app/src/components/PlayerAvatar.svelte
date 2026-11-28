<script lang="ts">
  interface Props {
    /** A path that has been through safePath(); nothing is shown without one. */
    src: string | undefined;
    size?: number;
  }
  let { src, size = 26 }: Props = $props();
</script>

<!-- A player's Discord picture. Decorative: their name is written beside it. -->
{#if src}
  <img class="avatar" {src} alt="" width={size} height={size} loading="lazy" />
{/if}

<style>
  .avatar { flex: none; border-radius: 50%; background: var(--well); object-fit: cover; }
</style>
