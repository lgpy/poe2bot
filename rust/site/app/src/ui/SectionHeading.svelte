<script lang="ts">
  interface Props {
    text: string;
    count?: number;
    tone?: 'default' | 'core' | 'nice';
    level?: 2 | 3;
    id?: string;
  }
  let { text, count, tone = 'default', level = 2, id }: Props = $props();
</script>

{#if level === 2}
  <h2 class={['sh', tone]} {id}>{text}{#if count !== undefined}{' '}<span class="ct">&middot; {count}</span>{/if}</h2>
{:else}
  <h3 class={['sh', tone, 'l3']} {id}>{text}{#if count !== undefined}{' '}<span class="ct">&middot; {count}</span>{/if}</h3>
{/if}

<style>
  /* A cast-metal diamond, the label and count, then an engraved rule (a lit line over a dark
     cut) that fades out to the right. Group headings (h3) get a smaller bronze diamond. */
  .sh { display: flex; align-items: baseline; gap: var(--s-2); margin: var(--s-6) 0 var(--s-3); color: var(--parchment); font: 400 var(--t-md)/1.3 var(--font-display); letter-spacing: var(--track-wide); text-shadow: 0 1px 0 #000; }
  .sh::before { content: ""; flex: none; align-self: center; width: 7px; height: 7px; margin: 0 4px 0 2px; transform: rotate(45deg); background: var(--metal-gold); box-shadow: 0 0 0 1px #050403; }
  .sh::after {
    content: ""; flex: 1; align-self: center; min-width: 24px; height: 2px; margin-left: var(--s-2);
    background: linear-gradient(90deg, rgba(184, 151, 90, .75), transparent) top / 100% 1px no-repeat,
      linear-gradient(90deg, #000, transparent) bottom / 100% 1px no-repeat;
  }
  .l3 { margin: var(--s-4) 0 var(--s-2); color: var(--muted); font-size: var(--t-sm); }
  .l3::before { width: 5px; height: 5px; background: var(--metal-bronze); }
  .l3::after { background: linear-gradient(90deg, rgba(122, 92, 58, .9), transparent) top / 100% 1px no-repeat, linear-gradient(90deg, #000, transparent) bottom / 100% 1px no-repeat; }
  .core { color: var(--core); }
  .nice { color: var(--nice); }
  .ct { color: var(--faint); font: var(--t-sm) var(--font-body); letter-spacing: 0; font-variant-numeric: tabular-nums; }
</style>
