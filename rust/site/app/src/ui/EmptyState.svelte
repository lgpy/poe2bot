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
  /* A sunk dashed well. */
  .es { display: grid; justify-items: center; gap: var(--s-3); padding: var(--s-5); background: linear-gradient(180deg, rgba(0, 0, 0, .35), rgba(0, 0, 0, .15)); border: 1px dashed #4e3a24; border-radius: var(--radius); box-shadow: inset 0 2px 6px rgba(0, 0, 0, .6); text-align: center; }
  p { margin: 0; color: var(--muted); font-style: italic; }
</style>
