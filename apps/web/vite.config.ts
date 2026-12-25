import { viteSingleFile } from 'vite-plugin-singlefile';
import { defineConfig } from 'vitest/config';

// One HTML file with everything inside, so it also opens with a double-click and never calls another server.
export default defineConfig({
  base: './',
  esbuild: { jsx: 'automatic' },
  plugins: [viteSingleFile()],
  // Motion marks its files for server components, which do not apply here. Hides only that notice.
  build: { rollupOptions: { onwarn: (w, warn) => w.code !== 'MODULE_LEVEL_DIRECTIVE' && warn(w) } },
  server: { port: 5180 },
  test: { environment: 'jsdom' },
});
