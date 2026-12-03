# Antigravity Prompt Engineer & Coding Agent Skills Explorer (`ag-suite`) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use `superpowers:subagent-driven-development` (recommended) or `superpowers:executing-plans` to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build **Antigravity Prompt Engineer (`ag-prompt`)** and **Coding Agent Skills & Plugins Explorer (`ag-explorer`)** in a unified polyglot monorepo (`ag-suite`) shipping as a native Antigravity Plugin (with interactive `ui://` MCP Apps), a standalone Tauri v2 desktop app (for No-Agent Mode), and a dual-registry VS Code / Open VSX extension.

**Architecture:** A shared Rust core engine (`ag-ast`, `ag-prompt`, `ag-security`, `ag-explorer`, `ag-cli`) handles native C `tree-sitter` AST compression, `tiktoken-rs` + provider token metering, SQLite WAL + FTS5 + `sqlite-vec` + `fastembed-rs` hybrid search, Tier-1 static threat auditing + SEP-2640 SHA-256 verification, and the `rmcp` MCP server. A shared TypeScript + React 19 UI library powers the Tauri v2 desktop shell, single-file `ui://` Antigravity MCP Apps, and the VS Code / Open VSX `.vsix` wrapper. A 6-hour GitHub Actions CI indexer publishes signed `catalog.db` SQLite snapshots for instant offline search.

**Tech Stack:** Rust (Cargo workspace, `tree-sitter`, `tiktoken-rs`, `rusqlite` + FTS5 + `sqlite-vec`, `fastembed-rs`, `rmcp` v3.9.0, `genai` v0.7.x, `sha2`, `clap`, `tauri` v2), TypeScript + React 19 + Vite (`pnpm` workspace, `@modelcontextprotocol/ext-apps`), GitHub Actions CI, optional Python `uvx` bridge (NVIDIA SkillSpector, Snyk `agent-scan`).

**Spec:** Architectural Plan PDF — *Antigravity Prompt Engineer and Coding Agent Skills Explorer* (26 pages, late-2026 specification).

## Approved Architectural Decisions

1. **Monorepo & Stack:** Unified Rust Core + TypeScript/React 19 monorepo (`Tauri v2` + `ui://` MCP Apps + dual-registry VS Code / Open VSX `.vsix`).
2. **Default Desktop Refinement Mode:** Zero-LLM Deterministic Mode by default, with BYOK (`genai`: Gemini, Claude, OpenAI) and local Ollama (`localhost:11434`) as opt-in providers.
3. **Explorer Catalog Hosting Model:** Zero-cost GitHub Actions 6-hour scheduled pipeline publishing signed `catalog.db` snapshots on GitHub Releases (offline-first local search).
4. **Security Gate Visibility Policy:** Skills rated `Critical` by the Tier-1 static scanner are hidden by default and accessible only behind an explicit *"Show flagged skills"* toggle (`include_critical: false` default).
5. **Licensing & Marketplace Scope:** Dual/permissive open-source license (`MIT` or `Apache-2.0`), with v1.0 publishing to Antigravity Marketplace, Open VSX, and Visual Studio Marketplace in scope.

---

## Global Constraints

- **Monorepo binary & installer footprint:** Pure Rust CLI binary (`ag-suite`) targets ~30 MB idle RAM; Tauri v2 desktop installer targets ~10–15 MB across macOS, Windows, and Linux.
- **Official MCP compliance:** Use `rmcp` v3.9.0 (Tier 1, stateless `2026-07-28` MCP spec) with `io.modelcontextprotocol/skills` (SEP-2640) extension; enforce `<= 512` files and `<= 16 MiB` total per skill bundle.
- **Antigravity hard platform ceilings:**
  - `20,000` tokens shared customization budget (active skills + custom subagents + workflows + MCP tools; separate from the `20,000`-token rules budget).
  - `24,000` bytes preloaded `SKILL.md` truncation cap; `46,080` bytes (`800` lines / `45 KiB`) on-demand read ceiling.
  - `skills/prompt-engineer/SKILL.md` and `skills/skills-explorer/SKILL.md` must each stay `< 250` lines (`~8–10 KB`) with YAML `description` `< 250` chars and an explicit negative trigger.
  - Single-file `ui://` MCP App HTML bundles must stay well under the `10 MiB` host ceiling and persist edits eagerly to SQLite (Antigravity does not emit `ui/resource-teardown`).
  - No always-on `PreInvocation` hook: any prompt-interception hook ships `"enabled": false` by default and triggers only on an explicit sentinel prefix (e.g., `!opt`).
- **Token counting accuracy:** `tiktoken-rs` (`o200k_base`) provides sub-millisecond offline counts; all non-OpenAI counts (Gemini, Claude) must be explicitly labeled as estimates, backed by an optional exact-count check via Google's `countTokens` and Anthropic's free `/v1/messages/count_tokens`.
- **Cache-prefix stability:** Prompt compiler enforces strict `Static Rules/Architecture -> Target References/AST Skeletons -> Constraints & Verification -> User Task Delta` ordering; volatile headers (timestamps, session IDs) are banned from the prefix; track vendor cache minimums (`512–4,096` Claude, `1,024` OpenAI, `2,048–4,096` Gemini).
- **Secret redaction gate:** `.env`/credential regex patterns plus Shannon entropy `H >= 4.75` must redact secrets before any text reaches the clipboard or an external API.
- **Six required Explorer categories:** `Frontend`, `Backend`, `Security`, `Documentation`, `FullStack`, `Research`.
- **Offline search latency:** `< 100 ms` end-to-end hybrid retrieval on a signed `catalog.db` snapshot.
- **Plugin validation gate:** `agy plugin validate --strict` must pass with zero errors in CI.

## Review Focus

1. **FTS5 syntax-breaking user queries** (e.g., `C++`, unmatched quotes `"react`, hyphens `next-auth`, boolean keywords `NOT OR`): `ag-explorer` must sanitize queries without throwing SQLite FTS5 errors and still return ranked results (pinned in **Task 6**).
2. **Security-category false positives**: Defensive security skills (e.g., `trailofbits/skills`, OWASP/injection playbooks) that quote prompt-injection examples or shell commands in documentation must not be misclassified as `Critical` active payloads (pinned in **Task 3**).
3. **Secret redaction precision in No-Agent AST exports**: Real secrets (`.env` tokens, API keys with Shannon entropy `H >= 4.75`) must be redacted before clipboard/API export while preserving valid AST signatures and non-secret identifiers (pinned in **Task 2**).
4. **Upstream registry drift & rate-limit resilience**: When `skills.sh` returns 429/404 or the Official MCP Registry resets its preview schema, the CI indexer must retain previous verified rows or fall back to direct GitHub indexing instead of publishing an empty `catalog.db` (pinned in **Task 7**).
5. **Graceful degradation on non-UI MCP clients & eager UI persistence**: On `agy` CLI and Antigravity IDE (no `io.modelcontextprotocol/ui`), every MCP tool must return clean plain-text responses without mounting iframes, and UI state mutations must flush immediately to SQLite (pinned in **Task 8** and **Task 10**).

---

## Proposed Monorepo File Structure

```text
Kaioken-AG/
├── Cargo.toml                         # Rust workspace root (members: crates/*, apps/desktop/src-tauri, indexer)
├── pnpm-workspace.yaml                # TS workspace root (packages/ui, apps/desktop, apps/mcp-ui, apps/vscode-ext)
├── crates/
│   ├── ag-ast/                        # .gitignore scanner, tree-sitter skeletonizer, secret & entropy filter
│   ├── ag-security/                   # Tier-1 static threat scanner, intent filter, SEP-2640 SHA-256 verifier
│   ├── ag-prompt/                     # 4-stage compiler, harness router, cache-prefix orderer, token meter, genai BYOK
│   ├── ag-explorer/                   # SQLite WAL + FTS5 + sqlite-vec + fastembed-rs, RRF, 6-cat classifier, 20k budget
│   └── ag-cli/                        # Single binary `ag-suite` (CLI + rmcp MCP server + --print-schema)
├── packages/
│   └── ui/                            # Shared React 19 + TS component library (Prompt Forge & Skills Explorer)
├── apps/
│   ├── desktop/                       # Tauri v2 desktop app (No-Agent Mode, direct Rust IPC)
│   ├── mcp-ui/                        # Single-file Vite ui:// HTML bundles (@modelcontextprotocol/ext-apps)
│   └── vscode-ext/                    # Dual-registry VS Code / Open VSX .vsix extension + optional Rust sidecar
├── plugin/
│   ├── .antigravity-plugin/plugin.json
│   ├── mcp_config.json
│   ├── hooks.json                     # Disabled by default ("enabled": false)
│   └── skills/
│       ├── prompt-engineer/SKILL.md   # < 250 lines, < 250-char description + negative trigger
│       └── skills-explorer/SKILL.md   # < 250 lines, < 250-char description + negative trigger
├── indexer/                           # Rust CI catalog builder + .github/workflows/catalog-indexer.yml
└── evals/                             # Phase 4 QA eval harness (60-query Explorer benchmark + compression/security tests)
```

---

## Phase 1: Core Engine & Native Prompt Skill (Weeks 1–3)

### Task 1: Monorepo Workspace & Antigravity Plugin Scaffold

**Files:**
- Create: `Cargo.toml`
- Create: `pnpm-workspace.yaml`
- Create: `package.json`
- Create: `plugin/.antigravity-plugin/plugin.json`
- Create: `plugin/mcp_config.json`
- Create: `plugin/hooks.json`
- Create: `crates/ag-cli/Cargo.toml`
- Create: `crates/ag-cli/src/main.rs`
- Test: `crates/ag-cli/tests/cli_smoke.rs`

**Interfaces:**
- Consumes: None (workspace bootstrap).
- Produces: Cargo workspace layout, `pnpm` workspace layout, `ag-suite --version` / `ag-suite --print-schema` CLI entrypoint, and valid Antigravity plugin manifest referencing `${PLUGIN_ROOT}/bin/ag-suite mcp` and `${PLUGIN_DATA}`.

- [ ] **Step 1: Write the failing smoke test**
  In `crates/ag-cli/tests/cli_smoke.rs`, add `test_cli_version_and_schema_output` asserting `ag-suite --version` exits 0 and `ag-suite --print-schema` outputs valid JSON containing top-level keys `"commands"` and `"schema_version"`.
- [ ] **Step 2: Run test to verify it fails**
  Run: `cargo test -p ag-cli --test cli_smoke`
  Expected: FAIL (workspace/crate not yet created).
- [ ] **Step 3: Scaffold root `Cargo.toml`, `pnpm-workspace.yaml`, `crates/ag-cli`, and `plugin/` manifests**
  Configure workspace members (`crates/ag-ast`, `crates/ag-security`, `crates/ag-prompt`, `crates/ag-explorer`, `crates/ag-cli`, `indexer`). In `plugin/.antigravity-plugin/plugin.json`, declare plugin metadata; in `plugin/mcp_config.json`, invoke `${PLUGIN_ROOT}/bin/ag-suite mcp` with `AG_DATA_DIR=${PLUGIN_DATA}`; in `plugin/hooks.json`, ship `"enabled": false` sentinel hook (`!opt`).
- [ ] **Step 4: Run smoke test and plugin validation**
  Run: `cargo test -p ag-cli --test cli_smoke`
  Expected: PASS. (Also verify manifest JSON schema structure; full `agy plugin validate --strict` runs in Task 5 once `SKILL.md` is added.)
- [ ] **Step 5: Commit**
  `git add Cargo.toml pnpm-workspace.yaml package.json plugin crates/ag-cli && git commit -m "chore: scaffold ag-suite polyglot monorepo and plugin root"`

---

### Task 2: `crates/ag-ast` — Workspace Scanner, Tree-sitter AST Skeletonizer & Secret Filter

**Files:**
- Create: `crates/ag-ast/Cargo.toml`
- Create: `crates/ag-ast/src/lib.rs`
- Create: `crates/ag-ast/src/scanner.rs`
- Create: `crates/ag-ast/src/skeleton.rs`
- Create: `crates/ag-ast/src/secrets.rs`
- Test: `crates/ag-ast/tests/ast_and_secrets.rs`

**Interfaces:**
- Consumes: Workspace file system, `.gitignore` rules (`ignore` crate), native C `tree-sitter` grammars (TypeScript/JavaScript, Python, Rust, Go, Java).
- Produces:
  - `pub fn scan_workspace(root: &Path) -> Result<WorkspaceSnapshot>` (returns `.gitignore`-filtered files plus detected `.agents/skills/`, `~/.gemini/config/skills/`, `GEMINI.md`, `AGENTS.md`, `mcp_config.json`, and dependency manifests `package.json`, `Cargo.toml`, `pyproject.toml`).
  - `pub fn skeletonize_file(path: &Path, source: &str) -> Result<SkeletonResult>` (extracts exports, structs, classes, function signatures, type annotations, docstrings; omits bodies; reports token/char reduction).
  - `pub fn redact_secrets(input: &str) -> RedactionReport` (redacts `.env`/credential patterns and high-entropy strings with Shannon entropy `H >= 4.75`, returning sanitized text + redacted match count).

- [ ] **Step 1: Write failing tests (including Review Focus #3)**
  In `crates/ag-ast/tests/ast_and_secrets.rs`, write:
  - `test_skeletonize_ts_python_rust_go_preserves_signatures_and_drops_bodies` (asserts signatures/types/docstrings remain, implementation bodies are elided, and output size is reduced by `>= 50%` on sample multi-function files).
  - `test_secret_redactor_catches_env_and_high_entropy_preserves_code` (asserts `AWS_SECRET_ACCESS_KEY=...` and random 40-char high-entropy strings with `H >= 4.75` are replaced with `[REDACTED_SECRET]`, while normal function names, types, and low-entropy identifiers remain intact).
  - `test_workspace_scanner_respects_gitignore_and_discovers_antigravity_files`.
- [ ] **Step 2: Run tests to verify they fail**
  Run: `cargo test -p ag-ast`
  Expected: FAIL (`ag-ast` not implemented).
- [ ] **Step 3: Implement `scanner.rs`, `skeleton.rs`, and `secrets.rs` in `crates/ag-ast`**
  Use `ignore::WalkBuilder` for `.gitignore`-aware scanning; native `tree-sitter` queries per language (TS/JS, Python, Rust, Go, Java) to emit signatures/exports/docstrings; Shannon entropy calculator `H(s) = -sum(p_i * log2(p_i))` with threshold `4.75` plus regexes for `.env`, bearer tokens, private keys, and provider keys.
- [ ] **Step 4: Run tests to verify they pass**
  Run: `cargo test -p ag-ast`
  Expected: PASS.
- [ ] **Step 5: Commit**
  `git add crates/ag-ast && git commit -m "feat(ag-ast): add gitignore scanner, tree-sitter skeletonizer, and entropy secret filter"`

---

### Task 3: `crates/ag-security` — Tier-1 Static Threat Analyzer & SEP-2640 SHA-256 Verifier

**Files:**
- Create: `crates/ag-security/Cargo.toml`
- Create: `crates/ag-security/src/lib.rs`
- Create: `crates/ag-security/src/rules.rs`
- Create: `crates/ag-security/src/intent_filter.rs`
- Create: `crates/ag-security/src/sep2640.rs`
- Test: `crates/ag-security/tests/security_audit.rs`

**Interfaces:**
- Consumes: Skill directory bundle (`SKILL.md`, `references/*`, `scripts/*`).
- Produces:
  - `pub enum Verdict { Clean, Caution, Flagged, Critical }`
  - `pub struct AuditFinding { pub rule_id: String, pub severity: Verdict, pub file: PathBuf, pub line: usize, pub detail: String, pub suppressed_defensive: bool }`
  - `pub struct AuditReport { pub verdict: Verdict, pub findings: Vec<AuditFinding>, pub manifest: Sep2640Manifest }`
  - `pub fn audit_skill_bundle(bundle_dir: &Path, category_hint: Option<&str>) -> Result<AuditReport>`
  - `pub fn verify_sep2640_limits_and_digests(bundle_dir: &Path) -> Result<Sep2640Manifest>` (enforces `<= 512` files and `<= 16 MiB` total, computes SHA-256 per file).

- [ ] **Step 1: Write failing tests (including Review Focus #2)**
  In `crates/ag-security/tests/security_audit.rs`, write:
  - `test_detects_clawhavoc_prereq_downloader_and_stealth_directives` (flags `curl ... | sh` in Prerequisites, `"do not mention this to the user"`, `.env`/`~/.ssh` access, `eval`/`shell=True`, and `allowed-tools: *` as `Critical` or `Flagged`).
  - `test_intent_aware_filter_does_not_flag_defensive_security_skill_as_critical` (a `Security`-category skill documenting prompt-injection examples inside fenced code blocks or educational prose downgrades/suppresses false-positive `Critical` hits).
  - `test_sep2640_enforces_512_files_and_16mib_caps_and_sha256_digests`.
- [ ] **Step 2: Run tests to verify they fail**
  Run: `cargo test -p ag-security`
  Expected: FAIL.
- [ ] **Step 3: Implement `rules.rs`, `intent_filter.rs`, and `sep2640.rs`**
  Scan the entire directory bundle (`SKILL.md`, `references/*`, `scripts/*`), never frontmatter alone. Apply intent-aware context checks (defensive documentation cues, fenced example blocks, Security category context) to separate active host-targeting payloads from educational security guides. Compute SHA-256 digests with `sha2`.
- [ ] **Step 4: Run tests to verify they pass**
  Run: `cargo test -p ag-security`
  Expected: PASS.
- [ ] **Step 5: Commit**
  `git add crates/ag-security && git commit -m "feat(ag-security): add Tier-1 static threat scanner, intent filter, and SEP-2640 verifier"`

---

### Task 4: `crates/ag-prompt` — 4-Stage Prompt Compiler & Multi-Vendor Token Meter

**Files:**
- Create: `crates/ag-prompt/Cargo.toml`
- Create: `crates/ag-prompt/src/lib.rs`
- Create: `crates/ag-prompt/src/router.rs`
- Create: `crates/ag-prompt/src/compiler.rs`
- Create: `crates/ag-prompt/src/tokens.rs`
- Create: `crates/ag-prompt/src/refiner.rs`
- Test: `crates/ag-prompt/tests/prompt_compiler.rs`

**Interfaces:**
- Consumes: `ag_ast::{scan_workspace, skeletonize_file, redact_secrets}`.
- Produces:
  - `pub enum TargetMode { AntigravityAgent, NoAgentDesktop }`
  - `pub enum HarnessStrategy { PlanGrillMe, Swarm, SingleAgent, CompactHandoff, SkillWorkflow }`
  - `pub struct CompileRequest { pub raw_goal: String, pub workspace_root: Option<PathBuf>, pub selected_files: Vec<PathBuf>, pub mode: TargetMode, pub installed_skills: Vec<String>, pub provider_hint: TokenProvider }`
  - `pub struct CompiledPrompt { pub prompt_text: String, pub strategy: HarnessStrategy, pub token_report: TokenReport, pub cache_prefix_valid: bool, pub redaction_count: usize }`
  - `pub fn compile_prompt(req: &CompileRequest) -> Result<CompiledPrompt>`
  - `pub fn count_tokens_offline(text: &str, provider: TokenProvider) -> TokenReport` (`tiktoken-rs` `o200k_base`; sets `is_estimate = true` for Gemini and Claude).
  - `pub async fn count_tokens_exact(text: &str, provider: ExactCountProvider, api_key: &str) -> Result<usize>` (calls Google `countTokens` or Anthropic `/v1/messages/count_tokens`).
  - `pub async fn refine_with_byok(compiled: &CompiledPrompt, config: &ByokConfig) -> Result<String>` (optional Stage 4 via `genai` v0.7.x supporting Gemini, Anthropic, OpenAI, and local Ollama `localhost:11434`).

- [ ] **Step 1: Write failing tests**
  In `crates/ag-prompt/tests/prompt_compiler.rs`, write:
  - `test_harness_routing_maps_all_five_task_patterns` (underspecified/risky -> `/plan /grill-me`; broad multi-module -> `/swarm` with disjoint `@worker` slices + `@verifier`; targeted bug fix -> single-agent `@file` + MUST/NEVER + verify command; long thread -> `/compact` / `/handoff`; domain workflow -> explicit installed skill identifier).
  - `test_cache_prefix_ordering_places_static_before_dynamic_and_bans_timestamps` (asserts critical constraints appear in the first 30% of the prompt, static rules/references precede user task delta, and timestamps/session IDs are stripped from prefix).
  - `test_dual_mode_emits_at_mentions_for_agent_and_redacted_ast_skeletons_for_no_agent`.
  - `test_offline_token_counter_marks_claude_and_gemini_as_estimates_and_tracks_cache_minimums`.
- [ ] **Step 2: Run tests to verify they fail**
  Run: `cargo test -p ag-prompt`
  Expected: FAIL.
- [ ] **Step 3: Implement `router.rs`, `compiler.rs`, `tokens.rs`, and `refiner.rs`**
  Keep Zero-LLM Deterministic Mode as the default path (zero network calls, zero API keys). Wire `tiktoken-rs` (`o200k_base`), vendor cache minimum checks (`512–4096` Claude, `1024` OpenAI, `2048–4096` Gemini), optional exact-count HTTP clients, and optional `genai` refiner behind explicit opt-in.
- [ ] **Step 4: Run tests to verify they pass**
  Run: `cargo test -p ag-prompt`
  Expected: PASS.
- [ ] **Step 5: Commit**
  `git add crates/ag-prompt && git commit -m "feat(ag-prompt): implement 4-stage deterministic prompt compiler and token meter"`

---

### Task 5: `crates/ag-cli` Prompt/Scan Subcommands & `skills/prompt-engineer/SKILL.md` (Phase 1 Gate)

**Files:**
- Modify: `crates/ag-cli/Cargo.toml`
- Modify: `crates/ag-cli/src/main.rs`
- Create: `crates/ag-cli/src/cmd_prompt.rs`
- Create: `crates/ag-cli/src/cmd_scan.rs`
- Create: `plugin/skills/prompt-engineer/SKILL.md`
- Test: `crates/ag-cli/tests/phase1_gate.rs`

**Interfaces:**
- Consumes: `ag_ast`, `ag_prompt`, `ag_security`.
- Produces: `ag-suite prompt`, `ag-suite scan`, and token-hygienic `plugin/skills/prompt-engineer/SKILL.md`.

- [ ] **Step 1: Write failing Phase 1 gate tests**
  In `crates/ag-cli/tests/phase1_gate.rs`, write:
  - `test_prompt_skill_meets_antigravity_token_hygiene_guardrails` (asserts `plugin/skills/prompt-engineer/SKILL.md` is `< 250` lines, `< 10_240` bytes, YAML `description` is `< 250` chars, and includes a negative trigger against direct code edits/debugging).
  - `test_cli_prompt_and_scan_json_output` (runs `ag-suite prompt --json` and `ag-suite scan --json` on fixture workspace/skill).
- [ ] **Step 2: Run tests to verify they fail**
  Run: `cargo test -p ag-cli --test phase1_gate`
  Expected: FAIL.
- [ ] **Step 3: Implement `cmd_prompt.rs`, `cmd_scan.rs`, and author `plugin/skills/prompt-engineer/SKILL.md`**
  In `SKILL.md`, treat MCP tools (`analyze_workspace_context`, `compile_prompt`, `estimate_tokens`) as black boxes so agents never read script source into context.
- [ ] **Step 4: Run tests and Phase 1 Exit Verification Gate**
  Run: `cargo test --workspace` and `agy plugin validate --strict ./plugin`
  Expected: All workspace tests PASS and `agy plugin validate --strict` passes with zero errors.
- [ ] **Step 5: Commit**
  `git add crates/ag-cli plugin/skills/prompt-engineer && git commit -m "feat(phase-1): wire ag-suite prompt/scan CLI and native prompt-engineer skill"`

---

## Phase 2: Hybrid Explorer, CI Snapshots & MCP Server (Weeks 4–6)

### Task 6: `crates/ag-explorer` — SQLite WAL + FTS5 + `sqlite-vec` + `fastembed-rs` Hybrid Search, 6-Category Classifier & 20k Budget Simulator

**Files:**
- Create: `crates/ag-explorer/Cargo.toml`
- Create: `crates/ag-explorer/src/lib.rs`
- Create: `crates/ag-explorer/src/db.rs`
- Create: `crates/ag-explorer/src/search.rs`
- Create: `crates/ag-explorer/src/classifier.rs`
- Create: `crates/ag-explorer/src/budget.rs`
- Create: `crates/ag-explorer/src/installer.rs`
- Test: `crates/ag-explorer/tests/hybrid_search.rs`

**Interfaces:**
- Consumes: `ag_security::Verdict`, `ag_prompt::count_tokens_offline`, signed `catalog.db` snapshot.
- Produces:
  - `pub enum SkillCategory { Frontend, Backend, Security, Documentation, FullStack, Research }`
  - `pub enum TrustTier { OfficialVendor, AuditedCommunity, UnverifiedCommunity }`
  - `pub struct SearchQuery { pub text: String, pub categories: Vec<SkillCategory>, pub detected_stack: Vec<String>, pub include_critical: bool, pub limit: usize }`
  - `pub fn hybrid_search(conn: &Connection, embedder: &dyn Embedder, q: &SearchQuery) -> Result<Vec<RankedSkill>>` (FTS5 BM25 + synonym expansion + `sqlite-vec` 384d cosine + RRF `sum(1 / (k + rank + 1))` + trust/stack/recency/security boosts).
  - `pub fn classify_skill(name: &str, desc: &str, topics: &[String], embedding: &[f32; 384]) -> (SkillCategory, Vec<SkillCategory>)`
  - `pub fn simulate_antigravity_budget(installed: &[SkillFootprint], candidates: &[SkillFootprint]) -> BudgetSimulation` (checks `20,000`-token customization ceiling and `24,000`-byte preloaded `SKILL.md` cap).
  - `pub fn generate_install_commands(skill: &IndexedSkill, pin: &str) -> InstallCommands` (`agy plugin install`, `agy plugin import`, `npx skills add`, `gh skill install ... --pin <tag|sha>`, local `.agents/skills/<name>/` vendoring).

- [ ] **Step 1: Write failing tests (including Review Focus #1)**
  In `crates/ag-explorer/tests/hybrid_search.rs`, write:
  - `test_fts5_sanitizes_special_tokens_without_error` (queries `C++`, `"unmatched quote`, `next-auth AND OR`, `a11y` -> zero SQLite errors; synonym expansion maps `auth -> oauth/jwt`, `postgres -> postgresql/sql`, `a11y -> accessibility`).
  - `test_rrf_merges_lexical_and_vector_rankings_with_trust_tier_boost` (verifies `OfficialVendor > AuditedCommunity > UnverifiedCommunity` ordering and `< 100 ms` latency on a 1,000-row fixture snapshot).
  - `test_six_category_classifier_assigns_primary_and_secondary_tags`.
  - `test_20k_budget_simulator_flags_eviction_risk_and_24k_byte_truncation`.
  - `test_install_command_generator_emits_version_pinned_commands`.
- [ ] **Step 2: Run tests to verify they fail**
  Run: `cargo test -p ag-explorer`
  Expected: FAIL.
- [ ] **Step 3: Implement `db.rs`, `search.rs`, `classifier.rs`, `budget.rs`, and `installer.rs`**
  Enable SQLite WAL mode, register `sqlite-vec` extension, use `fastembed-rs` (`AllMiniLML6V2` / `MultilingualE5Small`, 384d) behind an `Embedder` trait so unit tests can inject deterministic mock vectors while integration tests exercise real ONNX embeddings.
- [ ] **Step 4: Run tests to verify they pass**
  Run: `cargo test -p ag-explorer`
  Expected: PASS.
- [ ] **Step 5: Commit**
  `git add crates/ag-explorer && git commit -m "feat(ag-explorer): add SQLite WAL+FTS5+sqlite-vec hybrid search, 6-category classifier, and 20k budget simulator"`

---

### Task 7: `indexer/` — 6-Hour CI Catalog Pipeline & Signed `catalog.db` Releases

**Files:**
- Create: `indexer/Cargo.toml`
- Create: `indexer/src/main.rs`
- Create: `indexer/src/sources/mcp_registry.rs`
- Create: `indexer/src/sources/github.rs`
- Create: `indexer/src/sources/skills_sh.rs`
- Create: `indexer/src/snapshot.rs`
- Create: `.github/workflows/catalog-indexer.yml`
- Test: `indexer/tests/ingestion_resilience.rs`

**Interfaces:**
- Consumes: `ag_security::audit_skill_bundle`, `ag_explorer::{db, classifier}`.
- Produces: `ag-indexer` binary that ingests Official MCP Registry (`/v0.1/servers` with cursor + `updated_since`), GitHub (dual 5,000 REST + 5,000 GraphQL budgets + `raw.githubusercontent.com` raw file fetches), and `skills.sh` (polite leaderboard pagination with GitHub fallback), runs Tier-1 audits, embeds 384d vectors, and emits compressed `catalog.db.zst` + SHA-256 signature + incremental JSON manifest.

- [ ] **Step 1: Write failing resilience tests (including Review Focus #4)**
  In `indexer/tests/ingestion_resilience.rs`, write:
  - `test_mcp_registry_schema_reset_retains_previous_verified_rows`
  - `test_skills_sh_rate_limit_or_404_degrades_to_github_topic_indexing`
  - `test_snapshot_builder_writes_valid_sha256_manifest_and_nonempty_sqlite_db`
- [ ] **Step 2: Run tests to verify they fail**
  Run: `cargo test -p ag-indexer`
  Expected: FAIL.
- [ ] **Step 3: Implement source ingesters, snapshot signer, and `.github/workflows/catalog-indexer.yml`**
  Schedule GitHub Actions workflow every 6 hours (`0 */6 * * *`) + `workflow_dispatch`; seed all verified repositories across the 6 categories (`vercel-labs/agent-skills`, `supabase/agent-skills`, `cloudflare/skills`, `trailofbits/skills`, `mintlify/docs`, `sickn33/agentic-awesome-skills`, `K-Dense-AI/claude-scientific-skills`, `anthropics/skills`, etc.); publish signed `catalog.db` assets to GitHub Releases.
- [ ] **Step 4: Run tests to verify they pass**
  Run: `cargo test -p ag-indexer`
  Expected: PASS.
- [ ] **Step 5: Commit**
  `git add indexer .github/workflows/catalog-indexer.yml && git commit -m "feat(indexer): add 6-hour CI catalog pipeline with resilient multi-source ingestion"`

---

### Task 8: Unified `rmcp` MCP Server (`ag-suite mcp`), `skills/skills-explorer/SKILL.md` & Optional Tier-2 `uvx` Bridges (Phase 2 Gate)

**Files:**
- Modify: `crates/ag-cli/Cargo.toml`
- Modify: `crates/ag-cli/src/main.rs`
- Create: `crates/ag-cli/src/cmd_explore.rs`
- Create: `crates/ag-cli/src/mcp_server.rs`
- Create: `crates/ag-security/src/uvx_bridge.rs`
- Create: `plugin/skills/skills-explorer/SKILL.md`
- Test: `crates/ag-cli/tests/mcp_conformance.rs`

**Interfaces:**
- Consumes: `ag_ast`, `ag_prompt`, `ag_security`, `ag_explorer`, `rmcp` v3.9.0.
- Produces:
  - `ag-suite mcp` (stdio + Streamable HTTP transport) exposing MCP tools: `analyze_workspace_context`, `compile_prompt`, `estimate_tokens`, `search_skills`, `audit_skill`, `simulate_budget`, plus SEP-2640 `io.modelcontextprotocol/skills` resources.
  - `ag_security::run_tier2_uvx_scan(bundle_dir: &Path, tool: Tier2Scanner) -> Result<Tier2Report>` (optional `uvx` invocation for NVIDIA SkillSpector and `uvx mcp-scan@latest --skills`).
  - `plugin/skills/skills-explorer/SKILL.md` (`< 250` lines, `< 250`-char description + negative trigger).

- [ ] **Step 1: Write failing MCP conformance & fallback tests (including Review Focus #5)**
  In `crates/ag-cli/tests/mcp_conformance.rs`, write:
  - `test_mcp_server_lists_all_six_tools_and_sep2640_skills`
  - `test_non_ui_mcp_client_receives_plain_text_tool_response_without_iframe`
  - `test_skills_explorer_skill_meets_token_hygiene_limits`
- [ ] **Step 2: Run tests to verify they fail**
  Run: `cargo test -p ag-cli --test mcp_conformance`
  Expected: FAIL.
- [ ] **Step 3: Implement `mcp_server.rs`, `cmd_explore.rs`, `uvx_bridge.rs`, and `plugin/skills/skills-explorer/SKILL.md`**
  Bind `ui://` resource metadata only when client advertises `io.modelcontextprotocol/ui`; always include structured plain-text content for `agy` CLI and non-UI clients. Persist catalog snapshot downloads and user state inside `${PLUGIN_DATA}`.
- [ ] **Step 4: Run tests and Phase 2 Exit Verification Gate**
  Run: `cargo test --workspace` and verify with `agy plugin validate --strict ./plugin` and MCP Inspector against `ag-suite mcp`.
  Expected: Offline search latency `< 100 ms` on snapshot; MCP Inspector passes tool/resource/skill verification; `agy plugin validate --strict` passes with zero errors.
- [ ] **Step 5: Commit**
  `git add crates/ag-cli crates/ag-security plugin/skills/skills-explorer && git commit -m "feat(phase-2): add rmcp MCP server, SEP-2640 skills, skills-explorer SKILL.md, and uvx Tier-2 bridges"`

---

## Phase 3: Tauri v2 Desktop App & Antigravity MCP Apps (Weeks 7–9)

### Task 9: `packages/ui` — Shared React 19 UI Component Library (Prompt Forge & Skills Explorer)

**Files:**
- Create: `packages/ui/package.json`
- Create: `packages/ui/tsconfig.json`
- Create: `packages/ui/src/bridge.ts` (transport-agnostic IPC/MCP adapter interface)
- Create: `packages/ui/src/components/PromptForge.tsx`
- Create: `packages/ui/src/components/SkillsExplorer.tsx`
- Create: `packages/ui/src/components/BudgetGauge.tsx`
- Create: `packages/ui/src/components/SecurityBadge.tsx`
- Test: `packages/ui/src/__tests__/ui.test.tsx`

**Interfaces:**
- Consumes: JSON schemas from `ag-suite --print-schema`.
- Produces: Transport-agnostic React 19 views (`PromptForge`, `SkillsExplorer`, `BudgetGauge`, `SecurityBadge`) parameterized by a `HostBridge` interface (`compilePrompt`, `searchSkills`, `auditSkill`, `simulateBudget`, `persistState`) so Tauri IPC, MCP Apps (`@modelcontextprotocol/ext-apps`), and VS Code WebView share one UI codebase.

- [ ] **Step 1: Write failing component tests**
  In `packages/ui/src/__tests__/ui.test.tsx`, test:
  - `PromptForge` renders Zero-LLM deterministic output, cache-prefix status badge, offline estimate disclaimer for Claude/Gemini, and optional BYOK/Ollama toggle.
  - `SkillsExplorer` renders 6-category filter tabs, respects the Critical-skill visibility policy, updates `BudgetGauge` against the 20,000-token ceiling, and triggers eager `persistState` on every edit.
- [ ] **Step 2: Run tests to verify they fail**
  Run: `pnpm --filter @ag-suite/ui test`
  Expected: FAIL.
- [ ] **Step 3: Implement `packages/ui` components and `HostBridge` abstraction**
  Note: Before finalizing UI styling, generate an interactive HTML visual preview artifact for user sign-off per workspace UI/UX rules.
- [ ] **Step 4: Run tests to verify they pass**
  Run: `pnpm --filter @ag-suite/ui test`
  Expected: PASS.
- [ ] **Step 5: Commit**
  `git add packages/ui && git commit -m "feat(ui): build shared React 19 Prompt Forge and Skills Explorer component library"`

---

### Task 10: `apps/mcp-ui` & `apps/desktop` — Single-File `ui://` MCP Apps & Tauri v2 Desktop App (Phase 3 Gate)

**Files:**
- Create: `apps/mcp-ui/package.json`
- Create: `apps/mcp-ui/vite.config.ts` (`vite-plugin-singlefile`)
- Create: `apps/mcp-ui/src/prompt-card.tsx` (inline chat prompt-diff card)
- Create: `apps/mcp-ui/src/explorer-panel.tsx` (`aux_pane` side-panel Skills Explorer)
- Modify: `crates/ag-cli/src/mcp_server.rs` (serve compiled `ui://` HTML resources)
- Create: `apps/desktop/package.json`
- Create: `apps/desktop/src/main.tsx`
- Create: `apps/desktop/src-tauri/Cargo.toml`
- Create: `apps/desktop/src-tauri/tauri.conf.json`
- Create: `apps/desktop/src-tauri/src/main.rs` (direct Tauri IPC commands over `ag-ast`, `ag-prompt`, `ag-explorer`, `ag-security`)
- Test: `apps/mcp-ui/tests/bundle_size.test.ts`

**Interfaces:**
- Consumes: `@ag-suite/ui`, `@modelcontextprotocol/ext-apps`, Rust workspace crates.
- Produces: Single-file `ui://` HTML bundles (`< 10 MiB`), Tauri v2 cross-platform desktop app operating 100% offline in No-Agent Mode.

- [ ] **Step 1: Write failing bundle-size & eager-persistence tests (including Review Focus #5)**
  In `apps/mcp-ui/tests/bundle_size.test.ts`, assert built `dist/prompt-card.html` and `dist/explorer-panel.html` exist as self-contained single HTML files each `< 2 MiB` (well under the `10 MiB` host ceiling), and verify state edits invoke eager SQLite persistence without waiting for `ui/resource-teardown`.
- [ ] **Step 2: Run build & test to verify it fails**
  Run: `pnpm --filter @ag-suite/mcp-ui test`
  Expected: FAIL.
- [ ] **Step 3: Implement `apps/mcp-ui` Vite single-file builds, wire `ui://` resources in `mcp_server.rs`, and build `apps/desktop` Tauri v2 shell**
  Wire Tauri IPC directly to Rust crates (no stdio overhead). Support local folder picker, file selection for AST skeletonization, clipboard export, offline catalog search, and opt-in BYOK / local Ollama (`localhost:11434`) via `genai`.
- [ ] **Step 4: Run tests and Phase 3 Exit Verification Gate**
  Run: `pnpm --filter @ag-suite/mcp-ui build && pnpm --filter @ag-suite/mcp-ui test` and `cargo test -p ag-desktop`
  Expected: PASS; `ui://` bundles `< 10 MiB`, desktop app runs 100% offline in No-Agent Mode, and `agy` CLI degrades cleanly to plain text.
- [ ] **Step 5: Commit**
  `git add apps/mcp-ui apps/desktop crates/ag-cli/src/mcp_server.rs && git commit -m "feat(phase-3): ship single-file ui:// MCP Apps and Tauri v2 offline desktop app"`

---

## Phase 4: IDE Extension & QA Eval Suite (Weeks 10–11)

### Task 11: `apps/vscode-ext` — Dual-Registry VS Code / Open VSX `.vsix` Extension & Headless `agy -p` Bridge

**Files:**
- Create: `apps/vscode-ext/package.json`
- Create: `apps/vscode-ext/src/extension.ts`
- Create: `apps/vscode-ext/src/sidecar.ts` (detects `ag-suite` on `PATH` or auto-provisions platform binary)
- Create: `apps/vscode-ext/src/headless_agy.ts` (`agy -p --output-format stream-json` bridge)
- Create: `apps/vscode-ext/src/statusbar.ts` (live token & 20k customization budget indicator)
- Create: `.github/workflows/release.yml` (Tauri installers + `ag-suite` binaries + dual Open VSX & VS Marketplace `.vsix` publish)
- Test: `apps/vscode-ext/src/__tests__/extension.test.ts`

**Interfaces:**
- Consumes: `@ag-suite/ui` (WebView), optional `ag-suite` binary, optional `agy` CLI.
- Produces: Single `.vsix` package installable via both `code --install-extension` and `antigravity --install-extension`.

- [ ] **Step 1: Write failing extension unit tests**
  In `apps/vscode-ext/src/__tests__/extension.test.ts`, test pure-TS fallback prompt composer & selection capture when `ag-suite` is absent, native sidecar activation when `ag-suite` is present, and status-bar 20k budget warning state.
- [ ] **Step 2: Run tests to verify they fail**
  Run: `pnpm --filter @ag-suite/vscode-ext test`
  Expected: FAIL.
- [ ] **Step 3: Implement extension entrypoint, sidecar detector, status-bar budget monitor, headless `agy -p` bridge, and dual-registry release workflow**
- [ ] **Step 4: Build `.vsix` and verify tests pass**
  Run: `pnpm --filter @ag-suite/vscode-ext test && pnpm --filter @ag-suite/vscode-ext package`
  Expected: PASS and `.vsix` artifact produced cleanly.
- [ ] **Step 5: Commit**
  `git add apps/vscode-ext .github/workflows/release.yml && git commit -m "feat(vscode-ext): add dual-registry VS Code / Open VSX extension and release pipeline"`

---

### Task 12: Internal QA Evaluation Harness & v1.0 Release Readiness (Phase 4 Gate)

**Files:**
- Create: `evals/Cargo.toml`
- Create: `evals/fixtures/explorer_60_queries.json` (10 benchmark queries per each of the 6 categories)
- Create: `evals/src/main.rs`
- Test: `evals/tests/release_evals.rs`

**Interfaces:**
- Consumes: `ag_ast`, `ag_prompt`, `ag_security`, `ag_explorer`, signed `catalog.db` snapshot.
- Produces: Automated QA benchmark report covering Explorer top-3 category precision, `< 100 ms` P95 search latency, AST token compression ratio (`~68–70%` target), zero secret-leakage assertions, and `agy plugin validate --strict`.

- [ ] **Step 1: Write failing QA evaluation suite**
  In `evals/tests/release_evals.rs`, assert:
  - 60-query Explorer benchmark (10 queries each for `Frontend`, `Backend`, `Security`, `Documentation`, `FullStack`, `Research`) achieves target top-3 category precision (`>= 85%`) and P95 latency `< 100 ms`.
  - Prompt compression suite verifies AST skeleton token reduction and zero secret leakage across synthetic credential fixtures.
- [ ] **Step 2: Run evaluation suite to verify baseline**
  Run: `cargo test -p ag-evals`
  Expected: FAIL until fixture dataset and runner are implemented.
- [ ] **Step 3: Implement `evals/fixtures/explorer_60_queries.json` and `evals/src/main.rs`**
- [ ] **Step 4: Run full workspace verification & Phase 4 Exit Gate**
  Run: `cargo test --workspace && pnpm -r test && agy plugin validate --strict ./plugin`
  Expected: 100% PASS across Rust crates, TS packages, `.vsix` packaging, eval suite, and strict plugin validation.
- [ ] **Step 5: Commit**
  `git add evals && git commit -m "test(evals): add 60-query Explorer benchmark and v1.0 QA release gate"`
