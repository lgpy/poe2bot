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
  :global([data-ui='button']) {
    display: inline-flex; align-items: center; justify-content: center; gap: var(--s-2);
    min-height: var(--control-h); padding: 0 var(--s-5); border: 1px solid var(--edge); border-radius: var(--radius);
    background: var(--panel-2); color: var(--parchment); cursor: pointer; text-decoration: none; white-space: nowrap;
    font: var(--t-md)/1 var(--font-display); letter-spacing: var(--track-wide);
    transition: color .15s var(--ease), border-color .15s var(--ease), background-color .15s var(--ease);
  }
  :global([data-ui='button']:hover) { color: var(--gold-hi); border-color: var(--gold); }
  :global([data-ui='button'][data-disabled]) { opacity: .45; cursor: default; }
  :global([data-ui='button'][data-disabled]:hover) { color: var(--parchment); border-color: var(--edge); }
  :global([data-ui='button'][data-size='sm']) { min-height: 30px; padding: 0 var(--s-3); font-size: var(--t-sm); letter-spacing: var(--track); }
  :global([data-ui='button'][data-block]) { display: flex; width: 100%; }
  :global([data-ui='button'][data-variant='primary']) { background: var(--raised); border-color: var(--gold); color: var(--gold-hi); }
  :global([data-ui='button'][data-variant='primary']:hover) { border-color: var(--gold-hi); color: var(--fg); }
  :global([data-ui='button'][data-variant='ghost']) { background: transparent; border-color: transparent; color: var(--muted); }
  :global([data-ui='button'][data-variant='ghost']:hover) { border-color: var(--edge); color: var(--parchment); }
  :global([data-ui='button'][data-variant='danger']) { background: var(--bad-tint); border-color: var(--bad); color: var(--bad-text); }
  :global([data-ui='button'][data-variant='danger']:hover) { border-color: var(--bad-text); color: var(--fg); }
  .ic { display: inline-flex; }
  @media (max-width: 767px) { :global([data-ui='button']) { min-height: 44px; } }
</style>
