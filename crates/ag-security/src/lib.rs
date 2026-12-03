use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod intent_filter;
pub mod rules;
pub mod sep2640;
pub mod uvx_bridge;

pub use sep2640::verify_sep2640_limits_and_digests;
pub use uvx_bridge::{build_uvx_command, run_tier2_uvx_scan, Tier2Report, Tier2Scanner};

pub const MAX_BUNDLE_FILES: usize = 512;
pub const MAX_BUNDLE_BYTES: u64 = 16 * 1024 * 1024;

pub type Result<T> = std::result::Result<T, AgSecurityError>;

#[derive(Debug, Error)]
pub enum AgSecurityError {
    #[error("I/O error for '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("bundle root '{0}' does not exist or is not a directory")]
    InvalidBundleDir(PathBuf),
    #[error("SEP-2640 file limit exceeded: found {count} files (max {max})")]
    TooManyFiles { count: usize, max: usize },
    #[error("SEP-2640 size limit exceeded: {bytes} bytes (max {max} bytes)")]
    BundleTooLarge { bytes: u64, max: u64 },
    #[error("symlink '{0}' escapes bundle root or is not permitted")]
    InvalidSymlink(PathBuf),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Clean,
    Caution,
    Flagged,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditFinding {
    pub rule_id: String,
    pub severity: Verdict,
    pub file: PathBuf,
    pub line: usize,
    pub detail: String,
    pub suppressed_defensive: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sep2640Manifest {
    pub file_count: usize,
    pub total_bytes: u64,
    pub file_digests: BTreeMap<String, String>,
    pub bundle_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditReport {
    pub verdict: Verdict,
    pub findings: Vec<AuditFinding>,
    pub manifest: Sep2640Manifest,
}

pub fn audit_skill_bundle(bundle_dir: &Path, category_hint: Option<&str>) -> Result<AuditReport> {
    let (manifest, entries) = sep2640::inspect_bundle(bundle_dir)?;

    let mut skill_md_content = None;
    let mut loaded_texts = Vec::with_capacity(entries.len());

    for entry in entries {
        let bytes = fs::read(&entry.absolute_path).map_err(|source| AgSecurityError::Io {
            path: entry.absolute_path.clone(),
            source,
        })?;
        // Skip binary files containing NUL bytes; scan valid UTF-8 / lossy text files.
        if bytes.contains(&0) {
            continue;
        }
        let text = String::from_utf8_lossy(&bytes).into_owned();
        if entry.normalized_path.eq_ignore_ascii_case("SKILL.md") {
            skill_md_content = Some(text.clone());
        }
        loaded_texts.push((entry, text));
    }

    let is_defensive =
        intent_filter::is_defensive_security_bundle(category_hint, skill_md_content.as_deref());

    let mut raw_findings = Vec::new();
    for (entry, text) in &loaded_texts {
        raw_findings.extend(rules::scan_file_content(
            &entry.relative_path,
            &entry.normalized_path,
            text,
        ));
    }

    let findings = intent_filter::apply_intent_filter(raw_findings, is_defensive);
    let verdict = findings
        .iter()
        .map(|f| f.severity)
        .max()
        .unwrap_or(Verdict::Clean);

    Ok(AuditReport {
        verdict,
        findings,
        manifest,
    })
}
