---
name: prompt-engineer
description: >-
  Compiles rough task goals into cache-friendly, harness-routed engineering prompts
  with AST context and token budgets. Do not use for direct code edits, debugging,
  or running builds.
---

# Antigravity Prompt Engineer

Use this skill when the user wants to draft, optimize, or structure a prompt for an agent session or external LLM. Treat all `ag-suite` MCP tools and CLI subcommands as black boxes; never read tool implementation source into context.

## Workflow

1. **Gather workspace context (black-box tool call):**
   - Call `analyze_workspace_context` with the workspace root to discover `.gitignore`-filtered files, `AGENTS.md`/`GEMINI.md` rules, dependency manifests, and installed skills.
   - Prefer `@file` mentions in Antigravity Agent Mode; use AST skeletons only for No-Agent Mode exports.

2. **Compile the prompt (`compile_prompt`):**
   - Invoke `compile_prompt` with the user's raw goal, target mode (`antigravity_agent` or `no_agent_desktop`), selected file paths, and provider hint (`gemini`, `claude`, or `openai`).
   - Deterministic Zero-LLM compilation runs by default. Only offer optional BYOK or local Ollama (`localhost:11434`) refinement when the user explicitly requests LLM rewriting.

3. **Verify harness routing & cache-prefix discipline:**
   - Confirm the compiled prompt follows strict cache-prefix ordering:
     1. Static Rules & Architecture (no timestamps or session IDs in the prefix)
     2. Target References (`@file` mentions or redacted AST skeletons)
     3. Constraints & Verification (harness command + `MUST`/`NEVER` rules + verify command)
     4. User Task Delta (dynamic request at the end)
   - Verify strategy routing matches the task shape:
     - Underspecified / risky architecture -> `/plan` + `/grill-me`
     - Broad multi-module work -> `/swarm` with disjoint `@worker` slices + `@verifier`
     - Targeted bug fix -> single-agent `@file` + `MUST`/`NEVER` + verification command
     - Long thread / context limit -> `/compact` + `/handoff`
     - Domain workflow -> explicit installed skill identifier

4. **Check token budget (`estimate_tokens`):**
   - Call `estimate_tokens` for the target provider.
   - Report offline `o200k_base` counts for Claude and Gemini explicitly as **estimates**, noting vendor cache minimums (`512–4,096` Claude, `1,024` OpenAI, `2,048–4,096` Gemini).

## Guardrails

- **Secret redaction:** Never copy or transmit raw `.env` credentials or high-entropy secrets (`H >= 4.75`); ensure `[REDACTED_SECRET]` placeholders remain intact.
- **CLI fallback:** When MCP tools are unavailable, invoke `ag-suite prompt --goal "<goal>" --workspace <path> --json` directly.
- **Scope boundary:** Output the refined prompt and token summary only; do not modify project source files unless the user explicitly asks to execute the compiled prompt next.
