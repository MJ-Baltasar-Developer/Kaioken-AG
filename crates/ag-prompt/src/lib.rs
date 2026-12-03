use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod compiler;
pub mod refiner;
pub mod router;
pub mod tokens;

pub use compiler::compile_prompt;
pub use refiner::{refine_with_byok, ByokConfig, ByokProvider};
pub use router::select_harness_strategy;
pub use tokens::{
    count_tokens_exact, count_tokens_offline, ExactCountProvider, TokenProvider, TokenReport,
    VendorCacheWindow,
};

pub type Result<T> = std::result::Result<T, AgPromptError>;

#[derive(Debug, Error)]
pub enum AgPromptError {
    #[error("prompt goal must not be empty")]
    EmptyGoal,
    #[error("I/O error for '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("AST error: {0}")]
    Ast(#[from] ag_ast::AgAstError),
    #[error("HTTP token-count error: {0}")]
    Http(String),
    #[error("BYOK refinement error: {0}")]
    Refinement(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetMode {
    AntigravityAgent,
    NoAgentDesktop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HarnessStrategy {
    PlanGrillMe,
    Swarm,
    SingleAgent,
    CompactHandoff,
    SkillWorkflow,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompileRequest {
    pub raw_goal: String,
    pub workspace_root: Option<PathBuf>,
    pub selected_files: Vec<PathBuf>,
    pub mode: TargetMode,
    pub installed_skills: Vec<String>,
    pub provider_hint: TokenProvider,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompiledPrompt {
    pub prompt_text: String,
    pub strategy: HarnessStrategy,
    pub token_report: TokenReport,
    pub cache_prefix_valid: bool,
    pub redaction_count: usize,
}
