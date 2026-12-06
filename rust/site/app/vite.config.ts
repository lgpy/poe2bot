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

// The fonts live in rust/site/, next to where app.css is published. In dev, a request for one at
// any path is handed to Vite's own file serving (fs.allow lists them).
const fontNames = ['fontin-smallcaps.ttf', ...['400', '400i', '500', '600', '700'].map((w) => `spectral-${w}.woff2`)];
const fontDir = new URL('../', import.meta.url).pathname;
const devFonts: Plugin = {
  name: 'dev-fonts',
  apply: 'serve',
  configureServer(server) {
    server.middlewares.use((req, _res, next) => {
      // Typed loosely: the project has no Node type definitions.
      const r = req as { url?: string };
      const name = r.url?.split('?')[0].split('/').pop();
      if (name && fontNames.includes(name)) r.url = `/@fs${fontDir}${name}`;
      next();
    });
  },
};

export default defineConfig(({ command }) => ({
  base: './',
  plugins: [svelte(), svelteTesting(), fontCredit, devFonts],
  // In dev, serve the bot's generated site/ folder so data.json and img/ are its real output.
  publicDir: command === 'serve' ? '../../../site' : false,
  server: {
    host: '127.0.0.1',
    port: 5183,
    strictPort: true,
    // security.test.ts reads site.rs, which is outside this folder. Vite checks a ?raw import both
    // with and without the query, so a single-file entry needs both spellings. The logo is for the
    // dev-only design page (design.html); the fonts are for devFonts.
    fs: { allow: ['.', '../../src/site.rs', '../../src/site.rs?raw', '../logo.png', ...fontNames.map((f) => `../${f}`)] },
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
