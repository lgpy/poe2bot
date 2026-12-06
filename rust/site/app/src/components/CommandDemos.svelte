<script lang="ts">
  import { DEMOS } from '../lib/home';
  import Button from '../ui/Button.svelte';
  import CopyField from '../ui/CopyField.svelte';
  import Tabs from '../ui/Tabs.svelte';

  let shown = $state(DEMOS[0]!.id);
  // People who ask for less motion start on the still picture.
  let playing = $state(!(typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches));
  const tabs = DEMOS.map((demo) => ({ value: demo.id, label: demo.tab }));
</script>

{#snippet panel(id: string)}
  {@const demo = DEMOS.find((d) => d.id === id)!}
  <div class="about">
    <CopyField text={demo.command} what={demo.command} />
    <p>{demo.text}</p>
  </div>
  <!-- Only the open tab has a picture, so its animation starts from the first step. -->
  {#if shown === demo.id}
    <div class="screen">
      <img src="img/guide/{demo.id}.{playing ? 'gif' : 'png'}" alt="{playing ? 'Animation' : 'Picture'} of {demo.command} in Discord" width="760" height="480" />
      <span class="motion"><Button variant="secondary" size="sm" onclick={() => (playing = !playing)}>{playing ? 'Pause' : 'Play'}</Button></span>
    </div>
  {/if}
{/snippet}

<Tabs label="Bot commands" {tabs} value={shown} onchange={(next) => (shown = next)} {panel} />

<style>
  .about { display: grid; gap: var(--s-2); }
  p { margin: 0; color: var(--muted); }
  .screen { position: relative; margin-top: var(--s-4); border: 1px solid var(--line-2); box-shadow: 0 0 0 1px #050403; background: #313338; }
  img { display: block; width: 100%; height: auto; }
  .motion { position: absolute; left: 50%; top: 8px; transform: translateX(-50%); }
  @media (max-width: 767px) {
    /* The step label sits at the right of the picture, so the button goes to its foot. */
    .motion { top: auto; bottom: 4px; }
  }
</style>
