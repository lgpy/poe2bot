<script lang="ts">
  interface Props {
    href: string;
    name: string;
    tagline?: string;
    logo?: string;
  }
  let { href, name, tagline, logo }: Props = $props();

  const label = $derived(tagline ? `${name}, ${tagline}` : name);
</script>

<a class="br" {href} aria-label={label}>
  {#if logo}<img src={logo} alt="" width="44" height="44" />{/if}
  <b>{name}</b>
  {#if tagline}<small aria-hidden="true">{tagline}</small>{/if}
</a>

<style>
  .br { display: flex; align-items: center; gap: var(--s-3); color: var(--fg); text-decoration: none; }
  img { width: 44px; height: 44px; object-fit: contain; }
  b { color: var(--gold-hi); font: 400 var(--t-xl) var(--font-display); letter-spacing: var(--track); }
  small { color: var(--muted); font: var(--t-sm) var(--font-display); letter-spacing: var(--track-wide); }
  @media (max-width: 767px) { small { display: none; } }
</style>
