<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import { relTime } from '../lib/text';
  import StatusDot from '../ui/StatusDot.svelte';
  import Tooltip from '../ui/Tooltip.svelte';

  interface Props {
    /** The phone version drops the word "Updated" and sits above the page title. */
    phone?: boolean;
  }
  let { phone = false }: Props = $props();

  const app = useApp();
  const generated = $derived(app.data?.generatedAt ?? null);
  const when = $derived(generated === null ? '' : relTime(generated, app.now));
  const plain = $derived.by(() => {
    if (app.status === 'error') return "Couldn't load";
    if (app.status === 'loading') return phone ? '' : 'Loading\u{2026}';
    return 'Updated time unknown';
  });
</script>

<div class="upd" class:upd-phone={phone}>
  <StatusDot tone={app.status === 'ready' ? 'ok' : app.status === 'error' ? 'bad' : 'idle'}>
    {#if generated === null}
      <span class="plain">{plain}</span>
    {:else}
      <Tooltip text={new Date(generated).toLocaleString()}>{phone ? when : `Updated ${when}`}</Tooltip>
    {/if}
  </StatusDot>
</div>

<style>
  .upd { display: flex; align-items: center; font-variant-numeric: tabular-nums; }
  .upd :global([data-slot="tooltip-trigger"]) { min-height: 24px; text-decoration: none; cursor: help; }
  .upd-phone { display: none; }
  @media (max-width: 767px) {
    /* In the footer line, after the data credit: no row of its own above the title. */
    .upd-phone { display: inline-flex; margin-left: var(--s-2); vertical-align: middle; }
    .upd-phone :global([data-slot="tooltip-trigger"]) { min-height: 44px; min-width: 44px; text-align: right; }
    .upd-phone .plain { display: inline-flex; align-items: center; min-height: 44px; }
  }
</style>
