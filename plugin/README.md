# ag-suite Antigravity Plugin

Native Antigravity plugin bundling:

- **`prompt-engineer` skill** (`skills/prompt-engineer/SKILL.md`): Compiles rough task goals into cache-prefix-ordered, harness-routed engineering prompts with AST context, secret redaction, and multi-vendor token budgets.
- **`skills-explorer` skill** (`skills/skills-explorer/SKILL.md`): Searches and audits coding agent skills & MCP servers across 6 categories, simulates Antigravity's `20,000`-token customization ceiling and `24,000`-byte `SKILL.md` preload cap, and generates version-pinned install commands.
- **Unified `ag-suite` MCP server** (`mcp_config.json`): Exposes 6 tools (`analyze_workspace_context`, `compile_prompt`, `estimate_tokens`, `search_skills`, `audit_skill`, `simulate_budget`), eager SQLite state persistence (`persist_ui_state`), SEP-2640 skill resources, and single-file `ui://` MCP Apps.
- **Opt-in `!opt` sentinel hook** (`hooks.json`): Ships with `"enabled": false` by default.

## Validation

```bash
agy plugin validate --strict ./plugin
```
