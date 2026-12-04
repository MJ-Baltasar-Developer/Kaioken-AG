export type TargetMode = 'antigravity_agent' | 'no_agent_desktop';
export type TokenProvider = 'openai' | 'claude' | 'gemini';
export type HarnessStrategy =
  | 'plan_grill_me'
  | 'swarm'
  | 'single_agent'
  | 'compact_handoff'
  | 'skill_workflow';

export type SkillCategory =
  | 'Frontend'
  | 'Backend'
  | 'Security'
  | 'Documentation'
  | 'FullStack'
  | 'Research';

export const ALL_SKILL_CATEGORIES: readonly SkillCategory[] = [
  'Frontend',
  'Backend',
  'Security',
  'Documentation',
  'FullStack',
  'Research',
] as const;

export type TrustTier =
  | 'official_vendor'
  | 'audited_community'
  | 'unverified_community';

export type Verdict = 'clean' | 'caution' | 'flagged' | 'critical';

export interface CompilePromptInput {
  raw_goal: string;
  workspace_root?: string;
  selected_files?: string[];
  mode: TargetMode;
  installed_skills?: string[];
  provider_hint: TokenProvider;
}

export interface TokenReport {
  tokens: number;
  tokenizer: string;
  provider: TokenProvider;
  is_estimate: boolean;
  disclaimer?: string | null;
  cache_window: {
    min_tokens: number;
    max_min_tokens: number;
  };
  meets_cache_minimum: boolean;
}

export interface CompiledPromptResult {
  prompt_text: string;
  strategy: HarnessStrategy;
  token_report: TokenReport;
  cache_prefix_valid: boolean;
  redaction_count: number;
}

export interface InstallCommands {
  agy_plugin_install: string;
  agy_plugin_import: string;
  npx_skills_add: string;
  gh_skill_install: string;
  local_vendor_path: string;
}

export interface IndexedSkill {
  id: string;
  name: string;
  description: string;
  source_repo: string;
  source_url: string;
  primary_category: SkillCategory;
  secondary_categories: SkillCategory[];
  topics: string[];
  trust_tier: TrustTier;
  verdict: Verdict;
  updated_epoch_secs: number;
  stars: number;
  skill_md_bytes: number;
  estimated_tokens: number;
  install?: InstallCommands;
}

export interface SearchSkillsInput {
  text: string;
  categories: SkillCategory[];
  detected_stack?: string[];
  include_critical: boolean;
  limit?: number;
}

export interface RankedSkill {
  skill: IndexedSkill;
  score: number;
  fts_rank?: number | null;
  vec_rank?: number | null;
}

export interface AuditFinding {
  rule_id: string;
  severity: Verdict;
  file: string;
  line: number;
  detail: string;
  suppressed_defensive: boolean;
}

export interface AuditReport {
  verdict: Verdict;
  findings: AuditFinding[];
}

export interface SkillFootprint {
  name: string;
  skill_md_bytes: number;
  skill_md_text?: string | null;
  estimated_tokens?: number | null;
}

export interface BudgetSimulation {
  installed_tokens: number;
  candidate_tokens: number;
  projected_total_tokens: number;
  ceiling_tokens: number;
  remaining_tokens: number;
  eviction_risk: boolean;
  truncated_skills: string[];
}

export interface HostBridge {
  compilePrompt(input: CompilePromptInput): Promise<CompiledPromptResult>;
  searchSkills(input: SearchSkillsInput): Promise<RankedSkill[]>;
  auditSkill(bundleDir: string, categoryHint?: SkillCategory): Promise<AuditReport>;
  simulateBudget(
    installed: SkillFootprint[],
    candidates: SkillFootprint[],
  ): Promise<BudgetSimulation>;
  persistState(key: string, value: unknown): Promise<void>;
}
