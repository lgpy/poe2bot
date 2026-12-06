<script lang="ts">
  import CopyButton from './CopyButton.svelte';

  interface Props {
    text: string;
    what: string;
  }
  let { text, what }: Props = $props();
</script>

<div class="cf">
  <code>{text}</code>
  <CopyButton {text} {what} />
</div>

<style>
  /* The sunk well from .ui-field. */
  .cf { display: flex; align-items: center; gap: var(--s-3); padding: var(--s-2) var(--s-2) var(--s-2) var(--s-4); background: var(--grain), linear-gradient(180deg, #040404, #0a0908); border: 1px solid; border-color: #5a4329 var(--edge) #a5815a var(--edge); border-radius: var(--radius); box-shadow: inset 0 2px 4px rgba(0, 0, 0, .85), 0 1px 0 rgba(236, 217, 166, .06); }
  code { flex: 1; min-width: 0; overflow-wrap: anywhere; color: var(--parchment); font: var(--t-sm) var(--font-mono); user-select: all; }
</style>
