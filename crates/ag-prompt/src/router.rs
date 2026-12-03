use std::collections::BTreeSet;
use std::path::Path;

use crate::{CompileRequest, HarnessStrategy};

pub fn select_harness_strategy(req: &CompileRequest) -> HarnessStrategy {
    let lower = req.raw_goal.to_ascii_lowercase();

    // 1. Long thread / context-window rollover -> CompactHandoff
    if matches_any(
        &lower,
        &[
            "/compact",
            "/handoff",
            "handoff",
            "context window",
            "context limit",
            "thread is getting",
            "long thread",
            "compact and",
            "rollover",
            "summarize this session",
        ],
    ) {
        return HarnessStrategy::CompactHandoff;
    }

    // 2. Explicit match against an installed domain skill -> SkillWorkflow
    if matched_installed_skill(req).is_some() {
        return HarnessStrategy::SkillWorkflow;
    }

    // 3. Underspecified / risky architectural work -> PlanGrillMe
    if matches_any(
        &lower,
        &[
            "ambiguous",
            "underspecified",
            "risky",
            "redesign",
            "migration architecture",
            "architecture",
            "greenfield",
            "design doc",
            "not sure how",
            "unclear requirements",
        ],
    ) {
        return HarnessStrategy::PlanGrillMe;
    }

    // 4. Broad multi-module / parallel work -> Swarm
    let distinct_modules = count_distinct_modules(&req.selected_files);
    if distinct_modules >= 3
        || matches_any(
            &lower,
            &[
                "/swarm",
                "in parallel",
                "across all modules",
                "multi-module",
                "multiple modules",
                "frontend, backend",
                "disjoint",
            ],
        )
    {
        return HarnessStrategy::Swarm;
    }

    // 5. Targeted bug fix / focused change -> SingleAgent
    HarnessStrategy::SingleAgent
}

pub(crate) fn matched_installed_skill(req: &CompileRequest) -> Option<String> {
    let lower_goal = req.raw_goal.to_ascii_lowercase();
    for skill in &req.installed_skills {
        let trimmed = skill.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower_skill = trimmed.to_ascii_lowercase();
        if lower_goal.contains(&lower_skill) {
            return Some(trimmed.to_string());
        }
        let spaced = lower_skill.replace(['-', '_'], " ");
        if spaced.len() >= 6 && lower_goal.contains(&spaced) {
            return Some(trimmed.to_string());
        }
    }
    None
}

fn matches_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| haystack.contains(n))
}

fn count_distinct_modules(files: &[std::path::PathBuf]) -> usize {
    let mut modules = BTreeSet::new();
    for path in files {
        if let Some(key) = module_key(path) {
            modules.insert(key);
        }
    }
    modules.len()
}

pub(crate) fn module_key(path: &Path) -> Option<String> {
    let normalized = path.to_string_lossy().replace('\\', "/");
    let parts: Vec<&str> = normalized
        .split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .collect();
    match parts.as_slice() {
        [] => None,
        [only] => Some((*only).to_string()),
        [first, second, ..] if matches!(*first, "crates" | "packages" | "apps" | "services") => {
            Some(format!("{first}/{second}"))
        }
        [first, ..] => Some((*first).to_string()),
    }
}
