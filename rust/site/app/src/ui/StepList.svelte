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
  /* The number sits upright on a cast-gold diamond. */
  .n { position: relative; z-index: 0; flex: none; display: inline-grid; place-items: center; width: 22px; height: 22px; color: #1a120a; font: var(--t-sm)/1 var(--font-display); text-shadow: 0 1px 0 rgba(255, 240, 200, .4); }
  .n::before { content: ""; position: absolute; inset: 2px; z-index: -1; transform: rotate(45deg); background: var(--metal-gold); box-shadow: 0 0 0 1px #050403; }
</style>
