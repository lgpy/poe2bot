<script lang="ts">
  import ViewHead from '../components/ViewHead.svelte';
  import { RESOURCES } from '../lib/resources';
</script>

<section>
  <ViewHead title="Resources">
    {#snippet help()}Useful tools and links.{/snippet}
  </ViewHead>

  {#each RESOURCES as group (group.title)}
    <div>
      <h2 class="sec">{group.title}</h2>
      <ul class="rlinks">
        {#each group.links as link (link.url)}
          <li>
            <a href={link.url} target="_blank" rel="noopener noreferrer">
              {#if link.icon}
                <img class={{ light: link.light }} src={link.icon} alt="" width="32" height="32">
              {:else}
                <span class="mono" aria-hidden="true">RE</span>
              {/if}
              <span class="rt">{link.name}<small>{link.domain}</small></span>
            </a>
          </li>
        {/each}
      </ul>
    </div>
  {/each}
</section>

<style>
  .rlinks { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 8px; }
  a { display: flex; align-items: center; gap: 12px; height: 100%; padding: 12px 14px; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; color: var(--fg); font-weight: 600; text-decoration: none; }
  a:hover { background: var(--panel-2); border-color: var(--line-2); }
  img, .mono { width: 32px; height: 32px; flex: none; border-radius: 6px; }
  img { object-fit: contain; }
  img.light { background: #e6e8eb; padding: 2px; }
  .mono { display: grid; place-items: center; background: var(--well); color: var(--muted); font: 700 12px var(--font-mono); }
  .rt { display: flex; flex-direction: column; min-width: 0; }
  small { color: var(--muted); font-weight: 400; font-size: 12px; overflow-wrap: anywhere; }
</style>
