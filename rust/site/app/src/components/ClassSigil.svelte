<script lang="ts">
  import { Avatar, AvatarFallback, AvatarImage } from '@ui-sdk/svelte/avatar';

  interface Props {
    /** A path that has been through safePath(). */
    icon: string | null;
    /** Shown while there's no picture. */
    letter: string;
    /** The class name, where nothing beside the sigil says it. */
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
  :global(.sigil) { width: 36px; height: 36px; flex: none; display: grid; place-items: center; overflow: hidden; border-radius: 50%; background: var(--well); color: var(--muted); font: 700 15px var(--font-display); }
  :global(.sigil img) { width: 30px; height: 30px; object-fit: contain; }
</style>
