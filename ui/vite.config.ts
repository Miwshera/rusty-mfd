import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

// `npm run dev` serves the UI with hot reload and forwards /api and /ws to a running
// `rusty-mfd --headless` (default port 2943; override with RUSTY_MFD_URL).
const backend = process.env.RUSTY_MFD_URL ?? 'http://127.0.0.1:2943';

export default defineConfig({
  plugins: [svelte()],
  build: {
    outDir: 'dist',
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
});
