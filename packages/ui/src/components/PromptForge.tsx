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
  const [error, setError] = useState<string | null>(null);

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

  return (
    <section className="ag-panel" aria-label="Prompt Forge">
      <div className="ag-row" style={{ marginBottom: 12 }}>
        <h2 className="ag-heading">Prompt Forge</h2>
        <div className="ag-group">
          <span className="ag-badge ag-badge-ok">
            {byokEnabled ? 'Opt-in BYOK / Ollama Active' : 'Zero-LLM Deterministic'}
          </span>
          {compiled?.cache_prefix_valid && (
            <span className="ag-badge ag-badge-ok">Cache-Prefix Valid</span>
          )}
          {compiled && (
            <span
              className={`ag-badge ${
                compiled.redaction_count > 0 ? 'ag-badge-danger' : 'ag-badge-ok'
              }`}
            >
              {compiled.redaction_count}{' '}
              {compiled.redaction_count === 1 ? 'Secret Redacted' : 'Secrets Redacted'}
            </span>
          )}
        </div>
      </div>

      <label className="ag-label" htmlFor="ag-goal-input">
        Task Goal
      </label>
      <textarea
        id="ag-goal-input"
        className="ag-textarea"
        value={goal}
        onChange={(e) => {
          setGoal(e.target.value);
          void bridge.persistState('forge.goal', e.target.value);
        }}
        placeholder="Describe your engineering task..."
      />

      <div className="ag-row" style={{ marginTop: 12 }}>
        <div className="ag-group" role="group" aria-label="Target Mode">
          <button
            type="button"
            className={`ag-btn ${mode === 'antigravity_agent' ? 'ag-btn-active' : ''}`}
            onClick={() => handleModeChange('antigravity_agent')}
          >
            Antigravity Agent (@file)
          </button>
          <button
            type="button"
            className={`ag-btn ${mode === 'no_agent_desktop' ? 'ag-btn-active' : ''}`}
            onClick={() => handleModeChange('no_agent_desktop')}
          >
            No-Agent Desktop (AST)
          </button>
        </div>

        <div className="ag-group">
          <label className="ag-label" htmlFor="ag-provider-select" style={{ margin: 0 }}>
            Provider
          </label>
          <select
            id="ag-provider-select"
            className="ag-select"
            style={{ width: 'auto' }}
            value={provider}
            onChange={(e) => handleProviderChange(e.target.value as TokenProvider)}
          >
            <option value="gemini">Gemini (offline estimate)</option>
            <option value="claude">Claude (offline estimate)</option>
            <option value="openai">OpenAI (o200k_base exact)</option>
          </select>
        </div>
      </div>

      <div style={{ marginTop: 12 }}>
        <label style={{ display: 'inline-flex', alignItems: 'center', gap: 8, cursor: 'pointer', fontSize: 12 }}>
          <input
            type="checkbox"
            checked={byokEnabled}
            onChange={(e) => handleByokToggle(e.target.checked)}
          />
          <span>Enable Opt-in Stage 4 Refinement (BYOK / Local Ollama)</span>
        </label>

        {byokEnabled && (
          <div className="ag-drawer">
            <div className="ag-group">
              <div style={{ flex: 1, minWidth: 160 }}>
                <label className="ag-label" htmlFor="ag-byok-provider">
                  BYOK Provider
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
                  <option value="ollama">Local Ollama (http://localhost:11434)</option>
                  <option value="gemini">Google Gemini (BYOK)</option>
                  <option value="anthropic">Anthropic Claude (BYOK)</option>
                  <option value="openai">OpenAI (BYOK)</option>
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
      </div>

      {error && (
        <div role="alert" style={{ marginTop: 12, color: 'var(--ag-danger)', fontSize: 12 }}>
          {error}
        </div>
      )}

      {compiled && (
        <div style={{ marginTop: 14 }}>
          <div className="ag-row" style={{ marginBottom: 6 }}>
            <span className="ag-label" style={{ margin: 0 }}>
              Compiled Prompt
            </span>
            <span className="ag-badge ag-badge-info">{compiled.strategy}</span>
          </div>
          <pre className="ag-code-preview">{compiled.prompt_text}</pre>

          <div className="ag-row" style={{ marginTop: 8, fontSize: 12 }}>
            <strong>
              {compiled.token_report.tokens.toLocaleString()} tokens (
              {compiled.token_report.is_estimate ? 'offline estimate' : 'exact o200k_base'})
            </strong>
            <span className="ag-badge ag-badge-neutral">
              Cache min: {compiled.token_report.cache_window.min_tokens}–
              {compiled.token_report.cache_window.max_min_tokens}
            </span>
          </div>
          {compiled.token_report.disclaimer && (
            <p style={{ margin: '4px 0 0', fontSize: 11.5, color: 'var(--ag-text-muted)' }}>
              {compiled.token_report.disclaimer}
            </p>
          )}
        </div>
      )}
    </section>
  );
}
