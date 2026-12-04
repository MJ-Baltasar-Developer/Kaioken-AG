import React from 'react';
import { createRoot } from 'react-dom/client';
import {
  App,
  applyDocumentTheme,
  applyHostStyleVariables,
} from '@modelcontextprotocol/ext-apps';
import { SkillsExplorer } from '@ag-suite/ui';
import '@ag-suite/ui/tokens.css';
import { createMcpHostBridge } from './mcp-bridge';

const app = new App({ name: 'ag-suite-explorer-panel', version: '0.1.0' }, {});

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
root.render(
  <React.StrictMode>
    <SkillsExplorer bridge={bridge} />
  </React.StrictMode>,
);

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
