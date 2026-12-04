import type {
  AuditReport,
  BudgetSimulation,
  CompilePromptInput,
  CompiledPromptResult,
  HostBridge,
  RankedSkill,
  SearchSkillsInput,
  SkillCategory,
  SkillFootprint,
} from '@ag-suite/ui';

type TauriInvoke = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

function getTauriInvoke(): TauriInvoke | null {
  const w = window as unknown as {
    __TAURI__?: { core?: { invoke?: TauriInvoke } };
  };
  return w.__TAURI__?.core?.invoke ?? null;
}

export function createDesktopHostBridge(): HostBridge {
  const invoke = getTauriInvoke();

  return {
    async compilePrompt(input: CompilePromptInput): Promise<CompiledPromptResult> {
      if (invoke) {
        return invoke<CompiledPromptResult>('compile_prompt_ipc', { request: input });
      }
      // Offline browser preview fallback when opened outside Tauri shell.
      return {
        prompt_text: `## Static Rules & Architecture\n## Target References\n## Constraints & Verification\n## User Task Delta\n${input.raw_goal}`,
        strategy: 'single_agent',
        token_report: {
          tokens: Math.max(12, Math.ceil(input.raw_goal.length / 4)),
          tokenizer: 'o200k_base',
          provider: input.provider_hint,
          is_estimate: input.provider_hint !== 'openai',
          disclaimer:
            input.provider_hint === 'openai'
              ? null
              : 'Offline estimate via o200k_base; verify with provider count API.',
          cache_window: { min_tokens: 2048, max_min_tokens: 4096 },
          meets_cache_minimum: false,
        },
        cache_prefix_valid: true,
        redaction_count: 0,
      };
    },

    async searchSkills(input: SearchSkillsInput): Promise<RankedSkill[]> {
      if (invoke) {
        return invoke<RankedSkill[]>('search_skills_ipc', { query: input });
      }
      return [];
    },

    async auditSkill(bundleDir: string, categoryHint?: SkillCategory): Promise<AuditReport> {
      if (invoke) {
        return invoke<AuditReport>('audit_skill_ipc', {
          bundleDir,
          categoryHint: categoryHint ?? null,
        });
      }
      return { verdict: 'clean', findings: [] };
    },

    async simulateBudget(
      installed: SkillFootprint[],
      candidates: SkillFootprint[],
    ): Promise<BudgetSimulation> {
      if (invoke) {
        return invoke<BudgetSimulation>('simulate_budget_ipc', { installed, candidates });
      }
      const installedTokens = installed.reduce((s, x) => s + (x.estimated_tokens ?? 0), 0);
      const candidateTokens = candidates.reduce((s, x) => s + (x.estimated_tokens ?? 0), 0);
      const total = installedTokens + candidateTokens;
      return {
        installed_tokens: installedTokens,
        candidate_tokens: candidateTokens,
        projected_total_tokens: total,
        ceiling_tokens: 20000,
        remaining_tokens: 20000 - total,
        eviction_risk: total > 20000,
        truncated_skills: [],
      };
    },

    async persistState(key: string, value: unknown): Promise<void> {
      if (invoke) {
        await invoke<void>('persist_state_ipc', {
          key,
          valueJson: JSON.stringify(value),
        });
      }
    },
  };
}
