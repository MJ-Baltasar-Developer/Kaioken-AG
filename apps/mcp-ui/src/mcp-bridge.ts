import type {
  AuditReport,
  BudgetSimulation,
  CompilePromptInput,
  CompiledPromptResult,
  HostBridge,
  IndexedSkill,
  RankedSkill,
  SearchSkillsInput,
  SkillCategory,
  SkillFootprint,
} from '@ag-suite/ui';

export interface McpToolCaller {
  callServerTool(params: {
    name: string;
    arguments?: Record<string, unknown>;
  }): Promise<{ content?: Array<{ type: string; text?: string }> }>;
}

function extractText(res: { content?: Array<{ type: string; text?: string }> }): string {
  const first = res.content?.find((c) => c.type === 'text' && typeof c.text === 'string');
  return first?.text ?? '';
}

export function createMcpHostBridge(caller: McpToolCaller): HostBridge {
  return {
    async compilePrompt(input: CompilePromptInput): Promise<CompiledPromptResult> {
      const res = await caller.callServerTool({
        name: 'compile_prompt',
        arguments: {
          raw_goal: input.raw_goal,
          workspace_root: input.workspace_root,
          selected_files: input.selected_files ?? [],
          mode: input.mode,
          installed_skills: input.installed_skills ?? [],
          provider_hint: input.provider_hint,
        },
      });
      const text = extractText(res);
      return {
        prompt_text: text,
        strategy: 'single_agent',
        token_report: {
          tokens: Math.max(1, Math.ceil(text.length / 4)),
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
        cache_prefix_valid: text.includes('## Static Rules & Architecture'),
        redaction_count: (text.match(/\[REDACTED_SECRET\]/g) ?? []).length,
      };
    },

    async searchSkills(input: SearchSkillsInput): Promise<RankedSkill[]> {
      const res = await caller.callServerTool({
        name: 'search_skills',
        arguments: {
          query: input.text,
          categories: input.categories,
          detected_stack: input.detected_stack ?? [],
          include_critical: input.include_critical,
          limit: input.limit ?? 20,
        },
      });
      const raw = extractText(res);
      if (!raw) return [];
      const rows = JSON.parse(raw) as Array<{
        id: string;
        name: string;
        category: SkillCategory;
        trust_tier: IndexedSkill['trust_tier'];
        verdict: IndexedSkill['verdict'];
        score: number;
        description: string;
        install?: IndexedSkill['install'];
      }>;
      return rows.map((r) => ({
        score: r.score,
        skill: {
          id: r.id,
          name: r.name,
          description: r.description,
          source_repo: r.id.replace(/^(github|mcp)\//, ''),
          source_url: '',
          primary_category: r.category,
          secondary_categories: [],
          topics: [],
          trust_tier: r.trust_tier,
          verdict: r.verdict,
          updated_epoch_secs: 0,
          stars: 0,
          skill_md_bytes: 3600,
          estimated_tokens: 600,
          install: r.install,
        },
      }));
    },

    async auditSkill(
      bundleDir: string,
      categoryHint?: SkillCategory,
    ): Promise<AuditReport> {
      const res = await caller.callServerTool({
        name: 'audit_skill',
        arguments: {
          bundle_dir: bundleDir,
          category_hint: categoryHint,
        },
      });
      return JSON.parse(extractText(res)) as AuditReport;
    },

    async simulateBudget(
      installed: SkillFootprint[],
      candidates: SkillFootprint[],
    ): Promise<BudgetSimulation> {
      const res = await caller.callServerTool({
        name: 'simulate_budget',
        arguments: { installed, candidates },
      });
      return JSON.parse(extractText(res)) as BudgetSimulation;
    },

    // Antigravity does not emit ui/resource-teardown: persist every edit eagerly to SQLite.
    async persistState(key: string, value: unknown): Promise<void> {
      await caller.callServerTool({
        name: 'persist_ui_state',
        arguments: {
          key,
          value_json: JSON.stringify(value),
        },
      });
    },
  };
}
