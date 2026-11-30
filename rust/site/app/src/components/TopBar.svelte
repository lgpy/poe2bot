<script lang="ts">
  import { Field, FieldLabel } from '@ui-sdk/svelte/field';
  import { Input } from '@ui-sdk/svelte/input';
  import { tick, type Snippet } from 'svelte';
  import { useApp } from '../lib/app-state.svelte';
  import Account from './Account.svelte';
  import Updated from './Updated.svelte';

  interface Props {
    /** The player typed in the search box, or pressed Enter in it. */
    onsearch: () => void;
    /** The site links. */
    nav: Snippet;
  }
  let { onsearch, nav }: Props = $props();

  const app = useApp();
  let box: HTMLElement;
  let height = $state(0);

  // Sticky parts of a view sit below this bar, which is one or two rows tall.
  $effect(() => {
    if (height) document.documentElement.style.setProperty('--head', `${height}px`);
  });

  async function openSearch(open: boolean) {
    app.searchOpen = open;
    if (!open) return;
    // The phone's search box is display:none until the body class lands.
    await tick();
    box.querySelector('input')?.focus();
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

<header class="top" bind:offsetHeight={height}>
  <a class="logo" href="#home"><img src="img/site/logo.png" alt="" width="48" height="48"><b>Fat Ark</b><small>League Board</small></a>
  {@render nav()}
  <span class="spacer"></span>
  <Account />
  <button type="button" class="iconbtn" aria-label="Search" aria-expanded={app.searchOpen} onclick={() => openSearch(!app.searchOpen)}>
    <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/></svg>
  </button>
  <button type="button" class="iconbtn menu" aria-label="Menu" aria-expanded={app.menuOpen} aria-controls="site-nav" onclick={() => (app.menuOpen = !app.menuOpen)}>
    <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16"/></svg>
  </button>
  <div class="search" role="search" bind:this={box}>
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/></svg>
    <Field class="search-field">
      <FieldLabel class="sr">Search uniques or players</FieldLabel>
      <Input
        type="search"
        placeholder="Search"
        autocomplete="off"
        value={app.search}
        onValueChange={(value) => {
          app.search = value;
          if (value) onsearch();
        }}
        onkeydown={(e) => {
          if (e.key === 'Enter') onsearch();
        }}
      />
    </Field>
    <kbd aria-hidden="true">/</kbd>
  </div>
  <div class="upd-slot"><Updated /></div>
</header>

<style>
  header.top {
    position: sticky; top: env(safe-area-inset-top, 0px); z-index: 20; background: var(--bg);
    display: flex; flex-wrap: wrap; align-items: center; gap: 10px 16px; min-height: 67px;
    padding: 12px max(24px, env(safe-area-inset-right, 0px)) 12px max(24px, env(safe-area-inset-left, 0px));
    border-bottom: 1px solid var(--line);
  }
  .logo { display: flex; align-items: center; gap: 10px; min-height: 40px; text-decoration: none; color: var(--fg); }
  .logo img { width: 48px; height: 48px; object-fit: contain; }
  .logo b { font: 700 17px var(--font-title); letter-spacing: -.01em; }
  .logo small { color: var(--muted); font-size: 13px; }
  .spacer { flex: 1; }
  .search { display: flex; align-items: center; gap: 8px; width: 240px; height: 40px; padding: 0 12px; background: var(--panel-2); border: 1px solid var(--line-2); border-radius: 8px; }
  .search:focus-within { outline: 2px solid var(--unique); outline-offset: 1px; }
  .search svg { flex: none; color: var(--muted); }
  .search :global(.search-field) { display: contents; }
  .search :global(input) { flex: 1; min-width: 0; height: 100%; padding: 0; background: transparent; border: 0; outline: none; color: var(--fg); font: inherit; }
  .search :global(input::placeholder) { color: var(--muted); }
  .search kbd { font: 11px var(--font-body); color: var(--muted); border: 1px solid var(--line-2); border-radius: 4px; padding: 1px 6px; }
  :global(body:not([data-state="ready"])) .search { opacity: .45; }
  .iconbtn { display: none; width: 44px; height: 44px; flex: none; align-items: center; justify-content: center; padding: 0; background: transparent; border: 1px solid transparent; border-radius: 8px; color: var(--fg); cursor: pointer; }
  .iconbtn.menu { background: var(--panel-2); border-color: var(--line-2); }

  @media (min-width: 1440px) and (max-width: 1679px) {
    .logo small { display: none; }
    .search { width: 180px; }
  }
  @media (max-width: 767px) {
    header.top { gap: 8px; min-height: 0; padding: 10px max(16px, env(safe-area-inset-right, 0px)) 10px max(16px, env(safe-area-inset-left, 0px)); }
    .logo { min-height: 44px; }
    .logo small, .upd-slot, .search kbd { display: none; }
    .iconbtn { display: inline-flex; }
    .search { display: none; order: 9; width: 100%; height: 44px; }
    :global(body.search-open) .search { display: flex; }
    .search :global(input) { font-size: 16px; } /* stops iOS zooming on focus */
  }
</style>
