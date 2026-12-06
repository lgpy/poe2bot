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
  /* A glass plate with a cast bar in the class colour down the left, as for PlayerRow. */
  .pcard { display: grid; gap: var(--s-3); min-width: 0; padding: var(--s-4) var(--s-4) var(--s-4) calc(var(--s-4) + 3px); border-radius: var(--radius); color: var(--fg); text-decoration: none; border: 1px solid; border-color: #4e3a24 #3a2a18 #2a1f14 #050403; background: linear-gradient(180deg, color-mix(in srgb, var(--cc) 70%, #fff), var(--cc) 35%, color-mix(in srgb, var(--cc) 55%, #000)) 0 0 / 3px 100% no-repeat, var(--grain), var(--glass); box-shadow: 0 0 0 1px #050403, var(--bevel); }
  a.pcard:hover { border-color: var(--gold-hi) var(--gold) #8a6a3e #050403; background: linear-gradient(180deg, color-mix(in srgb, var(--cc) 70%, #fff), var(--cc) 35%, color-mix(in srgb, var(--cc) 55%, #000)) 0 0 / 3px 100% no-repeat, radial-gradient(ellipse 45% 120% at 0% 50%, color-mix(in srgb, var(--cc) 16%, transparent), transparent 75%), var(--grain), var(--glass); }
  .top { display: flex; justify-content: space-between; gap: var(--s-3); }
  .who { display: grid; min-width: 0; }
  .nm { margin: 0; color: var(--gold-hi); font: 400 var(--t-lg) var(--font-display); letter-spacing: .07em; overflow-wrap: anywhere; background: var(--metal-gold) 0 0 / 100% 1.2em; -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent; line-height: 1.2; filter: drop-shadow(0 1px 0 #000); }
  span { color: color-mix(in srgb, var(--cc) 40%, var(--muted)); font-size: var(--t-sm); }
</style>
