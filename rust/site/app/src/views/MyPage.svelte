<script lang="ts">
  import BuildsEditor from '../components/BuildsEditor.svelte';
  import FarmsEditor from '../components/FarmsEditor.svelte';
  import SegmentSwitch from '../components/SegmentSwitch.svelte';
  import ShowcaseEditor from '../components/ShowcaseEditor.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import WishlistEditor from '../components/WishlistEditor.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { playerHref } from '../lib/data';

  interface Props {
    /** Where a sign-in that didn't work lands. */
    problem?: 'signin-failed' | 'signin-not-member';
  }
  let { problem }: Props = $props();

  const app = useApp();
  const data = $derived(app.data);
  const me = $derived(app.me?.signedIn ? app.me : null);
  let part = $state('wishlist');
  let wishes = $state<number | null>(null);
  let shown = $state<number | null>(null);
  let saved = $state<number | null>(null);
  // data.json's counts until the builds and showcase themselves have loaded.
  const builds = $derived(saved ?? data?.builds.filter((b) => b.id === me?.player).length ?? 0);
  const items = $derived(shown ?? data?.showcase.filter((s) => s.id === me?.player).length ?? 0);
  const parts = $derived([
    { value: 'wishlist', label: wishes === null ? 'Wishlist' : `Wishlist (${wishes})` },
    { value: 'showcase', label: `Showcase (${items})` },
    { value: 'builds', label: `Builds (${builds})` },
  ]);
</script>

<section>
  <h1>My page</h1>
  {#if problem === 'signin-not-member'}
    <div class="empty state error" role="alert"><b>Not in the Discord server</b><span>Only server members can sign in. You can still browse the board.</span><a href="#home">Back to the board</a></div>
  {:else if problem}
    <div class="empty state error" role="alert"><b>Sign-in didn&rsquo;t work</b><span>Please try again in a moment.</span><a href="#home">Back to the board</a></div>
  {:else if !me}
    <div class="empty">{#if app.me}<a href="auth/login">Sign in with Discord</a> to see your page.{:else}Sign-in isn&rsquo;t available here.{/if}</div>
  {:else if !data}
    <ViewStatus loading="Loading your page" />
  {:else}
    <p class="help">Changes save straight away. The rest of the site catches up in about a minute.</p>
    <div class="parts"><SegmentSwitch label="What to show" items={parts} value={part} onchange={(v) => { if (v) part = v; }} /></div>
    {#if part === 'wishlist'}
      {#key me.player}<WishlistEditor oncount={(n) => (wishes = n)} />{/key}
    {:else if part === 'builds'}
      {#key me.player}<BuildsEditor {data} oncount={(n) => (saved = n)} />{/key}
    {:else}
      {#key me.player}<ShowcaseEditor {data} oncount={(n) => (shown = n)} />{/key}
    {/if}
    {#if data.everyone.some((p) => p.id === me.player)}
      <p><a href={playerHref(me.player)}>See your public player page</a></p>
    {/if}
    <div class="farming">{#key me.player}<FarmsEditor mechanics={data.mechanics} />{/key}</div>
  {/if}
</section>

<style>
  h1 { margin-bottom: 14px; }
  .help { margin: 0 0 14px; color: var(--muted); }
  .parts { display: flex; margin-bottom: 20px; }
  .farming { margin-top: 32px; }
</style>
