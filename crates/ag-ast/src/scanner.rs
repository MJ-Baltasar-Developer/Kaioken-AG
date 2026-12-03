use std::path::{Path, PathBuf};

use ignore::WalkBuilder;
use serde::{Deserialize, Serialize};

use crate::{AgAstError, Result};

/// Summary of workspace source files, Antigravity configuration/skills, and manifests.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceSnapshot {
    pub root: PathBuf,
    /// Relative paths (from `root`) of `.gitignore`-filtered workspace files.
    pub files: Vec<PathBuf>,
    /// Relative paths (from `root`) of skill files under `.agents/skills/`.
    pub workspace_skills: Vec<PathBuf>,
    /// Absolute paths of global skill files under `~/.gemini/config/skills/`.
    pub global_skills: Vec<PathBuf>,
    /// Relative paths (from `root`) of `GEMINI.md`, `AGENTS.md`, and `mcp_config.json`.
    pub antigravity_files: Vec<PathBuf>,
    /// Relative paths (from `root`) of `package.json`, `Cargo.toml`, and `pyproject.toml`.
    pub manifests: Vec<PathBuf>,
}

/// Scans `root` for `.gitignore`-filtered files, Antigravity files/skills, and dependency manifests.
pub fn scan_workspace(root: &Path) -> Result<WorkspaceSnapshot> {
    let home_dir = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    scan_workspace_with_home(root, home_dir.as_deref())
}

/// Scans `root` using an explicit `home_dir` override for discovering `~/.gemini/config/skills/`.
pub fn scan_workspace_with_home(root: &Path, home_dir: Option<&Path>) -> Result<WorkspaceSnapshot> {
    if !root.exists() {
        return Err(AgAstError::Io {
            path: root.to_path_buf(),
            source: std::io::Error::new(std::io::ErrorKind::NotFound, "workspace root not found"),
        });
    }
    if !root.is_dir() {
        return Err(AgAstError::Io {
            path: root.to_path_buf(),
            source: std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "workspace root is not a directory",
            ),
        });
    }

    let mut files = Vec::new();
    let mut workspace_skills = Vec::new();
    let mut global_skills = Vec::new();
    let mut antigravity_files = Vec::new();
    let mut manifests = Vec::new();

    // Walk normal (non-hidden) files while respecting `.gitignore` even outside a `.git` repo.
    let walker = WalkBuilder::new(root)
        .require_git(false)
        .git_ignore(true)
        .git_exclude(true)
        .git_global(false)
        .hidden(true)
        .build();

    for result in walker {
        let entry = result.map_err(|err| AgAstError::Walk(err.to_string()))?;
        if !entry.file_type().is_some_and(|ft| ft.is_file()) {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(root)
            .unwrap_or(entry.path())
            .to_path_buf();

        if let Some(name) = rel.file_name().and_then(|n| n.to_str()) {
            if is_antigravity_file(name) {
                antigravity_files.push(rel.clone());
            }
            if is_manifest_file(name) {
                manifests.push(rel.clone());
            }
        }

        files.push(rel);
    }

    // Explicitly inspect `.agents/skills/` since `.agents` is a hidden directory.
    let agents_skills_dir = root.join(".agents").join("skills");
    if agents_skills_dir.is_dir() {
        walk_hidden_dir(&agents_skills_dir, |path| {
            let rel = path.strip_prefix(root).unwrap_or(path).to_path_buf();
            workspace_skills.push(rel);
        })?;
    }

    // Explicitly inspect `.gemini/` inside the workspace for `GEMINI.md`, `AGENTS.md`, or `mcp_config.json`.
    let dot_gemini_dir = root.join(".gemini");
    if dot_gemini_dir.is_dir() {
        walk_hidden_dir(&dot_gemini_dir, |path| {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if is_antigravity_file(name) {
                    let rel = path.strip_prefix(root).unwrap_or(path).to_path_buf();
                    antigravity_files.push(rel);
                }
            }
        })?;
    }

    // Inspect global Antigravity skills directory `~/.gemini/config/skills/`.
    if let Some(home) = home_dir {
        let global_skills_dir = home.join(".gemini").join("config").join("skills");
        if global_skills_dir.is_dir() {
            walk_hidden_dir(&global_skills_dir, |path| {
                global_skills.push(path.to_path_buf());
            })?;
        }
    }

    files.sort();
    files.dedup();
    workspace_skills.sort();
    workspace_skills.dedup();
    global_skills.sort();
    global_skills.dedup();
    antigravity_files.sort();
    antigravity_files.dedup();
    manifests.sort();
    manifests.dedup();

    Ok(WorkspaceSnapshot {
        root: root.to_path_buf(),
        files,
        workspace_skills,
        global_skills,
        antigravity_files,
        manifests,
    })
}

fn walk_hidden_dir(dir: &Path, mut on_file: impl FnMut(&Path)) -> Result<()> {
    let walker = WalkBuilder::new(dir)
        .require_git(false)
        .git_ignore(true)
        .git_exclude(true)
        .git_global(false)
        .hidden(false)
        .filter_entry(|entry| entry.file_name() != ".git")
        .build();

    for result in walker {
        let entry = result.map_err(|err| AgAstError::Walk(err.to_string()))?;
        if entry.file_type().is_some_and(|ft| ft.is_file()) {
            on_file(entry.path());
        }
    }
    Ok(())
}

fn is_antigravity_file(name: &str) -> bool {
    matches!(name, "GEMINI.md" | "AGENTS.md" | "mcp_config.json")
}

fn is_manifest_file(name: &str) -> bool {
    matches!(name, "package.json" | "Cargo.toml" | "pyproject.toml")
}
