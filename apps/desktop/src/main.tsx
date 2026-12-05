import React, { useCallback, useMemo, useState } from 'react';
import { createRoot } from 'react-dom/client';
import {
  Dashboard,
  KaiokenLogo,
  PromptForge,
  SkillsExplorer,
  type BudgetSimulation,
  type SkillFootprint,
} from '@ag-suite/ui';
import '@ag-suite/ui/tokens.css';
import { createDesktopHostBridge } from './tauri-bridge';

const INITIAL_BUDGET: BudgetSimulation = {
  installed_tokens: 0,
  candidate_tokens: 0,
  projected_total_tokens: 0,
  ceiling_tokens: 20000,
  remaining_tokens: 20000,
  eviction_risk: false,
  truncated_skills: [],
};

function DesktopApp(): React.ReactElement {
  const bridge = useMemo(() => createDesktopHostBridge(), []);
  const [view, setView] = useState<'dashboard' | 'studio' | 'explorer'>('dashboard');
  const [theme, setTheme] = useState<'dark' | 'light'>('dark');
  const [studioGoal, setStudioGoal] = useState('');
  const [stagedSkills, setStagedSkills] = useState<SkillFootprint[]>([]);
  const [budget, setBudget] = useState<BudgetSimulation>(INITIAL_BUDGET);

  const toggleTheme = () => {
    const next = theme === 'dark' ? 'light' : 'dark';
    setTheme(next);
    document.documentElement.setAttribute('data-theme', next);
    void bridge.persistState('desktop.theme', next);
  };

  const handleQuickPrompt = useCallback((goal: string) => {
    setStudioGoal(goal);
    setView('studio');
  }, []);

  const handleStagedChange = useCallback(
    (skills: SkillFootprint[], sim: BudgetSimulation) => {
      setStagedSkills(skills);
      setBudget(sim);
    },
    [],
  );

  return (
    <div className="ag-root">
      <div style={{ maxWidth: 1180, margin: '0 auto', padding: '22px 22px 48px' }}>
        <header className="ag-topbar">
          <div
            className="ag-group"
            style={{ gap: 12, cursor: 'pointer' }}
            onClick={() => setView('dashboard')}
          >
            <KaiokenLogo size={40} />
            <div>
              <div className="ag-group" style={{ gap: 8 }}>
                <h1 className="ag-heading" style={{ fontSize: 17 }}>
                  Kaioken-AG
                </h1>
                <span className="ag-badge ag-badge-ok">Offline Ready</span>
              </div>
              <div style={{ fontSize: 12, color: 'var(--ag-text-muted)' }}>
                Smart prompts &amp; safe skills for your coding assistant
              </div>
            </div>
          </div>

          <nav className="ag-nav-tabs" aria-label="Workspace views">
            <button
              type="button"
              className={`ag-nav-tab ${view === 'dashboard' ? 'active' : ''}`}
              onClick={() => setView('dashboard')}
            >
              Dashboard
            </button>
            <button
              type="button"
              className={`ag-nav-tab ${view === 'studio' ? 'active' : ''}`}
              onClick={() => setView('studio')}
            >
              Prompt Studio
            </button>
            <button
              type="button"
              className={`ag-nav-tab ${view === 'explorer' ? 'active' : ''}`}
              onClick={() => setView('explorer')}
            >
              Skills &amp; Plugins
              {stagedSkills.length > 0 && (
                <span className="ag-badge ag-badge-brand" style={{ padding: '1px 7px', fontSize: 11 }}>
                  {stagedSkills.length}
                </span>
              )}
            </button>
          </nav>

          <button type="button" className="ag-btn" onClick={toggleTheme}>
            {theme === 'dark' ? 'Light Mode' : 'Dark Mode'}
          </button>
        </header>

        {view === 'dashboard' && (
          <Dashboard
            budget={budget}
            activeSkills={stagedSkills}
            onNavigate={setView}
            onQuickPrompt={handleQuickPrompt}
          />
        )}
        {view === 'studio' && (
          <PromptForge
            bridge={bridge}
            initialGoal={studioGoal}
            initialMode="no_agent_desktop"
          />
        )}
        {view === 'explorer' && (
          <SkillsExplorer bridge={bridge} onStagedChange={handleStagedChange} />
        )}
      </div>
    </div>
  );
}

createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <DesktopApp />
  </React.StrictMode>,
);
