use ag_prompt::{count_tokens_offline, TokenProvider};
use serde::{Deserialize, Serialize};

use crate::{ANTIGRAVITY_CUSTOMIZATION_TOKEN_CEILING, ANTIGRAVITY_SKILL_PRELOAD_BYTE_CAP};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillFootprint {
    pub name: String,
    pub skill_md_bytes: usize,
    pub skill_md_text: Option<String>,
    pub estimated_tokens: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetSimulation {
    pub installed_tokens: usize,
    pub candidate_tokens: usize,
    pub projected_total_tokens: usize,
    pub ceiling_tokens: usize,
    pub remaining_tokens: isize,
    pub eviction_risk: bool,
    pub truncated_skills: Vec<String>,
}

pub fn simulate_antigravity_budget(
    installed: &[SkillFootprint],
    candidates: &[SkillFootprint],
) -> BudgetSimulation {
    let installed_tokens: usize = installed.iter().map(resolve_tokens).sum();
    let candidate_tokens: usize = candidates.iter().map(resolve_tokens).sum();
    let projected_total_tokens = installed_tokens.saturating_add(candidate_tokens);
    let ceiling_tokens = ANTIGRAVITY_CUSTOMIZATION_TOKEN_CEILING;
    let remaining_tokens = ceiling_tokens as isize - projected_total_tokens as isize;
    let eviction_risk = projected_total_tokens > ceiling_tokens;

    let mut truncated_skills = Vec::new();
    for skill in installed.iter().chain(candidates.iter()) {
        let byte_size = skill
            .skill_md_text
            .as_ref()
            .map(|t| t.len())
            .unwrap_or(skill.skill_md_bytes);
        if byte_size > ANTIGRAVITY_SKILL_PRELOAD_BYTE_CAP {
            truncated_skills.push(skill.name.clone());
        }
    }

    BudgetSimulation {
        installed_tokens,
        candidate_tokens,
        projected_total_tokens,
        ceiling_tokens,
        remaining_tokens,
        eviction_risk,
        truncated_skills,
    }
}

fn resolve_tokens(fp: &SkillFootprint) -> usize {
    if let Some(est) = fp.estimated_tokens {
        return est;
    }
    if let Some(text) = &fp.skill_md_text {
        return count_tokens_offline(text, TokenProvider::Gemini).tokens;
    }
    fp.skill_md_bytes.div_ceil(4)
}
