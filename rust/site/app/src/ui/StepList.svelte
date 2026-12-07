<script lang="ts">
  interface Props {
    steps: { key: string; text: string }[];
  }
  let { steps }: Props = $props();
</script>

<!-- VoiceOver drops a list role from a list-style: none list unless it is asked for. -->
<ol class="sl" role="list">
  {#each steps as step, i (step.key)}<li><span class="n" aria-hidden="true">{i + 1}</span><span class="tx">{step.text}</span></li>{/each}
</ol>

<style>
  .sl { display: grid; margin: 0; padding: 0; list-style: none; }
  li { position: relative; display: grid; grid-template-columns: 26px minmax(0, 1fr); align-items: center; gap: var(--s-3); min-height: 40px; padding: var(--s-2) 0; }
  /* One engraved rail through the markers, open at both ends. */
  li::before { content: ""; position: absolute; left: 13px; top: 0; bottom: 0; width: 1px; background: linear-gradient(180deg, #3a2a18, #6e5434 45%, #3a2a18); box-shadow: 1px 0 0 #000; }
  li:first-child::before { top: 50%; }
  li:last-child::before { bottom: 50%; }
  /* The number sits upright on a cast-gold diamond, in the body face at a readable size. */
  .n { position: relative; z-index: 1; display: grid; place-items: center; width: 26px; height: 26px; color: #1a120a; font: 600 13px/1 var(--font-body); font-variant-numeric: lining-nums; text-shadow: 0 1px 0 rgba(255, 240, 200, .35); }
  .n::before { content: ""; position: absolute; inset: 3px; z-index: -1; transform: rotate(45deg); background: var(--metal-gold); box-shadow: 0 0 0 1px #050403, 0 0 8px rgba(220, 194, 138, .18); }
  .tx { color: var(--fg); overflow-wrap: anywhere; }
</style>
