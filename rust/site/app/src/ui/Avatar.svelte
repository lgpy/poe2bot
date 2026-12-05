<script lang="ts">
  import { Avatar, AvatarFallback, AvatarImage } from '@ui-sdk/svelte/avatar';

  interface Props {
    src?: string | null;
    name: string;
    size?: number;
    color?: string;
    decorative?: boolean;
  }
  let { src = null, name, size = 36, color, decorative = false }: Props = $props();
  const trimmed = $derived(name.trim());
  const letter = $derived(firstGrapheme(trimmed).toUpperCase() || '?');
  const named = $derived(!decorative && trimmed.length > 0);

  // Codes like [...text][0] split a flag or a skin-toned emoji into halves.
  function firstGrapheme(text: string) {
    if (!text) return '';
    const [first] = new Intl.Segmenter(undefined, { granularity: 'grapheme' }).segment(text);
    return first?.segment ?? '';
  }
</script>

<Avatar
  class="ui-av"
  style="--size: {size}px; --ring: {color ?? 'var(--line-2)'}"
  role={named ? 'img' : undefined}
  aria-label={named ? name : undefined}
  aria-hidden={decorative ? 'true' : undefined}
>
  {#if src}<AvatarImage {src} alt="" loading="lazy" />{/if}<AvatarFallback><span aria-hidden="true">{letter}</span></AvatarFallback>
</Avatar>

<style>
  :global(.ui-av) { display: inline-grid; place-items: center; flex: none; width: var(--size); height: var(--size); overflow: hidden; background: var(--well); border: 1px solid var(--ring); border-radius: var(--radius); color: var(--parchment); font: calc(var(--size) * .45) var(--font-display); }
  :global(.ui-av img) { width: 100%; height: 100%; object-fit: cover; }
</style>
