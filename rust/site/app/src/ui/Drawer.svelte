<script lang="ts">
  import { Drawer, DrawerBackdrop, DrawerClose, DrawerContent, DrawerDescription, DrawerTitle } from '@ui-sdk/svelte/drawer';
  import type { ComponentProps, Snippet } from 'svelte';
  import Button from './Button.svelte';

  type Focus = ComponentProps<typeof DrawerContent>;

  interface Props {
    open: boolean;
    onclose: () => void;
    title: string;
    titleTone?: 'default' | 'unique';
    description?: string;
    initialFocus?: Focus['initialFocus'];
    finalFocus?: Focus['finalFocus'];
    children: Snippet;
  }
  let { open, onclose, title, titleTone = 'default', description, initialFocus = 'content', finalFocus, children }: Props = $props();
</script>

<!-- A function binding: in ui-sdk beta.17, a controlled `open` computed from other state opens
     the drawer only once. -->
<Drawer side="right" bind:open={() => open, (next) => { if (!next) onclose(); }}>
  <DrawerBackdrop class="ui-drw-back" />
  <DrawerContent class="ui-drw" {initialFocus} {finalFocus}>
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
  /* A vignetted backdrop, as for Dialog. */
  :global(.ui-drw-back) { position: fixed; inset: 0; background: radial-gradient(ellipse 80% 70% at 50% 45%, rgba(0, 0, 0, .55), rgba(0, 0, 0, .88)); }
  :global(.ui-drw) {
    width: min(420px, 100%); padding: var(--s-5); overflow-y: auto;
    /* The gold rail runs down the inner edge only. */
    background: var(--grain), rgba(20, 18, 16, .98); border: 0; border-inline-start: 3px solid; border-image: linear-gradient(180deg, #e2cb93, #b8975a 30%, #86683d) 1; color: var(--fg);
    font: var(--t-md)/1.55 var(--font-body); box-shadow: -1px 0 0 #050403, -10px 0 30px rgba(0, 0, 0, .6);
  }
  .hd {
    display: flex; align-items: flex-start; justify-content: space-between; gap: var(--s-3);
    margin: calc(-1 * var(--s-5)) calc(-1 * var(--s-5)) var(--s-4); padding: var(--s-3) var(--s-5);
    background: linear-gradient(180deg, #2a241c, #16130f); border-bottom: 1px solid; border-image: var(--rule-gold) 1; box-shadow: inset 0 1px 0 rgba(236, 217, 166, .1);
  }
  /* Engraved gold, except a unique's name, which keeps its rarity colour with a faint glow. */
  .hd :global([data-slot='drawer-title']) {
    margin: 0; color: var(--gold-hi); font: 400 var(--t-xl)/1.2 var(--font-display); letter-spacing: .08em; overflow-wrap: anywhere;
    background: var(--metal-gold-text) 0 0 / 100% 1.2em; -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent;
    filter: drop-shadow(0 -1px 0 rgba(0, 0, 0, .9)) drop-shadow(0 1px 0 rgba(236, 217, 166, .18));
  }
  .hd :global([data-slot='drawer-title'][data-tone='unique']) { color: var(--unique); background: none; -webkit-text-fill-color: currentColor; filter: none; letter-spacing: .06em; text-shadow: 0 1px 0 #000, 0 0 14px rgba(200, 128, 60, .3); }
  :global(.ui-drw [data-slot='drawer-description']) { margin: 0 0 var(--s-4); color: var(--muted); }
</style>
