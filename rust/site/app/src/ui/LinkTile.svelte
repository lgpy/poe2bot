<script lang="ts">
  interface Props {
    href: string;
    title: string;
    domain: string;
    icon?: string | null;
    // The icon is dark and needs a light backing.
    light?: boolean;
    // The stand-in when there's no icon; the title's first letter by default.
    letters?: string;
  }
  let { href, title, domain, icon = null, light = false, letters }: Props = $props();
</script>

<a class="lt" {href} target="_blank" rel="noopener noreferrer">
  <span class="ic" aria-hidden="true">{#if icon}<img class={{ light }} src={icon} alt="" />{:else}{letters ?? title.charAt(0)}{/if}</span>
  <span class="tx"><b>{title}</b><small>{domain}</small></span>
</a>

<style>
  /* A glass plate like the row cards; the icon sits in a sunk well. */
  .lt { display: flex; align-items: center; gap: var(--s-3); min-width: 0; padding: var(--s-3); background: var(--grain), var(--glass); border: 1px solid; border-color: #a5815a var(--edge) #5a4329 var(--edge); border-radius: var(--radius); box-shadow: 0 0 0 1px #050403, var(--bevel); color: var(--fg); text-decoration: none; }
  .lt:hover { border-color: var(--gold-hi) var(--gold) #8a6a3e var(--gold); background: radial-gradient(ellipse 60% 120% at 0% 50%, rgba(220, 194, 138, .08), transparent 70%), var(--grain), var(--glass); }
  .ic { display: grid; place-items: center; flex: none; width: 32px; height: 32px; background: linear-gradient(180deg, #030303, #0a0908); border: 1px solid; border-color: #2a1f14 #3a2a18 #4e3a24 #3a2a18; box-shadow: inset 0 2px 4px rgba(0, 0, 0, .9); color: var(--parchment); font: var(--t-lg) var(--font-display); }
  .ic img { width: 22px; height: 22px; object-fit: contain; }
  .ic img.light { padding: 1px; background: var(--parchment); }
  .tx { display: grid; min-width: 0; line-height: 1.3; }
  b { font-weight: 600; overflow-wrap: anywhere; }
  small { color: var(--muted); font-size: var(--t-sm); }
</style>
