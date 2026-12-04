import React, { useMemo, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { PromptForge, SkillsExplorer } from '@ag-suite/ui';
import '@ag-suite/ui/tokens.css';
import { createDesktopHostBridge } from './tauri-bridge';

function DesktopApp(): React.ReactElement {
  const bridge = useMemo(() => createDesktopHostBridge(), []);
  const [view, setView] = useState<'forge' | 'explorer'>('forge');
  const [theme, setTheme] = useState<'dark' | 'light'>('dark');

  const toggleTheme = () => {
    const next = theme === 'dark' ? 'light' : 'dark';
    setTheme(next);
    document.documentElement.setAttribute('data-theme', next);
    void bridge.persistState('desktop.theme', next);
  };

  return (
    <div style={{ maxWidth: 1200, margin: '0 auto', padding: 18 }}>
      <header className="ag-row" style={{ marginBottom: 14 }}>
        <div className="ag-group">
          <h1 className="ag-heading" style={{ fontSize: 16 }}>
            ag-suite Desktop Workbench
          </h1>
          <span className="ag-badge ag-badge-ok">100% Offline No-Agent Mode</span>
        </div>
        <div className="ag-group">
          <button
            type="button"
            className={`ag-btn ${view === 'forge' ? 'ag-btn-active' : ''}`}
            onClick={() => setView('forge')}
          >
            Prompt Forge
          </button>
          <button
            type="button"
            className={`ag-btn ${view === 'explorer' ? 'ag-btn-active' : ''}`}
            onClick={() => setView('explorer')}
          >
            Skills &amp; Plugins Explorer
          </button>
          <button type="button" className="ag-btn" onClick={toggleTheme}>
            Theme: {theme === 'dark' ? 'Code Dark' : 'Light'}
          </button>
        </div>
      </header>

      {view === 'forge' ? (
        <PromptForge bridge={bridge} initialMode="no_agent_desktop" />
      ) : (
        <SkillsExplorer bridge={bridge} />
      )}
    </div>
  );
}

createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <DesktopApp />
  </React.StrictMode>,
);
