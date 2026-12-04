import { execFile } from 'node:child_process';

export interface HeadlessAgyEvent {
  type: string;
  content?: string;
  raw: Record<string, unknown>;
}

export function buildHeadlessAgyArgs(prompt: string, workspaceRoot?: string): string[] {
  const args = ['-p', prompt, '--output-format', 'stream-json'];
  if (workspaceRoot && workspaceRoot.trim()) {
    args.push('--cwd', workspaceRoot.trim());
  }
  return args;
}

export function parseStreamJsonOutput(ndjson: string): HeadlessAgyEvent[] {
  const events: HeadlessAgyEvent[] = [];
  for (const line of ndjson.split(/\r?\n/)) {
    const trimmed = line.trim();
    if (!trimmed) continue;
    try {
      const parsed = JSON.parse(trimmed) as Record<string, unknown>;
      if (typeof parsed === 'object' && parsed !== null) {
        events.push({
          type: typeof parsed.type === 'string' ? parsed.type : 'message',
          content: typeof parsed.content === 'string' ? parsed.content : undefined,
          raw: parsed,
        });
      }
    } catch {
      // Ignore non-JSON log lines from stream output.
    }
  }
  return events;
}

export function runHeadlessAgy(
  prompt: string,
  workspaceRoot?: string,
  agyBin: string = process.platform === 'win32' ? 'agy.exe' : 'agy',
): Promise<HeadlessAgyEvent[]> {
  return new Promise((resolve, reject) => {
    execFile(
      agyBin,
      buildHeadlessAgyArgs(prompt, workspaceRoot),
      { encoding: 'utf8', maxBuffer: 10 * 1024 * 1024 },
      (err, stdout) => {
        if (err) {
          reject(err);
          return;
        }
        resolve(parseStreamJsonOutput(stdout));
      },
    );
  });
}
