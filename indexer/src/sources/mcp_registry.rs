use ag_explorer::{classify_skill, IndexedSkill, TrustTier, EMBEDDING_DIM};
use ag_prompt::{count_tokens_offline, TokenProvider};
use ag_security::Verdict;
use serde_json::Value;

use crate::sources::{HttpFetcher, SourceIngestionResult};

const MAX_PAGES: usize = 20;

pub fn ingest_mcp_registry(
    fetcher: &dyn HttpFetcher,
    base_url: &str,
    updated_since: Option<&str>,
    previous_verified: &[IndexedSkill],
) -> SourceIngestionResult {
    let base = base_url.trim_end_matches('/');
    let mut cursor: Option<String> = None;
    let mut collected = Vec::new();

    for _ in 0..MAX_PAGES {
        let mut url = format!("{base}/v0.1/servers?limit=100");
        if let Some(since) = updated_since {
            url.push_str("&updated_since=");
            url.push_str(since);
        }
        if let Some(cur) = &cursor {
            url.push_str("&cursor=");
            url.push_str(cur);
        }

        let resp = match fetcher.get(&url) {
            Ok(r) => r,
            Err(err) => {
                return fallback_previous(
                    previous_verified,
                    format!("MCP Registry request failed ({err}); retained previous verified rows"),
                );
            }
        };

        if resp.status != 200 {
            return fallback_previous(
                previous_verified,
                format!(
                    "MCP Registry returned HTTP {}; retained {} previous verified rows",
                    resp.status,
                    previous_verified.len()
                ),
            );
        }

        let parsed: Value = match serde_json::from_str(&resp.body) {
            Ok(v) => v,
            Err(err) => {
                return fallback_previous(
                    previous_verified,
                    format!(
                        "MCP Registry returned invalid JSON ({err}); retained previous verified rows"
                    ),
                );
            }
        };

        let Some(servers) = parsed.get("servers").and_then(Value::as_array) else {
            return fallback_previous(
                previous_verified,
                "MCP Registry response missing expected 'servers' array (schema drift/reset); retained previous verified rows".to_string(),
            );
        };

        for entry in servers {
            if let Some(skill) = parse_mcp_server_entry(entry) {
                collected.push(skill);
            }
        }

        cursor = parsed
            .get("metadata")
            .and_then(|m| m.get("nextCursor"))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);

        if cursor.is_none() {
            break;
        }
    }

    if collected.is_empty() && !previous_verified.is_empty() {
        return fallback_previous(
            previous_verified,
            "MCP Registry returned 0 servers; retained previous verified rows".to_string(),
        );
    }

    SourceIngestionResult {
        skills: collected,
        used_fallback: false,
        warning: None,
    }
}

fn fallback_previous(previous_verified: &[IndexedSkill], warning: String) -> SourceIngestionResult {
    SourceIngestionResult {
        skills: previous_verified.to_vec(),
        used_fallback: true,
        warning: Some(warning),
    }
}

fn parse_mcp_server_entry(entry: &Value) -> Option<IndexedSkill> {
    let server = entry.get("server").unwrap_or(entry);
    let name = server.get("name")?.as_str()?.trim();
    if name.is_empty() {
        return None;
    }
    let description = server
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("Official MCP Registry server")
        .trim()
        .to_string();
    let repo_url = server
        .get("repository")
        .and_then(|r| r.get("url"))
        .and_then(Value::as_str)
        .unwrap_or("https://registry.modelcontextprotocol.io")
        .to_string();
    let source_repo = repo_url
        .trim_start_matches("https://github.com/")
        .trim_end_matches(".git")
        .to_string();

    let topics = vec!["mcp".to_string(), "registry".to_string()];
    let zero = [0.0_f32; EMBEDDING_DIM];
    let (primary_category, secondary_categories) =
        classify_skill(name, &description, &topics, &zero);

    let trust_tier = if name.starts_with("io.github.modelcontextprotocol/")
        || name.starts_with("com.anthropic.")
        || name.starts_with("com.google.")
    {
        TrustTier::OfficialVendor
    } else {
        TrustTier::AuditedCommunity
    };

    let estimated_tokens = count_tokens_offline(&description, TokenProvider::Gemini)
        .tokens
        .max(64);

    Some(IndexedSkill {
        id: format!("mcp/{name}"),
        name: name.to_string(),
        description: description.clone(),
        source_repo,
        source_url: repo_url,
        primary_category,
        secondary_categories,
        topics,
        trust_tier,
        verdict: Verdict::Clean,
        updated_epoch_secs: current_epoch_secs(),
        stars: 0,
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
