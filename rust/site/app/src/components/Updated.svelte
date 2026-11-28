<script lang="ts">
  import { Tooltip, TooltipContent, TooltipTrigger } from '@ui-sdk/svelte/tooltip';
  import { useApp } from '../lib/app-state.svelte';
  import { relTime } from '../lib/text';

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
  {#if generated === null}
    <span class="plain">{plain}</span>
  {:else}
    <!-- toggleable: the full time is the only thing a press does, so a tap can show it. -->
    <Tooltip toggleable>
      <TooltipTrigger>{phone ? when : `Updated ${when}`}</TooltipTrigger>
      <TooltipContent side="bottom" align="end" sideOffset={6} collisionPadding={8}>
        {new Date(generated).toLocaleString()}
      </TooltipContent>
    </Tooltip>
  {/if}
</div>

<style>
  .upd { display: flex; align-items: center; gap: 6px; color: var(--muted); font-size: 12px; font-variant-numeric: tabular-nums; }
  .upd::before { content: ""; width: 7px; height: 7px; border-radius: 50%; background: var(--faint); }
  :global(body[data-state="ready"]) .upd::before { background: var(--ok); }
  :global(body[data-state="error"]) .upd::before { background: var(--bad); }
  .upd :global([data-slot="tooltip-trigger"]) { min-height: 24px; padding: 0; background: none; border: 0; border-radius: 4px; color: inherit; font: inherit; cursor: help; }
  .upd :global([data-slot="tooltip-content"]) { margin: 0; padding: 6px 10px; background: var(--raised); border: 1px solid var(--line-2); border-radius: 6px; color: var(--fg); font: 12px/1.4 var(--font-body); }
  .upd-phone { display: none; }
  @media (max-width: 767px) {
    .upd-phone { display: flex; justify-content: flex-end; margin: -21px 0 -7px; }
    .upd-phone :global([data-slot="tooltip-trigger"]) { min-height: 44px; min-width: 44px; text-align: right; }
    /* As tall as the button, so the negative margins fit these states too. */
    .upd-phone .plain { display: flex; align-items: center; min-height: 44px; }
  }
</style>
