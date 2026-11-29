<script lang="ts">
  import ClassSigil from '../components/ClassSigil.svelte';
  import PlayerAvatar from '../components/PlayerAvatar.svelte';
  import PlayerCounts from '../components/PlayerCounts.svelte';
  import SearchField from '../components/SearchField.svelte';
  import ViewHead from '../components/ViewHead.svelte';
  import ViewStatus from '../components/ViewStatus.svelte';
  import { useApp } from '../lib/app-state.svelte';
  import { ccClass, classIcon } from '../lib/classes';
  import { playerHref } from '../lib/data';
  import { playerInfo } from '../lib/players';

  const app = useApp();
  const data = $derived(app.data);

  const cards = $derived.by(() => {
    if (!data) return [];
    const q = app.playersQuery.trim().toLowerCase();
    return data.everyone
      .filter((p) => !q || p.name.toLowerCase().includes(q))
      .map((p) => {
        const info = playerInfo(data, p.id);
        const avatar = data.avatars.get(p.id);
        return { info, avatar, icon: classIcon(data, info.mainClass), href: playerHref(p.id) };
      });
  });
</script>

<section>
  <ViewHead title="Players">
    {#snippet filters()}
      <SearchField label="Search" placeholder="Player name" value={app.playersQuery} disabled={!data} onchange={(v) => (app.playersQuery = v)} />
    {/snippet}
  </ViewHead>

  {#if !data}
    <ViewStatus loading="Loading players" />
  {:else}
    <div class="pcards">
      {#each cards as { info, avatar, icon, href } (info.id)}
        <!-- A player without a proper key has no page, so their card isn't a link. -->
        <svelte:element this={href ? 'a' : 'div'} class={['pcard', ccClass(info.mainClass), avatar && 'pictured']} {href}>
          <!-- Their Discord picture takes the place of the class badge. -->
          {#if avatar}
            <PlayerAvatar src={avatar} size={48} />
          {:else if icon}
            <span class="pbadge"><ClassSigil {icon} letter={info.mainClass.charAt(0)} label={info.mainClass} /></span>
          {/if}
          <div class="pbody">
            <div class="pname">{info.name}</div>
            {#if info.classes.length}
              <!-- A line only breaks between classes, never inside "Class . Ascendancy". -->
              <div class="pcls">{#each info.classes as c, i (c)}{i ? ' ' : ''}<span class="one">{c}{i < info.classes.length - 1 ? ',' : ''}</span>{/each}</div>
            {:else}
              <div class="pcls">No builds yet</div>
            {/if}
            <PlayerCounts {info} />
          </div>
        </svelte:element>
      {:else}
        <div class="empty">{data.everyone.length ? 'No matches.' : 'None yet. Use /build add.'}</div>
      {/each}
    </div>
  {/if}
</section>

<style>
  /* Wide enough for the longest "Class . Ascendancy" beside a picture. */
  .pcards { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(340px, 100%), 1fr)); gap: 12px; }
  .one { display: inline-block; }
  .empty { grid-column: 1 / -1; }
  /* A light wash of the newest build's class colour (--cc, from global.css), as on the home page. */
  .pcard { position: relative; display: block; min-width: 0; padding: 14px 16px; background: color-mix(in srgb, var(--cc, transparent) 10%, var(--panel)); border: 1px solid color-mix(in srgb, var(--cc, var(--line)) 28%, var(--line)); border-radius: 10px; box-shadow: inset 3px 0 0 color-mix(in srgb, var(--cc, transparent) 70%, transparent); color: inherit; text-decoration: none; }
  a.pcard:hover { background: color-mix(in srgb, var(--cc, var(--faint)) 16%, var(--panel-2)); border-color: color-mix(in srgb, var(--cc, var(--line-2)) 45%, var(--line-2)); }
  .pcard :global(.avatar) { border: 2px solid color-mix(in srgb, var(--cc, var(--line-2)) 60%, transparent); }
  .pname { padding-right: 40px; font-weight: 600; font-size: 16px; overflow-wrap: anywhere; }
  .pcls { padding-right: 40px; color: color-mix(in srgb, var(--cc, var(--muted)) 75%, var(--fg)); font-size: 13px; overflow-wrap: anywhere; }
  .pictured { display: flex; align-items: flex-start; gap: 12px; }
  .pbody { min-width: 0; }
  .pictured .pname, .pictured .pcls { padding-right: 0; }
  .pbadge { position: absolute; top: 12px; right: 12px; display: flex; }
</style>
