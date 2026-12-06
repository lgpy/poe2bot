<script lang="ts">
  import { Button } from '@ui-sdk/svelte/button';
  import type { ComponentProps, Snippet } from 'svelte';

  interface Props extends Omit<ComponentProps<typeof Button>, 'children' | 'render'> {
    variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
    size?: 'md' | 'sm';
    block?: boolean;
    href?: string;
    icon?: Snippet;
    children: Snippet;
  }
  let { variant = 'secondary', size = 'md', block = false, href, icon, children, ...rest }: Props = $props();
</script>

<Button data-ui="button" data-variant={variant} data-size={size} data-block={block || undefined} {...rest}>
  {#snippet render({ props })}
    {#if href}
      <a {...props} {href}>{@render content()}</a>
    {:else}
      <button {...props}>{@render content()}</button>
    {/if}
  {/snippet}
</Button>

{#snippet content()}
  {#if icon}<span class="ic">{@render icon()}</span>{/if}{@render children()}
{/snippet}

<style>
  /* A dark metal plate in a thin frame, with a black hairline outside it. Text sits engraved
     (a black shadow under it). Pressing swaps the raised bevel for a sunk one. */
  :global([data-ui='button']) {
    display: inline-flex; align-items: center; justify-content: center; gap: var(--s-2);
    min-height: var(--control-h); padding: 0 var(--s-5); border: 1px solid; border-color: #a5815a var(--edge) #5a4329 var(--edge); border-radius: var(--radius);
    background: linear-gradient(180deg, #221e19, #141210); box-shadow: 0 0 0 1px #050403, var(--bevel);
    color: var(--parchment); cursor: pointer; text-decoration: none; white-space: nowrap; text-shadow: 0 1px 0 #000;
    font: var(--t-md)/1 var(--font-display); letter-spacing: var(--track-wide);
    transition: color .15s var(--ease), border-color .15s var(--ease), box-shadow .15s var(--ease);
  }
  :global([data-ui='button']:hover) { color: var(--gold-hi); border-color: var(--gold-hi) var(--gold) #6e5434 var(--gold); box-shadow: 0 0 0 1px #050403, var(--bevel), inset 0 -10px 18px -8px rgba(220, 194, 138, .16); }
  :global([data-ui='button']:active) { box-shadow: 0 0 0 1px #050403, var(--bevel-sunk); }
  :global([data-ui='button'][data-disabled]) { opacity: .45; cursor: default; }
  :global([data-ui='button'][data-disabled]:hover) { color: var(--parchment); border-color: #a5815a var(--edge) #5a4329 var(--edge); box-shadow: 0 0 0 1px #050403, var(--bevel); }
  :global([data-ui='button'][data-size='sm']) { min-height: 30px; padding: 0 var(--s-3); font-size: var(--t-sm); letter-spacing: var(--track); }
  :global([data-ui='button'][data-block]) { display: flex; width: 100%; }
  /* Primary wears the same gold rail as a focal panel. */
  :global([data-ui='button'][data-variant='primary']) {
    border: var(--rail-width) solid; border-color: var(--rail-color);
    background: linear-gradient(180deg, #2e261c, #17130f); color: var(--gold-hi);
    box-shadow: 0 0 0 1px #050403, inset 0 0 0 1px rgba(0, 0, 0, .85), var(--bevel);
  }
  :global([data-ui='button'][data-variant='primary']:hover) { color: #f3e6c4; border-color: #f0dfb0 #d0b072 #9a7a48 #d0b072; box-shadow: 0 0 0 1px #050403, inset 0 0 0 1px rgba(0, 0, 0, .85), var(--bevel), inset 0 -12px 20px -8px rgba(220, 194, 138, .22); }
  :global([data-ui='button'][data-variant='primary']:active) { box-shadow: 0 0 0 1px #050403, inset 0 0 0 1px rgba(0, 0, 0, .85), var(--bevel-sunk); }
  :global([data-ui='button'][data-variant='ghost']) { background: transparent; border-color: transparent; box-shadow: none; color: var(--muted); }
  :global([data-ui='button'][data-variant='ghost']:hover) { background: rgba(36, 32, 27, .6); border-color: var(--line-2); box-shadow: none; color: var(--parchment); }
  :global([data-ui='button'][data-variant='danger']) { background: linear-gradient(180deg, #2a1315, #160b0c); border-color: #b03a38 var(--crimson) #4e1012 var(--crimson); color: var(--bad-text); }
  :global([data-ui='button'][data-variant='danger']:hover) { border-color: var(--bad-text) var(--crimson-hi) #6a1518 var(--crimson-hi); color: var(--fg); box-shadow: 0 0 0 1px #050403, var(--bevel), inset 0 -10px 18px -8px rgba(192, 66, 63, .22); }
  .ic { display: inline-flex; }
  @media (max-width: 767px) { :global([data-ui='button']) { min-height: 44px; } }
</style>
