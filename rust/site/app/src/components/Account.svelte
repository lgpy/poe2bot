<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import Button from '../ui/Button.svelte';

  const app = useApp();
</script>

{#if app.me?.signedIn}
  <div class="account">
    <a class="who" href="#me">{app.me.name}</a>
    <Button variant="ghost" size="sm" onclick={() => app.signOut()}>Sign out</Button>
  </div>
{:else if app.me}
  <Button variant="primary" size="sm" href="auth/login">Sign in<span class="long">&nbsp;with Discord</span></Button>
{/if}

<style>
  .account { display: flex; align-items: center; gap: var(--s-2); min-width: 0; }
  .who { max-width: 14ch; overflow: hidden; color: var(--parchment); font: var(--t-md) var(--font-display); letter-spacing: var(--track); text-overflow: ellipsis; white-space: nowrap; text-decoration: none; text-shadow: 0 1px 0 #000; }
  .who:hover { color: var(--gold-hi); }
  @media (max-width: 767px) {
    .long, .who { display: none; }
  }
</style>
