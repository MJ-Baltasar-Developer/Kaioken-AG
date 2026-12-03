use std::collections::HashMap;
use std::fs;

use ag_explorer::{
    hybrid_search, open_catalog_db, DeterministicEmbedder, IndexedSkill, SearchQuery,
    SkillCategory, TrustTier,
};
use ag_indexer::snapshot::build_signed_snapshot;
use ag_indexer::sources::github::curated_seed_skills;
use ag_indexer::sources::mcp_registry::ingest_mcp_registry;
use ag_indexer::sources::skills_sh::ingest_skills_sh_with_fallback;
use ag_indexer::sources::{HttpFetcher, HttpResponse};
use ag_indexer::IndexerError;
use ag_security::Verdict;
use sha2::{Digest, Sha256};
use tempfile::TempDir;

struct MockFetcher {
    responses: HashMap<String, HttpResponse>,
}

impl MockFetcher {
    fn new(pairs: Vec<(&str, u16, &str)>) -> Self {
        let responses = pairs
            .into_iter()
            .map(|(url, status, body)| {
                (
                    url.to_string(),
                    HttpResponse {
                        status,
                        body: body.to_string(),
                    },
                )
            })
            .collect();
        Self { responses }
    }
}

impl HttpFetcher for MockFetcher {
    fn get(&self, url: &str) -> ag_indexer::Result<HttpResponse> {
        if let Some(resp) = self.responses.get(url) {
            return Ok(resp.clone());
        }
        // Prefix match fallback for query-string URLs.
        for (k, v) in &self.responses {
            if url.starts_with(k) {
                return Ok(v.clone());
            }
        }
        Err(IndexerError::Http {
            status: Some(404),
            message: format!("no mock for {url}"),
        })
    }
}

fn verified_mcp_skill() -> IndexedSkill {
    IndexedSkill {
        id: "mcp/io.github.modelcontextprotocol/filesystem".to_string(),
        name: "filesystem-mcp".to_string(),
        description: "Official MCP filesystem server".to_string(),
        source_repo: "modelcontextprotocol/servers".to_string(),
        source_url: "https://github.com/modelcontextprotocol/servers".to_string(),
        primary_category: SkillCategory::Backend,
        secondary_categories: vec![SkillCategory::FullStack],
        topics: vec!["mcp".into(), "filesystem".into()],
        trust_tier: TrustTier::OfficialVendor,
        verdict: Verdict::Clean,
        updated_epoch_secs: 1_760_000_000,
        stars: 12_000,
        skill_md_bytes: 2_000,
        estimated_tokens: 500,
    }
}

#[test]
fn test_mcp_registry_schema_reset_retains_previous_verified_rows() {
    let previous = vec![verified_mcp_skill()];

    // Simulate Official MCP Registry breaking/resetting its preview schema.
    let broken_fetcher = MockFetcher::new(vec![(
        "https://registry.modelcontextprotocol.io/v0.1/servers",
        200,
        r#"{"schema_reset": true, "items_v2": []}"#,
    )]);

    let res = ingest_mcp_registry(
        &broken_fetcher,
        "https://registry.modelcontextprotocol.io",
        Some("2026-12-01T00:00:00Z"),
        &previous,
    );

    assert!(
        res.used_fallback,
        "schema reset must trigger retention fallback"
    );
    assert!(
        res.warning.is_some(),
        "expected warning describing schema drift/reset"
    );
    assert_eq!(
        res.skills.len(),
        previous.len(),
        "must retain all previously verified rows instead of publishing empty set"
    );
    assert_eq!(res.skills[0].id, previous[0].id);
}

#[test]
fn test_skills_sh_rate_limit_or_404_degrades_to_github_topic_indexing() {
    let github_payload = r#"{
      "items": [
        {
          "full_name": "trailofbits/skills",
          "name": "skills",
          "description": "Defensive smart contract and application security audit skills",
          "html_url": "https://github.com/trailofbits/skills",
          "stargazers_count": 4200,
          "topics": ["security", "owasp", "agent-skills"]
        }
      ]
    }"#;

    // 1. HTTP 429 rate-limit from skills.sh
    let fetcher_429 = MockFetcher::new(vec![
        ("https://skills.sh", 429, "Too Many Requests"),
        (
            "https://api.github.com/search/repositories",
            200,
            github_payload,
        ),
    ]);
    let res_429 = ingest_skills_sh_with_fallback(
        &fetcher_429,
        "https://skills.sh",
        "https://api.github.com",
        &[],
    );
    assert!(res_429.used_fallback);
    assert!(res_429.warning.is_some());
    assert!(
        res_429
            .skills
            .iter()
            .any(|s| s.source_repo == "trailofbits/skills"),
        "429 fallback must degrade to GitHub topic indexing"
    );

    // 2. HTTP 404 from skills.sh
    let fetcher_404 = MockFetcher::new(vec![
        ("https://skills.sh", 404, "Not Found"),
        (
            "https://api.github.com/search/repositories",
            200,
            github_payload,
        ),
    ]);
    let res_404 = ingest_skills_sh_with_fallback(
        &fetcher_404,
        "https://skills.sh",
        "https://api.github.com",
        &[],
    );
    assert!(res_404.used_fallback);
    assert!(
        !res_404.skills.is_empty(),
        "404 fallback must return GitHub-indexed skills"
    );
}

#[test]
fn test_snapshot_builder_writes_valid_sha256_manifest_and_nonempty_sqlite_db() {
    let dir = TempDir::new().expect("tempdir");
    let seeds = curated_seed_skills();
    assert!(
        seeds.len() >= 6,
        "expected curated seed repositories spanning all 6 categories"
    );

    let embedder = DeterministicEmbedder;
    let built = build_signed_snapshot(dir.path(), &seeds, &embedder, Vec::new())
        .expect("build signed snapshot");

    assert!(built.db_path.is_file());
    assert!(built.zst_path.is_file());
    assert!(built.sha256_path.is_file());
    assert!(built.manifest_path.is_file());
    assert_eq!(built.manifest.skill_count, seeds.len());

    // Verify SHA-256 digests match actual bytes on disk.
    let db_bytes = fs::read(&built.db_path).expect("read catalog.db");
    let zst_bytes = fs::read(&built.zst_path).expect("read catalog.db.zst");
    let actual_db_sha = format!("{:x}", Sha256::digest(&db_bytes));
    let actual_zst_sha = format!("{:x}", Sha256::digest(&zst_bytes));
    assert_eq!(built.manifest.db_sha256, actual_db_sha);
    assert_eq!(built.manifest.zst_sha256, actual_zst_sha);

    let sha_file = fs::read_to_string(&built.sha256_path).expect("read catalog.sha256");
    assert!(sha_file.contains(&actual_zst_sha));

    // Decompress zstd archive and verify round-trip SQLite search works.
    let restored_bytes = zstd::decode_all(zst_bytes.as_slice()).expect("zstd decompress");
    assert_eq!(restored_bytes, db_bytes);

    let restored_db = dir.path().join("restored.db");
    fs::write(&restored_db, restored_bytes).expect("write restored db");
    let conn = open_catalog_db(&restored_db).expect("open restored catalog.db");
    let hits = hybrid_search(
        &conn,
        &embedder,
        &SearchQuery {
            text: "security audit".to_string(),
            ..SearchQuery::default()
        },
    )
    .expect("search restored snapshot");
    assert!(!hits.is_empty(), "restored snapshot must be searchable");

    // Empty skill list must be refused (never publish an empty catalog.db).
    let empty_err = build_signed_snapshot(dir.path(), &[], &embedder, Vec::new())
        .expect_err("empty snapshot must be refused");
    assert!(matches!(empty_err, IndexerError::EmptyCatalog));
}
