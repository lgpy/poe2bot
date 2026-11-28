import { svelte } from '@sveltejs/vite-plugin-svelte';
import { svelteTesting } from '@testing-library/svelte/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig(({ command }) => ({
  base: './',
  plugins: [svelte(), svelteTesting()],
  // In dev, serve the bot's generated site/ folder so data.json and img/ are its real output.
  publicDir: command === 'serve' ? '../../../site' : false,
  server: { host: '127.0.0.1', port: 5183, strictPort: true },
  build: {
    outDir: '../dist',
    emptyOutDir: true,
    modulePreload: false,
    cssCodeSplit: false,
    // Fixed names: the bot embeds and uploads these files by name.
    rolldownOptions: {
      output: { entryFileNames: 'app.js', assetFileNames: 'app.css', codeSplitting: false },
    },
  },
  test: { environment: 'jsdom', setupFiles: ['./src/test/setup.ts'], css: false },
}));
