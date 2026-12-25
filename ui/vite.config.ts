import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

// `npm run dev` serves the UI with hot reload and forwards /api and /ws to a running
// `rusty-mfd --headless` (default port 2943; override with RUSTY_MFD_URL).
const backend = process.env.RUSTY_MFD_URL ?? 'http://127.0.0.1:2943';

// `npm run build:demo`: the demo on the website. It lies in a subfolder of a static site, so its
// paths are relative, and it cannot be installed as an app.
const demoPage = {
  name: 'demo-page',
  transformIndexHtml: (html: string) =>
    html
      .replace(/\s*<link rel="manifest"[^>]*>/, '')
      .replace('<title>RustyMFD</title>', '<title>RustyMFD demo</title>\n    <meta name="robots" content="noindex" />'),
};

export default defineConfig(({ mode }) => ({
  plugins: [svelte(), ...(mode === 'demo' ? [demoPage] : [])],
  base: mode === 'demo' ? './' : '/',
  build: {
    outDir: mode === 'demo' ? '../target/site/demo' : 'dist',
    emptyOutDir: true,
    target: 'es2022',
    // Embedded in the binary: no source maps, one small bundle.
    sourcemap: false,
  },
  server: {
    port: 5173,
    proxy: {
      '/api': backend,
      '/ws': { target: backend.replace(/^http/, 'ws'), ws: true },
    },
  },
}));
