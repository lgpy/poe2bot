<script lang="ts">
  import Brand from '../../ui/Brand.svelte';
  import NavBar from '../../ui/NavBar.svelte';
  import NavLink from '../../ui/NavLink.svelte';
  import NavMenu from '../../ui/NavMenu.svelte';
  import TopBar from '../../ui/TopBar.svelte';

  interface Props {
    current?: string;
    label?: string;
  }
  let { current = '', label }: Props = $props();
</script>

{#snippet barBrand()}
  <Brand href="#home" name="Fat Ark" tagline="League Board" />
{/snippet}

{#snippet barNav()}
  <NavBar {label}>
    <NavLink href="#home" current={current === 'home'}>Home</NavLink>
    <NavMenu
      label="League"
      items={[
        { href: '#leaderboard', label: 'Leaderboard', current: current === 'leaderboard' },
        { href: '#players', label: 'Players' },
      ]}
    />
    <NavLink href="#guide">Guide</NavLink>
  </NavBar>
{/snippet}

{#snippet barEnd()}
  <span class="updated">Updated 7 days ago</span>
{/snippet}

<TopBar brand={barBrand} nav={barNav} end={barEnd} />
