<script lang="ts">
  import { DISCORD_INVITE } from '../lib/home';
  import Button from '../ui/Button.svelte';
  import CopyButton from '../ui/CopyButton.svelte';
  import Dialog from '../ui/Dialog.svelte';
  import SectionHeading from '../ui/SectionHeading.svelte';

  const still = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
</script>

<Dialog title="Get set up" trigger="Get set up">
  <SectionHeading text="1. Join the Discord" level={3} />
  {#if DISCORD_INVITE}
    <Button variant="primary" block href={DISCORD_INVITE} target="_blank" rel="noopener noreferrer">Join the Discord</Button>
  {:else}
    <p>The invite link is coming soon.</p>
  {/if}

  <SectionHeading text="2. Link your PoE account" level={3} />
  <p>Shows your Discord name on the leaderboard. Include the number.</p>
  <div class="cmd"><code>/account link <span>account: Name#1234</span></code><CopyButton text="/account link" what="/account link" /></div>

  <SectionHeading text="3. Add your build" level={3} />
  <p>Paste a pobb.in, poe.ninja or pastebin link, then pick the uniques your build needs to work.</p>
  <div class="cmd"><code>/build add <span>link_or_code: your build link</span></code><CopyButton text="/build add" what="/build add" /></div>
  <img src="img/guide/builds.{still ? 'png' : 'gif'}" alt="{still ? 'Picture' : 'Animation'} of /build add in Discord" width="760" height="480" />
</Dialog>

<style>
  p { margin: 0; color: var(--muted); }
  /* The command in a sunk well, like CopyField, with the option's hint after it. */
  .cmd {
    display: flex; align-items: center; justify-content: space-between; gap: var(--s-3); margin-top: var(--s-2); padding: var(--s-1) var(--s-1) var(--s-1) var(--s-3);
    background: var(--grain), linear-gradient(180deg, #040404, #0a0908); border: 1px solid; border-color: #2a1f14 #3a2a18 #4e3a24 #3a2a18; box-shadow: inset 0 2px 4px rgba(0, 0, 0, .85);
  }
  code { min-width: 0; overflow-wrap: anywhere; color: var(--parchment); font: var(--t-sm) var(--font-mono); }
  code span { color: var(--muted); }
  img { display: block; width: 100%; height: auto; margin-top: var(--s-3); border: 1px solid var(--line-2); }
</style>
