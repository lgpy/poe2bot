<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import ErrorState from '../ui/ErrorState.svelte';
  import Spinner from '../ui/Spinner.svelte';

  interface Props {
    // What the loading line says, like "Loading farms".
    loading: string;
  }
  let { loading }: Props = $props();

  const app = useApp();
</script>

{#if app.status === 'loading'}
  <div class="loading" role="status"><Spinner label={loading} /><span aria-hidden="true">{loading}&hellip;</span></div>
{:else if app.status === 'error'}
  <ErrorState title={'Couldn\u{2019}t load the league board'} detail="{app.error} Refresh in a minute." live />
{/if}

<style>
  .loading { display: flex; align-items: center; justify-content: center; gap: var(--s-3); padding: var(--s-6) var(--s-4); color: var(--muted); font-style: italic; }
</style>
