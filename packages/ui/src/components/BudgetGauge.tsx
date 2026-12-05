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
    : pct >= 80
      ? 'warn'
      : '';

  return (
    <section
      className="ag-panel"
      aria-label="Skill Space limit"
      style={{ marginBottom: 16 }}
    >
      <div className="ag-row">
        <div>
          <h3 className="ag-heading" style={{ fontSize: 16 }}>
            Skill Space
          </h3>
          <p className="ag-subtext">
            Keep your active skills under {simulation.ceiling_tokens.toLocaleString()} tokens so your assistant remembers all of them.
          </p>
        </div>
        <div className="ag-group">
          <span className="ag-badge ag-badge-neutral">Max 24 KB per skill</span>
          <span
            className={`ag-badge ${
              simulation.eviction_risk
                ? 'ag-badge-danger'
                : pct >= 80
                  ? 'ag-badge-warn'
                  : 'ag-badge-brand'
            }`}
          >
            {simulation.projected_total_tokens.toLocaleString()} /{' '}
            {simulation.ceiling_tokens.toLocaleString()} used
          </span>
        </div>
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
          style={{ width: `${Math.max(5, pct)}%` }}
        />
      </div>

      <div
        style={{
          fontSize: 12.5,
          color: simulation.eviction_risk ? 'var(--ag-danger)' : 'var(--ag-text-secondary)',
        }}
      >
        {simulation.eviction_risk
          ? `Too many skills selected — remove at least ${Math.abs(simulation.remaining_tokens).toLocaleString()} tokens so none get dropped.`
          : `Installed: ${simulation.installed_tokens.toLocaleString()} · Added: +${simulation.candidate_tokens.toLocaleString()} · ${simulation.remaining_tokens.toLocaleString()} tokens available`}
      </div>

      {simulation.truncated_skills.length > 0 && (
        <div
          role="alert"
          style={{ marginTop: 6, fontSize: 12.5, color: 'var(--ag-warn)' }}
        >
          Large skill notice (over 24 KB limit): {simulation.truncated_skills.join(', ')}
        </div>
      )}
    </section>
  );
}
