<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    /** The line of help under the title. */
    help: Snippet;
  }
  let { title, help }: Props = $props();
</script>

<div class="vhead">
  <div>
    <h1>{title}</h1>
    <p class="help">{@render help()}</p>
  </div>
</div>
