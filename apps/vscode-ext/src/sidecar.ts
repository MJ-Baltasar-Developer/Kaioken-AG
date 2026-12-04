import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

export interface SidecarProbeResult {
  available: boolean;
  binaryPath: string | null;
}

export interface ComposeSelectionInput {
  goal: string;
  selectionText: string;
  filePath?: string;
}

export interface ComposeResult {
  engine: 'native-sidecar' | 'pure-ts-fallback';
  promptText: string;
  redactionCount: number;
}

const SECRET_PATTERNS: RegExp[] = [
  /([A-Z][A-Z0-9_]*(?:KEY|SECRET|TOKEN|PASSWORD|PASS|CREDENTIAL)[A-Z0-9_]*[ \t]*=[ \t]*)(?:"([^"\r\n]+)"|'([^'\r\n]+)'|([^\s#\r\n;'"=>][^\s#\r\n;'"]*))/g,
  /(Bearer[ \t]+)[A-Za-z0-9._~+/=-]{16,}/g,
  /-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z0-9 ]*PRIVATE KEY-----/g,
];

function shannonEntropy(s: string): number {
  if (s.length === 0) return 0;
  const freq = new Map<string, number>();
  for (const ch of s) {
    freq.set(ch, (freq.get(ch) ?? 0) + 1);
  }
  let h = 0;
  for (const count of freq.values()) {
    const p = count / s.length;
    h -= p * Math.log2(p);
  }
  return h;
}

export function redactSecretsFallback(input: string): {
  sanitized: string;
  count: number;
} {
  let count = 0;
  let out = input;

  for (const re of SECRET_PATTERNS) {
    out = out.replace(re, (full, prefix?: string) => {
      count += 1;
      if (prefix && (prefix.includes('=') || prefix.startsWith('Bearer'))) {
        return `${prefix}[REDACTED_SECRET]`;
      }
      return '[REDACTED_SECRET]';
    });
  }

  // Catch standalone high-entropy tokens (H >= 4.75, length >= 28).
  out = out.replace(/\b[A-Za-z0-9+/_=-]{28,}\b/g, (token) => {
    if (token === 'REDACTED_SECRET') return token;
    if (shannonEntropy(token) >= 4.75 && /[A-Z]/.test(token) && /[a-z]/.test(token) && /[0-9]/.test(token)) {
      count += 1;
      return '[REDACTED_SECRET]';
    }
    return token;
  });

  return { sanitized: out, count };
}

export function detectSidecar(searchPath: string = process.env.PATH ?? ''): SidecarProbeResult {
  const binNames = process.platform === 'win32' ? ['ag-suite.exe', 'ag-suite.cmd'] : ['ag-suite'];
  for (const dir of searchPath.split(path.delimiter)) {
    if (!dir) continue;
    for (const name of binNames) {
      const candidate = path.join(dir, name);
      if (fs.existsSync(candidate)) {
        return { available: true, binaryPath: candidate };
      }
    }
  }
  return { available: false, binaryPath: null };
}

function defaultExecNative(bin: string, input: ComposeSelectionInput): string {
  const args = ['prompt', '--goal', input.goal, '--json'];
  if (input.filePath) {
    args.push('--file', input.filePath);
  }
  const stdout = execFileSync(bin, args, { encoding: 'utf8', timeout: 10_000 });
  const parsed = JSON.parse(stdout) as { prompt_text?: string };
  return parsed.prompt_text ?? stdout;
}

export function composePromptWithFallback(
  input: ComposeSelectionInput,
  probe: SidecarProbeResult = detectSidecar(),
  execNative: (bin: string, input: ComposeSelectionInput) => string = defaultExecNative,
): ComposeResult {
  if (probe.available && probe.binaryPath) {
    try {
      const nativeOutput = execNative(probe.binaryPath, input);
      const { sanitized, count } = redactSecretsFallback(nativeOutput);
      return {
        engine: 'native-sidecar',
        promptText: sanitized,
        redactionCount: count,
      };
    } catch {
      // Fall through cleanly to pure-TS deterministic fallback.
    }
  }

  const refLine = input.filePath ? `- @${input.filePath.replace(/\\/g, '/')}` : '- Inline selection';
  const rawPrompt = [
    '## Static Rules & Architecture',
    '- MUST preserve existing public contracts and run automated verification.',
    '- NEVER leak secrets, credentials, or `.env` values.',
    '',
    '## Target References',
    refLine,
    input.selectionText.trim() ? `\`\`\`text\n${input.selectionText.trim()}\n\`\`\`` : '',
    '',
    '## Constraints & Verification',
    '- Orchestration: Single focused agent pass with regression test first.',
    '- Verification command: run project test suite.',
    '',
    '## User Task Delta',
    input.goal.trim(),
  ]
    .filter((line) => line !== undefined)
    .join('\n');

  const { sanitized, count } = redactSecretsFallback(rawPrompt);
  return {
    engine: 'pure-ts-fallback',
    promptText: sanitized,
    redactionCount: count,
  };
}
