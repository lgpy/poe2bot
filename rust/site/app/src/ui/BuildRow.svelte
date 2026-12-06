<script lang="ts">
  import { onMount } from 'svelte';
  import Badge from './Badge.svelte';
  import Button from './Button.svelte';
  import CheckboxGroup from './CheckboxGroup.svelte';
  import ConfirmInline from './ConfirmInline.svelte';
  import ItemThumb from './ItemThumb.svelte';
  import TextLink from './TextLink.svelte';

  interface Props {
    name: string;
    ascendancy: string;
    uniqueCount: number;
    classIcon: string | null;
    color?: string;
    link?: string;
    playing: boolean;
    implicitCurrent?: boolean;
    uniques: { value: string; label: string }[];
    needed: string[];
    busy?: boolean;
    // Open the build-enabling picker at once, as for a build just added.
    startPicking?: boolean;
    onsetplaying: () => void;
    onsaveneeded: (values: string[]) => void;
    onremove: () => void;
  }
  let {
    name,
    ascendancy,
    uniqueCount,
    classIcon,
    color,
    link,
    playing,
    implicitCurrent = false,
    uniques,
    needed,
    busy = false,
    startPicking = false,
    onsetplaying,
    onsaveneeded,
    onremove,
  }: Props = $props();

  let open = $state<'none' | 'needed' | 'remove'>('none');
  let ticked = $state<string[]>([]);
  let acts = $state<HTMLElement | null>(null);
  const panelId = $props.id();
  const count = $derived(`${uniqueCount} ${uniqueCount === 1 ? 'unique' : 'uniques'}`);

  // Closing a panel takes the focused button with it, which drops focus to <body>.
  function focusTrigger(trigger: 'needed' | 'remove') {
    acts?.querySelector<HTMLElement>(`[data-trigger="${trigger}"]`)?.focus();
  }

  onMount(() => {
    if (startPicking && uniques.length) toggleNeeded();
  });

  function toggleNeeded() {
    if (open === 'needed') {
      open = 'none';
      ticked = [];
      return;
    }
    ticked = [...needed];
    open = 'needed';
  }

  function save() {
    const values = [...ticked];
    open = 'none';
    focusTrigger('needed');
    onsaveneeded(values);
  }

  function cancel() {
    ticked = [...needed];
    open = 'none';
    focusTrigger('needed');
  }

  function keep() {
    open = 'none';
    focusTrigger('remove');
  }
</script>

<div class="brow" style:--cc={color ?? 'var(--edge)'}>
  <div class="line">
    {#if classIcon}<ItemThumb src={classIcon} size="sm" />{/if}
    <span class="what">
      <b>{name}</b>
      <small><span class="asc">{ascendancy}</span>, {count}</small>
    </span>
    {#if link}<TextLink href={link} kind="external">Open build<span class="sr">: {name}</span></TextLink>{/if}
    <div class="acts" bind:this={acts}>
      {#if playing}
        <Badge tone="gold">Playing now</Badge>
      {:else}
        {#if implicitCurrent}<small class="hint">Newest, so it counts for now</small>{/if}
        <Button size="sm" aria-label={`Set as playing: ${name}`} disabled={busy} onclick={onsetplaying}>Set as playing</Button>
      {/if}
      {#if uniques.length}
        <Button
          size="sm"
          aria-label={`Build-enabling uniques for ${name}`}
          aria-expanded={open === 'needed'}
          aria-controls={panelId}
          data-trigger="needed"
          onclick={toggleNeeded}
        >Build-enabling</Button>
      {/if}
      <Button variant="ghost" size="sm" aria-label={`Remove ${name}`} data-trigger="remove" onclick={() => (open = 'remove')}>Remove</Button>
    </div>
  </div>
  <div class="panel tick" id={panelId} hidden={open !== 'needed'}>
    {#if open === 'needed'}
      <CheckboxGroup
        legend={`Tick the uniques ${name} needs to work (optional)`}
        items={uniques}
        value={ticked}
        onchange={(values) => (ticked = values)}
      />
      <div class="row">
        <Button size="sm" variant="primary" aria-label={`Save: ${name}`} disabled={busy} onclick={save}>Save</Button>
        <Button size="sm" aria-label={`Cancel: ${name}`} onclick={cancel}>Cancel</Button>
      </div>
    {/if}
  </div>
  {#if open === 'remove'}
    <div class="panel">
      <ConfirmInline
        message={`Remove ${name}? Its uniques leave your wishlist unless another build wants them.`}
        label={`Confirm removing ${name}`}
        subject={name}
        confirmLabel="Remove build"
        {busy}
        onkeep={keep}
        onconfirm={onremove}
      />
    </div>
  {/if}
</div>

<style>
  /* A glass plate with a cast bar in the class colour down the left, as for PlayerRow. */
  .brow { padding: var(--s-2) var(--s-3) var(--s-2) calc(var(--s-3) + 3px); border: 1px solid; border-color: #4e3a24 #3a2a18 #2a1f14 #050403; background: linear-gradient(180deg, color-mix(in srgb, var(--cc) 70%, #fff), var(--cc) 35%, color-mix(in srgb, var(--cc) 55%, #000)) 0 0 / 3px 100% no-repeat, var(--grain), var(--glass); box-shadow: 0 0 0 1px #050403, var(--bevel); }
  .line { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-2) var(--s-3); }
  .what { display: grid; flex: 1 1 180px; min-width: 0; line-height: 1.35; }
  .what b { color: var(--gold-hi); font: 400 var(--t-md)/1.3 var(--font-display); letter-spacing: var(--track); overflow-wrap: anywhere; text-shadow: 0 1px 0 #000; }
  .what small { color: var(--muted); font-size: var(--t-sm); }
  .asc { color: color-mix(in srgb, var(--cc) 40%, var(--muted)); }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-2); margin-left: auto; }
  .hint { color: var(--muted); font-size: var(--t-sm); }
  .panel { margin-top: var(--s-3); }
  .tick { padding: var(--s-3); border: 1px solid var(--line-2); background: var(--panel-2); }
  .row { display: flex; flex-wrap: wrap; gap: var(--s-2); margin-top: var(--s-3); }
  @media (max-width: 767px) {
    .acts, .row { width: 100%; }
    .acts > :global(*) { flex: 1; }
  }
</style>
