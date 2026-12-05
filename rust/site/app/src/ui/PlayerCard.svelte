<script lang="ts">
  import Avatar from './Avatar.svelte';
  import StatLine from './StatLine.svelte';

  interface Props {
    name: string;
    subtitle?: string;
    href?: string;
    avatar?: string | null;
    color?: string;
    stats?: { value: number; label: string }[];
    headingLevel?: 2 | 3;
  }
  let { name, subtitle, href, avatar = null, color, stats = [], headingLevel = 3 }: Props = $props();
</script>

{#snippet body()}
  <div class="top">
    <div class="who">
      {#if headingLevel === 2}<h2 class="nm">{name}</h2>{:else}<h3 class="nm">{name}</h3>{/if}
      {#if subtitle}<span>{subtitle}</span>{/if}
    </div>
    <Avatar src={avatar} {name} {color} decorative />
  </div>
  {#if stats.length}<StatLine {stats} />{/if}
{/snippet}

{#if href}
  <a class="pcard" {href} style:--cc={color ?? 'var(--edge)'}>{@render body()}</a>
{:else}
  <div class="pcard" style:--cc={color ?? 'var(--edge)'}>{@render body()}</div>
{/if}

<style>
  .pcard { display: grid; gap: var(--s-3); min-width: 0; padding: var(--s-4); background: var(--panel); border: 1px solid var(--line); border-left: 2px solid var(--cc); border-radius: var(--radius); color: var(--fg); text-decoration: none; }
  a.pcard:hover { background: var(--panel-2); border-color: var(--line-2); border-left-color: var(--cc); }
  .top { display: flex; justify-content: space-between; gap: var(--s-3); }
  .who { display: grid; min-width: 0; }
  .nm { margin: 0; color: var(--gold-hi); font: 400 var(--t-lg) var(--font-display); letter-spacing: var(--track); overflow-wrap: anywhere; }
  span { color: color-mix(in srgb, var(--cc) 40%, var(--muted)); font-size: var(--t-sm); }
</style>
