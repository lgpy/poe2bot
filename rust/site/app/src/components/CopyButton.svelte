<script lang="ts">
  interface Props {
    text: string;
    /** What is being copied, for screen readers: "Copy invite link". */
    what: string;
    /** The button's word before it's clicked. */
    label?: string;
  }
  let { text, what, label = 'Copy' }: Props = $props();

  let result = $state<'idle' | 'copied' | 'failed'>('idle');
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function copy() {
    clearTimeout(timer);
    try {
      await navigator.clipboard.writeText(text);
      result = 'copied';
    } catch {
      result = 'failed';
    }
    timer = setTimeout(() => (result = 'idle'), 2500);
  }
  $effect(() => () => clearTimeout(timer));
</script>

<button type="button" aria-label="Copy {what}" onclick={copy}>
  {result === 'copied' ? 'Copied' : result === 'failed' ? "Couldn't copy" : label}
</button>
<span class="sr" role="status">{result === 'copied' ? `Copied ${what}` : ''}</span>

<style>
  button { flex: none; min-height: 36px; padding: 0 14px; background: transparent; border: 1px solid var(--line-2); border-radius: 6px; color: var(--fg); font: inherit; cursor: pointer; }
  button:hover { background: var(--raised); }
  @media (max-width: 767px) {
    button { min-height: 44px; }
  }
</style>
