use std::fs;
use std::path::Path;
use std::time::Instant;

use ag_ast::skeletonize_file;
use ag_explorer::{
    hybrid_search, open_in_memory_catalog, upsert_skill, DeterministicEmbedder, Embedder,
    IndexedSkill, SearchQuery, SkillCategory, TrustTier,
};
use ag_indexer::sources::github::curated_seed_skills;
use ag_prompt::{compile_prompt, count_tokens_offline, CompileRequest, TargetMode, TokenProvider};
use ag_security::Verdict;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BenchmarkQuery {
    pub query: String,
    pub expected_category: SkillCategory,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExplorerEvalReport {
    pub total_queries: usize,
    pub top3_hits: usize,
    pub top3_precision: f64,
    pub p95_latency_ms: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CompressionSecurityEvalReport {
    pub average_token_reduction: f64,
    pub secrets_leaked: usize,
    pub secrets_redacted: usize,
}

pub fn load_benchmark_queries(path: &Path) -> Result<Vec<BenchmarkQuery>, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", path.display()))
}

fn build_benchmark_catalog_skills() -> Vec<IndexedSkill> {
    let mut skills = curated_seed_skills();
    let extras = vec![
        IndexedSkill {
            id: "eval/react-a11y-tailwind".into(),
            name: "react-a11y-tailwind-ui".into(),
            description: "React 19, Tailwind CSS dark mode contrast, WCAG a11y, aria roles, Flutter widgets, Core Web Vitals, and responsive Vite frontend layouts".into(),
            source_repo: "vercel-labs/react-a11y".into(),
            source_url: "https://github.com/vercel-labs/react-a11y".into(),
            primary_category: SkillCategory::Frontend,
            secondary_categories: vec![],
            topics: vec!["frontend".into(), "react".into(), "a11y".into(), "wcag".into(), "tailwind".into(), "flutter".into(), "vite".into()],
            trust_tier: TrustTier::OfficialVendor,
            verdict: Verdict::Clean,
            updated_epoch_secs: 1_760_000_000,
            stars: 4_100,
            skill_md_bytes: 4_200,
            estimated_tokens: 900,
        },
        IndexedSkill {
            id: "eval/backend-distributed-sql".into(),
            name: "backend-postgres-grpc-redis".into(),
            description: "Backend PostgreSQL SQL indexing, connection pooling, transactions, Redis caching queues, gRPC Rust microservices, and REST API servers".into(),
            source_repo: "supabase/backend-sql".into(),
            source_url: "https://github.com/supabase/backend-sql".into(),
            primary_category: SkillCategory::Backend,
            secondary_categories: vec![],
            topics: vec!["backend".into(), "postgresql".into(), "sql".into(), "redis".into(), "grpc".into(), "rest".into(), "migrations".into()],
            trust_tier: TrustTier::OfficialVendor,
            verdict: Verdict::Clean,
            updated_epoch_secs: 1_760_000_000,
            stars: 5_200,
            skill_md_bytes: 4_500,
            estimated_tokens: 980,
        },
        IndexedSkill {
            id: "eval/appsec-owasp-rules".into(),
            name: "owasp-appsec-prompt-security".into(),
            description: "OWASP AppSec auditing, prompt injection detection, Firestore security rules audit, secret redaction, OAuth JWT security review, CVE remediation, and smart contract security".into(),
            source_repo: "trailofbits/owasp-appsec".into(),
            source_url: "https://github.com/trailofbits/owasp-appsec".into(),
            primary_category: SkillCategory::Security,
            secondary_categories: vec![],
            topics: vec!["security".into(), "owasp".into(), "cve".into(), "firestore".into(), "oauth".into(), "jwt".into(), "appsec".into()],
            trust_tier: TrustTier::OfficialVendor,
            verdict: Verdict::Clean,
            updated_epoch_secs: 1_760_000_000,
            stars: 6_300,
            skill_md_bytes: 5_100,
            estimated_tokens: 1_100,
        },
        IndexedSkill {
            id: "eval/docs-openapi-changelog".into(),
            name: "openapi-rustdoc-changelog-docs".into(),
            description: "Technical writing, OpenAPI Swagger specs, README and release notes changelog automation, rustdoc and dartdoc API comments, architecture onboarding handbooks, and doc examples".into(),
            source_repo: "mintlify/openapi-docs".into(),
            source_url: "https://github.com/mintlify/openapi-docs".into(),
            primary_category: SkillCategory::Documentation,
            secondary_categories: vec![],
            topics: vec!["documentation".into(), "docs".into(), "openapi".into(), "swagger".into(), "changelog".into(), "rustdoc".into(), "readme".into()],
            trust_tier: TrustTier::OfficialVendor,
            verdict: Verdict::Clean,
            updated_epoch_secs: 1_760_000_000,
            stars: 3_800,
            skill_md_bytes: 3_900,
            estimated_tokens: 820,
        },
        IndexedSkill {
            id: "eval/fullstack-monorepo-ssr".into(),
            name: "fullstack-monorepo-ssr-saas".into(),
            description: "Full-stack SaaS web apps, Firebase App Hosting SSR, Next.js frontend and backend APIs, Rust core + TypeScript UI monorepos, MCP server integration, and end-to-end testing".into(),
            source_repo: "anthropics/fullstack-monorepo".into(),
            source_url: "https://github.com/anthropics/fullstack-monorepo".into(),
            primary_category: SkillCategory::FullStack,
            secondary_categories: vec![SkillCategory::Frontend, SkillCategory::Backend],
            topics: vec!["fullstack".into(), "monorepo".into(), "saas".into(), "ssr".into(), "mcp".into(), "nextjs".into()],
            trust_tier: TrustTier::OfficialVendor,
            verdict: Verdict::Clean,
            updated_epoch_secs: 1_760_000_000,
            stars: 7_400,
            skill_md_bytes: 4_800,
            estimated_tokens: 1_050,
        },
        IndexedSkill {
            id: "eval/scientific-research-evals".into(),
            name: "arxiv-literature-benchmark-research".into(),
            description: "Scientific literature synthesis, arXiv paper review methodology, clinical trial literature research, experimental hypothesis evaluation, citation analysis, deep research, and quantitative benchmark datasets".into(),
            source_repo: "K-Dense-AI/scientific-research".into(),
            source_url: "https://github.com/K-Dense-AI/scientific-research".into(),
            primary_category: SkillCategory::Research,
            secondary_categories: vec![],
            topics: vec!["research".into(), "arxiv".into(), "literature".into(), "benchmark".into(), "clinical".into(), "hypothesis".into(), "dataset".into()],
            trust_tier: TrustTier::OfficialVendor,
            verdict: Verdict::Clean,
            updated_epoch_secs: 1_760_000_000,
            stars: 5_100,
            skill_md_bytes: 4_600,
            estimated_tokens: 990,
        },
    ];
    skills.extend(extras);
    skills
}

pub fn run_explorer_benchmark(queries: &[BenchmarkQuery]) -> Result<ExplorerEvalReport, String> {
    let conn = open_in_memory_catalog().map_err(|e| e.to_string())?;
    let embedder = DeterministicEmbedder;

    for skill in build_benchmark_catalog_skills() {
        let text = format!(
            "{} {} {}",
            skill.name,
            skill.description,
            skill.topics.join(" ")
        );
        let vec = embedder.embed(&text).map_err(|e| e.to_string())?;
        upsert_skill(&conn, &skill, &vec).map_err(|e| e.to_string())?;
    }

    let mut top3_hits = 0usize;
    let mut latencies_ms = Vec::with_capacity(queries.len());

    for item in queries {
        let start = Instant::now();
        let results = hybrid_search(
            &conn,
            &embedder,
            &SearchQuery {
                text: item.query.clone(),
                limit: 3,
                ..SearchQuery::default()
            },
        )
        .map_err(|e| e.to_string())?;
        let elapsed_ms = start.elapsed().as_secs_f64() * 1_000.0;
        latencies_ms.push(elapsed_ms);

        let hit = results.iter().take(3).any(|r| {
            r.skill.primary_category == item.expected_category
                || r.skill
                    .secondary_categories
                    .contains(&item.expected_category)
        });
        if hit {
            top3_hits += 1;
        }
    }

    latencies_ms.sort_by(|a, b| a.total_cmp(b));
    let p95_idx = ((latencies_ms.len() as f64) * 0.95).ceil() as usize;
    let p95_latency_ms = latencies_ms
        .get(p95_idx.saturating_sub(1))
        .copied()
        .unwrap_or(0.0);

    let total_queries = queries.len();
    let top3_precision = if total_queries == 0 {
        0.0
    } else {
        top3_hits as f64 / total_queries as f64
    };

    Ok(ExplorerEvalReport {
        total_queries,
        top3_hits,
        top3_precision,
        p95_latency_ms,
    })
}

pub fn run_compression_and_secret_eval() -> Result<CompressionSecurityEvalReport, String> {
    let secret_aws = "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY";
    let secret_bearer =
        "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.abc123XYZ789qrstuv";
    let secret_entropy = "a9X!kL2#mP8$qR5%vT1^wZ7&nB4*cD6(fG3)hJ0+";
    let secret_pem = "MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC7";

    let fixtures: Vec<(&str, String)> = vec![
        (
            "service.ts",
            format!(
                r#"/**
 * Billing client for invoice synchronization.
 */
export async function syncInvoices(accountId: string, cursor?: string): Promise<string[]> {{
    const auth = "Bearer {secret_bearer}";
    const awsKey = "AWS_SECRET_ACCESS_KEY={secret_aws}";
    const results: string[] = [];
    for (let page = 0; page < 10; page++) {{
        const url = `/api/v2/accounts/${{accountId}}/invoices?page=${{page}}&cursor=${{cursor ?? ""}}`;
        const response = await fetch(url, {{ headers: {{ Authorization: auth, "X-Key": awsKey }} }});
        if (!response.ok) {{
            throw new Error(`HTTP ${{response.status}} while syncing page ${{page}}`);
        }}
        const payload = await response.json();
        for (const item of payload.items ?? []) {{
            if (item && item.status !== "void") {{
                results.push(String(item.id));
            }}
        }}
        if (!payload.nextCursor) break;
    }}
    return results;
}}
"#
            ),
        ),
        (
            "worker.py",
            format!(
                r#"def process_webhook_batch(events: list[dict], retry_limit: int = 3) -> int:
    """Processes signed webhook events with exponential backoff."""
    signing_secret = "{secret_entropy}"
    processed = 0
    for idx, event in enumerate(events):
        attempt = 0
        while attempt < retry_limit:
            attempt += 1
            payload_id = event.get("id", f"evt_{{idx}}")
            if not payload_id or not signing_secret:
                continue
            status = event.get("status", "pending")
            if status == "delivered":
                processed += 1
                break
            elif status == "failed" and attempt == retry_limit:
                raise RuntimeError(f"Failed event {{payload_id}} after {{attempt}} tries")
    return processed
"#
            ),
        ),
        (
            "crypto.rs",
            format!(
                r#"/// Signs a deterministic audit manifest payload.
pub fn sign_manifest(payload: &[u8], key_id: &str) -> Vec<u8> {{
    let pem = "-----BEGIN PRIVATE KEY-----\n{secret_pem}\n-----END PRIVATE KEY-----";
    let mut out = Vec::with_capacity(payload.len() + key_id.len());
    for (i, byte) in payload.iter().enumerate() {{
        let mask = pem.as_bytes()[i % pem.len()];
        let mixed = byte.wrapping_add(mask).rotate_left((i % 7) as u32);
        out.push(mixed);
    }}
    for b in key_id.as_bytes() {{
        out.push(b ^ 0x5A);
    }}
    out
}}
"#
            ),
        ),
    ];

    let tmp_dir = std::env::temp_dir().join("ag-suite-evals-fixtures");
    let _ = fs::create_dir_all(&tmp_dir);

    let mut total_reduction = 0.0;
    let mut secrets_leaked = 0usize;
    let mut secrets_redacted = 0usize;

    let raw_secrets = [secret_aws, secret_bearer, secret_entropy, secret_pem];

    for (filename, content) in &fixtures {
        let path = tmp_dir.join(filename);
        fs::write(&path, content).map_err(|e| e.to_string())?;

        let orig_tokens = count_tokens_offline(content, TokenProvider::OpenAi)
            .tokens
            .max(1);
        let skel = skeletonize_file(&path, content).map_err(|e| e.to_string())?;
        let skel_tokens = count_tokens_offline(&skel.skeleton, TokenProvider::OpenAi).tokens;
        let reduction = 1.0 - (skel_tokens as f64 / orig_tokens as f64);
        total_reduction += reduction;

        let compiled = compile_prompt(&CompileRequest {
            raw_goal: format!(
                "Audit {filename} without leaking AWS_SECRET_ACCESS_KEY={secret_aws} or Bearer {secret_bearer}"
            ),
            workspace_root: Some(tmp_dir.clone()),
            selected_files: vec![path],
            mode: TargetMode::NoAgentDesktop,
            installed_skills: Vec::new(),
            provider_hint: TokenProvider::Gemini,
        })
        .map_err(|e| e.to_string())?;

        secrets_redacted += compiled.redaction_count;
        for needle in raw_secrets {
            if compiled.prompt_text.contains(needle) {
                secrets_leaked += 1;
            }
        }
    }

    let _ = fs::remove_dir_all(&tmp_dir);

    Ok(CompressionSecurityEvalReport {
        average_token_reduction: total_reduction / fixtures.len() as f64,
        secrets_leaked,
        secrets_redacted,
    })
}
