import React from 'react';
import type { BudgetSimulation } from '../bridge';

export interface BudgetGaugeProps {
  simulation: BudgetSimulation;
}

export function BudgetGauge({ simulation }: BudgetGaugeProps): React.ReactElement {
  const pct = Math.min(
    100,
    Math.round((simulation.projected_total_tokens / Math.max(1, simulation.ceiling_tokens)) * 100),
  );
  const barTone = simulation.eviction_risk
    ? 'danger'
    : pct >= 85
      ? 'warn'
      : '';

  return (
    <section
      className="ag-panel"
      aria-label="Antigravity 20,000-token customization budget"
      style={{ marginBottom: 14 }}
    >
      <div className="ag-row">
        <div className="ag-group">
          <h3 className="ag-heading">Antigravity 20,000-Token Customization Budget</h3>
          <span className="ag-badge ag-badge-neutral">24,000-byte SKILL.md cap</span>
        </div>
        <span
          className={`ag-badge ${
            simulation.eviction_risk
              ? 'ag-badge-danger'
              : pct >= 85
                ? 'ag-badge-warn'
                : 'ag-badge-ok'
          }`}
        >
          {simulation.projected_total_tokens.toLocaleString()} /{' '}
          {simulation.ceiling_tokens.toLocaleString()} tokens
        </span>
      </div>

      <div
        className="ag-meter-track"
        role="progressbar"
        aria-valuenow={simulation.projected_total_tokens}
        aria-valuemin={0}
        aria-valuemax={simulation.ceiling_tokens}
      >
        <div
          className={`ag-meter-fill ${barTone}`.trim()}
          style={{ width: `${Math.max(4, pct)}%` }}
        />
      </div>

      <div style={{ fontSize: 12, color: simulation.eviction_risk ? 'var(--ag-danger)' : 'var(--ag-text-secondary)' }}>
        {simulation.eviction_risk
          ? `EVICTION RISK: Exceeds ${simulation.ceiling_tokens.toLocaleString()}-token ceiling by ${Math.abs(simulation.remaining_tokens).toLocaleString()} tokens.`
          : `Installed: ${simulation.installed_tokens.toLocaleString()} · Staged: +${simulation.candidate_tokens.toLocaleString()} · Remaining: ${simulation.remaining_tokens.toLocaleString()} tokens`}
      </div>

      {simulation.truncated_skills.length > 0 && (
        <div
          role="alert"
          style={{ marginTop: 6, fontSize: 12, color: 'var(--ag-warn)' }}
        >
          TRUNCATION WARNING (over 24,000 bytes): {simulation.truncated_skills.join(', ')}
        </div>
      )}
    </section>
  );
}
