<script lang="ts">
  interface Props {
    steps: { key: string; text: string }[];
  }
  let { steps }: Props = $props();
</script>

<!-- VoiceOver drops a list role from a list-style: none list unless it is asked for. -->
<ol class="sl" role="list">
  {#each steps as step, i (step.key)}<li><span class="n" aria-hidden="true">{i + 1}</span><span>{step.text}</span></li>{/each}
</ol>

<style>
  .sl { display: grid; gap: var(--s-2); margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: baseline; gap: var(--s-3); color: var(--fg); }
  .n { flex: none; display: inline-grid; place-items: center; width: 22px; height: 22px; border: 1px solid var(--bronze); color: var(--gold-hi); font: var(--t-sm)/1 var(--font-display); }
</style>
