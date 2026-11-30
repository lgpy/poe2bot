<script lang="ts">
  import ItemGrid from '../components/ItemGrid.svelte';
  import ItemTable from '../components/ItemTable.svelte';
  import SectionLabel from '../components/SectionLabel.svelte';
  import SegmentSwitch from '../components/SegmentSwitch.svelte';
  import ShowcaseCard from '../components/ShowcaseCard.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { playerHref, type Item } from '../lib/data';
  import { keyed } from '../lib/keys';
  import { playerInfo } from '../lib/players';
  import { bySlot } from '../lib/slots';

  interface Props {
    /** Where a sign-in that didn't work lands. */
    problem?: 'signin-failed' | 'signin-not-member';
  }
  let { problem }: Props = $props();

  const app = useApp();
  const data = $derived(app.data);
  const me = $derived(app.me?.signedIn ? app.me : null);
  const info = $derived(data && me ? playerInfo(data, me.player) : null);
  const shown = $derived(data && me ? keyed(data.showcase.filter((s) => s.id === me.player), (s) => `${s.id}|${s.name}|${s.at}`) : []);
  let part = $state('wishlist');
  const parts = $derived([
    { value: 'wishlist', label: `Wishlist (${(info?.core.length ?? 0) + (info?.nice.length ?? 0)})` },
    { value: 'showcase', label: `Showcase (${shown.length})` },
  ]);

  const inOrder = (items: Item[]): Item[] => {
    const slots = bySlot(data?.slotOrder ?? []);
    return [...items].sort((a, b) => slots(a, b) || a.item.localeCompare(b.item));
  };
</script>

<section>
  <h1>My page</h1>
  {#if problem === 'signin-not-member'}
    <div class="empty state error" role="alert"><b>Not in the Discord server</b><span>Only server members can sign in. You can still browse the board.</span><a href="#home">Back to the board</a></div>
  {:else if problem}
    <div class="empty state error" role="alert"><b>Sign-in didn&rsquo;t work</b><span>Please try again in a moment.</span><a href="#home">Back to the board</a></div>
  {:else if !me}
    <div class="empty">{#if app.me}<a href="auth/login">Sign in with Discord</a> to see your page.{:else}Sign-in isn&rsquo;t available here.{/if}</div>
  {:else if !data || !info}
    <ViewStatus loading="Loading your page" />
  {:else}
    <p class="help">Make changes in Discord for now. They show here after about a minute.</p>
    <div class="parts"><SegmentSwitch label="What to show" items={parts} value={part} onchange={(v) => { if (v) part = v; }} /></div>
    {#if part === 'wishlist'}
      <SectionLabel text="Build-enabling" count={info.core.length} tier="core" />
      {#if info.core.length}<ItemGrid items={inOrder(info.core)} />{:else}<div class="empty">None.</div>{/if}
      <SectionLabel text="Nice to have" count={info.nice.length} tier="nice" />
      {#if info.nice.length}<ItemTable items={inOrder(info.nice)} />{:else}<div class="empty">None.</div>{/if}
    {:else}
      <div class="sgrid">
        {#each shown as { key, row } (key)}
          <ShowcaseCard {data} entry={row} />
        {:else}
          <div class="empty">None yet. Use /showcase add.</div>
        {/each}
      </div>
    {/if}
    {#if info.builds.length || info.core.length || info.nice.length || shown.length}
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
