import React from 'react';
import { createRoot } from 'react-dom/client';
import {
  App,
  applyDocumentTheme,
  applyHostStyleVariables,
} from '@modelcontextprotocol/ext-apps';
import { PromptForge } from '@ag-suite/ui';
import '@ag-suite/ui/tokens.css';
import { createMcpHostBridge } from './mcp-bridge';

const app = new App({ name: 'ag-suite-prompt-card', version: '0.1.0' }, {});
let initialGoal = '';

// Register handlers BEFORE connect() so no host notification is missed.
app.ontoolinput = (params) => {
  const args = params.arguments as { raw_goal?: string } | undefined;
  if (args?.raw_goal) {
    initialGoal = args.raw_goal;
    renderApp();
  }
};

app.onhostcontextchanged = (ctx) => {
  if (ctx.theme) {
    applyDocumentTheme(ctx.theme);
    document.documentElement.setAttribute('data-theme', ctx.theme);
  }
  if (ctx.styles?.variables) {
    applyHostStyleVariables(ctx.styles.variables);
  }
};

const bridge = createMcpHostBridge({
  callServerTool: (params) => app.callServerTool(params) as Promise<{ content?: Array<{ type: string; text?: string }> }>,
});

const root = createRoot(document.getElementById('root')!);

function renderApp() {
  root.render(
    <React.StrictMode>
      <PromptForge bridge={bridge} initialGoal={initialGoal} initialMode="antigravity_agent" />
    </React.StrictMode>,
  );
}

renderApp();

void app.connect().then(() => {
  const ctx = app.getHostContext();
  if (ctx?.theme) {
    applyDocumentTheme(ctx.theme);
    document.documentElement.setAttribute('data-theme', ctx.theme);
  }
  if (ctx?.styles?.variables) {
    applyHostStyleVariables(ctx.styles.variables);
  }
});
