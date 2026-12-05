<script lang="ts">
  interface Props {
    stats: { value: number; label: string }[];
  }
  let { stats }: Props = $props();
</script>

<ul class="st">
  {#each stats as s (s.label)}<li><b>{s.value}</b> {s.label}</li>{/each}
</ul>

<style>
  .st { display: flex; flex-wrap: wrap; gap: var(--s-1) var(--s-3); margin: 0; padding: 0; list-style: none; color: var(--muted); font-size: var(--t-sm); }
  b { color: var(--fg); font-weight: 600; font-variant-numeric: tabular-nums; }
</style>
