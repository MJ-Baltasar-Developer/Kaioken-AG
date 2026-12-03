use crate::{SkillCategory, EMBEDDING_DIM};

const FRONTEND_KEYWORDS: &[&str] = &[
    "frontend",
    "react",
    "vue",
    "svelte",
    "angular",
    "tailwind",
    "css",
    "html",
    "ui",
    "ux",
    "component",
    "a11y",
    "accessibility",
    "wcag",
    "aria",
    "vite",
    "flutter",
    "compose",
    "swiftui",
    "design system",
    "responsive",
];

const BACKEND_KEYWORDS: &[&str] = &[
    "backend",
    "postgres",
    "postgresql",
    "mysql",
    "sqlite",
    "sql",
    "redis",
    "grpc",
    "graphql",
    "rest",
    "microservice",
    "api",
    "database",
    "migration",
    "server",
    "worker",
    "queue",
    "kafka",
    "supabase",
    "firebase",
    "docker",
    "kubernetes",
];

const SECURITY_KEYWORDS: &[&str] = &[
    "security",
    "owasp",
    "audit",
    "vulnerability",
    "cve",
    "threat",
    "pentest",
    "appsec",
    "prompt injection",
    "redaction",
    "secrets",
    "auth0",
    "cryptography",
    "static analysis",
    "remediation",
    "hardening",
    "firestore rules",
];

const DOCUMENTATION_KEYWORDS: &[&str] = &[
    "documentation",
    "docs",
    "mintlify",
    "openapi",
    "swagger",
    "readme",
    "changelog",
    "dartdoc",
    "rustdoc",
    "jsdoc",
    "markdown",
    "technical writing",
    "api reference",
    "guide",
];

const FULLSTACK_KEYWORDS: &[&str] = &[
    "fullstack",
    "full-stack",
    "full stack",
    "nextjs",
    "next.js",
    "nuxt",
    "remix",
    "sveltekit",
    "saas",
    "monorepo",
    "end-to-end",
    "ssr",
    "app hosting",
];

const RESEARCH_KEYWORDS: &[&str] = &[
    "research",
    "scientific",
    "literature",
    "arxiv",
    "paper",
    "papers",
    "benchmark",
    "evaluation",
    "eval",
    "hypothesis",
    "clinical",
    "synthesis",
    "deep research",
    "methodology",
    "experiment",
    "dataset",
];

pub fn classify_skill(
    name: &str,
    desc: &str,
    topics: &[String],
    _embedding: &[f32; EMBEDDING_DIM],
) -> (SkillCategory, Vec<SkillCategory>) {
    let name_lower = name.to_ascii_lowercase();
    let desc_lower = desc.to_ascii_lowercase();
    let topics_lower: Vec<String> = topics.iter().map(|t| t.to_ascii_lowercase()).collect();

    let mut scores: Vec<(SkillCategory, f64)> = SkillCategory::ALL
        .iter()
        .map(|&cat| {
            let kws = keywords_for(cat);
            let mut score = 0.0;
            for &kw in kws {
                if topics_lower.iter().any(|t| t == kw || t.contains(kw)) {
                    score += 3.0;
                }
                if name_lower.contains(kw) {
                    score += 2.5;
                }
                if desc_lower.contains(kw) {
                    score += 1.5;
                }
            }
            (cat, score)
        })
        .collect();

    // If both Frontend and Backend are strongly present, boost FullStack.
    let fe_score = score_of(&scores, SkillCategory::Frontend);
    let be_score = score_of(&scores, SkillCategory::Backend);
    if fe_score >= 3.0 && be_score >= 3.0 {
        for (cat, sc) in &mut scores {
            if *cat == SkillCategory::FullStack {
                *sc += (fe_score.min(be_score)) + 2.0;
            }
        }
    }

    scores.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let (primary, top_score) = scores[0];
    let primary = if top_score <= 0.0 {
        SkillCategory::FullStack
    } else {
        primary
    };

    let secondary: Vec<SkillCategory> = scores
        .iter()
        .skip(1)
        .filter(|(_, sc)| *sc >= 2.0)
        .take(2)
        .map(|(cat, _)| *cat)
        .collect();

    (primary, secondary)
}

fn score_of(scores: &[(SkillCategory, f64)], target: SkillCategory) -> f64 {
    scores
        .iter()
        .find(|(cat, _)| *cat == target)
        .map(|(_, s)| *s)
        .unwrap_or(0.0)
}

fn keywords_for(cat: SkillCategory) -> &'static [&'static str] {
    match cat {
        SkillCategory::Frontend => FRONTEND_KEYWORDS,
        SkillCategory::Backend => BACKEND_KEYWORDS,
        SkillCategory::Security => SECURITY_KEYWORDS,
        SkillCategory::Documentation => DOCUMENTATION_KEYWORDS,
        SkillCategory::FullStack => FULLSTACK_KEYWORDS,
        SkillCategory::Research => RESEARCH_KEYWORDS,
    }
}
