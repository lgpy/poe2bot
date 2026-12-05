<script lang="ts">
  interface Props {
    name: string;
    color?: string;
    href?: string;
  }
  let { name, color, href }: Props = $props();
</script>

{#if href}
  <a class="pc" {href} style:--cc={color ?? 'var(--edge)'}>{name}</a>
{:else}
  <span class="pc" style:--cc={color ?? 'var(--edge)'}>{name}</span>
{/if}

<style>
  .pc { display: inline-block; margin: 2px 0; padding: 1px var(--s-2); border: 1px solid color-mix(in srgb, var(--cc) 50%, var(--edge)); border-radius: var(--radius); background: color-mix(in srgb, var(--cc) 10%, var(--well)); color: color-mix(in srgb, var(--cc) 35%, var(--fg)); font-size: var(--t-sm); line-height: 1.5; text-decoration: none; white-space: nowrap; }
  a.pc:hover { border-color: var(--cc); color: var(--fg); }
</style>
