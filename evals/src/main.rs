use std::path::Path;
use std::process::ExitCode;

use ag_evals::{load_benchmark_queries, run_compression_and_secret_eval, run_explorer_benchmark};
use serde_json::json;

fn main() -> ExitCode {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/explorer_60_queries.json");
    let queries = match load_benchmark_queries(&fixture) {
        Ok(q) => q,
        Err(err) => {
            eprintln!("failed to load benchmark queries: {err}");
            return ExitCode::FAILURE;
        }
    };

    let explorer = match run_explorer_benchmark(&queries) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("explorer benchmark failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    let compression = match run_compression_and_secret_eval() {
        Ok(r) => r,
        Err(err) => {
            eprintln!("compression/security eval failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    let report = json!({
        "explorer_60_query_benchmark": explorer,
        "compression_and_security": compression,
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".to_string())
    );
    ExitCode::SUCCESS
}
