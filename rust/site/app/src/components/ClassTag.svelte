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

<span class="ct" style:--cc={classColor(cls) ?? 'var(--edge)'}>
  {#if icon && broken !== icon}<img src={icon} alt="" width="18" height="18" onerror={() => (broken = icon)} />{/if}
  <span>{text}</span>
</span>

<style>
  .ct {
    display: inline-flex; align-items: center; gap: var(--s-2); max-width: 100%;
    color: color-mix(in srgb, var(--cc) 60%, var(--fg)); font-size: var(--t-md); text-shadow: 0 1px 0 #000;
  }
  img { width: 18px; height: 18px; flex: none; object-fit: contain; }
  @media (max-width: 767px) {
    .ct { display: inline; font-size: inherit; overflow-wrap: normal; }
    img { display: none; }
  }
</style>
