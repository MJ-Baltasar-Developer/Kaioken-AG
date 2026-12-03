use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ag_ast::{redact_secrets, scan_workspace, skeletonize_file, WorkspaceSnapshot};
use regex::Regex;

use crate::router::{matched_installed_skill, module_key, select_harness_strategy};
use crate::tokens::count_tokens_offline;
use crate::{AgPromptError, CompileRequest, CompiledPrompt, HarnessStrategy, Result, TargetMode};

const MAX_RULE_PREVIEW_LINES: usize = 16;
const MAX_FALLBACK_FILE_CHARS: usize = 2_000;

pub fn compile_prompt(req: &CompileRequest) -> Result<CompiledPrompt> {
    if req.raw_goal.trim().is_empty() {
        return Err(AgPromptError::EmptyGoal);
    }

    // Stage 1: Workspace context intake (deterministic, offline).
    let snapshot = match &req.workspace_root {
        Some(root) if root.is_dir() => Some(scan_workspace(root)?),
        _ => None,
    };

    // Stage 2: Harness strategy routing.
    let strategy = select_harness_strategy(req);
    let matched_skill = matched_installed_skill(req);

    // Stage 3: Cache-prefix ordered assembly:
    //   Static Rules & Architecture -> Target References -> Constraints & Verification -> User Task Delta
    let static_rules_section = build_static_rules_section(req, snapshot.as_ref())?;
    let target_refs_section = build_target_references_section(req)?;
    let constraints_section =
        build_constraints_section(req, strategy, matched_skill.as_deref(), snapshot.as_ref());
    let delta_section = format!("## User Task Delta\n\n{}\n", req.raw_goal.trim());

    let raw_prefix =
        format!("{static_rules_section}\n{target_refs_section}\n{constraints_section}\n");
    let clean_prefix = strip_volatile_prefix_markers(&raw_prefix);
    let raw_full = format!("{clean_prefix}{delta_section}");

    // Mandatory secret redaction gate before any clipboard or external API output.
    let redaction = redact_secrets(&raw_full);
    let prompt_text = redaction.sanitized_text;

    let cache_prefix_valid = verify_cache_prefix(&prompt_text);

    // Stage 4: Offline multi-vendor token metering.
    let token_report = count_tokens_offline(&prompt_text, req.provider_hint);

    Ok(CompiledPrompt {
        prompt_text,
        strategy,
        token_report,
        cache_prefix_valid,
        redaction_count: redaction.redaction_count,
    })
}

fn build_static_rules_section(
    req: &CompileRequest,
    snapshot: Option<&WorkspaceSnapshot>,
) -> Result<String> {
    let mut out = String::from("## Static Rules & Architecture\n\n");
    out.push_str("- MUST preserve existing public contracts, verify with automated tests, and keep changes minimal and focused.\n");
    out.push_str("- NEVER leak secrets, credentials, or `.env` values; never skip failing-test verification.\n");

    if let Some(snap) = snapshot {
        if !snap.manifests.is_empty() {
            let manifests: Vec<String> = snap
                .manifests
                .iter()
                .map(|p| normalize_rel_path(p, req.workspace_root.as_deref()))
                .collect();
            out.push_str(&format!("- Detected manifests: {}\n", manifests.join(", ")));
        }
        if !snap.workspace_skills.is_empty() {
            out.push_str(&format!(
                "- Workspace skills detected: {}\n",
                snap.workspace_skills.len()
            ));
        }

        for ag_file in &snap.antigravity_files {
            let file_name = ag_file
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            if !matches!(file_name, "AGENTS.md" | "GEMINI.md") {
                continue;
            }
            let resolved = resolve_file_path(ag_file, req.workspace_root.as_deref());
            if let Ok(text) = fs::read_to_string(&resolved) {
                let rel = normalize_rel_path(ag_file, req.workspace_root.as_deref());
                let sanitized = strip_volatile_prefix_markers(&text);
                let excerpt: Vec<&str> = sanitized
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .take(MAX_RULE_PREVIEW_LINES)
                    .collect();
                if !excerpt.is_empty() {
                    out.push_str(&format!("\n### Rules from `{rel}`\n"));
                    for line in excerpt {
                        out.push_str(line);
                        out.push('\n');
                    }
                }
            }
        }
    }

    Ok(out)
}

fn build_target_references_section(req: &CompileRequest) -> Result<String> {
    let mut out = String::from("## Target References\n\n");

    if req.selected_files.is_empty() {
        out.push_str(
            "- No explicit target files selected; inspect workspace entrypoints on demand.\n",
        );
        return Ok(out);
    }

    match req.mode {
        TargetMode::AntigravityAgent => {
            for file in &req.selected_files {
                let rel = normalize_rel_path(file, req.workspace_root.as_deref());
                out.push_str(&format!("- @{rel}\n"));
            }
        }
        TargetMode::NoAgentDesktop => {
            for file in &req.selected_files {
                let resolved = resolve_file_path(file, req.workspace_root.as_deref());
                let rel = normalize_rel_path(file, req.workspace_root.as_deref());
                let source = fs::read_to_string(&resolved).map_err(|source| AgPromptError::Io {
                    path: resolved.clone(),
                    source,
                })?;

                match skeletonize_file(&resolved, &source) {
                    Ok(skel) => {
                        out.push_str(&format!(
                            "### `{rel}` (AST skeleton, {:.0}% smaller)\n```text\n{}\n```\n\n",
                            skel.reduction_ratio * 100.0,
                            skel.skeleton.trim_end()
                        ));
                    }
                    Err(_) => {
                        let clipped: String =
                            source.chars().take(MAX_FALLBACK_FILE_CHARS).collect();
                        out.push_str(&format!(
                            "### `{rel}` (excerpt)\n```text\n{}\n```\n\n",
                            clipped.trim_end()
                        ));
                    }
                }
            }
        }
    }

    Ok(out)
}

fn build_constraints_section(
    req: &CompileRequest,
    strategy: HarnessStrategy,
    matched_skill: Option<&str>,
    snapshot: Option<&WorkspaceSnapshot>,
) -> String {
    let verify_cmd = infer_verify_command(snapshot);
    let mut out = String::from("## Constraints & Verification\n\n");

    match strategy {
        HarnessStrategy::PlanGrillMe => {
            out.push_str("- Orchestration: Start with `/plan` and `/grill-me` to resolve ambiguities, blast radius, and rollback criteria before editing code.\n");
        }
        HarnessStrategy::Swarm => {
            out.push_str("- Orchestration: Launch `/swarm` with disjoint ownership slices and an independent `@verifier`:\n");
            let mut by_module: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for file in &req.selected_files {
                let rel = normalize_rel_path(file, req.workspace_root.as_deref());
                let key = module_key(Path::new(&rel)).unwrap_or_else(|| "core".to_string());
                by_module.entry(key).or_default().push(rel);
            }
            if by_module.is_empty() {
                out.push_str("  - `@worker-1`: own primary module slice.\n");
                out.push_str("  - `@worker-2`: own secondary module slice.\n");
            } else {
                for (i, (module, files)) in by_module.iter().enumerate() {
                    out.push_str(&format!(
                        "  - `@worker-{}` ({module}): {}\n",
                        i + 1,
                        files.join(", ")
                    ));
                }
            }
            out.push_str(
                "  - `@verifier`: run full test suite and inspect cross-slice integration.\n",
            );
        }
        HarnessStrategy::SingleAgent => {
            out.push_str("- Orchestration: Execute as a single focused agent pass over the referenced `@file` targets.\n");
        }
        HarnessStrategy::CompactHandoff => {
            out.push_str("- Orchestration: Run `/compact` and emit a structured `/handoff` checkpoint capturing completed work, modified files, test state, and next steps.\n");
        }
        HarnessStrategy::SkillWorkflow => {
            let skill_name = matched_skill.unwrap_or("installed-skill");
            out.push_str(&format!(
                "- Orchestration: Activate and follow the installed `{skill_name}` skill workflow verbatim.\n"
            ));
        }
    }

    out.push_str(
        "- MUST write or update a failing regression test before changing production code.\n",
    );
    out.push_str("- NEVER claim completion without running the verification command and reporting actual exit status.\n");
    out.push_str(&format!("- Verification command: `{verify_cmd}`\n"));
    out
}

fn infer_verify_command(snapshot: Option<&WorkspaceSnapshot>) -> &'static str {
    let Some(snap) = snapshot else {
        return "cargo test --workspace";
    };

    let has_cargo = snap
        .manifests
        .iter()
        .any(|p| p.file_name().and_then(|n| n.to_str()) == Some("Cargo.toml"));
    let has_pkg = snap
        .manifests
        .iter()
        .any(|p| p.file_name().and_then(|n| n.to_str()) == Some("package.json"));
    let has_py = snap
        .manifests
        .iter()
        .any(|p| p.file_name().and_then(|n| n.to_str()) == Some("pyproject.toml"));

    match (has_cargo, has_pkg, has_py) {
        (true, true, _) => "cargo test --workspace && pnpm test",
        (true, false, _) => "cargo test --workspace",
        (false, true, _) => "pnpm test",
        (false, false, true) => "pytest",
        (false, false, false) => "run the project test suite",
    }
}

fn resolve_file_path(file: &Path, workspace_root: Option<&Path>) -> PathBuf {
    if file.is_absolute() {
        file.to_path_buf()
    } else if let Some(root) = workspace_root {
        root.join(file)
    } else {
        file.to_path_buf()
    }
}

fn normalize_rel_path(path: &Path, workspace_root: Option<&Path>) -> String {
    let rel = workspace_root
        .and_then(|root| path.strip_prefix(root).ok())
        .unwrap_or(path);
    rel.to_string_lossy()
        .replace('\\', "/")
        .trim_start_matches("./")
        .to_string()
}

pub(crate) fn strip_volatile_prefix_markers(input: &str) -> String {
    let mut kept_lines = Vec::new();
    for line in input.lines() {
        let lower = line.trim().to_ascii_lowercase();
        if lower.starts_with("timestamp:")
            || lower.starts_with("current time:")
            || lower.starts_with("session id:")
            || lower.starts_with("session_id:")
            || lower.starts_with("request id:")
        {
            continue;
        }
        let cleaned = iso_timestamp_regex().replace_all(line, "[STATIC_DATE]");
        let cleaned = session_id_regex().replace_all(&cleaned, "[STATIC_SESSION]");
        kept_lines.push(cleaned.into_owned());
    }
    let mut result = kept_lines.join("\n");
    if input.ends_with('\n') {
        result.push('\n');
    }
    result
}

fn verify_cache_prefix(prompt: &str) -> bool {
    let Some(idx_rules) = prompt.find("## Static Rules & Architecture") else {
        return false;
    };
    let Some(idx_refs) = prompt.find("## Target References") else {
        return false;
    };
    let Some(idx_constraints) = prompt.find("## Constraints & Verification") else {
        return false;
    };
    let Some(idx_delta) = prompt.find("## User Task Delta") else {
        return false;
    };

    if !(idx_rules < idx_refs && idx_refs < idx_constraints && idx_constraints < idx_delta) {
        return false;
    }

    let prefix = &prompt[..idx_delta];
    !iso_timestamp_regex().is_match(prefix) && !session_id_regex().is_match(prefix)
}

fn iso_timestamp_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2})\b")
            .expect("valid iso_timestamp_regex")
    })
}

fn session_id_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:sess|session|req|trace)_[a-z0-9_-]{6,}\b")
            .expect("valid session_id_regex")
    })
}
