import React, { useEffect, useMemo, useState } from 'react';
import {
  ALL_SKILL_CATEGORIES,
  type BudgetSimulation,
  type HostBridge,
  type RankedSkill,
  type SkillCategory,
  type SkillFootprint,
} from '../bridge';
import { BudgetGauge } from './BudgetGauge';
import { SecurityBadge } from './SecurityBadge';

export interface SkillsExplorerProps {
  bridge: HostBridge;
  installedSkills?: SkillFootprint[];
  detectedStack?: string[];
}

const DEFAULT_BUDGET: BudgetSimulation = {
  installed_tokens: 0,
  candidate_tokens: 0,
  projected_total_tokens: 0,
  ceiling_tokens: 20000,
  remaining_tokens: 20000,
  eviction_risk: false,
  truncated_skills: [],
};

const EMPTY_FOOTPRINTS: SkillFootprint[] = [];
const EMPTY_STACK: string[] = [];

export function SkillsExplorer({
  bridge,
  installedSkills = EMPTY_FOOTPRINTS,
  detectedStack = EMPTY_STACK,
}: SkillsExplorerProps): React.ReactElement {
  const [query, setQuery] = useState('');
  const [selectedCategory, setSelectedCategory] = useState<SkillCategory | 'All'>('All');
  const [includeCritical, setIncludeCritical] = useState(false);
  const [results, setResults] = useState<RankedSkill[]>([]);
  const [stagedIds, setStagedIds] = useState<string[]>([]);
  const [budget, setBudget] = useState<BudgetSimulation>(DEFAULT_BUDGET);

  useEffect(() => {
    let active = true;
    bridge
      .searchSkills({
        text: query,
        categories: selectedCategory === 'All' ? [] : [selectedCategory],
        detected_stack: detectedStack,
        include_critical: includeCritical,
        limit: 24,
      })
      .then((rows) => {
        if (active) setResults(rows);
      })
      .catch(() => {
        if (active) setResults([]);
      });
    return () => {
      active = false;
    };
  }, [bridge, query, selectedCategory, detectedStack, includeCritical]);

  const stagedCandidates = useMemo<SkillFootprint[]>(
    () =>
      results
        .filter((r) => stagedIds.includes(r.skill.id))
        .map((r) => ({
          name: r.skill.name,
          skill_md_bytes: r.skill.skill_md_bytes,
          estimated_tokens: r.skill.estimated_tokens,
        })),
    [results, stagedIds],
  );

  useEffect(() => {
    let active = true;
    bridge
      .simulateBudget(installedSkills, stagedCandidates)
      .then((sim) => {
        if (active) setBudget(sim);
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, [bridge, installedSkills, stagedCandidates]);

  const handleCategoryChange = (cat: SkillCategory | 'All') => {
    setSelectedCategory(cat);
    void bridge.persistState('explorer.category', cat);
  };

  const handleCriticalToggle = (checked: boolean) => {
    setIncludeCritical(checked);
    void bridge.persistState('explorer.include_critical', checked);
  };

  const handleStageToggle = (skillId: string) => {
    const next = stagedIds.includes(skillId)
      ? stagedIds.filter((id) => id !== skillId)
      : [...stagedIds, skillId];
    setStagedIds(next);
    void bridge.persistState('explorer.staged_skills', next);
  };

  return (
    <section className="ag-panel" aria-label="Skills and Plugins Explorer">
      <BudgetGauge simulation={budget} />

      <div className="ag-row">
        <div style={{ flex: 1, minWidth: 220 }}>
          <label className="ag-label" htmlFor="ag-explorer-search">
            Search Catalog (Offline Hybrid FTS5 + Vector)
          </label>
          <input
            id="ag-explorer-search"
            className="ag-input"
            type="text"
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              void bridge.persistState('explorer.query', e.target.value);
            }}
            placeholder="Search skills (FTS5-safe: C++, a11y, auth, postgres)..."
          />
        </div>

        <label
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: 8,
            cursor: 'pointer',
            fontSize: 12,
            marginTop: 18,
          }}
        >
          <input
            type="checkbox"
            checked={includeCritical}
            onChange={(e) => handleCriticalToggle(e.target.checked)}
          />
          <span>Show flagged skills (Critical)</span>
        </label>
      </div>

      <div className="ag-group" style={{ marginTop: 12 }} role="group" aria-label="Categories">
        <button
          type="button"
          className={`ag-btn ${selectedCategory === 'All' ? 'ag-btn-active' : ''}`}
          onClick={() => handleCategoryChange('All')}
        >
          All
        </button>
        {ALL_SKILL_CATEGORIES.map((cat) => (
          <button
            key={cat}
            type="button"
            className={`ag-btn ${selectedCategory === cat ? 'ag-btn-active' : ''}`}
            onClick={() => handleCategoryChange(cat)}
          >
            {cat}
          </button>
        ))}
      </div>

      <div className="ag-skill-grid">
        {results.map((item, idx) => {
          const isStaged = stagedIds.includes(item.skill.id);
          return (
            <article
              key={item.skill.id}
              className={`ag-skill-card ${item.skill.verdict === 'critical' ? 'critical' : ''}`}
              style={{ ['--ag-stagger' as string]: Math.min(idx, 6) }}
            >
              <div className="ag-row">
                <div>
                  <h4 className="ag-heading">{item.skill.name}</h4>
                  <div style={{ fontSize: 11, color: 'var(--ag-text-muted)', fontFamily: 'var(--ag-font-mono)' }}>
                    {item.skill.source_repo} · {item.skill.estimated_tokens} tok
                  </div>
                </div>
                <SecurityBadge verdict={item.skill.verdict} />
              </div>

              <p style={{ margin: 0, fontSize: 12.5, color: 'var(--ag-text-secondary)' }}>
                {item.skill.description}
              </p>

              <div className="ag-row">
                <div className="ag-group">
                  <span className="ag-badge ag-badge-info">{item.skill.trust_tier}</span>
                  <span className="ag-badge ag-badge-neutral">{item.skill.primary_category}</span>
                </div>
                <button
                  type="button"
                  className={`ag-btn ${isStaged ? 'ag-btn-primary' : ''}`}
                  onClick={() => handleStageToggle(item.skill.id)}
                >
                  {isStaged ? 'Staged' : 'Stage Skill'}
                </button>
              </div>
            </article>
          );
        })}
      </div>
    </section>
  );
}
