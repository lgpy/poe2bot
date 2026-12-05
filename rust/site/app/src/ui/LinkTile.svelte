<script lang="ts">
  interface Props {
    href: string;
    title: string;
    domain: string;
    icon?: string | null;
  }
  let { href, title, domain, icon = null }: Props = $props();
</script>

<a class="lt" {href} target="_blank" rel="noopener noreferrer">
  <span class="ic" aria-hidden="true">{#if icon}<img src={icon} alt="" />{:else}{title.charAt(0)}{/if}</span>
  <span class="tx"><b>{title}</b><small>{domain}</small></span>
</a>

<style>
  .lt { display: flex; align-items: center; gap: var(--s-3); min-width: 0; padding: var(--s-3); background: var(--panel); border: 1px solid var(--edge); border-radius: var(--radius); color: var(--fg); text-decoration: none; }
  .lt:hover { border-color: var(--gold); background: var(--panel-2); }
  .ic { display: grid; place-items: center; flex: none; width: 32px; height: 32px; background: var(--well); border: 1px solid var(--line); color: var(--parchment); font: var(--t-lg) var(--font-display); }
  .ic img { width: 22px; height: 22px; object-fit: contain; }
  .tx { display: grid; min-width: 0; line-height: 1.3; }
  b { font-weight: 600; overflow-wrap: anywhere; }
  small { color: var(--muted); font-size: var(--t-sm); }
</style>
