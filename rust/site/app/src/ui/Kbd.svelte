<script lang="ts">
  interface Props {
    key: string;
  }
  let { key }: Props = $props();
</script>

<kbd class="kb">{key}</kbd>

<style>
  /* A small raised metal cap. */
  .kb { display: inline-block; min-width: 1.6em; padding: 0 5px; border: 1px solid; border-color: #a5815a var(--edge) #3a2a18 var(--edge); border-bottom-width: 2px; border-radius: var(--radius); background: linear-gradient(180deg, #2a241c, #15120f); box-shadow: 0 0 0 1px #050403, inset 0 1px 0 rgba(236, 217, 166, .15); color: var(--parchment); font: var(--t-xs)/1.6 var(--font-mono); text-align: center; text-shadow: 0 1px 0 #000; }
</style>
