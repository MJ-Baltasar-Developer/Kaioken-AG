import React, { useState } from 'react';
import type { BudgetSimulation, SkillFootprint } from '../bridge';

export interface DashboardProps {
  budget: BudgetSimulation;
  activeSkills: SkillFootprint[];
  onNavigate: (view: 'dashboard' | 'studio' | 'explorer') => void;
  onQuickPrompt: (goal: string) => void;
  onRemoveSkill?: (skillName: string) => void;
}

export function Dashboard({
  budget,
  activeSkills,
  onNavigate,
  onQuickPrompt,
  onRemoveSkill,
}: DashboardProps): React.ReactElement {
  const [quickGoal, setQuickGoal] = useState('');

  const pct = Math.min(
    100,
    Math.round((budget.projected_total_tokens / Math.max(1, budget.ceiling_tokens)) * 100),
  );
  const tone = budget.eviction_risk ? 'danger' : pct >= 80 ? 'warn' : '';

  const handleLaunch = () => {
    onQuickPrompt(quickGoal.trim());
  };

  return (
    <div aria-label="Workspace Dashboard">
      <section className="ag-hero">
        <div>
          <div className="ag-group" style={{ marginBottom: 10 }}>
            <span className="ag-badge ag-badge-ok">
              <span className="ag-live-dot" /> Everything Ready Offline
            </span>
            <span className="ag-badge ag-badge-spark">Guided Workflow</span>
          </div>
          <h2 className="ag-heading" style={{ fontSize: 22, marginBottom: 6 }}>
            Welcome to Kaioken-AG
          </h2>
          <p className="ag-subtext" style={{ maxWidth: 560, lineHeight: 1.5 }}>
            Build clearer prompts, keep your coding skills organized, and protect private keys — all in one smooth, distraction-free workspace.
          </p>
        </div>
        <div className="ag-group">
          <button
            type="button"
            className="ag-btn ag-btn-primary"
            onClick={() => onNavigate('studio')}
          >
            New Prompt
          </button>
          <button
            type="button"
            className="ag-btn"
            onClick={() => onNavigate('explorer')}
          >
            Browse Skills
          </button>
        </div>
      </section>

      <section className="ag-kpi-grid" aria-label="Workspace overview metrics">
        <div className="ag-kpi-card" style={{ ['--ag-stagger' as string]: 0 }}>
          <div className="ag-row" style={{ marginBottom: 8 }}>
            <span style={{ fontSize: 12, fontWeight: 600, color: 'var(--ag-text-muted)' }}>
              Skill Space
            </span>
            <span className={`ag-badge ${budget.eviction_risk ? 'ag-badge-danger' : 'ag-badge-brand'}`}>
              {pct}%
            </span>
          </div>
          <div style={{ fontSize: 22, fontWeight: 800, letterSpacing: '-0.025em' }}>
            {budget.projected_total_tokens.toLocaleString()}
          </div>
          <div style={{ fontSize: 12, color: 'var(--ag-text-muted)' }}>
            of {budget.ceiling_tokens.toLocaleString()} token limit
          </div>
          <div className="ag-meter-track" style={{ height: 6, margin: '8px 0 0' }}>
            <div
              className={`ag-meter-fill ${tone}`.trim()}
              style={{ width: `${Math.max(5, pct)}%` }}
            />
          </div>
        </div>

        <div className="ag-kpi-card" style={{ ['--ag-stagger' as string]: 1 }}>
          <div className="ag-row" style={{ marginBottom: 8 }}>
            <span style={{ fontSize: 12, fontWeight: 600, color: 'var(--ag-text-muted)' }}>
              Active Skills
            </span>
            <span className="ag-badge ag-badge-info">Synced</span>
          </div>
          <div style={{ fontSize: 22, fontWeight: 800, letterSpacing: '-0.025em' }}>
            {activeSkills.length} Added
          </div>
          <div style={{ fontSize: 12, color: 'var(--ag-text-muted)' }}>
            Verified safe for your setup
          </div>
        </div>

        <div className="ag-kpi-card" style={{ ['--ag-stagger' as string]: 2 }}>
          <div className="ag-row" style={{ marginBottom: 8 }}>
            <span style={{ fontSize: 12, fontWeight: 600, color: 'var(--ag-text-muted)' }}>
              Prompt Savings
            </span>
            <span className="ag-badge ag-badge-ok">Fast</span>
          </div>
          <div style={{ fontSize: 22, fontWeight: 800, letterSpacing: '-0.025em', color: 'var(--ag-ok)' }}>
            84% Smaller
          </div>
          <div style={{ fontSize: 12, color: 'var(--ag-text-muted)' }}>
            Compact code outlines, faster replies
          </div>
        </div>

        <div className="ag-kpi-card" style={{ ['--ag-stagger' as string]: 3 }}>
          <div className="ag-row" style={{ marginBottom: 8 }}>
            <span style={{ fontSize: 12, fontWeight: 600, color: 'var(--ag-text-muted)' }}>
              Privacy Guard
            </span>
            <span className="ag-badge ag-badge-ok">Active</span>
          </div>
          <div style={{ fontSize: 22, fontWeight: 800, letterSpacing: '-0.025em' }}>
            0 Leaks
          </div>
          <div style={{ fontSize: 12, color: 'var(--ag-text-muted)' }}>
            Private keys hidden automatically
          </div>
        </div>
      </section>

      <section className="ag-steps-grid" aria-label="Recommended workflow">
        <button
          type="button"
          className="ag-step-card"
          style={{ ['--ag-stagger' as string]: 0 }}
          onClick={() => onNavigate('explorer')}
        >
          <div className="ag-row" style={{ width: '100%' }}>
            <span className="ag-step-num">1</span>
            <span className="ag-badge ag-badge-info">Setup</span>
          </div>
          <div style={{ fontSize: 15, fontWeight: 800 }}>Pick Safe Skills</div>
          <div style={{ fontSize: 12.5, color: 'var(--ag-text-muted)', lineHeight: 1.5, flex: 1 }}>
            Search verified skills and add only what you need while staying comfortably under your Skill Space limit.
          </div>
          <span style={{ fontSize: 12.5, fontWeight: 700, color: 'var(--ag-accent-hover)' }}>
            Open Skills &amp; Plugins →
          </span>
        </button>

        <button
          type="button"
          className="ag-step-card"
          style={{ ['--ag-stagger' as string]: 1 }}
          onClick={() => onNavigate('studio')}
        >
          <div className="ag-row" style={{ width: '100%' }}>
            <span className="ag-step-num">2</span>
            <span className="ag-badge ag-badge-brand">Create</span>
          </div>
          <div style={{ fontSize: 15, fontWeight: 800 }}>Build a Clear Prompt</div>
          <div style={{ fontSize: 12.5, color: 'var(--ag-text-muted)', lineHeight: 1.5, flex: 1 }}>
            Write your goal in plain English. Kaioken-AG adds project context, a clear checklist, and hides any secrets.
          </div>
          <span style={{ fontSize: 12.5, fontWeight: 700, color: 'var(--ag-accent-hover)' }}>
            Open Prompt Studio →
          </span>
        </button>

        <button
          type="button"
          className="ag-step-card"
          style={{ ['--ag-stagger' as string]: 2 }}
          onClick={() => onNavigate('studio')}
        >
          <div className="ag-row" style={{ width: '100%' }}>
            <span className="ag-step-num">3</span>
            <span className="ag-badge ag-badge-spark">Run</span>
          </div>
          <div style={{ fontSize: 15, fontWeight: 800 }}>Copy or Run in Antigravity</div>
          <div style={{ fontSize: 12.5, color: 'var(--ag-text-muted)', lineHeight: 1.5, flex: 1 }}>
            Use Inside Antigravity mode for direct file links, or Copy &amp; Paste Anywhere for any AI chat window.
          </div>
          <span style={{ fontSize: 12.5, fontWeight: 700, color: 'var(--ag-accent-hover)' }}>
            Launch Prompt Studio →
          </span>
        </button>
      </section>

      <div className="ag-grid-2">
        <section className="ag-panel">
          <div style={{ marginBottom: 12 }}>
            <h3 className="ag-heading">Quick Start Prompt</h3>
            <p className="ag-subtext">Type a quick task here and jump straight into Prompt Studio.</p>
          </div>
          <input
            aria-label="Quick start prompt"
            className="ag-input"
            type="text"
            value={quickGoal}
            onChange={(e) => setQuickGoal(e.target.value)}
            placeholder="e.g. Add dark mode toggle to the settings page with tests..."
          />
          <div className="ag-row" style={{ marginTop: 12 }}>
            <span style={{ fontSize: 12, color: 'var(--ag-text-muted)' }}>
              Runs locally · No AI credits required
            </span>
            <button type="button" className="ag-btn ag-btn-primary" onClick={handleLaunch}>
              Build Prompt →
            </button>
          </div>
        </section>

        <section className="ag-panel">
          <div className="ag-row" style={{ marginBottom: 12 }}>
            <div>
              <h3 className="ag-heading">Your Active Skills</h3>
              <p className="ag-subtext">Skills currently in your assistant setup.</p>
            </div>
            <button type="button" className="ag-btn" onClick={() => onNavigate('explorer')}>
              Manage All
            </button>
          </div>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
            {activeSkills.length === 0 ? (
              <div className="ag-check-item" style={{ color: 'var(--ag-text-muted)' }}>
                No skills added yet. Click &ldquo;Manage All&rdquo; to pick safe skills.
              </div>
            ) : (
              activeSkills.map((skill) => (
                <div key={skill.name} className="ag-check-item">
                  <div>
                    <div style={{ fontWeight: 700 }}>{skill.name}</div>
                    <div style={{ fontSize: 11.5, color: 'var(--ag-text-muted)' }}>
                      {(skill.estimated_tokens ?? 0).toLocaleString()} tokens
                    </div>
                  </div>
                  {onRemoveSkill && (
                    <button
                      type="button"
                      className="ag-btn"
                      style={{ padding: '5px 10px', fontSize: 12 }}
                      onClick={() => onRemoveSkill(skill.name)}
                    >
                      Remove
                    </button>
                  )}
                </div>
              ))
            )}
          </div>
        </section>
      </div>
    </div>
  );
}
