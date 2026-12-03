use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ag_explorer::{
    generate_install_commands, hybrid_search, open_catalog_db, upsert_skill, Connection,
    DeterministicEmbedder, Embedder, SearchQuery, SkillCategory,
};
use ag_indexer::sources::github::curated_seed_skills;
use clap::Args;
use serde_json::json;

#[derive(Debug, Args)]
pub struct ExploreArgs {
    /// Natural-language search query (sanitized safely for FTS5 + vector hybrid search)
    pub query: String,

    /// Optional category filters (Frontend, Backend, Security, Documentation, FullStack, Research)
    #[arg(long = "category")]
    pub categories: Vec<String>,

    /// Detected project stack tokens for relevance boosting (e.g. rust, react, postgresql)
    #[arg(long = "stack")]
    pub stack: Vec<String>,

    /// Show skills rated Critical by Tier-1 security analysis (hidden by default)
    #[arg(long, default_value_t = false)]
    pub include_critical: bool,

    /// Maximum number of ranked results to return
    #[arg(long, default_value_t = 10)]
    pub limit: usize,

    /// Path to local catalog.db SQLite snapshot (defaults to $AG_DATA_DIR/catalog.db)
    #[arg(long)]
    pub catalog: Option<PathBuf>,

    /// Emit machine-readable JSON output
    #[arg(long)]
    pub json: bool,
}

pub fn resolve_catalog_path(explicit: Option<&Path>) -> PathBuf {
    if let Some(p) = explicit {
        return p.to_path_buf();
    }
    if let Ok(data_dir) = std::env::var("AG_DATA_DIR") {
        let trimmed = data_dir.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed).join("catalog.db");
        }
    }
    std::env::temp_dir().join("ag-suite").join("catalog.db")
}

pub fn open_or_seed_catalog(path: &Path) -> ag_explorer::Result<Connection> {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let conn = open_catalog_db(path)?;
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM skills", [], |r| r.get(0))?;
    if count == 0 {
        let embedder = DeterministicEmbedder;
        conn.execute_batch("BEGIN IMMEDIATE;")?;
        for skill in curated_seed_skills() {
            let text = format!(
                "{} {} {}",
                skill.name,
                skill.description,
                skill.topics.join(" ")
            );
            let vec = embedder.embed(&text)?;
            upsert_skill(&conn, &skill, &vec)?;
        }
        conn.execute_batch("COMMIT;")?;
    }
    Ok(conn)
}

pub fn run(args: ExploreArgs) -> ExitCode {
    let catalog_path = resolve_catalog_path(args.catalog.as_deref());
    let conn = match open_or_seed_catalog(&catalog_path) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("failed to open catalog '{}': {err}", catalog_path.display());
            return ExitCode::FAILURE;
        }
    };

    let categories: Vec<SkillCategory> = args
        .categories
        .iter()
        .filter_map(|c| SkillCategory::parse_label(c))
        .collect();

    let query = SearchQuery {
        text: args.query,
        categories,
        detected_stack: args.stack,
        include_critical: args.include_critical,
        limit: args.limit,
    };

    let embedder = DeterministicEmbedder;
    match hybrid_search(&conn, &embedder, &query) {
        Ok(results) => {
            if args.json {
                let enriched: Vec<_> = results
                    .iter()
                    .map(|r| {
                        json!({
                            "skill": r.skill,
                            "score": r.score,
                            "fts_rank": r.fts_rank,
                            "vec_rank": r.vec_rank,
                            "install": generate_install_commands(&r.skill, "main"),
                        })
                    })
                    .collect();
                match serde_json::to_string_pretty(&enriched) {
                    Ok(out) => println!("{out}"),
                    Err(err) => {
                        eprintln!("failed to serialize search results: {err}");
                        return ExitCode::FAILURE;
                    }
                }
            } else if results.is_empty() {
                println!("No matching skills found.");
            } else {
                for (i, item) in results.iter().enumerate() {
                    println!(
                        "{}. {} [{}] ({:?} | {:?}) — {}",
                        i + 1,
                        item.skill.name,
                        item.skill.primary_category.as_str(),
                        item.skill.trust_tier,
                        item.skill.verdict,
                        item.skill.description
                    );
                }
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("catalog search failed: {err}");
            ExitCode::FAILURE
        }
    }
}
