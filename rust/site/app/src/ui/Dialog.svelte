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
  /* A vignetted backdrop: darkest at the edges. */
  :global(.ui-dlg-back) { position: fixed; inset: 0; background: radial-gradient(ellipse 80% 70% at 50% 45%, rgba(0, 0, 0, .55), rgba(0, 0, 0, .88)); }
  :global(.ui-dlg) {
    position: fixed; inset: 0; width: min(520px, calc(100% - 24px)); height: fit-content;
    max-height: calc(100dvh - 32px); margin: auto; padding: var(--s-5); overflow-y: auto;
    /* An open dialog is the page's focal point, so it wears the gold rail. */
    background: var(--grain), rgba(22, 20, 18, .97); border: var(--rail-width) solid; border-color: var(--rail-color); border-radius: var(--radius); color: var(--fg);
    font: var(--t-md)/1.55 var(--font-body); box-shadow: var(--rail-shadow), var(--bevel), var(--shadow-pop);
    transition: opacity .15s var(--ease), scale .15s var(--ease);
  }
  :global(.ui-dlg[data-starting-style]), :global(.ui-dlg[data-ending-style]) { opacity: 0; scale: .98; }
  :global(.ui-dlg:focus) { outline: 1px solid var(--gold); outline-offset: -1px; }
  /* The title on a dark bevelled band across the top, over a gold rule; engraved letters. */
  .hd {
    display: flex; align-items: center; justify-content: space-between; gap: var(--s-3);
    margin: calc(-1 * var(--s-5)) calc(-1 * var(--s-5)) var(--s-4); padding: var(--s-3) var(--s-5);
    background: linear-gradient(180deg, #2a241c, #16130f); border-bottom: 1px solid; border-image: var(--rule-gold) 1; box-shadow: inset 0 1px 0 rgba(236, 217, 166, .1);
  }
  .hd :global([data-slot='dialog-title']) {
    margin: 0; color: var(--gold-hi); font: 400 var(--t-xl)/1.2 var(--font-display); letter-spacing: .08em;
    background: var(--metal-gold-text) 0 0 / 100% 1.2em; -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent;
    filter: drop-shadow(0 -1px 0 rgba(0, 0, 0, .9)) drop-shadow(0 1px 0 rgba(236, 217, 166, .18));
  }
  :global([data-slot='dialog-description']) { margin: 0 0 var(--s-4); color: var(--muted); }
</style>
