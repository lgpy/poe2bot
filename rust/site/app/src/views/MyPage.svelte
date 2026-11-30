<script lang="ts">
  import SegmentSwitch from '../components/SegmentSwitch.svelte';
  import ShowcaseCard from '../components/ShowcaseCard.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import WishlistEditor from '../components/WishlistEditor.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { playerHref } from '../lib/data';
  import { keyed } from '../lib/keys';

  interface Props {
    /** Where a sign-in that didn't work lands. */
    problem?: 'signin-failed' | 'signin-not-member';
  }
  let { problem }: Props = $props();

  const app = useApp();
  const data = $derived(app.data);
  const me = $derived(app.me?.signedIn ? app.me : null);
  const shown = $derived(data && me ? keyed(data.showcase.filter((s) => s.id === me.player), (s) => `${s.id}|${s.name}|${s.at}`) : []);
  let part = $state('wishlist');
  let wishes = $state<number | null>(null);
  const parts = $derived([
    { value: 'wishlist', label: wishes === null ? 'Wishlist' : `Wishlist (${wishes})` },
    { value: 'showcase', label: `Showcase (${shown.length})` },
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
    <p class="help">
      {#if part === 'wishlist'}Changes save straight away. The rest of the site catches up in about a minute.
      {:else}Add and remove items in Discord for now.{/if}
    </p>
    <div class="parts"><SegmentSwitch label="What to show" items={parts} value={part} onchange={(v) => { if (v) part = v; }} /></div>
    {#if part === 'wishlist'}
      {#key me.player}<WishlistEditor oncount={(n) => (wishes = n)} />{/key}
    {:else}
      <div class="sgrid">
        {#each shown as { key, row } (key)}
          <ShowcaseCard {data} entry={row} />
        {:else}
          <div class="empty">None yet. Use /showcase add.</div>
        {/each}
      </div>
    {/if}
    {#if data.everyone.some((p) => p.id === me.player)}
      <p><a href={playerHref(me.player)}>See your public player page</a></p>
    {/if}
  {/if}
</section>

<style>
  h1 { margin-bottom: 14px; }
  .help { margin: 0 0 14px; color: var(--muted); }
  .parts { display: flex; margin-bottom: 20px; }
  .sgrid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(440px, 100%), 1fr)); gap: 12px; align-items: start; }
  .sgrid .empty { grid-column: 1 / -1; }
</style>
