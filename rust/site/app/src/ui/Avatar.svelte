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
  /* A sunk square in a class-colour ring with a black hairline outside, a faint class-colour
     light inside, and the initial engraved. */
  :global(.ui-av) {
    display: inline-grid; place-items: center; flex: none; width: var(--size); height: var(--size); overflow: hidden;
    background: radial-gradient(circle at 50% 35%, color-mix(in srgb, var(--ring) 18%, transparent), transparent 70%), linear-gradient(180deg, #0d0b09, #040404);
    border: 1px solid var(--ring); border-radius: var(--radius); box-shadow: 0 0 0 1px #050403, inset 0 0 0 1px rgba(0, 0, 0, .8), inset 0 2px 4px rgba(0, 0, 0, .6);
    color: color-mix(in srgb, var(--ring) 45%, var(--parchment)); font: calc(var(--size) * .45) var(--font-display); text-shadow: 0 1px 0 #000;
  }
  :global(.ui-av img) { width: 100%; height: 100%; object-fit: cover; }
</style>
