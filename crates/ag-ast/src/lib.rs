use std::path::PathBuf;
use thiserror::Error;

pub mod scanner;
pub mod secrets;
pub mod skeleton;

pub use scanner::{scan_workspace, scan_workspace_with_home, WorkspaceSnapshot};
pub use secrets::{
    redact_secrets, shannon_entropy, RedactionKind, RedactionMatch, RedactionReport,
    DEFAULT_ENTROPY_THRESHOLD, REDACTED_PLACEHOLDER,
};
pub use skeleton::{detect_language, skeletonize_file, LanguageKind, SkeletonResult};

pub type Result<T> = std::result::Result<T, AgAstError>;

#[derive(Debug, Error)]
pub enum AgAstError {
    #[error("I/O error for '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("workspace traversal failed: {0}")]
    Walk(String),
    #[error("unsupported file extension '{extension}' for '{path}'")]
    UnsupportedLanguage { extension: String, path: PathBuf },
    #[error("failed to parse '{path}' as {language}")]
    ParseFailed { language: String, path: PathBuf },
}
