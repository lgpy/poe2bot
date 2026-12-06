<script lang="ts">
  import { tick } from 'svelte';
  import { useApp } from '../lib/app-state.svelte';
  import type { Route } from '../lib/route.svelte';
  import Brand from '../ui/Brand.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import TextField from '../ui/TextField.svelte';
  import TopBar from '../ui/TopBar.svelte';
  import Account from './Account.svelte';
  import SiteNav from './SiteNav.svelte';
  import Updated from './Updated.svelte';

  interface Props {
    route: Route;
    // The player typed in the search box, or pressed Enter in it.
    onsearch: () => void;
  }
  let { route, onsearch }: Props = $props();

  const app = useApp();
  let form = $state<HTMLFormElement>();
  let height = $state(0);

  // Sticky parts of a view sit below this bar, which is one to three rows tall.
  $effect(() => {
    if (height) document.documentElement.style.setProperty('--head', `${height}px`);
  });

  async function openSearch(open: boolean) {
    app.searchOpen = open;
    if (!open) return;
    // The phone's search box is hidden until the class lands.
    await tick();
    form?.querySelector('input')?.focus();
  }

  // "/" jumps to the search box, unless the player is typing somewhere or the drawer is open.
  function slash(e: KeyboardEvent) {
    if (e.key !== '/' || e.ctrlKey || e.metaKey || e.altKey || app.openItem !== null) return;
    if (e.target instanceof Element && e.target.closest('input, select, textarea, [role="combobox"], [role="listbox"]')) return;
    e.preventDefault();
    void openSearch(true);
  }
</script>

<svelte:window onkeydown={slash} />

{#snippet brand()}<Brand href="#home" name="Fat Ark" tagline="League Board" logo="img/site/logo.png" />{/snippet}
{#snippet nav()}<SiteNav {route} />{/snippet}
{#snippet searchIcon()}
  <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="11" cy="11" r="7" /><path d="M20 20l-3.5-3.5" /></svg>
{/snippet}
{#snippet search()}
  <form
    class="site-search"
    class:open={app.searchOpen}
    class:waiting={app.status !== 'ready'}
    role="search"
    bind:this={form}
    onsubmit={(e) => {
      e.preventDefault();
      onsearch();
    }}
  >
    <TextField
      type="search"
      label="Search uniques or players"
      hideLabel
      placeholder="Search"
      kbd="/"
      icon={searchIcon}
      value={app.search}
      onchange={(value) => {
        app.search = value;
        if (value) onsearch();
      }}
    />
  </form>
{/snippet}
{#snippet end()}
  <Account />
  <span class="phone">
    <IconButton label="Search" variant="plain" aria-expanded={app.searchOpen} onclick={() => openSearch(!app.searchOpen)}>
      {@render searchIcon()}
    </IconButton>
  </span>
  <span class="wide"><Updated /></span>
{/snippet}

<div class="head" bind:offsetHeight={height}>
  <TopBar {brand} {nav} {search} {end} />
</div>

<style>
  .head { position: sticky; top: env(safe-area-inset-top, 0px); z-index: 20; }
  .site-search { display: flex; width: 240px; }
  .site-search :global(.ui-field) { flex: 1; }
  .site-search.waiting { opacity: .45; }
  .phone { display: none; }
  @media (max-width: 767px) {
    .site-search { width: 100%; }
    .site-search :global(kbd) { display: none; }
    .site-search:not(.open) { display: none; }
    :global(.tb .search:has(> .site-search:not(.open))) { display: none; }
    .phone { display: inline-flex; }
    .wide { display: none; }
  }
</style>
