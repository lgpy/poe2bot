<script lang="ts">
  import Avatar from './Avatar.svelte';
  import StatLine from './StatLine.svelte';

  interface Props {
    name: string;
    subtitle?: string;
    // The main class's picture, shown beside the subtitle.
    icon?: string | null;
    href?: string;
    avatar?: string | null;
    color?: string;
    stats?: { value: number; label: string }[];
    headingLevel?: 2 | 3;
  }
  let { name, subtitle, icon = null, href, avatar = null, color, stats = [], headingLevel = 3 }: Props = $props();
</script>

{#snippet body()}
  <div class="top">
    <div class="who">
      {#if headingLevel === 2}<h2 class="nm">{name}</h2>{:else}<h3 class="nm">{name}</h3>{/if}
      {#if subtitle}<span class="sub">{subtitle}</span>{/if}
    </div>
    <span class="face">
      <Avatar src={avatar} {name} {color} decorative />
      {#if icon}<span class="cls" aria-hidden="true"><img src={icon} alt="" /></span>{/if}
    </span>
  </div>
  {#if stats.length}<StatLine {stats} />{/if}
{/snippet}

{#if href}
  <a class="pcard" {href} style:--cc={color ?? 'var(--edge)'}>{@render body()}</a>
{:else}
  <div class="pcard" style:--cc={color ?? 'var(--edge)'}>{@render body()}</div>
{/if}

<style>
  /* A glass plate; the class shows as its picture and a tinted line, not a colour bar. */
  .pcard { display: grid; gap: var(--s-3); min-width: 0; padding: var(--s-4); border-radius: var(--radius); color: var(--fg); text-decoration: none; border: 1px solid; border-color: #4e3a24 #3a2a18 #2a1f14 #050403; background: var(--grain), var(--glass); box-shadow: 0 0 0 1px #050403, var(--bevel); }
  a.pcard:hover { border-color: var(--gold-hi) var(--gold) #8a6a3e #050403; }
  .top { display: flex; justify-content: space-between; gap: var(--s-3); }
  .who { display: grid; min-width: 0; }
  .nm { margin: 0; color: var(--gold-hi); font: 400 var(--t-lg) var(--font-display); letter-spacing: .07em; overflow-wrap: anywhere; background: var(--metal-gold-text) 0 0 / 100% 1.2em; -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent; line-height: 1.2; filter: drop-shadow(0 1px 0 #000); }
  .sub { color: color-mix(in srgb, var(--cc) 40%, var(--muted)); font-size: var(--t-sm); }
  /* The class emblem sits on the corner of the player's picture, ringed in its colour. */
  .face { position: relative; display: flex; flex: none; }
  .cls { position: absolute; right: -6px; bottom: -6px; display: grid; place-items: center; width: 26px; height: 26px; background: #0a0908; border: 1px solid color-mix(in srgb, var(--cc) 55%, #3a2a18); border-radius: 3px; box-shadow: 0 0 0 1px #050403; }
  .cls img { width: 21px; height: 21px; object-fit: contain; }
</style>
