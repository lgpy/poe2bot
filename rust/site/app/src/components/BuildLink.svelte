<script lang="ts">
  import type { Build } from '../lib/data';

  interface Props {
    build: Build;
  }
  let { build }: Props = $props();
</script>

{#if build.link}
  <a class="blink" href={build.link} target="_blank" rel="noopener noreferrer">Open<span class="sr">{' '}build {build.name}</span></a>
{:else}
  <span class="none">None</span>
{/if}

<style>
  .blink { display: inline-flex; align-items: center; gap: 4px; color: var(--unique); text-decoration: none; white-space: nowrap; }
  .blink:hover { text-decoration: underline; }
  .blink::after { content: "\2197"; }
  .none { color: var(--muted); }
  @media (max-width: 767px) {
    .blink { min-height: 44px; }
  }
</style>
