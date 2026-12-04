use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use ag_ast::scan_workspace;
use ag_explorer::{
    generate_install_commands, hybrid_search, save_ui_state, simulate_antigravity_budget,
    Connection, DeterministicEmbedder, SearchQuery, SkillCategory, SkillFootprint,
};
use ag_prompt::{compile_prompt, count_tokens_offline, CompileRequest, TargetMode, TokenProvider};
use ag_security::audit_skill_bundle;
use clap::Args;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolResult, ContentBlock, Implementation, InitializeRequestParams, InitializeResult,
    ListResourcesResult, ListSkillsResult, PaginatedRequestParams, ReadResourceRequestParams,
    ReadResourceResponse, ReadResourceResult, Resource, ResourceContents, ServerCapabilities,
    ServerConfig, Skill, SkillFrontmatter, SkillResource, SkillResources,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::{tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler, ServiceExt};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use crate::cmd_explore::{open_or_seed_catalog, resolve_catalog_path};

const PROMPT_ENGINEER_SKILL_MD: &str =
    include_str!("../../../plugin/skills/prompt-engineer/SKILL.md");
const SKILLS_EXPLORER_SKILL_MD: &str =
    include_str!("../../../plugin/skills/skills-explorer/SKILL.md");

const PROMPT_ENGINEER_URI: &str = "skills://prompt-engineer/SKILL.md";
const SKILLS_EXPLORER_URI: &str = "skills://skills-explorer/SKILL.md";
const PROMPT_CARD_UI_URI: &str = "ui://ag-suite/prompt-card.html";
const EXPLORER_PANEL_UI_URI: &str = "ui://ag-suite/explorer-panel.html";
const MCP_APP_MIME: &str = "text/html;profile=mcp-app";

#[derive(Debug, Args)]
pub struct McpArgs {
    /// Optional explicit catalog.db path (defaults to $AG_DATA_DIR/catalog.db)
    #[arg(long)]
    pub catalog: Option<PathBuf>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct AnalyzeWorkspaceParams {
    /// Absolute or relative path to the workspace directory to inspect
    workspace_root: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct CompilePromptParams {
    /// Raw user task goal
    raw_goal: String,
    /// Optional workspace root directory
    workspace_root: Option<String>,
    /// Optional target files
    #[serde(default)]
    selected_files: Vec<String>,
    /// Output mode: "antigravity_agent" (default) or "no_agent_desktop"
    mode: Option<String>,
    /// Installed skill identifiers
    #[serde(default)]
    installed_skills: Vec<String>,
    /// Provider hint: "gemini" (default), "claude", or "openai"
    provider_hint: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct EstimateTokensParams {
    /// Text to count offline via o200k_base
    text: String,
    /// Provider: "gemini" (default), "claude", or "openai"
    provider: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct SearchSkillsParams {
    /// Natural-language search query
    query: String,
    /// Optional category filters
    #[serde(default)]
    categories: Vec<String>,
    /// Optional detected project stack tags
    #[serde(default)]
    detected_stack: Vec<String>,
    /// Include Critical-rated skills (default false)
    #[serde(default)]
    include_critical: bool,
    /// Maximum results (default 10)
    limit: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct AuditSkillParams {
    /// Directory containing SKILL.md and optional scripts/references
    bundle_dir: String,
    /// Optional category hint (e.g. "Security")
    category_hint: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct BudgetFootprintParam {
    name: String,
    skill_md_bytes: usize,
    skill_md_text: Option<String>,
    estimated_tokens: Option<usize>,
}

impl From<BudgetFootprintParam> for SkillFootprint {
    fn from(p: BudgetFootprintParam) -> Self {
        Self {
            name: p.name,
            skill_md_bytes: p.skill_md_bytes,
            skill_md_text: p.skill_md_text,
            estimated_tokens: p.estimated_tokens,
        }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
struct SimulateBudgetParams {
    /// Currently installed skill footprints
    #[serde(default)]
    installed: Vec<BudgetFootprintParam>,
    /// Candidate skill footprints to add
    #[serde(default)]
    candidates: Vec<BudgetFootprintParam>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct PersistUiStateParams {
    /// State key to persist eagerly into SQLite ui_state
    key: String,
    /// JSON-serialized state value
    value_json: String,
}

#[derive(Clone)]
struct AgSuiteMcpServer {
    catalog: Arc<Mutex<Connection>>,
    client_supports_ui: Arc<Mutex<bool>>,
    #[allow(dead_code)]
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl AgSuiteMcpServer {
    fn new(conn: Connection) -> Self {
        Self {
            catalog: Arc::new(Mutex::new(conn)),
            client_supports_ui: Arc::new(Mutex::new(false)),
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "Scan a workspace directory respecting .gitignore and detect Antigravity rules, skills, and manifests."
    )]
    async fn analyze_workspace_context(
        &self,
        Parameters(params): Parameters<AnalyzeWorkspaceParams>,
    ) -> Result<CallToolResult, McpError> {
        let root = PathBuf::from(&params.workspace_root);
        let snapshot = scan_workspace(&root)
            .map_err(|e| McpError::invalid_params(format!("workspace scan failed: {e}"), None))?;
        let text = serde_json::to_string_pretty(&snapshot)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
    }

    #[tool(
        description = "Compile a rough goal into a cache-prefix-ordered, harness-routed engineering prompt with secret redaction."
    )]
    async fn compile_prompt(
        &self,
        Parameters(params): Parameters<CompilePromptParams>,
    ) -> Result<CallToolResult, McpError> {
        let mode = match params
            .mode
            .as_deref()
            .unwrap_or("antigravity_agent")
            .to_ascii_lowercase()
            .as_str()
        {
            "no_agent_desktop" | "no-agent" | "desktop" => TargetMode::NoAgentDesktop,
            _ => TargetMode::AntigravityAgent,
        };
        let provider_hint = parse_provider(params.provider_hint.as_deref());

        let req = CompileRequest {
            raw_goal: params.raw_goal,
            workspace_root: params.workspace_root.map(PathBuf::from),
            selected_files: params
                .selected_files
                .into_iter()
                .map(PathBuf::from)
                .collect(),
            mode,
            installed_skills: params.installed_skills,
            provider_hint,
        };

        let compiled = compile_prompt(&req)
            .map_err(|e| McpError::invalid_params(format!("compile_prompt failed: {e}"), None))?;

        let summary = format!(
            "{}\n---\nstrategy={:?} | tokens={} (estimate={}) | cache_prefix_valid={} | redactions={}",
            compiled.prompt_text.trim_end(),
            compiled.strategy,
            compiled.token_report.tokens,
            compiled.token_report.is_estimate,
            compiled.cache_prefix_valid,
            compiled.redaction_count
        );

        // Plain-text response works identically on agy CLI & non-UI clients without mounting iframes.
        let _ui_capable = self.client_supports_ui.lock().map(|g| *g).unwrap_or(false);
        Ok(CallToolResult::success(vec![ContentBlock::text(summary)]))
    }

    #[tool(
        description = "Count prompt tokens offline via o200k_base with explicit estimate disclaimers for Claude/Gemini and vendor cache windows."
    )]
    async fn estimate_tokens(
        &self,
        Parameters(params): Parameters<EstimateTokensParams>,
    ) -> Result<CallToolResult, McpError> {
        let provider = parse_provider(params.provider.as_deref());
        let report = count_tokens_offline(&params.text, provider);
        let text = serde_json::to_string_pretty(&report)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
    }

    #[tool(
        description = "Hybrid FTS5 + sqlite-vec search over the local signed skills catalog. Hides Critical skills unless include_critical is true."
    )]
    async fn search_skills(
        &self,
        Parameters(params): Parameters<SearchSkillsParams>,
    ) -> Result<CallToolResult, McpError> {
        let categories: Vec<SkillCategory> = params
            .categories
            .iter()
            .filter_map(|c| SkillCategory::parse_label(c))
            .collect();

        let query = SearchQuery {
            text: params.query,
            categories,
            detected_stack: params.detected_stack,
            include_critical: params.include_critical,
            limit: params.limit.unwrap_or(10),
        };

        let conn = self
            .catalog
            .lock()
            .map_err(|e| McpError::internal_error(format!("catalog lock poisoned: {e}"), None))?;
        let embedder = DeterministicEmbedder;
        let ranked = hybrid_search(&conn, &embedder, &query)
            .map_err(|e| McpError::internal_error(format!("search failed: {e}"), None))?;

        let payload: Vec<_> = ranked
            .iter()
            .map(|r| {
                json!({
                    "id": r.skill.id,
                    "name": r.skill.name,
                    "category": r.skill.primary_category.as_str(),
                    "trust_tier": r.skill.trust_tier,
                    "verdict": r.skill.verdict,
                    "score": r.score,
                    "description": r.skill.description,
                    "install": generate_install_commands(&r.skill, "main"),
                })
            })
            .collect();

        let text = serde_json::to_string_pretty(&payload)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
    }

    #[tool(
        description = "Run Tier-1 static threat analysis (with defensive Security-category intent filtering) and SEP-2640 SHA-256 verification on a skill bundle."
    )]
    async fn audit_skill(
        &self,
        Parameters(params): Parameters<AuditSkillParams>,
    ) -> Result<CallToolResult, McpError> {
        let dir = PathBuf::from(&params.bundle_dir);
        let report = audit_skill_bundle(&dir, params.category_hint.as_deref())
            .map_err(|e| McpError::invalid_params(format!("audit_skill failed: {e}"), None))?;
        let text = serde_json::to_string_pretty(&report)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
    }

    #[tool(
        description = "Simulate Antigravity's 20,000-token customization budget and 24,000-byte preloaded SKILL.md truncation cap."
    )]
    async fn simulate_budget(
        &self,
        Parameters(params): Parameters<SimulateBudgetParams>,
    ) -> Result<CallToolResult, McpError> {
        let installed: Vec<SkillFootprint> = params.installed.into_iter().map(Into::into).collect();
        let candidates: Vec<SkillFootprint> =
            params.candidates.into_iter().map(Into::into).collect();
        let sim = simulate_antigravity_budget(&installed, &candidates);
        let text = serde_json::to_string_pretty(&sim)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
    }

    #[tool(
        description = "Eagerly persist UI state edits to SQLite inside $AG_DATA_DIR (Antigravity does not emit ui/resource-teardown)."
    )]
    async fn persist_ui_state(
        &self,
        Parameters(params): Parameters<PersistUiStateParams>,
    ) -> Result<CallToolResult, McpError> {
        let conn = self
            .catalog
            .lock()
            .map_err(|e| McpError::internal_error(format!("catalog lock poisoned: {e}"), None))?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        save_ui_state(&conn, &params.key, &params.value_json, now)
            .map_err(|e| McpError::internal_error(format!("persist_ui_state failed: {e}"), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(
            r#"{"ok":true}"#,
        )]))
    }
}

#[tool_handler]
impl ServerHandler for AgSuiteMcpServer {
    fn get_info(&self) -> ServerConfig {
        let capabilities = ServerCapabilities::builder()
            .enable_tools()
            .enable_resources()
            .enable_skills()
            .build();
        ServerConfig::new(capabilities)
            .with_server_info(Implementation::new("ag-suite", env!("CARGO_PKG_VERSION")))
            .with_instructions(
                "Antigravity Prompt Engineer & Coding Agent Skills Explorer MCP server. \
                 All tools return plain-text payloads on non-UI clients.",
            )
    }

    async fn initialize(
        &self,
        request: InitializeRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<InitializeResult, McpError> {
        let supports_ui = request
            .capabilities
            .extensions
            .as_ref()
            .is_some_and(|exts| exts.contains_key("io.modelcontextprotocol/ui"));
        if let Ok(mut guard) = self.client_supports_ui.lock() {
            *guard = supports_ui;
        }
        if context.peer.peer_info().is_none() {
            context.peer.set_peer_info(request);
        }
        Ok(self.get_info())
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        let prompt_res = Resource::new(PROMPT_ENGINEER_URI, "prompt-engineer")
            .with_description("Antigravity Prompt Engineer SKILL.md (SEP-2640)")
            .with_mime_type("text/markdown");
        let explorer_res = Resource::new(SKILLS_EXPLORER_URI, "skills-explorer")
            .with_description("Coding Agent Skills & Plugins Explorer SKILL.md (SEP-2640)")
            .with_mime_type("text/markdown");

        let mut resources = vec![prompt_res, explorer_res];

        // Expose ui:// MCP App resources only when client advertises io.modelcontextprotocol/ui.
        let ui_capable = self.client_supports_ui.lock().map(|g| *g).unwrap_or(false);
        if ui_capable {
            resources.push(
                Resource::new(PROMPT_CARD_UI_URI, "ag-suite-prompt-card")
                    .with_description("Interactive Prompt Forge MCP App (single-file HTML)")
                    .with_mime_type(MCP_APP_MIME),
            );
            resources.push(
                Resource::new(EXPLORER_PANEL_UI_URI, "ag-suite-explorer-panel")
                    .with_description("Interactive Skills & Plugins Explorer Aux Pane MCP App")
                    .with_mime_type(MCP_APP_MIME),
            );
        }

        Ok(ListResourcesResult::with_all_items(resources))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, McpError> {
        let (mime, text) = match request.uri.as_str() {
            PROMPT_ENGINEER_URI => ("text/markdown", PROMPT_ENGINEER_SKILL_MD.to_string()),
            SKILLS_EXPLORER_URI => ("text/markdown", SKILLS_EXPLORER_SKILL_MD.to_string()),
            PROMPT_CARD_UI_URI => (
                MCP_APP_MIME,
                load_mcp_ui_bundle("AG_PROMPT_CARD_HTML", "prompt-card.html")?,
            ),
            EXPLORER_PANEL_UI_URI => (
                MCP_APP_MIME,
                load_mcp_ui_bundle("AG_EXPLORER_PANEL_HTML", "explorer-panel.html")?,
            ),
            other => {
                return Err(McpError::resource_not_found(
                    format!("unknown resource URI: {other}"),
                    None,
                ));
            }
        };

        Ok(
            ReadResourceResult::new(vec![ResourceContents::TextResourceContents {
                uri: request.uri,
                mime_type: Some(mime.to_string()),
                text,
                meta: None,
            }])
            .into(),
        )
    }

    async fn list_skills(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListSkillsResult, McpError> {
        let prompt_skill = Skill::new(
            PROMPT_ENGINEER_URI,
            SkillFrontmatter::new(
                "prompt-engineer",
                "Compiles rough task goals into cache-friendly, harness-routed engineering prompts with AST context and token budgets.",
            ),
            SkillResources::Files(vec![SkillResource::from_bytes(
                PROMPT_ENGINEER_URI,
                PROMPT_ENGINEER_SKILL_MD.as_bytes(),
            )]),
        );
        let explorer_skill = Skill::new(
            SKILLS_EXPLORER_URI,
            SkillFrontmatter::new(
                "skills-explorer",
                "Searches and audits coding agent skills and MCP servers across 6 categories and simulates Antigravity's 20,000-token budget.",
            ),
            SkillResources::Files(vec![SkillResource::from_bytes(
                SKILLS_EXPLORER_URI,
                SKILLS_EXPLORER_SKILL_MD.as_bytes(),
            )]),
        );
        Ok(ListSkillsResult::with_all_items(vec![
            prompt_skill,
            explorer_skill,
        ]))
    }
}

fn load_mcp_ui_bundle(env_override: &str, filename: &str) -> Result<String, McpError> {
    if let Ok(path) = std::env::var(env_override) {
        if !path.trim().is_empty() {
            return std::fs::read_to_string(&path).map_err(|e| {
                McpError::internal_error(
                    format!("failed to read {env_override} ({path}): {e}"),
                    None,
                )
            });
        }
    }

    let candidates = [
        PathBuf::from("apps/mcp-ui/dist").join(filename),
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../apps/mcp-ui/dist")
            .join(filename),
    ];
    for candidate in &candidates {
        if candidate.is_file() {
            return std::fs::read_to_string(candidate).map_err(|e| {
                McpError::internal_error(
                    format!("failed to read UI bundle '{}': {e}", candidate.display()),
                    None,
                )
            });
        }
    }

    Err(McpError::resource_not_found(
        format!("MCP App bundle '{filename}' not built yet; run `npm --workspace=@ag-suite/mcp-ui run build`"),
        None,
    ))
}

fn parse_provider(raw: Option<&str>) -> TokenProvider {
    match raw.unwrap_or("gemini").to_ascii_lowercase().as_str() {
        "openai" | "gpt" => TokenProvider::OpenAi,
        "claude" | "anthropic" => TokenProvider::Claude,
        _ => TokenProvider::Gemini,
    }
}

pub fn run(args: McpArgs) -> ExitCode {
    let catalog_path = resolve_catalog_path(args.catalog.as_deref());
    let conn = match open_or_seed_catalog(&catalog_path) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("failed to open catalog '{}': {err}", catalog_path.display());
            return ExitCode::FAILURE;
        }
    };

    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(err) => {
            eprintln!("failed to initialize async runtime: {err}");
            return ExitCode::FAILURE;
        }
    };

    rt.block_on(async move {
        let server = AgSuiteMcpServer::new(conn);
        match server.serve(rmcp::transport::stdio()).await {
            Ok(running) => {
                if let Err(err) = running.waiting().await {
                    eprintln!("MCP server exited with error: {err}");
                    return ExitCode::FAILURE;
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("MCP server failed to start: {err}");
                ExitCode::FAILURE
            }
        }
    })
}
