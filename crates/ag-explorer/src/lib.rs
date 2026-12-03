use std::path::PathBuf;

use ag_security::Verdict;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod budget;
pub mod classifier;
pub mod db;
pub mod installer;
pub mod search;

pub const EMBEDDING_DIM: usize = 384;
pub const ANTIGRAVITY_CUSTOMIZATION_TOKEN_CEILING: usize = 20_000;
pub const ANTIGRAVITY_SKILL_PRELOAD_BYTE_CAP: usize = 24_000;

pub use budget::{simulate_antigravity_budget, BudgetSimulation, SkillFootprint};
pub use classifier::classify_skill;
pub use db::{
    init_catalog_schema, load_ui_state, open_catalog_db, open_in_memory_catalog,
    register_sqlite_vec, save_ui_state, upsert_skill,
};
pub use installer::{generate_install_commands, InstallCommands};
pub use rusqlite::Connection;
#[cfg(feature = "onnx-embed")]
pub use search::FastEmbedder;
pub use search::{
    hybrid_search, sanitize_fts5_query, DeterministicEmbedder, Embedder, RankedSkill, SearchQuery,
};

pub type Result<T> = std::result::Result<T, AgExplorerError>;

#[derive(Debug, Error)]
pub enum AgExplorerError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("embedding error: {0}")]
    Embedding(String),
    #[error("I/O error for '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SkillCategory {
    Frontend,
    Backend,
    Security,
    Documentation,
    FullStack,
    Research,
}

impl SkillCategory {
    pub const ALL: [SkillCategory; 6] = [
        SkillCategory::Frontend,
        SkillCategory::Backend,
        SkillCategory::Security,
        SkillCategory::Documentation,
        SkillCategory::FullStack,
        SkillCategory::Research,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            SkillCategory::Frontend => "Frontend",
            SkillCategory::Backend => "Backend",
            SkillCategory::Security => "Security",
            SkillCategory::Documentation => "Documentation",
            SkillCategory::FullStack => "FullStack",
            SkillCategory::Research => "Research",
        }
    }

    pub fn parse_label(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "frontend" => Some(Self::Frontend),
            "backend" => Some(Self::Backend),
            "security" => Some(Self::Security),
            "documentation" | "docs" => Some(Self::Documentation),
            "fullstack" | "full-stack" | "full_stack" => Some(Self::FullStack),
            "research" => Some(Self::Research),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrustTier {
    UnverifiedCommunity,
    AuditedCommunity,
    OfficialVendor,
}

impl TrustTier {
    pub fn as_str(self) -> &'static str {
        match self {
            TrustTier::OfficialVendor => "official_vendor",
            TrustTier::AuditedCommunity => "audited_community",
            TrustTier::UnverifiedCommunity => "unverified_community",
        }
    }

    pub fn parse_label(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "official_vendor" | "official" => Self::OfficialVendor,
            "audited_community" | "audited" => Self::AuditedCommunity,
            _ => Self::UnverifiedCommunity,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexedSkill {
    pub id: String,
    pub name: String,
    pub description: String,
    pub source_repo: String,
    pub source_url: String,
    pub primary_category: SkillCategory,
    pub secondary_categories: Vec<SkillCategory>,
    pub topics: Vec<String>,
    pub trust_tier: TrustTier,
    pub verdict: Verdict,
    pub updated_epoch_secs: i64,
    pub stars: u64,
    pub skill_md_bytes: usize,
    pub estimated_tokens: usize,
}
