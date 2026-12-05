<script lang="ts">
  import Button from './Button.svelte';

  interface Props {
    text: string;
    what: string;
    label?: string;
    size?: 'md' | 'sm';
  }
  let { text, what, label = 'Copy', size = 'sm' }: Props = $props();

  let result = $state<'idle' | 'copied' | 'failed'>('idle');
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
      result = 'copied';
    } catch {
      result = 'failed';
    }
    clearTimeout(timer);
    timer = setTimeout(() => (result = 'idle'), 1600);
  }

  $effect(() => () => clearTimeout(timer));
</script>

<Button {size} onclick={copy} aria-label="{label} {what}" data-state={result}>
  {label}
  {#if result === 'copied'}
    <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" aria-hidden="true"><path d="M4 12l6 6L20 6" /></svg>
  {:else if result === 'failed'}
    <span aria-hidden="true">&times;</span>
  {/if}
</Button>
<span class="sr" aria-live="polite">{result === 'copied' ? `Copied ${what}` : result === 'failed' ? `Couldn\u{2019}t copy ${what}` : ''}</span>

<style>
  :global([data-ui='button'][data-state='copied']) { color: var(--ok); border-color: var(--ok); }
  :global([data-ui='button'][data-state='failed']) { color: var(--bad-text); border-color: var(--bad); }
</style>
