<script lang="ts">
  import Tooltip from '../../ui/Tooltip.svelte';

  interface Props {
    text: string;
  }
  let { text }: Props = $props();
</script>

<Tooltip {text}>
  {#snippet render({ props, state, children })}
    <a {...props} href="#players">{@render children?.(state)}</a>
  {/snippet}
  The Director
</Tooltip>
