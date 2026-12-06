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
  .blink { display: inline-flex; align-items: center; gap: 4px; color: var(--gold); font: var(--t-sm) var(--font-display); letter-spacing: var(--track); text-decoration: none; white-space: nowrap; }
  .blink:hover { color: var(--gold-hi); text-decoration: underline; text-underline-offset: 3px; }
  .blink::after { content: "\2197"; }
  .none { color: var(--faint); font-style: italic; }
  @media (max-width: 767px) {
    .blink { min-height: 44px; }
  }
</style>
