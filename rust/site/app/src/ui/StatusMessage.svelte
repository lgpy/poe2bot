<script lang="ts">
  interface Props {
    message: string;
    tone?: 'info' | 'danger';
    label?: string;
  }
  let { message, tone = 'info', label = 'Status' }: Props = $props();
</script>

<p class={['sm', tone]} role="status" aria-label={label}>{message}</p>

<style>
  /* Its line is reserved, so saying "Saved" doesn't push what sits below it. */
  .sm { margin: 0; min-height: 1.5em; color: var(--muted); font-size: var(--t-sm); }
  .danger { color: var(--bad-text); }
</style>
