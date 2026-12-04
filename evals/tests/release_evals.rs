use std::collections::BTreeMap;
use std::path::Path;

use ag_evals::{load_benchmark_queries, run_compression_and_secret_eval, run_explorer_benchmark};
use ag_explorer::SkillCategory;

#[test]
fn test_60_query_explorer_benchmark_meets_precision_and_latency_targets() {
    let fixture_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/explorer_60_queries.json");
    let queries = load_benchmark_queries(&fixture_path).expect("load 60-query fixture");
    assert_eq!(queries.len(), 60, "expected exactly 60 benchmark queries");

    // Verify balanced 10 queries per each of the 6 required categories.
    let mut counts: BTreeMap<SkillCategory, usize> = BTreeMap::new();
    for q in &queries {
        *counts.entry(q.expected_category).or_default() += 1;
    }
    for cat in SkillCategory::ALL {
        assert_eq!(
            counts.get(&cat).copied().unwrap_or(0),
            10,
            "expected 10 benchmark queries for category {:?}",
            cat
        );
    }

    let report = run_explorer_benchmark(&queries).expect("run 60-query explorer benchmark");
    assert_eq!(report.total_queries, 60);
    assert!(
        report.top3_precision >= 0.85,
        "expected top-3 category precision >= 85%, got {:.1}% ({}/{})",
        report.top3_precision * 100.0,
        report.top3_hits,
        report.total_queries
    );
    assert!(
        report.p95_latency_ms < 100.0,
        "expected P95 search latency < 100ms, got {:.2}ms",
        report.p95_latency_ms
    );
}

#[test]
fn test_prompt_compression_and_zero_secret_leakage_gate() {
    let report = run_compression_and_secret_eval().expect("run compression/security eval");
    assert!(
        report.average_token_reduction >= 0.55,
        "expected AST skeleton average token reduction >= 55%, got {:.1}%",
        report.average_token_reduction * 100.0
    );
    assert_eq!(
        report.secrets_leaked, 0,
        "zero secret leakage required, found {} leaked secrets",
        report.secrets_leaked
    );
    assert!(
        report.secrets_redacted >= 4,
        "expected synthetic credential fixtures to be redacted, got {}",
        report.secrets_redacted
    );
}
