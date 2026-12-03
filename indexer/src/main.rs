use std::path::PathBuf;
use std::process::ExitCode;

use ag_explorer::DeterministicEmbedder;
use ag_indexer::snapshot::build_signed_snapshot;
use ag_indexer::sources::github::{curated_seed_skills, ingest_github_topics};
use ag_indexer::sources::mcp_registry::ingest_mcp_registry;
use ag_indexer::sources::skills_sh::ingest_skills_sh_with_fallback;
use ag_indexer::sources::ReqwestFetcher;
use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    name = "ag-indexer",
    version,
    about = "Builds signed offline catalog.db SQLite snapshots for ag-explorer"
)]
struct Cli {
    /// Output directory for catalog.db, catalog.db.zst, catalog.sha256, and manifest.json
    #[arg(long, default_value = "dist/catalog")]
    out_dir: PathBuf,

    /// Build using only built-in curated seed repositories (no network calls)
    #[arg(long)]
    offline_seeds_only: bool,

    /// Optional RFC-3339 timestamp for incremental MCP Registry sync
    #[arg(long)]
    updated_since: Option<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut all_skills = curated_seed_skills();
    let mut warnings = Vec::new();

    if !cli.offline_seeds_only {
        let github_token = std::env::var("GITHUB_TOKEN").ok();
        match ReqwestFetcher::new(github_token) {
            Ok(fetcher) => {
                let mcp_res = ingest_mcp_registry(
                    &fetcher,
                    "https://registry.modelcontextprotocol.io",
                    cli.updated_since.as_deref(),
                    &[],
                );
                if let Some(w) = mcp_res.warning {
                    warnings.push(w);
                }
                all_skills.extend(mcp_res.skills);

                let skills_res = ingest_skills_sh_with_fallback(
                    &fetcher,
                    "https://skills.sh",
                    "https://api.github.com",
                    &[],
                );
                if let Some(w) = skills_res.warning {
                    warnings.push(w);
                }
                all_skills.extend(skills_res.skills);

                all_skills.extend(ingest_github_topics(&fetcher, "https://api.github.com"));
            }
            Err(err) => {
                warnings.push(format!(
                    "HTTP client initialization failed ({err}); using curated seeds"
                ));
            }
        }
    }

    let embedder = DeterministicEmbedder;
    match build_signed_snapshot(&cli.out_dir, &all_skills, &embedder, warnings) {
        Ok(built) => {
            println!(
                "Built catalog snapshot: skills={} zst_bytes={} sha256={}",
                built.manifest.skill_count, built.manifest.zst_bytes, built.manifest.zst_sha256
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ag-indexer failed: {err}");
            ExitCode::FAILURE
        }
    }
}
