<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';

  interface Props {
    /** What the loading line says, like "Loading farms". */
    loading: string;
  }
  let { loading }: Props = $props();

  const app = useApp();
</script>

{#if app.status === 'loading'}
  <div class="empty state" role="status"><span class="spinner" aria-hidden="true"></span>{loading}&hellip;</div>
{:else if app.status === 'error'}
  <div class="empty state error" role="alert"><b>Couldn't load the league board</b><span>{app.error} Try refreshing the page in a minute.</span></div>
{/if}
