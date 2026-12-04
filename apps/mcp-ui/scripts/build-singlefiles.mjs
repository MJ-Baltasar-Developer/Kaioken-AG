import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'vite';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rootDir = path.resolve(__dirname, '..');
const distDir = path.join(rootDir, 'dist');

fs.rmSync(distDir, { recursive: true, force: true });

for (const entry of ['prompt-card', 'explorer-panel']) {
  process.env.AG_ENTRY = entry;
  await build({
    root: rootDir,
    configFile: path.join(rootDir, 'vite.config.ts'),
  });
}
