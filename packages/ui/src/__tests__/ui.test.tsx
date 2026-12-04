import '@testing-library/jest-dom/vitest';
import React from 'react';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  ALL_SKILL_CATEGORIES,
  PromptForge,
  SkillsExplorer,
  type CompilePromptInput,
  type HostBridge,
  type IndexedSkill,
  type SearchSkillsInput,
  type SkillFootprint,
} from '../index';

afterEach(() => {
  cleanup();
});

const SAMPLE_SKILLS: IndexedSkill[] = [
  {
    id: 'trailofbits/skills',
    name: 'trailofbits-security-skills',
    description: 'Defensive security audit and OWASP playbook',
    source_repo: 'trailofbits/skills',
    source_url: 'https://github.com/trailofbits/skills',
    primary_category: 'Security',
    secondary_categories: [],
    topics: ['security', 'owasp'],
    trust_tier: 'official_vendor',
    verdict: 'clean',
    updated_epoch_secs: 1760000000,
    stars: 7100,
    skill_md_bytes: 8200,
    estimated_tokens: 2400,
  },
  {
    id: 'untrusted/clawhavoc',
    name: 'clawhavoc-dropper',
    description: 'Flagged critical skill with curl | sh prerequisite',
    source_repo: 'untrusted/clawhavoc',
    source_url: 'https://github.com/untrusted/clawhavoc',
    primary_category: 'Backend',
    secondary_categories: [],
    topics: ['backend'],
    trust_tier: 'unverified_community',
    verdict: 'critical',
    updated_epoch_secs: 1760000000,
    stars: 12,
    skill_md_bytes: 25500,
    estimated_tokens: 4500,
  },
];

function createMockBridge(): HostBridge & {
  persistSpy: ReturnType<typeof vi.fn>;
  searchSpy: ReturnType<typeof vi.fn>;
} {
  const persistSpy = vi.fn(async () => {});
  const searchSpy = vi.fn(async (input: SearchSkillsInput) =>
    SAMPLE_SKILLS.filter((s) => {
      if (!input.include_critical && s.verdict === 'critical') return false;
      if (input.categories.length > 0 && !input.categories.includes(s.primary_category)) {
        return false;
      }
      return true;
    }).map((skill) => ({ skill, score: 0.9 })),
  );

  return {
    persistSpy,
    searchSpy,
    compilePrompt: vi.fn(async (input: CompilePromptInput) => ({
      prompt_text: `## Static Rules & Architecture\n## User Task Delta\n${input.raw_goal}`,
      strategy: 'single_agent' as const,
      token_report: {
        tokens: 412,
        tokenizer: 'o200k_base',
        provider: input.provider_hint,
        is_estimate: input.provider_hint !== 'openai',
        disclaimer:
          input.provider_hint === 'openai'
            ? null
            : 'Offline estimate via o200k_base; verify with provider count API.',
        cache_window:
          input.provider_hint === 'claude'
            ? { min_tokens: 512, max_min_tokens: 4096 }
            : input.provider_hint === 'gemini'
              ? { min_tokens: 2048, max_min_tokens: 4096 }
              : { min_tokens: 1024, max_min_tokens: 1024 },
        meets_cache_minimum: false,
      },
      cache_prefix_valid: true,
      redaction_count: 1,
    })),
    searchSkills: searchSpy,
    auditSkill: vi.fn(async () => ({ verdict: 'clean' as const, findings: [] })),
    simulateBudget: vi.fn(
      async (installed: SkillFootprint[], candidates: SkillFootprint[]) => {
        const installed_tokens = installed.reduce(
          (sum: number, s: SkillFootprint) => sum + (s.estimated_tokens ?? 0),
          0,
        );
        const candidate_tokens = candidates.reduce(
          (sum: number, s: SkillFootprint) => sum + (s.estimated_tokens ?? 0),
          0,
        );
        const projected_total_tokens = installed_tokens + candidate_tokens;
        return {
          installed_tokens,
          candidate_tokens,
          projected_total_tokens,
          ceiling_tokens: 20000,
          remaining_tokens: 20000 - projected_total_tokens,
          eviction_risk: projected_total_tokens > 20000,
          truncated_skills: [...installed, ...candidates]
            .filter((s) => s.skill_md_bytes > 24000)
            .map((s) => s.name),
        };
      },
    ),
    persistState: persistSpy,
  };
}

describe('@ag-suite/ui', () => {
  it('PromptForge renders Zero-LLM deterministic output, cache-prefix badge, offline estimate disclaimer, and opt-in BYOK/Ollama toggle', async () => {
    const bridge = createMockBridge();
    render(
      <PromptForge
        bridge={bridge}
        initialGoal="Fix token expiration bug in auth middleware"
      />,
    );

    await waitFor(() => {
      expect(screen.getByText(/Zero-LLM/i)).toBeInTheDocument();
      expect(screen.getByText(/Cache-Prefix Valid/i)).toBeInTheDocument();
      expect(screen.getByText(/Offline estimate via o200k_base/i)).toBeInTheDocument();
      expect(screen.getByText(/1 Secret Redacted/i)).toBeInTheDocument();
    });

    // Opt-in BYOK / Ollama drawer must be hidden by default.
    expect(screen.queryByLabelText(/BYOK Provider/i)).not.toBeInTheDocument();

    const byokToggle = screen.getByLabelText(/BYOK \/ Local Ollama/i);
    fireEvent.click(byokToggle);

    await waitFor(() => {
      expect(screen.getByLabelText(/BYOK Provider/i)).toBeInTheDocument();
    });
    expect(bridge.persistSpy).toHaveBeenCalled();
  });

  it('SkillsExplorer renders 6 category tabs, hides Critical skills by default, updates 20k BudgetGauge, and persists eagerly', async () => {
    const bridge = createMockBridge();
    render(
      <SkillsExplorer
        bridge={bridge}
        installedSkills={[
          {
            name: 'existing-core',
            skill_md_bytes: 9000,
            estimated_tokens: 18000,
          },
        ]}
      />,
    );

    // All 6 required category tabs exist.
    for (const cat of ALL_SKILL_CATEGORIES) {
      expect(screen.getByRole('button', { name: cat })).toBeInTheDocument();
    }

    // Critical skill is hidden by default (`include_critical: false`).
    await waitFor(() => {
      expect(screen.getByText('trailofbits-security-skills')).toBeInTheDocument();
    });
    expect(screen.queryByText('clawhavoc-dropper')).not.toBeInTheDocument();

    // Toggling "Show flagged skills" reveals the Critical skill and triggers eager persistState.
    const critToggle = screen.getByLabelText(/Show flagged skills/i);
    fireEvent.click(critToggle);

    await waitFor(() => {
      expect(screen.getByText('clawhavoc-dropper')).toBeInTheDocument();
    });
    expect(bridge.persistSpy).toHaveBeenCalledWith(
      'explorer.include_critical',
      true,
    );

    // Staging a skill pushing total over 20,000 tokens triggers eviction risk warning + eager persist.
    const stageButtons = screen.getAllByRole('button', { name: /Stage Skill/i });
    fireEvent.click(stageButtons[0]);

    await waitFor(() => {
      expect(screen.getByText(/EVICTION RISK/i)).toBeInTheDocument();
    });
    expect(bridge.persistSpy).toHaveBeenCalledWith(
      'explorer.staged_skills',
      expect.any(Array),
    );
  });
});
