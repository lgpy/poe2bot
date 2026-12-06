<script lang="ts">
  import { Button } from '@ui-sdk/svelte/button';
  import { Tooltip, TooltipContent, TooltipTrigger } from '@ui-sdk/svelte/tooltip';
  import type { ComponentProps, Snippet } from 'svelte';

  interface Props extends Omit<ComponentProps<typeof Button>, 'children' | 'render'> {
    label: string;
    variant?: 'framed' | 'plain';
    children: Snippet;
  }
  let { label, variant = 'framed', children, ...rest }: Props = $props();
</script>

<Tooltip>
  <TooltipTrigger>
    {#snippet render({ props })}
      <Button {...props} {...rest} aria-label={label} data-ui="icon-button" data-variant={variant}>{@render children()}</Button>
    {/snippet}
  </TooltipTrigger>
  <TooltipContent>{label}</TooltipContent>
</Tooltip>

<style>
  :global([data-ui='icon-button']) {
    display: inline-flex; align-items: center; justify-content: center; flex: none;
    width: var(--control-h); height: var(--control-h); padding: 0;
    /* The same plate as a secondary Button. */
    background: linear-gradient(180deg, #221e19, #141210); border: 1px solid; border-color: #a5815a var(--edge) #5a4329 var(--edge); border-radius: var(--radius); box-shadow: 0 0 0 1px #050403, var(--bevel);
    color: var(--parchment); cursor: pointer; text-decoration: none;
  }
  :global([data-ui='icon-button']:hover) { color: var(--gold-hi); border-color: var(--gold-hi) var(--gold) #6e5434 var(--gold); }
  :global([data-ui='icon-button'][data-disabled]) { opacity: .45; cursor: default; }
  :global([data-ui='icon-button'][data-variant='plain']) { background: transparent; border-color: transparent; box-shadow: none; }
  @media (max-width: 767px) { :global([data-ui='icon-button']) { width: 44px; height: 44px; } }
</style>
