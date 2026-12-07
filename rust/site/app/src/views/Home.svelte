<script lang="ts">
  import CommandDemos from '../components/CommandDemos.svelte';
  import FoundEntry from '../components/FoundEntry.svelte';
  import HomePlayers from '../components/HomePlayers.svelte';
  import JoinDialog from '../components/JoinDialog.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { JOIN_STEPS, LEAGUE_INVITE } from '../lib/home';
  import { keyed } from '../lib/keys';
  import Button from '../ui/Button.svelte';
  import Callout from '../ui/Callout.svelte';
  import CopyField from '../ui/CopyField.svelte';
  import FeedList from '../ui/FeedList.svelte';
  import PageHeader from '../ui/PageHeader.svelte';
  import Panel from '../ui/Panel.svelte';
  import SectionHeading from '../ui/SectionHeading.svelte';
  import StepList from '../ui/StepList.svelte';
  import TextLink from '../ui/TextLink.svelte';

  // The newest few; the Found uniques view shows them all.
  const LATEST = 8;

  const app = useApp();
  const data = $derived(app.data);
  const latest = $derived(keyed((data?.found ?? []).slice(0, LATEST), (f) => `${f.id}|${f.name}|${f.at}`));
  const steps = JOIN_STEPS.map((text) => ({ key: text, text }));
</script>

{#snippet join()}<JoinDialog />{/snippet}
{#snippet guide()}<Button variant="secondary" href="#guide">New player guide</Button>{/snippet}

<!-- The middle comes first in the page, so it's first when read aloud and on a narrow screen. -->
<section class="home">
  <div class="centre">
    <PageHeader title="Quick start">{#snippet help()}Everything you need to play with Fat Ark.{/snippet}</PageHeader>

    <div class="callouts">
      <Callout title="Join our Discord" text="Get set up in a couple of minutes." action={join} />
      <Callout title="New to POE? Start with this" text="Beginner builds, what gear to keep and tips." action={guide} />
    </div>

    <SectionHeading text="Join the private league" />
    <div class="league">
      <CopyField text={LEAGUE_INVITE} what="invite link" />
      <StepList {steps} />
    </div>

    <SectionHeading text="Using the Discord bot" />
    <CommandDemos />
  </div>

  <aside class="rail players" aria-label="Leaderboard">
    <Panel variant="focal" title="Leaderboard" titleAlign="center" padding="sm"><HomePlayers /></Panel>
    <TextLink href="#leaderboard">Full leaderboard</TextLink>
  </aside>

  <aside class="rail finds" aria-labelledby="home-finds">
    <SectionHeading text="Recently found" id="home-finds" />
    <div class="latest">
      <FeedList>
        {#if app.status === 'loading'}
          <li class="fempty">Loading&hellip;</li>
        {:else if data}
          {#each latest as { key, row } (key)}
            <FoundEntry found={row} />
          {:else}
            <li class="fempty">None yet. Paste in #found-uniques.</li>
          {/each}
        {/if}
      </FeedList>
    </div>
    <TextLink href="#found-all">All found uniques</TextLink>
  </aside>
</section>

<style>
  .home { display: grid; grid-template-columns: 340px minmax(0, 1fr) 360px; grid-template-areas: "players centre finds"; align-items: stretch; min-height: calc(100vh - var(--head, 67px) - 100px); }
  .centre { grid-area: centre; width: 100%; max-width: 1120px; justify-self: center; padding: var(--s-6) var(--s-6) var(--s-7); min-width: 0; }
  .callouts { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--s-4); }
  .league { display: grid; gap: var(--s-3); }

  .rail { display: grid; align-content: start; justify-items: start; gap: var(--s-3); min-width: 0; padding: var(--s-6) var(--s-4); }
  .rail > :global(*:not(a)) { justify-self: stretch; }
  .players { grid-area: players; }
  .finds { grid-area: finds; padding: var(--s-6) var(--s-5); border-left: 1px solid var(--line); background: linear-gradient(90deg, rgba(0, 0, 0, .25), transparent 40%); }
  .finds :global(.sh) { margin: 0 0 var(--s-1); }
  .fempty { color: var(--muted); font-size: var(--t-sm); }

  @media (max-width: 1199px) {
    .home { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); grid-template-areas: "centre centre" "players finds"; min-height: 0; }
    .rail, .finds { padding: var(--s-5) var(--s-6); border: 0; border-top: 1px solid var(--line); background: none; }
  }
  @media (max-width: 767px) {
    .home { grid-template-columns: minmax(0, 1fr); grid-template-areas: "centre" "players" "finds"; }
    .centre { padding: var(--s-5) var(--s-4) var(--s-6); }
    .callouts { grid-template-columns: minmax(0, 1fr); }
    .rail, .finds { padding: var(--s-5) var(--s-4); }
  }
</style>
