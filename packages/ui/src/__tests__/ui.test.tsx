import '@testing-library/jest-dom/vitest';
import React from 'react';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  ALL_SKILL_CATEGORIES,
  Dashboard,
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
  it('Dashboard renders organized 3-step workflow, Skill Space summary, and launches quick prompts', () => {
    const onNavigate = vi.fn();
    const onQuickPrompt = vi.fn();

    render(
      <Dashboard
        budget={{
          installed_tokens: 2400,
          candidate_tokens: 0,
          projected_total_tokens: 2400,
          ceiling_tokens: 20000,
          remaining_tokens: 17600,
          eviction_risk: false,
          truncated_skills: [],
        }}
        activeSkills={[
          { name: 'trailofbits-security-skills', skill_md_bytes: 8200, estimated_tokens: 2400 },
        ]}
        onNavigate={onNavigate}
        onQuickPrompt={onQuickPrompt}
      />,
    );

    expect(screen.getByText(/Welcome to Kaioken-AG/i)).toBeInTheDocument();
    expect(screen.getByText(/Pick Safe Skills/i)).toBeInTheDocument();
    expect(screen.getByText(/Build a Clear Prompt/i)).toBeInTheDocument();

    const quickInput = screen.getByLabelText(/Quick start prompt/i);
    fireEvent.change(quickInput, { target: { value: 'Add dark mode toggle' } });
    fireEvent.click(screen.getByRole('button', { name: /Build Prompt/i }));

    expect(onQuickPrompt).toHaveBeenCalledWith('Add dark mode toggle');
  });

  it('PromptForge renders plain-English Prompt Studio controls, cache badge, privacy notice, and optional AI polish drawer', async () => {
    const bridge = createMockBridge();
    render(
      <PromptForge
        bridge={bridge}
        initialGoal="Fix token expiration bug in auth middleware"
      />,
    );

    await waitFor(() => {
      expect(screen.getByText(/Instant & Offline/i)).toBeInTheDocument();
      expect(screen.getByText(/Fast Caching Ready/i)).toBeInTheDocument();
      expect(screen.getByText(/Offline estimate via o200k_base/i)).toBeInTheDocument();
      expect(screen.getByText(/1 Private Key Hidden/i)).toBeInTheDocument();
    });

    // Optional AI polish drawer must be hidden by default.
    expect(screen.queryByLabelText(/AI Service/i)).not.toBeInTheDocument();

    const polishToggle = screen.getByLabelText(/Polish with AI/i);
    fireEvent.click(polishToggle);

    await waitFor(() => {
      expect(screen.getByLabelText(/AI Service/i)).toBeInTheDocument();
    });
    expect(bridge.persistSpy).toHaveBeenCalled();
  });

  it('SkillsExplorer renders 6 category chips, hides Blocked skills by default, updates Skill Space gauge, and persists eagerly', async () => {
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

    for (const cat of ALL_SKILL_CATEGORIES) {
      expect(screen.getByRole('button', { name: cat })).toBeInTheDocument();
    }

    await waitFor(() => {
      expect(screen.getByText('trailofbits-security-skills')).toBeInTheDocument();
    });
    expect(screen.queryByText('clawhavoc-dropper')).not.toBeInTheDocument();

    const riskyToggle = screen.getByLabelText(/Include blocked \/ risky skills/i);
    fireEvent.click(riskyToggle);

    await waitFor(() => {
      expect(screen.getByText('clawhavoc-dropper')).toBeInTheDocument();
    });
    expect(bridge.persistSpy).toHaveBeenCalledWith('explorer.include_critical', true);

    const addButtons = screen.getAllByRole('button', { name: /\+ Add to Setup/i });
    fireEvent.click(addButtons[0]);

    await waitFor(() => {
      expect(screen.getByText(/Too many skills selected/i)).toBeInTheDocument();
    });
    expect(bridge.persistSpy).toHaveBeenCalledWith(
      'explorer.staged_skills',
      expect.any(Array),
    );
  });
});
