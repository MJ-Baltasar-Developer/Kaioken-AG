use std::path::Path;

use ag_explorer::{classify_skill, IndexedSkill, SkillCategory, TrustTier, EMBEDDING_DIM};
use ag_prompt::{count_tokens_offline, TokenProvider};
use ag_security::{audit_skill_bundle, Verdict};
use serde_json::Value;

use crate::sources::HttpFetcher;

const VERIFIED_ORGS: &[&str] = &[
    "vercel-labs",
    "supabase",
    "cloudflare",
    "trailofbits",
    "mintlify",
    "anthropics",
    "google",
    "google-gemini",
    "firebase",
    "flutter",
    "modelcontextprotocol",
];

struct SeedSpec {
    repo: &'static str,
    name: &'static str,
    desc: &'static str,
    topics: &'static [&'static str],
    cat: SkillCategory,
    tier: TrustTier,
    stars: u64,
}

pub fn curated_seed_skills() -> Vec<IndexedSkill> {
    let seeds = [
        SeedSpec {
            repo: "vercel-labs/agent-skills",
            name: "vercel-agent-skills",
            desc: "Official React, Next.js, and frontend UI engineering skills from Vercel Labs",
            topics: &["frontend", "react", "nextjs", "ui"],
            cat: SkillCategory::Frontend,
            tier: TrustTier::OfficialVendor,
            stars: 8_500,
        },
        SeedSpec {
            repo: "supabase/agent-skills",
            name: "supabase-agent-skills",
            desc: "Official PostgreSQL, Row Level Security, and backend database skills from Supabase",
            topics: &["backend", "postgres", "postgresql", "supabase", "sql"],
            cat: SkillCategory::Backend,
            tier: TrustTier::OfficialVendor,
            stars: 6_200,
        },
        SeedSpec {
            repo: "cloudflare/skills",
            name: "cloudflare-workers-skills",
            desc: "Official Cloudflare Workers, D1, KV, and edge backend deployment skills",
            topics: &["backend", "cloudflare", "workers", "api"],
            cat: SkillCategory::Backend,
            tier: TrustTier::OfficialVendor,
            stars: 5_400,
        },
        SeedSpec {
            repo: "trailofbits/skills",
            name: "trailofbits-security-skills",
            desc: "Official Trail of Bits defensive security audit, threat modeling, and OWASP vulnerability review skills",
            topics: &["security", "owasp", "audit", "appsec"],
            cat: SkillCategory::Security,
            tier: TrustTier::OfficialVendor,
            stars: 7_100,
        },
        SeedSpec {
            repo: "mintlify/docs",
            name: "mintlify-docs-skills",
            desc: "Official Mintlify technical documentation, OpenAPI reference, and developer guide skills",
            topics: &["documentation", "docs", "openapi", "mintlify"],
            cat: SkillCategory::Documentation,
            tier: TrustTier::OfficialVendor,
            stars: 4_300,
        },
        SeedSpec {
            repo: "sickn33/agentic-awesome-skills",
            name: "agentic-awesome-skills",
            desc: "Curated full-stack coding agent skill collection spanning web apps, APIs, and DevOps",
            topics: &["fullstack", "nextjs", "react", "backend"],
            cat: SkillCategory::FullStack,
            tier: TrustTier::AuditedCommunity,
            stars: 3_900,
        },
        SeedSpec {
            repo: "K-Dense-AI/claude-scientific-skills",
            name: "claude-scientific-skills",
            desc: "Scientific literature synthesis, benchmark evaluation, and academic research workflow skills",
            topics: &["research", "scientific", "literature", "papers"],
            cat: SkillCategory::Research,
            tier: TrustTier::AuditedCommunity,
            stars: 4_800,
        },
        SeedSpec {
            repo: "anthropics/skills",
            name: "anthropics-skills",
            desc: "Official Anthropic reference skills for full-stack software development, documentation, and MCP builders",
            topics: &["fullstack", "mcp", "official", "agent-skills"],
            cat: SkillCategory::FullStack,
            tier: TrustTier::OfficialVendor,
            stars: 15_000,
        },
    ];

    let now = current_epoch_secs();
    seeds
        .into_iter()
        .map(|seed| {
            let topic_vec: Vec<String> = seed.topics.iter().map(|t| (*t).to_string()).collect();
            let zero = [0.0_f32; EMBEDDING_DIM];
            let (_, secondary) = classify_skill(seed.name, seed.desc, &topic_vec, &zero);
            let est_tokens = count_tokens_offline(seed.desc, TokenProvider::Gemini)
                .tokens
                .max(120);
            IndexedSkill {
                id: format!("github/{}", seed.repo),
                name: seed.name.to_string(),
                description: seed.desc.to_string(),
                source_repo: seed.repo.to_string(),
                source_url: format!("https://github.com/{}", seed.repo),
                primary_category: seed.cat,
                secondary_categories: secondary,
                topics: topic_vec,
                trust_tier: seed.tier,
                verdict: Verdict::Clean,
                updated_epoch_secs: now,
                stars: seed.stars,
                skill_md_bytes: 3_600,
                estimated_tokens: est_tokens,
            }
        })
        .collect()
}

pub fn ingest_github_topics(fetcher: &dyn HttpFetcher, api_base: &str) -> Vec<IndexedSkill> {
    let base = api_base.trim_end_matches('/');
    let url = format!(
        "{base}/search/repositories?q=topic:agent-skills+OR+topic:antigravity-skill&sort=stars&per_page=50"
    );

    let Ok(resp) = fetcher.get(&url) else {
        return Vec::new();
    };
    if resp.status != 200 {
        return Vec::new();
    }

    let Ok(parsed) = serde_json::from_str::<Value>(&resp.body) else {
        return Vec::new();
    };
    let Some(items) = parsed.get("items").and_then(Value::as_array) else {
        return Vec::new();
    };

    let now = current_epoch_secs();
    let zero = [0.0_f32; EMBEDDING_DIM];
    let mut out = Vec::new();

    for item in items {
        let Some(full_name) = item.get("full_name").and_then(Value::as_str) else {
            continue;
        };
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or(full_name)
            .to_string();
        let description = item
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("Coding agent skill repository")
            .to_string();
        let html_url = item
            .get("html_url")
            .and_then(Value::as_str)
            .map(ToString::to_string)
            .unwrap_or_else(|| format!("https://github.com/{full_name}"));
        let stars = item
            .get("stargazers_count")
            .and_then(Value::as_u64)
            .unwrap_or(0);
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

        let (primary_category, secondary_categories) =
            classify_skill(&name, &description, &topics, &zero);

        let owner = full_name.split('/').next().unwrap_or_default();
        let trust_tier = if VERIFIED_ORGS.iter().any(|o| o.eq_ignore_ascii_case(owner)) {
            TrustTier::OfficialVendor
        } else if stars >= 500 {
            TrustTier::AuditedCommunity
        } else {
            TrustTier::UnverifiedCommunity
        };

        let estimated_tokens = count_tokens_offline(&description, TokenProvider::Gemini)
            .tokens
            .max(100);

        out.push(IndexedSkill {
            id: format!("github/{full_name}"),
            name,
            description: description.clone(),
            source_repo: full_name.to_string(),
            source_url: html_url,
            primary_category,
            secondary_categories,
            topics,
            trust_tier,
            verdict: Verdict::Clean,
            updated_epoch_secs: now,
            stars,
            skill_md_bytes: description.len(),
            estimated_tokens,
        });
    }

    out
}

/// Audits a locally staged skill bundle directory with Tier-1 static analysis and updates
/// the skill's security verdict and byte footprint.
pub fn audit_local_skill_bundle(skill: &mut IndexedSkill, bundle_dir: &Path) -> crate::Result<()> {
    let report = audit_skill_bundle(bundle_dir, Some(skill.primary_category.as_str()))?;
    skill.verdict = report.verdict;
    skill.skill_md_bytes = report.manifest.total_bytes as usize;
    Ok(())
}

fn current_epoch_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1_760_000_000)
}
