<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    text: string;
    action?: Snippet;
  }
  let { text, action }: Props = $props();
</script>

<div class="es"><p>{text}</p>{#if action}{@render action()}{/if}</div>

<style>
  .es { display: grid; justify-items: center; gap: var(--s-3); padding: var(--s-5); border: 1px dashed var(--line-2); border-radius: var(--radius); text-align: center; }
  p { margin: 0; color: var(--muted); font-style: italic; }
</style>
