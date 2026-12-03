use ag_explorer::{classify_skill, IndexedSkill, TrustTier, EMBEDDING_DIM};
use ag_prompt::{count_tokens_offline, TokenProvider};
use ag_security::Verdict;
use serde_json::Value;

use crate::sources::github::{curated_seed_skills, ingest_github_topics};
use crate::sources::{HttpFetcher, SourceIngestionResult};

const MAX_LEADERBOARD_PAGES: usize = 5;

pub fn ingest_skills_sh_with_fallback(
    fetcher: &dyn HttpFetcher,
    skills_sh_base: &str,
    github_api_base: &str,
    previous_verified: &[IndexedSkill],
) -> SourceIngestionResult {
    let base = skills_sh_base.trim_end_matches('/');
    let mut collected = Vec::new();

    for page in 1..=MAX_LEADERBOARD_PAGES {
        let url = format!("{base}/api/skills?page={page}");
        let resp = match fetcher.get(&url) {
            Ok(r) => r,
            Err(err) => {
                return degrade_to_github(
                    fetcher,
                    github_api_base,
                    previous_verified,
                    format!("skills.sh request failed ({err}); degraded to GitHub topic indexing"),
                );
            }
        };

        if resp.status == 429 || resp.status == 404 || resp.status >= 500 {
            return degrade_to_github(
                fetcher,
                github_api_base,
                previous_verified,
                format!(
                    "skills.sh returned HTTP {}; degraded to GitHub topic indexing",
                    resp.status
                ),
            );
        }

        if resp.status != 200 {
            return degrade_to_github(
                fetcher,
                github_api_base,
                previous_verified,
                format!(
                    "skills.sh returned unexpected HTTP {}; degraded to GitHub topic indexing",
                    resp.status
                ),
            );
        }

        let parsed: Value = match serde_json::from_str(&resp.body) {
            Ok(v) => v,
            Err(err) => {
                return degrade_to_github(
                    fetcher,
                    github_api_base,
                    previous_verified,
                    format!(
                        "skills.sh returned non-JSON payload ({err}); degraded to GitHub topic indexing"
                    ),
                );
            }
        };

        let Some(items) = parsed
            .get("skills")
            .or_else(|| parsed.get("items"))
            .and_then(Value::as_array)
        else {
            return degrade_to_github(
                fetcher,
                github_api_base,
                previous_verified,
                "skills.sh response schema changed; degraded to GitHub topic indexing".to_string(),
            );
        };

        if items.is_empty() {
            break;
        }

        for item in items {
            if let Some(skill) = parse_skills_sh_item(item) {
                collected.push(skill);
            }
        }

        let has_next = parsed
            .get("hasMore")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if !has_next {
            break;
        }
    }

    if collected.is_empty() {
        return degrade_to_github(
            fetcher,
            github_api_base,
            previous_verified,
            "skills.sh returned 0 skills; degraded to GitHub topic indexing".to_string(),
        );
    }

    SourceIngestionResult {
        skills: collected,
        used_fallback: false,
        warning: None,
    }
}

fn degrade_to_github(
    fetcher: &dyn HttpFetcher,
    github_api_base: &str,
    previous_verified: &[IndexedSkill],
    warning: String,
) -> SourceIngestionResult {
    let mut fallback_skills = ingest_github_topics(fetcher, github_api_base);
    if fallback_skills.is_empty() {
        if !previous_verified.is_empty() {
            fallback_skills = previous_verified.to_vec();
        } else {
            fallback_skills = curated_seed_skills();
        }
    }
    SourceIngestionResult {
        skills: fallback_skills,
        used_fallback: true,
        warning: Some(warning),
    }
}

fn parse_skills_sh_item(item: &Value) -> Option<IndexedSkill> {
    let name = item.get("name")?.as_str()?.trim();
    if name.is_empty() {
        return None;
    }
    let repo = item
        .get("repo")
        .or_else(|| item.get("source_repo"))
        .and_then(Value::as_str)
        .unwrap_or(name)
        .trim();
    let description = item
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("Skill indexed from skills.sh")
        .trim()
        .to_string();
    let stars = item.get("stars").and_then(Value::as_u64).unwrap_or(0);
    let topics: Vec<String> = item
        .get("topics")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default();

    let zero = [0.0_f32; EMBEDDING_DIM];
    let (primary_category, secondary_categories) =
        classify_skill(name, &description, &topics, &zero);
    let estimated_tokens = count_tokens_offline(&description, TokenProvider::Gemini)
        .tokens
        .max(100);

    Some(IndexedSkill {
        id: format!("skills.sh/{repo}/{name}"),
        name: name.to_string(),
        description: description.clone(),
        source_repo: repo.to_string(),
        source_url: format!("https://github.com/{repo}"),
        primary_category,
        secondary_categories,
        topics,
        trust_tier: TrustTier::UnverifiedCommunity,
        verdict: Verdict::Clean,
        updated_epoch_secs: current_epoch_secs(),
        stars,
        skill_md_bytes: description.len(),
        estimated_tokens,
    })
}

fn current_epoch_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1_760_000_000)
}
