import { describe, expect, it, vi } from 'vitest';
import { composePromptWithFallback } from '../sidecar';
import { buildHeadlessAgyArgs, parseStreamJsonOutput } from '../headless_agy';
import { formatBudgetStatusBar } from '../statusbar';

describe('@ag-suite/vscode-ext', () => {
  it('falls back to pure-TS prompt composer with secret redaction when ag-suite sidecar is absent', () => {
    const res = composePromptWithFallback(
      {
        goal: 'Fix retry timeout handling',
        filePath: 'src/api.ts',
        selectionText:
          'const key = "AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY";\nexport function fetchUser() {}',
      },
      { available: false, binaryPath: null },
    );

    expect(res.engine).toBe('pure-ts-fallback');
    expect(res.promptText).toContain('## Static Rules & Architecture');
    expect(res.promptText).toContain('@src/api.ts');
    expect(res.promptText).toContain('## User Task Delta');
    expect(res.promptText).toContain('[REDACTED_SECRET]');
    expect(res.promptText).not.toContain('wJalrXUtnFEMI');
    expect(res.redactionCount).toBeGreaterThanOrEqual(1);
  });

  it('activates native ag-suite sidecar when binary is present', () => {
    const execNative = vi.fn(() => '## Static Rules & Architecture\nNative compiled prompt');
    const res = composePromptWithFallback(
      {
        goal: 'Optimize SQL query',
        filePath: 'src/db.rs',
        selectionText: 'pub fn query() {}',
      },
      { available: true, binaryPath: '/usr/local/bin/ag-suite' },
      execNative,
    );

    expect(res.engine).toBe('native-sidecar');
    expect(execNative).toHaveBeenCalledWith(
      '/usr/local/bin/ag-suite',
      expect.objectContaining({ goal: 'Optimize SQL query' }),
    );
    expect(res.promptText).toContain('Native compiled prompt');
  });

  it('builds headless agy -p --output-format stream-json args and parses NDJSON events', () => {
    const args = buildHeadlessAgyArgs('Run unit tests', '/workspace/demo');
    expect(args).toContain('-p');
    expect(args).toContain('--output-format');
    expect(args).toContain('stream-json');

    const events = parseStreamJsonOutput(
      '{"type":"assistant","content":"Running tests"}\nnot-json\n{"type":"result","content":"ok"}\n',
    );
    expect(events).toHaveLength(2);
    expect(events[0].type).toBe('assistant');
    expect(events[1].type).toBe('result');
  });

  it('formats live status-bar 20k customization budget indicator with warning and eviction-risk states', () => {
    const ok = formatBudgetStatusBar(9_500);
    expect(ok.severity).toBe('ok');
    expect(ok.evictionRisk).toBe(false);
    expect(ok.text).toContain('9,500');
    expect(ok.text).toContain('20,000');

    const warn = formatBudgetStatusBar(17_500);
    expect(warn.severity).toBe('warning');
    expect(warn.evictionRisk).toBe(false);

    const over = formatBudgetStatusBar(21_400);
    expect(over.severity).toBe('critical');
    expect(over.evictionRisk).toBe(true);
    expect(over.tooltip).toMatch(/eviction/i);
  });
});
