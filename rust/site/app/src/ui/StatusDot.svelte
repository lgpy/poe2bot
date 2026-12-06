<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    tone?: 'ok' | 'idle' | 'bad';
    children: Snippet;
  }
  let { tone = 'ok', children }: Props = $props();
  const words = { ok: 'OK', idle: 'Idle', bad: 'Problem' };
  const word = $derived(words[tone]);
</script>

<span class={['sd', tone]}><span class="sr">{`${word} `}</span>{@render children()}</span>

<style>
  .sd { display: inline-flex; align-items: center; gap: var(--s-2); color: var(--muted); font-size: var(--t-sm); white-space: nowrap; }
  .sd::before { content: ""; width: 6px; height: 6px; flex: none; transform: rotate(45deg); background: var(--faint); }
  .ok::before { background: var(--ok); box-shadow: 0 0 6px var(--ok); }
  .bad::before { background: var(--bad); box-shadow: 0 0 6px var(--bad); }
</style>
