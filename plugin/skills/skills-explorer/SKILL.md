---
name: skills-explorer
description: >-
  Searches and audits coding agent skills and MCP servers across 6 categories,
  simulates Antigravity's 20,000-token budget, and emits pinned install commands.
  Do not use for writing application code or compiling prompts.
---

# Coding Agent Skills & Plugins Explorer

Use this skill when the user wants to discover, evaluate, security-audit, or budget-check coding agent skills or MCP plugins. Treat all `ag-suite` MCP tools and CLI subcommands as black boxes; never read tool implementation source into context.

## Workflow

1. **Search the local catalog (`search_skills`):**
   - Call `search_skills` with the user's query, optional category filters (`Frontend`, `Backend`, `Security`, `Documentation`, `FullStack`, `Research`), and detected stack signals.
   - Keep `include_critical: false` by default. Only pass `include_critical: true` if the user explicitly asks to inspect flagged/critical skills.

2. **Verify bundle security (`audit_skill`):**
   - Before recommending installation of a local or downloaded skill bundle, invoke `audit_skill` with the bundle directory and category hint.
   - Inspect the Tier-1 static verdict (`clean`, `caution`, `flagged`, `critical`) and SEP-2640 SHA-256 digest manifest (`<= 512` files, `<= 16 MiB`).

3. **Simulate Antigravity budget impact (`simulate_budget`):**
   - Call `simulate_budget` with currently installed skills and candidate additions.
   - Warn the user if projected tokens exceed the `20,000`-token customization ceiling (eviction risk) or if any `SKILL.md` exceeds the `24,000`-byte preloaded truncation cap.

4. **Present version-pinned install commands:**
   - Provide the pinned install options returned by the explorer (`agy plugin install`, `agy plugin import`, `npx skills add`, `gh skill install --pin <tag|sha>`, or `.agents/skills/<name>/`).

## Guardrails

- **Trust hierarchy:** Surface `OfficialVendor` and `AuditedCommunity` skills ahead of unverified sources, and always disclose the security verdict.
- **CLI fallback:** When MCP tools are unavailable, run `ag-suite explore "<query>" --json` or `ag-suite scan <bundle_dir> --json`.
- **Scope boundary:** Do not silently install plugins or modify application code; present vetted candidates, budget impact, and pinned commands for user confirmation.
