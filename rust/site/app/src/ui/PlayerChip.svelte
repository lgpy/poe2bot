<script lang="ts">
  interface Props {
    name: string;
    color?: string;
    href?: string;
    plain?: boolean;
  }
  let { name, color, href, plain = false }: Props = $props();
</script>

{#if href}
  <a class="pc" data-plain={plain ? '' : undefined} {href} style:--cc={color ?? 'var(--edge)'}>{name}</a>
{:else}
  <span class="pc" data-plain={plain ? '' : undefined} style:--cc={color ?? 'var(--edge)'}>{name}</span>
{/if}

<style>
  /* A small plate tinted with the class colour, lit from above. */
  .pc {
    display: inline-block; margin: 2px 0; padding: 1px var(--s-2); border: 1px solid; border-radius: var(--radius);
    border-color: color-mix(in srgb, var(--cc) 60%, var(--edge)) color-mix(in srgb, var(--cc) 50%, var(--edge)) color-mix(in srgb, var(--cc) 35%, #000) color-mix(in srgb, var(--cc) 50%, var(--edge));
    background: linear-gradient(180deg, color-mix(in srgb, var(--cc) 16%, #15120f), color-mix(in srgb, var(--cc) 6%, #070707));
    box-shadow: 0 0 0 1px #050403, inset 0 1px 0 rgba(255, 255, 255, .05);
    color: color-mix(in srgb, var(--cc) 35%, var(--fg)); font-size: var(--t-sm); line-height: 1.5; text-decoration: none; white-space: nowrap; text-shadow: 0 1px 0 #000;
  }
  a.pc:hover { border-color: var(--cc); color: var(--fg); box-shadow: 0 0 0 1px #050403, 0 0 8px color-mix(in srgb, var(--cc) 35%, transparent); }
  .pc[data-plain] {
    display: inline;
    margin: 0;
    padding: 0;
    border: 0;
    background: none;
    box-shadow: none;
    color: color-mix(in srgb, var(--cc) 55%, var(--fg));
    font-size: inherit;
    white-space: normal;
  }
  a.pc[data-plain]:hover, a.pc[data-plain]:focus-visible { color: var(--fg); text-decoration: underline; text-underline-offset: 3px; border-color: transparent; box-shadow: none; }
  /* Inline names keep no box of their own: the underline marks hover and focus. */
  a.pc[data-plain]:focus-visible { outline: none; color: var(--gold-hi); text-decoration-thickness: 2px; }
</style>
