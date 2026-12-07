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
  /* Engraved like the page title: gold metal clipped to the letters. */
  b {
    font: 400 var(--t-xl)/1.2 var(--font-display); letter-spacing: .08em;
    color: var(--gold-hi); background: var(--metal-gold-text) 0 0 / 100% 1.2em; -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent;
    filter: drop-shadow(0 -1px 0 rgba(0, 0, 0, .9)) drop-shadow(0 1px 0 rgba(236, 217, 166, .18));
  }
  small { color: var(--muted); font: var(--t-sm) var(--font-display); letter-spacing: var(--track-wide); }
  @media (max-width: 767px) { small { display: none; } }
</style>
