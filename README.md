<div align="center">
  <img src="plugin/assets/logo.svg" alt="ag-suite logo" width="84" height="84" />
  <h1>ag-suite (Kaioken-AG)</h1>
  <p><strong>Antigravity Prompt Engineer &amp; Coding Agent Skills &amp; Plugins Explorer</strong></p>
  <p>
    <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-22c55e" alt="License: MIT OR Apache-2.0" /></a>
    <img src="https://img.shields.io/badge/rust-workspace%20(8%20crates)-f97316" alt="Rust Workspace" />
    <img src="https://img.shields.io/badge/react-19%20%2B%20vite-38bdf8" alt="React 19 + Vite" />
    <img src="https://img.shields.io/badge/mcp-rmcp%203.12%20%2B%20SEP--2640-a855f7" alt="MCP rmcp + SEP-2640" />
  </p>
</div>

---

**`ag-suite`** is an offline-first polyglot monorepo combining two tightly integrated developer tools in a single Rust core + React 19 UI surface:

1. **Antigravity Prompt Engineer (`ag-prompt`)** — Deterministically compiles rough task goals into cache-prefix-ordered, harness-routed prompts (`/plan /grill-me`, `/swarm`, `SingleAgent`, `/compact /handoff`, `SkillWorkflow`) with native C `tree-sitter` AST skeletonization, `.env` + Shannon entropy (`H >= 4.75`) secret redaction, and multi-vendor token metering (`o200k_base` offline + opt-in exact APIs & BYOK/Ollama).
2. **Coding Agent Skills & Plugins Explorer (`ag-explorer`)** — Sub-100 ms offline hybrid search (SQLite WAL + FTS5 + `sqlite-vec` + RRF) over signed 6-hour catalog snapshots across 6 categories (`Frontend`, `Backend`, `Security`, `Documentation`, `FullStack`, `Research`), backed by Tier-1 static threat auditing, SEP-2640 SHA-256 verification, Antigravity `20,000`-token budget simulation, and version-pinned install commands.

---

## Visual Preview

### Dashboard (Guided 3-Step Workflow + Live Skill Space & Quick Start)
![Kaioken-AG Dashboard UI](docs/images/dashboard.png)

### Prompt Studio (Instant & Offline + Privacy Guard + Optional AI Polish)
![Prompt Studio UI](docs/images/prompt-forge.png)

### Skills & Plugins Explorer (Safe Skill Search + Skill Space Meter + Risk Filter)
![Skills and Plugins Explorer UI](docs/images/skills-explorer.png)

---

## Architecture

```mermaid
flowchart LR
    subgraph RustCore["Unified Rust Core"]
        AST["ag-ast<br/>gitignore + tree-sitter + H>=4.75 redactor"]
        SEC["ag-security<br/>Tier-1 threat rules + intent filter + SEP-2640"]
        PRM["ag-prompt<br/>4-stage compiler + o200k_base + genai BYOK"]
        EXP["ag-explorer<br/>SQLite WAL + FTS5 + sqlite-vec + 20k budget"]
        CLI["ag-cli (ag-suite)<br/>CLI + rmcp 3.12 MCP Server + ui://"]
        AST --> PRM
        AST --> CLI
        SEC --> EXP
        SEC --> CLI
        PRM --> EXP
        PRM --> CLI
        EXP --> CLI
    end

    subgraph UISurface["Shared React 19 UI Surface"]
        UI["packages/ui<br/>Dashboard + Prompt Studio + Skills Explorer + KaiokenLogo"]
        MCPUI["apps/mcp-ui<br/>Single-file ui:// HTML (~691 kB)"]
        DESK["apps/desktop<br/>Tauri v2 Offline Desktop"]
        VSC["apps/vscode-ext<br/>Dual VS Code / Open VSX .vsix"]
        UI --> MCPUI
        UI --> DESK
        UI --> VSC
    end

    subgraph CatalogCI["Zero-Cost Catalog Pipeline (6h GitHub Actions)"]
        IDX["indexer (ag-indexer)<br/>MCP Registry + GitHub + skills.sh fallback"]
        SNAP["Signed catalog.db.zst + SHA-256"]
        IDX --> SNAP
    end

    SNAP --> EXP
    CLI --> MCPUI
    RustCore --> DESK
    CLI -.-> VSC
```

---

## Quickstart

### Prerequisites
- **Rust** (stable toolchain with MSVC/C compiler for native `tree-sitter` & `sqlite-vec`)
- **Node.js** `>= 20` & `npm` (or `pnpm`)
- Optional: **Antigravity CLI (`agy`)** for strict plugin validation

### 1. Build & Test the Rust Core
```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

### 2. Run the CLI (`ag-suite`)
```bash
# Inspect machine-readable CLI schema
cargo run -q -p ag-cli -- --print-schema

# Compile a prompt in No-Agent Desktop mode (AST skeletons + secret redaction)
cargo run -q -p ag-cli -- prompt \
  --goal "Fix token expiration check in validate_token" \
  --workspace . \
  --mode no-agent \
  --provider gemini \
  --json

# Audit a skill bundle with Tier-1 static analysis + SEP-2640 SHA-256 manifest
cargo run -q -p ag-cli -- scan ./plugin/skills/prompt-engineer --json

# Search the local offline catalog
cargo run -q -p ag-cli -- explore "security audit" --json

# Launch the unified rmcp MCP server (stdio)
cargo run -q -p ag-cli -- mcp
```

### 3. Validate the Antigravity Plugin
```bash
agy plugin validate --strict ./plugin
```

### 4. Build & Test the Shared UI, MCP Apps, Desktop Frontend & `.vsix`
```bash
npm install
npm --workspaces --if-present test
npm --workspace=@ag-suite/mcp-ui run build
npm --workspace=@ag-suite/desktop run build
npm --workspace=@ag-suite/vscode-ext run package
```

### 5. Run the 60-Query QA Evaluation Benchmark
```bash
cargo run -q -p ag-evals
```

---

## Security & Platform Guardrails

| Guardrail | Implementation |
|---|---|
| **Zero-LLM Default** | Deterministic 4-stage prompt compiler makes zero network calls by default; BYOK (`genai`: Gemini, Claude, OpenAI) and local Ollama (`localhost:11434`) are strictly opt-in. |
| **Secret Redaction Gate** | `.env`/credential/Bearer/PEM patterns + Shannon entropy `H >= 4.75` redact secrets to `[REDACTED_SECRET]` before clipboard or external API output while preserving AST signatures & comparison operators. |
| **Critical Skill Visibility Policy** | Skills rated `Critical` are hidden by default (`include_critical: false`) behind an explicit *"Show flagged skills"* toggle. |
| **Defensive Security False-Positive Filter** | Educational/defensive `Security`-category playbooks quoting attack examples in docs are downgraded cleanly while active `scripts/*` payloads and `allowed-tools: *` remain flagged. |
| **Antigravity Platform Ceilings** | Both `SKILL.md` files stay `< 250` lines with `< 250`-char YAML descriptions + explicit negative triggers; `BudgetGauge` enforces the `20,000`-token ceiling and `24,000`-byte preload cap; `hooks.json` ships `"enabled": false`. |
| **Non-UI MCP Fallback & Eager Persistence** | Non-UI clients (`agy` CLI / IDE) receive clean plain-text tool outputs with no iframes; MCP Apps flush every edit eagerly via `persist_ui_state` to SQLite. |

---

## Verified v1.0 QA Metrics

| Check | Result | Target |
|---|---|---|
| Rust Workspace Tests (`cargo test --workspace`) | **35 / 35 passing** (0 warnings) | 100% pass |
| TypeScript Workspace Tests (`@ag-suite/ui`, `mcp-ui`, `vscode-ext`) | **8 / 8 passing** | 100% pass |
| 60-Query Explorer Benchmark Top-3 Category Precision | **100.0% (60 / 60)** | `>= 85%` |
| Hybrid Search P95 Latency | **1.01 ms** | `< 100 ms` |
| AST Skeleton Average Token Reduction | **84.8%** | `~68–70%` |
| Synthetic Credential Leakage | **0 leaked** (6 redacted) | `0` |
| Single-File `ui://` MCP App Bundles | **690.8 kB** & **691.3 kB** | `< 10 MiB` |
| Strict Plugin Validation (`agy plugin validate --strict ./plugin`) | **Passed** (0 errors, 0 warnings, 0 notes) | 0 errors |

---

## Repository Structure

```text
Kaioken-AG/
├── crates/
│   ├── ag-ast/             # .gitignore scanner, tree-sitter skeletonizer, H>=4.75 secret redactor
│   ├── ag-security/        # Tier-1 static threat analyzer, intent filter, SEP-2640 verifier, uvx bridge
│   ├── ag-prompt/          # 4-stage compiler, harness router, cache-prefix orderer, token meter, genai BYOK
│   ├── ag-explorer/        # SQLite WAL + FTS5 + sqlite-vec hybrid search, 6-cat classifier, 20k budget
│   └── ag-cli/             # Unified `ag-suite` CLI + rmcp 3.12 MCP server
├── indexer/                # 6-hour CI catalog builder (`ag-indexer`) + resilient multi-source fallback
├── evals/                  # 60-query Explorer & compression/security QA release harness (`ag-evals`)
├── packages/ui/            # Shared React 19 UI library (UI/UX Pro Max tokens + GPU-composited animations)
├── apps/
│   ├── mcp-ui/             # Single-file Vite `ui://` HTML MCP Apps (@modelcontextprotocol/ext-apps)
│   ├── desktop/            # Tauri v2 offline desktop workbench + Rust IPC backend (`ag-desktop`)
│   └── vscode-ext/         # Dual-registry VS Code / Open VSX `.vsix` extension + headless `agy -p` bridge
├── plugin/                 # Native Antigravity plugin (plugin.json, logo.svg, mcp_config.json, hooks.json, 2 skills)
├── design-system/          # Persisted UI/UX Pro Max design system (`MASTER.md`)
└── .github/workflows/      # 6-hour catalog indexer + cross-platform release & dual-marketplace publish
```

---

## License

Dual-licensed under either **MIT** ([LICENSE-MIT](LICENSE-MIT)) or **Apache-2.0** ([LICENSE-APACHE](LICENSE-APACHE)), at your option.
