<script lang="ts">
  import type { PartProps } from '@ui-sdk/svelte';
  import { Tooltip, TooltipContent, TooltipTrigger } from '@ui-sdk/svelte/tooltip';
  import type { TooltipTriggerState } from '@ui-sdk/svelte/tooltip';
  import type { Snippet } from 'svelte';

  interface Props {
    text: string;
    render?: PartProps<'button', TooltipTriggerState>['render'];
    children: Snippet;
  }
  let { text, render, children }: Props = $props();
</script>

<Tooltip toggleable>
  <TooltipTrigger {...(render ? {} : { 'data-ui': 'tooltip-trigger' })} {render}>
    {@render children()}
  </TooltipTrigger>
  <TooltipContent side="bottom" sideOffset={6} collisionPadding={8}>{text}</TooltipContent>
</Tooltip>

<style>
  :global([data-ui='tooltip-trigger']) {
    display: inline; margin: 0; padding: 0; background: none; border: 0;
    color: inherit; font: inherit; cursor: pointer;
    text-decoration: underline dotted var(--edge); text-underline-offset: 3px;
  }
</style>
