import React, { useEffect, useState } from 'react';
import type {
  CompiledPromptResult,
  HostBridge,
  TargetMode,
  TokenProvider,
} from '../bridge';

export interface PromptForgeProps {
  bridge: HostBridge;
  initialGoal?: string;
  initialMode?: TargetMode;
  initialProvider?: TokenProvider;
  workspaceRoot?: string;
  selectedFiles?: string[];
}

const EMPTY_FILES: string[] = [];

const STRATEGY_LABELS: Record<string, string> = {
  single_agent: 'Direct Plan',
  plan_then_act: 'Step-by-Step Plan',
  verify_loop: 'Build & Verify',
  map_reduce: 'Multi-File Summary',
  debug_bisect: 'Bug Fix Plan',
};

export function PromptForge({
  bridge,
  initialGoal = '',
  initialMode = 'no_agent_desktop',
  initialProvider = 'gemini',
  workspaceRoot,
  selectedFiles = EMPTY_FILES,
}: PromptForgeProps): React.ReactElement {
  const [goal, setGoal] = useState(initialGoal);
  const [mode, setMode] = useState<TargetMode>(initialMode);
  const [provider, setProvider] = useState<TokenProvider>(initialProvider);
  const [byokEnabled, setByokEnabled] = useState(false);
  const [byokProvider, setByokProvider] = useState('ollama');
  const [byokModel, setByokModel] = useState('qwen2.5-coder:7b');
  const [compiled, setCompiled] = useState<CompiledPromptResult | null>(null);
  const [copied, setCopied] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setGoal(initialGoal);
  }, [initialGoal]);

  useEffect(() => {
    let active = true;
    if (!goal.trim()) {
      setCompiled(null);
      return;
    }
    bridge
      .compilePrompt({
        raw_goal: goal,
        workspace_root: workspaceRoot,
        selected_files: selectedFiles,
        mode,
        provider_hint: provider,
      })
      .then((res) => {
        if (!active) return;
        setCompiled(res);
        setError(null);
      })
      .catch((err: unknown) => {
        if (!active) return;
        setError(err instanceof Error ? err.message : String(err));
      });
    return () => {
      active = false;
    };
  }, [bridge, goal, mode, provider, workspaceRoot, selectedFiles]);

  const handleModeChange = (next: TargetMode) => {
    setMode(next);
    void bridge.persistState('forge.mode', next);
  };

  const handleProviderChange = (next: TokenProvider) => {
    setProvider(next);
    void bridge.persistState('forge.provider', next);
  };

  const handleByokToggle = (checked: boolean) => {
    setByokEnabled(checked);
    void bridge.persistState('forge.byok_enabled', checked);
  };

  const handleCopy = () => {
    if (!compiled?.prompt_text) return;
    if (typeof navigator !== 'undefined' && navigator.clipboard?.writeText) {
      void navigator.clipboard.writeText(compiled.prompt_text);
    }
    setCopied(true);
    setTimeout(() => setCopied(false), 1600);
  };

  return (
    <section className="ag-panel" aria-label="Prompt Studio">
      <div className="ag-row" style={{ marginBottom: 14 }}>
        <div>
          <h2 className="ag-heading">Prompt Studio</h2>
          <p className="ag-subtext">
            Turn a quick idea into a clear, ready-to-run coding prompt.
          </p>
        </div>
        <div className="ag-group">
          <span className="ag-badge ag-badge-ok">
            <span className="ag-live-dot" />
            {byokEnabled ? 'AI Polish Active' : 'Instant & Offline'}
          </span>
          {compiled?.cache_prefix_valid && (
            <span className="ag-badge ag-badge-info">Fast Caching Ready</span>
          )}
          {compiled && (
            <span
              className={`ag-badge ${
                compiled.redaction_count > 0 ? 'ag-badge-danger' : 'ag-badge-ok'
              }`}
            >
              {compiled.redaction_count === 0
                ? 'No Private Keys Found'
                : `${compiled.redaction_count} ${
                    compiled.redaction_count === 1 ? 'Private Key Hidden' : 'Private Keys Hidden'
                  }`}
            </span>
          )}
        </div>
      </div>

      <label className="ag-label" htmlFor="ag-goal-input">
        What do you want to build or fix?
      </label>
      <textarea
        id="ag-goal-input"
        className="ag-textarea"
        value={goal}
        onChange={(e) => {
          setGoal(e.target.value);
          void bridge.persistState('forge.goal', e.target.value);
        }}
        placeholder="Describe your task in plain English..."
      />

      <div style={{ marginTop: 16 }}>
        <span className="ag-label" style={{ marginBottom: 6 }}>
          How will you use this prompt?
        </span>
        <div className="ag-mode-grid" role="group" aria-label="Prompt Mode">
          <button
            type="button"
            className={`ag-mode-card ${mode === 'antigravity_agent' ? 'active' : ''}`}
            onClick={() => handleModeChange('antigravity_agent')}
          >
            <div style={{ fontWeight: 700, fontSize: 13.5, marginBottom: 3 }}>
              Inside Antigravity
            </div>
            <div style={{ fontSize: 12, color: 'var(--ag-text-muted)' }}>
              Links your project files directly so the prompt stays short and fast.
            </div>
          </button>
          <button
            type="button"
            className={`ag-mode-card ${mode === 'no_agent_desktop' ? 'active' : ''}`}
            onClick={() => handleModeChange('no_agent_desktop')}
          >
            <div style={{ fontWeight: 700, fontSize: 13.5, marginBottom: 3 }}>
              Copy &amp; Paste Anywhere
            </div>
            <div style={{ fontSize: 12, color: 'var(--ag-text-muted)' }}>
              Packs a compact outline of your code for ChatGPT, Claude, or Gemini web.
            </div>
          </button>
        </div>
      </div>

      <div className="ag-row" style={{ marginTop: 16 }}>
        <div className="ag-group">
          <label className="ag-label" htmlFor="ag-provider-select" style={{ margin: 0 }}>
            Target AI Assistant
          </label>
          <select
            id="ag-provider-select"
            className="ag-select"
            style={{ width: 'auto' }}
            value={provider}
            onChange={(e) => handleProviderChange(e.target.value as TokenProvider)}
          >
            <option value="gemini">Google Gemini (estimated size)</option>
            <option value="claude">Anthropic Claude (estimated size)</option>
            <option value="openai">OpenAI GPT (exact size)</option>
          </select>
        </div>

        <label
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: 8,
            cursor: 'pointer',
            fontSize: 13,
            fontWeight: 600,
          }}
        >
          <input
            type="checkbox"
            checked={byokEnabled}
            onChange={(e) => handleByokToggle(e.target.checked)}
          />
          <span>Polish with AI (Optional — Local Ollama or your API key)</span>
        </label>
      </div>

      {byokEnabled && (
        <div className="ag-drawer">
          <div className="ag-group">
            <div style={{ flex: 1, minWidth: 160 }}>
              <label className="ag-label" htmlFor="ag-byok-provider">
                AI Service
              </label>
              <select
                id="ag-byok-provider"
                className="ag-select"
                value={byokProvider}
                onChange={(e) => {
                  setByokProvider(e.target.value);
                  void bridge.persistState('forge.byok_provider', e.target.value);
                }}
              >
                <option value="ollama">Local Ollama (Free &amp; Private)</option>
                <option value="gemini">Google Gemini (Your Key)</option>
                <option value="anthropic">Anthropic Claude (Your Key)</option>
                <option value="openai">OpenAI (Your Key)</option>
              </select>
            </div>
            <div style={{ flex: 1, minWidth: 160 }}>
              <label className="ag-label" htmlFor="ag-byok-model">
                Model
              </label>
              <input
                id="ag-byok-model"
                className="ag-input"
                value={byokModel}
                onChange={(e) => {
                  setByokModel(e.target.value);
                  void bridge.persistState('forge.byok_model', e.target.value);
                }}
              />
            </div>
          </div>
        </div>
      )}

      {error && (
        <div role="alert" style={{ marginTop: 12, color: 'var(--ag-danger)', fontSize: 13 }}>
          {error}
        </div>
      )}

      {compiled && (
        <div style={{ marginTop: 18 }}>
          <div className="ag-row" style={{ marginBottom: 8 }}>
            <span className="ag-label" style={{ margin: 0 }}>
              Ready-to-Use Prompt
            </span>
            <div className="ag-group">
              <span className="ag-badge ag-badge-info">
                {STRATEGY_LABELS[compiled.strategy] ?? compiled.strategy}
              </span>
              <button
                type="button"
                className={`ag-btn ${copied ? 'ag-btn-added' : 'ag-btn-primary'}`}
                style={{ padding: '6px 12px', fontSize: 12.5 }}
                onClick={handleCopy}
              >
                {copied ? 'Copied ✓' : 'Copy Prompt'}
              </button>
            </div>
          </div>
          <pre className="ag-code-preview">{compiled.prompt_text}</pre>

          <div className="ag-row" style={{ marginTop: 10, fontSize: 12.5 }}>
            <strong>
              {compiled.token_report.tokens.toLocaleString()} tokens (
              {compiled.token_report.is_estimate ? 'estimated size' : 'exact size'})
            </strong>
            <span className="ag-badge ag-badge-neutral">
              Caching starts at {compiled.token_report.cache_window.min_tokens.toLocaleString()}–
              {compiled.token_report.cache_window.max_min_tokens.toLocaleString()} tokens
            </span>
          </div>
          {compiled.token_report.disclaimer && (
            <p style={{ margin: '5px 0 0', fontSize: 12, color: 'var(--ag-text-muted)' }}>
              {compiled.token_report.disclaimer}
            </p>
          )}
        </div>
      )}
    </section>
  );
}
