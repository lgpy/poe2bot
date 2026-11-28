<script lang="ts">
  interface Props {
    text: string;
    count: number;
    tier?: 'core' | 'nice';
  }
  let { text, count, tier }: Props = $props();
</script>

<h2 class={['sec', tier]}>{text} <span class="ct">&middot; {count}</span></h2>
