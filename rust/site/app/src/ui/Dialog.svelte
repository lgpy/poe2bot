<script lang="ts">
  import { Dialog, DialogBackdrop, DialogClose, DialogContent, DialogDescription, DialogTitle, DialogTrigger } from '@ui-sdk/svelte/dialog';
  import type { Snippet } from 'svelte';
  import Button from './Button.svelte';

  interface Props {
    title: string;
    description?: string;
    trigger: string;
    triggerVariant?: 'primary' | 'secondary';
    open?: boolean;
    onopenchange?: (open: boolean) => void;
    children: Snippet;
  }
  let { title, description, trigger, triggerVariant = 'primary', open, onopenchange, children }: Props = $props();
</script>

<Dialog {...open === undefined ? {} : { open }} onOpenChange={(next) => onopenchange?.(next)}>
  <DialogTrigger>
    {#snippet render({ props })}
      <Button {...props} variant={triggerVariant}>{trigger}</Button>
    {/snippet}
  </DialogTrigger>
  <DialogBackdrop class="ui-dlg-back" />
  <DialogContent class="ui-dlg" initialFocus="content">
    <div class="hd">
      <DialogTitle>{title}</DialogTitle>
      <DialogClose>
        {#snippet render({ props })}
          <Button {...props} variant="ghost" size="sm">Close</Button>
        {/snippet}
      </DialogClose>
    </div>
    {#if description}<DialogDescription>{description}</DialogDescription>{/if}
    {@render children()}
  </DialogContent>
</Dialog>

<style>
  :global(.ui-dlg-back) { position: fixed; inset: 0; background: rgba(0, 0, 0, .7); }
  :global(.ui-dlg) {
    position: fixed; inset: 0; width: min(520px, calc(100% - 24px)); height: fit-content;
    max-height: calc(100dvh - 32px); margin: auto; padding: var(--s-5); overflow-y: auto;
    background: var(--panel); border: 1px solid var(--bronze); border-radius: var(--radius); color: var(--fg);
    font: var(--t-md)/1.55 var(--font-body); box-shadow: var(--shadow-pop);
    transition: opacity .15s var(--ease), scale .15s var(--ease);
  }
  :global(.ui-dlg[data-starting-style]), :global(.ui-dlg[data-ending-style]) { opacity: 0; scale: .98; }
  :global(.ui-dlg:focus) { outline: 1px solid var(--gold); outline-offset: -1px; }
  .hd { display: flex; align-items: center; justify-content: space-between; gap: var(--s-3); margin-bottom: var(--s-4); }
  .hd :global([data-slot='dialog-title']) { margin: 0; color: var(--gold-hi); font: 400 var(--t-xl)/1.2 var(--font-display); letter-spacing: var(--track); }
  :global([data-slot='dialog-description']) { margin: 0 0 var(--s-4); color: var(--muted); }
</style>
