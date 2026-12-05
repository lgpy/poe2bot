<script lang="ts">
  import { Drawer, DrawerBackdrop, DrawerClose, DrawerContent, DrawerDescription, DrawerTitle } from '@ui-sdk/svelte/drawer';
  import type { Snippet } from 'svelte';
  import Button from './Button.svelte';

  interface Props {
    open: boolean;
    onclose: () => void;
    title: string;
    titleTone?: 'default' | 'unique';
    description?: string;
    children: Snippet;
  }
  let { open, onclose, title, titleTone = 'default', description, children }: Props = $props();
</script>

<!-- A function binding: in ui-sdk beta.17, a controlled `open` computed from other state opens
     the drawer only once. -->
<Drawer side="right" bind:open={() => open, (next) => { if (!next) onclose(); }}>
  <DrawerBackdrop class="ui-drw-back" />
  <DrawerContent class="ui-drw" initialFocus="content">
    <div class="hd">
      <DrawerTitle data-tone={titleTone}>{title}</DrawerTitle>
      <DrawerClose>
        {#snippet render({ props })}
          <Button {...props} variant="ghost" size="sm">Close</Button>
        {/snippet}
      </DrawerClose>
    </div>
    {#if description}<DrawerDescription>{description}</DrawerDescription>{/if}
    {@render children()}
  </DrawerContent>
</Drawer>

<style>
  :global(.ui-drw-back) { position: fixed; inset: 0; background: rgba(0, 0, 0, .6); }
  :global(.ui-drw) {
    width: min(420px, 100%); padding: var(--s-5); overflow-y: auto;
    background: var(--panel); border: 0; border-inline-start: 1px solid var(--bronze); color: var(--fg);
    font: var(--t-md)/1.55 var(--font-body); box-shadow: var(--shadow-pop);
  }
  .hd { display: flex; align-items: flex-start; justify-content: space-between; gap: var(--s-3); margin-bottom: var(--s-4); }
  .hd :global([data-slot='drawer-title']) { margin: 0; color: var(--gold-hi); font: 400 var(--t-xl)/1.2 var(--font-display); letter-spacing: var(--track); overflow-wrap: anywhere; }
  .hd :global([data-slot='drawer-title'][data-tone='unique']) { color: var(--unique); }
  :global(.ui-drw [data-slot='drawer-description']) { margin: 0 0 var(--s-4); color: var(--muted); }
</style>
