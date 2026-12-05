<script lang="ts">
  interface Props {
    key: string;
  }
  let { key }: Props = $props();
</script>

<kbd class="kb">{key}</kbd>

<style>
  .kb { display: inline-block; min-width: 1.6em; padding: 0 5px; border: 1px solid var(--edge); border-bottom-width: 2px; border-radius: var(--radius); background: var(--panel-2); color: var(--muted); font: var(--t-xs)/1.6 var(--font-mono); text-align: center; }
</style>
