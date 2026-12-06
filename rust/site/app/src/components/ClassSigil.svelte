<script lang="ts">
  import { Avatar, AvatarFallback, AvatarImage } from '@ui-sdk/svelte/avatar';

  interface Props {
    // A path that has been through safePath().
    icon: string | null;
    // Shown while there's no picture.
    letter: string;
    // The class name, where nothing beside the sigil says it.
    label?: string;
  }
  let { icon, letter, label }: Props = $props();
</script>

<!-- Without a label it's decorative: the class or player name is written beside it. -->
<Avatar class="sigil" role={label ? 'img' : undefined} aria-label={label} aria-hidden={label ? undefined : true}>
  {#if icon}<AvatarImage src={icon} alt="" />{/if}
  <AvatarFallback>{letter}</AvatarFallback>
</Avatar>

<style>
  /* A sunk square well like the ui Avatar, ringed in the class colour (--cc) where there is one. */
  :global(.sigil) {
    width: 36px; height: 36px; flex: none; display: grid; place-items: center; overflow: hidden;
    background: radial-gradient(circle at 50% 35%, color-mix(in srgb, var(--cc, var(--edge)) 18%, transparent), transparent 70%), linear-gradient(180deg, #0d0b09, #040404);
    border: 1px solid var(--cc, var(--line-2)); border-radius: var(--radius); box-shadow: 0 0 0 1px #050403, inset 0 2px 4px rgba(0, 0, 0, .6);
    color: color-mix(in srgb, var(--cc, var(--edge)) 45%, var(--parchment)); font: 16px var(--font-display); text-shadow: 0 1px 0 #000;
  }
  :global(.sigil img) { width: 30px; height: 30px; object-fit: contain; }
</style>
