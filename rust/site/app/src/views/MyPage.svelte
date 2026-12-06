<script lang="ts">
  import BuildsEditor from '../components/BuildsEditor.svelte';
  import FarmsEditor from '../components/FarmsEditor.svelte';
  import ShowcaseEditor from '../components/ShowcaseEditor.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import WishlistEditor from '../components/WishlistEditor.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { playerHref } from '../lib/data';
  import Button from '../ui/Button.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
  import ErrorState from '../ui/ErrorState.svelte';
  import PageHeader from '../ui/PageHeader.svelte';
  import SegmentedControl from '../ui/SegmentedControl.svelte';
  import TextLink from '../ui/TextLink.svelte';

  interface Props {
    // Where a sign-in that didn't work lands.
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
  <PageHeader title="My page" />
  {#snippet back()}<TextLink href="#home">Back to the board</TextLink>{/snippet}
  {#snippet signIn()}<Button variant="primary" href="auth/login">Sign in with Discord</Button>{/snippet}
  {#if problem === 'signin-not-member'}
    <ErrorState title="Not in the Discord server" detail="Only server members can sign in. You can still browse the board." action={back} live />
  {:else if problem}
    <ErrorState title={'Sign-in didn\u{2019}t work'} detail="Please try again in a moment." action={back} live />
  {:else if !me}
    {#if app.me}
      <EmptyState text="Sign in to see your page." action={signIn} />
    {:else}
      <EmptyState text={'Sign-in isn\u{2019}t available here.'} />
    {/if}
  {:else if !data}
    <ViewStatus loading="Loading your page" />
  {:else}
    <div class="parts"><SegmentedControl label="What to show" items={parts} value={part} onchange={(v) => { if (v) part = v; }} /></div>
    {#if part === 'wishlist'}
      {#key me.player}<WishlistEditor oncount={(n) => (wishes = n)} />{/key}
    {:else if part === 'builds'}
      {#key me.player}<BuildsEditor {data} oncount={(n) => (saved = n)} />{/key}
    {:else}
      {#key me.player}<ShowcaseEditor {data} oncount={(n) => (shown = n)} />{/key}
    {/if}
    {#if data.everyone.some((p) => p.id === me.player)}
      <p class="public"><TextLink href={playerHref(me.player) ?? '#players'}>See your public player page</TextLink></p>
    {/if}
    <div class="farming">{#key me.player}<FarmsEditor mechanics={data.mechanics} />{/key}</div>
  {/if}
</section>

<style>
  .parts { display: flex; margin-bottom: var(--s-5); }
  .public { margin: var(--s-4) 0 0; }
  .farming { margin-top: var(--s-6); }
</style>
