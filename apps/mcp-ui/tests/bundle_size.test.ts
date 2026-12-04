import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it, vi } from 'vitest';
import { createMcpHostBridge } from '../src/mcp-bridge';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const DIST_DIR = path.resolve(__dirname, '../dist');
const TWO_MIB = 2 * 1024 * 1024;

describe('@ag-suite/mcp-ui single-file bundles and eager persistence', () => {
  it('builds self-contained prompt-card.html and explorer-panel.html under 2 MiB each', () => {
    for (const file of ['prompt-card.html', 'explorer-panel.html']) {
      const fullPath = path.join(DIST_DIR, file);
      expect(fs.existsSync(fullPath), `missing built bundle ${fullPath}`).toBe(true);

      const stat = fs.statSync(fullPath);
      expect(stat.size).toBeGreaterThan(1024);
      expect(stat.size).toBeLessThan(TWO_MIB);

      const html = fs.readFileSync(fullPath, 'utf8');
      expect(html).toContain('<!DOCTYPE html>');
      // Must be completely self-contained (no external script or stylesheet references).
      expect(html).not.toMatch(/<script[^>]+src=/i);
      expect(html).not.toMatch(/<link[^>]+rel=["']stylesheet["'][^>]+href=/i);
    }
  });

  it('flushes state mutations eagerly to persist_ui_state without waiting for ui/resource-teardown', async () => {
    const callServerTool = vi.fn(async () => ({
      content: [{ type: 'text', text: '{"ok":true}' }],
    }));

    const bridge = createMcpHostBridge({ callServerTool });
    await bridge.persistState('explorer.include_critical', true);
    await bridge.persistState('explorer.staged_skills', ['trailofbits/skills']);

    expect(callServerTool).toHaveBeenCalledTimes(2);
    expect(callServerTool).toHaveBeenNthCalledWith(1, {
      name: 'persist_ui_state',
      arguments: {
        key: 'explorer.include_critical',
        value_json: 'true',
      },
    });
    expect(callServerTool).toHaveBeenNthCalledWith(2, {
      name: 'persist_ui_state',
      arguments: {
        key: 'explorer.staged_skills',
        value_json: JSON.stringify(['trailofbits/skills']),
      },
    });
  });
});
