<script lang="ts">
  import { Progress, ProgressIndicator, ProgressLabel, ProgressTrack } from '@ui-sdk/svelte/progress';

  interface Props {
    label?: string;
  }
  let { label = 'Loading' }: Props = $props();
</script>

<Progress value={null} class="ui-sp">
  <ProgressLabel class="ui-sp-label">{label}</ProgressLabel>
  <ProgressTrack class="ui-sp-track"><ProgressIndicator class="ui-sp-mark" /></ProgressTrack>
</Progress>

<style>
  :global(.ui-sp) { display: inline-flex; align-items: center; gap: var(--s-3); color: var(--muted); font: var(--t-sm) var(--font-display); letter-spacing: var(--track); }
  :global(.ui-sp-label) { color: inherit; font: inherit; letter-spacing: inherit; }
  :global(.ui-sp-track) { display: grid; flex: none; place-items: center; width: 10px; height: 10px; }
  :global(.ui-sp-mark) { width: 100%; height: 100%; border: 1px solid var(--gold-hi); box-shadow: 0 0 6px rgba(220, 194, 138, .4), inset 0 0 4px rgba(220, 194, 138, .3); transform: rotate(45deg); }
  @media (prefers-reduced-motion: no-preference) {
    :global(.ui-sp-mark) { animation: turn 1.2s var(--ease) infinite; }
    @keyframes turn { to { transform: rotate(405deg); } }
  }
</style>
