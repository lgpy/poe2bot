<script lang="ts">
  import { Tabs, TabsList, TabsPanel, TabsTab } from '@ui-sdk/svelte/tabs';
  import { DEMOS } from '../lib/home';
  import CopyButton from './CopyButton.svelte';

  let shown = $state(DEMOS[0]!.id);
  // People who ask for less motion start on the still picture.
  let playing = $state(!(typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches));
</script>

<Tabs class="boxtabs" value={shown} onValueChange={(next) => (shown = String(next))}>
  <TabsList aria-label="Bot commands">
    {#each DEMOS as demo (demo.id)}
      <TabsTab value={demo.id}>{demo.tab}</TabsTab>
    {/each}
  </TabsList>
  {#each DEMOS as demo (demo.id)}
    <TabsPanel value={demo.id}>
      <div class="about">
        <div class="line"><code>{demo.command}</code><CopyButton text={demo.command} what={demo.command} /></div>
        <p>{demo.text}</p>
      </div>
      <!-- Only the open tab has a picture, so its animation starts from the first step. -->
      {#if shown === demo.id}
        <div class="screen">
          <img src="img/guide/{demo.id}.{playing ? 'gif' : 'png'}" alt="{playing ? 'Animation' : 'Picture'} of {demo.command} in Discord" width="760" height="480">
          <button type="button" class="motion" onclick={() => (playing = !playing)}>{playing ? 'Pause' : 'Play'}</button>
        </div>
      {/if}
    </TabsPanel>
  {/each}
</Tabs>

<style>
  .about { padding: 14px 20px; }
  .line { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  code { color: #ff7fbc; font: 15px var(--font-mono); }
  p { margin: 6px 0 0; color: var(--muted); }
  .screen { position: relative; background: #313338; }
  img { display: block; width: 100%; height: auto; }
  .motion { position: absolute; left: 50%; top: 8px; transform: translateX(-50%); min-height: 28px; padding: 0 14px; background: var(--well); border: 1px solid var(--line-2); border-radius: 20px; color: var(--fg); font: 12px var(--font-body); cursor: pointer; }
  @media (max-width: 767px) {
    /* The step label sits at the right of the picture, so the button goes to its foot. */
    .motion { top: auto; bottom: 2px; }
  }
</style>
