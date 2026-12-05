<script lang="ts">
  interface Props {
    text: string;
    count?: number;
    tone?: 'default' | 'core' | 'nice';
    level?: 2 | 3;
  }
  let { text, count, tone = 'default', level = 2 }: Props = $props();
</script>

{#if level === 2}
  <h2 class={['sh', tone]}>{text}{#if count !== undefined}<span class="ct">&middot; {count}</span>{/if}</h2>
{:else}
  <h3 class={['sh', tone, 'l3']}>{text}{#if count !== undefined}<span class="ct">&middot; {count}</span>{/if}</h3>
{/if}

<style>
  .sh { display: flex; align-items: baseline; gap: var(--s-2); margin: var(--s-6) 0 var(--s-3); color: var(--parchment); font: 400 var(--t-md)/1.3 var(--font-display); letter-spacing: var(--track-wide); }
  .l3 { margin: var(--s-4) 0 var(--s-2); color: var(--muted); font-size: var(--t-sm); }
  .core { color: var(--core); }
  .nice { color: var(--nice); }
  .ct { color: var(--faint); font: var(--t-sm) var(--font-body); letter-spacing: 0; font-variant-numeric: tabular-nums; }
</style>
