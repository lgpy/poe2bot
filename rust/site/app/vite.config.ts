import { svelte } from '@sveltejs/vite-plugin-svelte';
import { svelteTesting } from '@testing-library/svelte/vite';
import type { Plugin } from 'vite';
import { defineConfig } from 'vitest/config';

// The font's licence asks for this notice in the CSS, and minifying drops comments, so it's
// added to the finished file.
const fontCredit: Plugin = {
  name: 'font-credit',
  enforce: 'post',
  generateBundle(_, bundle) {
    const css = bundle['app.css'];
    if (css?.type !== 'asset') return;
    css.source = String(css.source).replace(
      '@font-face',
      '/* A font by Jos Buivenga (exljbris) -> www.exljbris.com */ @font-face',
    );
  },
};

export default defineConfig(({ command }) => ({
  base: './',
  plugins: [svelte(), svelteTesting(), fontCredit],
  // In dev, serve the bot's generated site/ folder so data.json and img/ are its real output.
  publicDir: command === 'serve' ? '../../../site' : false,
  server: {
    host: '127.0.0.1',
    port: 5183,
    strictPort: true,
    // security.test.ts reads site.rs, which is outside this folder. Vite checks a ?raw import both
    // with and without the query, so a single-file entry needs both spellings. The font and logo are for the
    // dev-only design page (design.html).
    fs: { allow: ['.', '../../src/site.rs', '../../src/site.rs?raw', '../fontin-smallcaps.ttf', '../logo.png'] },
  },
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
