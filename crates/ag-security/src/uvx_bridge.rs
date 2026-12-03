use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::{AgSecurityError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier2Scanner {
    NvidiaSkillSpector,
    SnykAgentScan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tier2Report {
    pub scanner: Tier2Scanner,
    pub command: Vec<String>,
    pub available: bool,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

pub fn build_uvx_command(bundle_dir: &Path, tool: Tier2Scanner) -> Vec<String> {
    let target = bundle_dir.to_string_lossy().into_owned();
    match tool {
        Tier2Scanner::NvidiaSkillSpector => {
            vec!["uvx".into(), "skillspector".into(), "scan".into(), target]
        }
        Tier2Scanner::SnykAgentScan => vec![
            "uvx".into(),
            "mcp-scan@latest".into(),
            "--skills".into(),
            target,
        ],
    }
}

pub fn run_tier2_uvx_scan(bundle_dir: &Path, tool: Tier2Scanner) -> Result<Tier2Report> {
    if !bundle_dir.is_dir() {
        return Err(AgSecurityError::InvalidBundleDir(bundle_dir.to_path_buf()));
    }

    let command = build_uvx_command(bundle_dir, tool);
    let output = Command::new(&command[0]).args(&command[1..]).output();

    match output {
        Ok(out) => Ok(Tier2Report {
            scanner: tool,
            command,
            available: true,
            exit_code: out.status.code(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(Tier2Report {
            scanner: tool,
            command,
            available: false,
            exit_code: None,
            stdout: String::new(),
            stderr: "optional `uvx` binary not found on PATH; Tier-2 scan skipped".to_string(),
        }),
        Err(source) => Err(AgSecurityError::Io {
            path: bundle_dir.to_path_buf(),
            source,
        }),
    }
}
