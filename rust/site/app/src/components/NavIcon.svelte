<script lang="ts" module>
  // Line icons in the style of Tabler Icons (MIT). Inline, so nothing is loaded from elsewhere.
  const paths = {
    home: 'M5 12H3l9-9 9 9h-2M5 12v7a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-7M9 21v-6a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v6',
    heart: 'M19.5 12.6 12 20l-7.500-7.400a5 5 0 1 1 7.500-6.600 5 5 0 1 1 7.500 6.600',
    league: 'M5 7a4 4 0 1 0 8 0 4 4 0 1 0-8 0M3 21v-2a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v2M16 3.1a4 4 0 0 1 0 7.800M21 21v-2a4 4 0 0 0-3-3.850',
    gem: 'M6 5h12l3 5-9 10L3 10ZM10 12 8 9.8l.6-1',
    help: 'M3 12a9 9 0 1 0 18 0 9 9 0 1 0-18 0M12 17v.01M12 13.5a1.5 1.5 0 0 1 1-1.5 2.6 2.6 0 1 0-3-4',
    trophy: 'M8 21h8M12 17v4M7 4h10v8a5 5 0 0 1-10 0ZM3 9a2 2 0 1 0 4 0 2 2 0 1 0-4 0M17 9a2 2 0 1 0 4 0 2 2 0 1 0-4 0',
    user: 'M8 7a4 4 0 1 0 8 0 4 4 0 1 0-8 0M6 21v-2a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v2',
    hammer: 'm11.4 10-7.9 7.9a2.1 2.1 0 0 0 3 3L14.4 13M18 15l4-4M21.5 11.5l-1.9-1.9a2 2 0 0 1-.6-1.4V7l-2.3-2.3a6 6 0 0 0-4.2-1.7H9l.9.8a6.2 6.2 0 0 1 2 4.6V10l2 2h1.2a2 2 0 0 1 1.4.6l1.9 1.9',
    map: 'M3 7l6-3 6 3 6-3v13l-6 3-6-3-6 3ZM9 4v13M15 7v13',
    sparkles: 'M16 18a2 2 0 0 1 2 2 2 2 0 0 1 2-2 2 2 0 0 1-2-2 2 2 0 0 1-2 2M16 6a2 2 0 0 1 2 2 2 2 0 0 1 2-2 2 2 0 0 1-2-2 2 2 0 0 1-2 2M9 18a6 6 0 0 1 6-6 6 6 0 0 1-6-6 6 6 0 0 1-6 6 6 6 0 0 1 6 6',
    photo: 'M15 8h.01M3 6a3 3 0 0 1 3-3h12a3 3 0 0 1 3 3v12a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3ZM3 16l5-5c1-.9 2-.9 3 0l5 5M14 14l1-1c1-.9 2-.9 3 0l3 3',
    compass: 'M3 12a9 9 0 1 0 18 0 9 9 0 1 0-18 0M8 16l2-6 6-2-2 6Z',
    link: 'm9 15 6-6M11 6l.5-.5a5 5 0 0 1 7 7L18 13M13 18l-.4.5a5 5 0 0 1-7.100-7.100L6 11',
  };
  export type IconName = keyof typeof paths;
</script>

<script lang="ts">
  let { name }: { name: IconName } = $props();
</script>

<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={paths[name]} /></svg>

<style>
  svg { flex: none; }
</style>
