use std::path::PathBuf;

use thiserror::Error;

pub mod snapshot;
pub mod sources;

pub type Result<T> = std::result::Result<T, IndexerError>;

#[derive(Debug, Error)]
pub enum IndexerError {
    #[error("I/O error for '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("HTTP fetch error ({status:?}): {message}")]
    Http {
        status: Option<u16>,
        message: String,
    },
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("explorer error: {0}")]
    Explorer(#[from] ag_explorer::AgExplorerError),
    #[error("security audit error: {0}")]
    Security(#[from] ag_security::AgSecurityError),
    #[error("refusing to publish empty catalog snapshot")]
    EmptyCatalog,
}
