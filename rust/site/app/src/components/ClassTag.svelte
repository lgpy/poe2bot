<script lang="ts">
  import { classColor } from '../ui/colors';

  interface Props {
    // The class, which picks the colour.
    cls: string;
    // What the tag says: the ascendancy, or the class.
    text: string;
    // The class picture, when there is one.
    icon?: string | null;
  }
  let { cls, text, icon = null }: Props = $props();

  let broken = $state<string | null>(null);
</script>

<!-- A class's picture and name on a plate tinted with its colour. -->
<span class="ct" style:--cc={classColor(cls) ?? 'var(--edge)'}>
  {#if icon && broken !== icon}<img src={icon} alt="" width="18" height="18" onerror={() => (broken = icon)} />{/if}
  <span>{text}</span>
</span>

<style>
  .ct {
    display: inline-flex; align-items: center; gap: var(--s-2); max-width: 100%; padding: 1px var(--s-2); border: 1px solid; border-radius: var(--radius);
    border-color: color-mix(in srgb, var(--cc) 55%, #000) color-mix(in srgb, var(--cc) 45%, #000) color-mix(in srgb, var(--cc) 30%, #000);
    background: linear-gradient(180deg, color-mix(in srgb, var(--cc) 16%, #15120f), color-mix(in srgb, var(--cc) 6%, #070707));
    box-shadow: 0 0 0 1px #050403, inset 0 1px 0 rgba(255, 255, 255, .05);
    color: color-mix(in srgb, var(--cc) 45%, var(--fg)); font-size: var(--t-sm); line-height: 1.6; text-shadow: 0 1px 0 #000;
  }
  img { width: 18px; height: 18px; flex: none; object-fit: contain; }
  @media (max-width: 767px) {
    .ct { gap: 5px; padding: 1px 5px; }
    /* Class names break between words only, and the name alone says it where room is tight. */
    span { overflow-wrap: normal; }
    img { display: none; }
  }
</style>
