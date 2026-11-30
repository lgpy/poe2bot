<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';

  const app = useApp();
</script>

{#if app.me?.signedIn}
  <div class="account">
    <a class="who" href="#me">{app.me.name}</a>
    <button type="button" onclick={() => app.signOut()}>Sign out</button>
  </div>
{:else if app.me}
  <a class="signin" href="auth/login">Sign in<span class="long">&nbsp;with Discord</span></a>
{/if}

<style>
  .account { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .who { max-width: 14ch; overflow: hidden; color: var(--fg); font-weight: 700; text-overflow: ellipsis; white-space: nowrap; text-decoration: none; }
  button, .signin { display: inline-flex; align-items: center; min-height: 40px; padding: 0 12px; border: 1px solid var(--line-2); border-radius: 8px; font: inherit; white-space: nowrap; cursor: pointer; }
  button { background: var(--panel-2); color: var(--fg); }
  .signin { background: #5865f2; border-color: #5865f2; color: #fff; font-weight: 700; text-decoration: none; }
  @media (max-width: 767px) {
    button, .signin { min-height: 44px; }
    .long, .who { display: none; }
  }
</style>
