<script lang="ts">
  import { Dialog, DialogBackdrop, DialogClose, DialogContent, DialogTitle, DialogTrigger } from '@ui-sdk/svelte/dialog';
  import { DISCORD_INVITE } from '../lib/home';
  import CopyButton from './CopyButton.svelte';

  const still = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
</script>

<div class="join">
  <div>
    <h2>Join our Discord</h2>
    <p>Get set up in a couple of minutes.</p>
  </div>
  <Dialog>
    <DialogTrigger class="join-open">Get set up</DialogTrigger>
    <DialogBackdrop class="join-backdrop" />
    <DialogContent class="join-dialog" initialFocus="content">
      <div class="top">
        <DialogTitle>Get set up</DialogTitle>
        <DialogClose class="join-close">Close</DialogClose>
      </div>

      <h3>1. Join the Discord</h3>
      {#if DISCORD_INVITE}
        <a class="discord" href={DISCORD_INVITE} target="_blank" rel="noopener noreferrer">Join the Discord</a>
      {:else}
        <p>The invite link is coming soon.</p>
      {/if}

      <h3>2. Link your PoE account</h3>
      <p>Shows your Discord name on the leaderboard. Include the number.</p>
      <div class="cmd"><code>/account link <span>account: Name#1234</span></code><CopyButton text="/account link" what="/account link" /></div>

      <h3>3. Add your build</h3>
      <p>Paste a pobb.in, poe.ninja or pastebin link, then pick the uniques your build needs to work.</p>
      <div class="cmd"><code>/build add <span>link_or_code: your build link</span></code><CopyButton text="/build add" what="/build add" /></div>
      <img src="img/guide/builds.{still ? 'png' : 'gif'}" alt="{still ? 'Picture' : 'Animation'} of /build add in Discord" width="760" height="480">
    </DialogContent>
  </Dialog>
</div>

<style>
  .join { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 14px; margin-top: 26px; padding: 22px 24px; background: color-mix(in srgb, #5865f2 16%, var(--bg)); border: 1px solid #5865f2; border-radius: 12px; }
  .join h2 { margin: 0; font: 700 21px var(--font-display); }
  .join > div p { margin: 4px 0 0; }
  .join :global(.join-open), .discord { display: inline-flex; align-items: center; justify-content: center; min-height: 44px; padding: 0 26px; background: #4752c4; border: 0; border-radius: 8px; color: #fff; font: 700 14px var(--font-body); text-decoration: none; cursor: pointer; }
  .join :global(.join-open:hover), .discord:hover { background: #3c45a5; }
  :global(.join-dialog) { position: fixed; inset: 0; width: min(520px, calc(100% - 24px)); height: fit-content; max-height: calc(100dvh - 32px); margin: auto; padding: 20px; overflow-y: auto; background: var(--panel); border: 1px solid var(--line-2); border-radius: 12px; color: var(--fg); font: 14px/1.5 var(--font-body); }
  :global(.join-backdrop) { position: fixed; inset: 0; width: 100%; height: 100%; margin: 0; padding: 0; border: 0; background: rgba(0, 0, 0, .6); }
  /* The popup itself takes focus on opening, so it reads from the top; it needs no ring. */
  :global(.join-dialog:focus-visible) { outline: none; }
  .top { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .top :global([data-slot="dialog-title"]) { margin: 0; font: 700 22px/1.25 var(--font-display); }
  .top :global(.join-close) { min-height: 36px; padding: 0 14px; background: var(--panel-2); border: 1px solid var(--line-2); border-radius: 8px; color: var(--fg); font: inherit; cursor: pointer; }
  h3 { margin: 20px 0 6px; font: 700 16px var(--font-display); }
  p { margin: 0; color: var(--muted); }
  .discord { display: flex; }
  .cmd { display: flex; align-items: center; justify-content: space-between; gap: 12px; margin-top: 8px; padding: 8px 8px 8px 12px; background: var(--well); border-radius: 8px; }
  code { min-width: 0; overflow-wrap: anywhere; color: #6fe0a8; font: 13px var(--font-mono); }
  code span { color: var(--muted); }
  img { display: block; width: 100%; height: auto; margin-top: 10px; border-radius: 8px; }
  @media (max-width: 767px) {
    .join :global(.join-open) { width: 100%; }
    .top :global(.join-close) { min-height: 44px; }
  }
</style>
