import { composePromptWithFallback, detectSidecar } from './sidecar';
import { runHeadlessAgy } from './headless_agy';
import { formatBudgetStatusBar } from './statusbar';

interface MinimalVsCodeApi {
  commands: {
    registerCommand(id: string, cb: (...args: unknown[]) => unknown): { dispose(): void };
  };
  window: {
    activeTextEditor?: {
      document: { fileName: string; getText(range?: unknown): string };
      selection: unknown;
    };
    createStatusBarItem(): {
      text: string;
      tooltip: string;
      show(): void;
      dispose(): void;
    };
    showInformationMessage(msg: string): void;
    showInputBox(opts: { prompt: string }): Promise<string | undefined>;
  };
  env: {
    clipboard: { writeText(value: string): Promise<void> };
  };
}

export function activate(context: { subscriptions: Array<{ dispose(): void }> }): void {
  // Dynamically require `vscode` so unit tests run cleanly outside the VS Code extension host.
  const vscode = (globalThis as unknown as { __VSCODE_MOCK__?: MinimalVsCodeApi }).__VSCODE_MOCK__
    ?? (require('vscode') as MinimalVsCodeApi);

  const sidecar = detectSidecar();
  const statusBar = vscode.window.createStatusBarItem();
  const initialBudget = formatBudgetStatusBar(0);
  statusBar.text = initialBudget.text;
  statusBar.tooltip = `${initialBudget.tooltip} (sidecar: ${sidecar.available ? 'native' : 'ts-fallback'})`;
  statusBar.show();
  context.subscriptions.push(statusBar);

  context.subscriptions.push(
    vscode.commands.registerCommand('agSuite.compileSelection', async () => {
      const goal = await vscode.window.showInputBox({
        prompt: 'Enter task goal to compile into a cache-friendly prompt',
      });
      if (!goal) return;

      const editor = vscode.window.activeTextEditor;
      const selectionText = editor ? editor.document.getText(editor.selection) : '';
      const result = composePromptWithFallback(
        {
          goal,
          selectionText,
          filePath: editor?.document.fileName,
        },
        sidecar,
      );

      await vscode.env.clipboard.writeText(result.promptText);
      vscode.window.showInformationMessage(
        `ag-suite compiled prompt (${result.engine}, ${result.redactionCount} secrets redacted) and copied to clipboard.`,
      );
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand('agSuite.runHeadlessAgy', async () => {
      const prompt = await vscode.window.showInputBox({
        prompt: 'Enter prompt for headless `agy -p --output-format stream-json`',
      });
      if (!prompt) return;
      const events = await runHeadlessAgy(prompt);
      vscode.window.showInformationMessage(`agy -p completed with ${events.length} stream events.`);
    }),
  );
}

export function deactivate(): void {
  // All disposables are registered on context.subscriptions.
}
