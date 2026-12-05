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
  .cf { display: flex; align-items: center; gap: var(--s-3); padding: var(--s-2) var(--s-2) var(--s-2) var(--s-4); background: var(--well); border: 1px solid var(--line); border-radius: var(--radius); }
  code { flex: 1; min-width: 0; overflow-wrap: anywhere; color: var(--parchment); font: var(--t-sm) var(--font-mono); user-select: all; }
</style>
