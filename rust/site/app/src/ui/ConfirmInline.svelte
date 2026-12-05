<script lang="ts">
  import Button from './Button.svelte';

  interface Props {
    message: string;
    keepLabel?: string;
    confirmLabel: string;
    subject?: string;
    onkeep: () => void;
    onconfirm: () => void;
    busy?: boolean;
    label: string;
  }
  let { message, keepLabel = 'Keep it', confirmLabel, subject, onkeep, onconfirm, busy = false, label }: Props = $props();

  let group = $state<HTMLElement | null>(null);
  const messageId = $props.id();
  // The safe answer takes focus, so a stray Enter keeps the thing.
  $effect(() => {
    group?.querySelector<HTMLElement>('button')?.focus();
  });
</script>

<div class="ci" role="group" aria-label={label} aria-describedby={messageId} bind:this={group}>
  <span class="ms" id={messageId}>{message}</span>
  <div class="ac">
    <Button size="sm" aria-describedby={messageId} onclick={onkeep}>{keepLabel}{@render suffix()}</Button>
    <Button variant="danger" size="sm" disabled={busy} data-agent-confirm={message} onclick={onconfirm}>{confirmLabel}{@render suffix()}</Button>
  </div>
</div>

{#snippet suffix()}{#if subject}<span class="sr">: {subject}</span>{/if}{/snippet}

<style>
  .ci { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-2) var(--s-3); padding: var(--s-3); background: var(--bad-tint); border: 1px solid var(--bad); border-radius: var(--radius); }
  .ms { flex: 1 1 260px; min-width: 0; font-size: var(--t-sm); }
  .ac { display: flex; flex-wrap: wrap; gap: var(--s-2); margin-left: auto; }
  @media (max-width: 767px) { .ac, .ac > :global(*) { width: 100%; } }
</style>
