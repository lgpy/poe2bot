<script lang="ts">
  import ViewHead from '../components/ViewHead.svelte';
  import { RESOURCES } from '../lib/resources';
</script>

<section>
  <ViewHead title="Resources" />

  {#each RESOURCES as group (group.title)}
    <div class="group {group.accent}">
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
  .orange { --accent: #e8813a; }
  .green { --accent: #5fbf7a; }
  .blue { --accent: #5aa9e6; }
  .purple { --accent: #a98be8; }
  .gold { --accent: #d9b44a; }
  .teal { --accent: #45c1b8; }
  h2 { color: var(--accent); border-bottom-color: color-mix(in srgb, var(--accent) 35%, transparent); }
  .group + .group { margin-top: 22px; }
  .rlinks { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 8px; }
  a { display: flex; align-items: center; gap: 12px; height: 100%; padding: 12px 14px; background: linear-gradient(100deg, color-mix(in srgb, var(--accent) 14%, var(--panel)), var(--panel) 70%); border: 1px solid color-mix(in srgb, var(--accent) 28%, var(--line)); border-left: 3px solid var(--accent); border-radius: 10px; color: var(--fg); font-weight: 600; text-decoration: none; }
  a:hover { background: color-mix(in srgb, var(--accent) 18%, var(--panel)); border-color: var(--accent); }
  img, .mono { width: 32px; height: 32px; flex: none; border-radius: 6px; }
  img { object-fit: contain; }
  img.light { background: #e6e8eb; padding: 2px; }
  .mono { display: grid; place-items: center; background: var(--well); color: var(--accent); font: 700 12px var(--font-mono); }
  .rt { display: flex; flex-direction: column; min-width: 0; }
  small { color: var(--muted); font-weight: 400; font-size: 12px; overflow-wrap: anywhere; }
</style>
