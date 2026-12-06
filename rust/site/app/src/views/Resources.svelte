<script lang="ts">
  import { RESOURCES } from '../lib/resources';
  import LinkTile from '../ui/LinkTile.svelte';
  import PageHeader from '../ui/PageHeader.svelte';
  import SectionHeading from '../ui/SectionHeading.svelte';
</script>

<section>
  <PageHeader title="Resources" />

  {#each RESOURCES as group (group.title)}
    <SectionHeading text={group.title} />
    <ul class="rlinks" role="list">
      {#each group.links as link (link.url)}
        <li><LinkTile href={link.url} title={link.name} domain={link.domain} icon={link.icon} light={link.light} letters="RE" /></li>
      {/each}
    </ul>
  {/each}
</section>

<style>
  .rlinks { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: var(--s-2); margin: 0; padding: 0; list-style: none; }
  .rlinks :global(.lt) { height: 100%; }
</style>
