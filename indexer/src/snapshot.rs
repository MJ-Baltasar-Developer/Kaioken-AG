use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use ag_explorer::{open_catalog_db, upsert_skill, Embedder, IndexedSkill};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{IndexerError, Result};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotManifest {
    pub schema_version: String,
    pub generated_epoch_secs: i64,
    pub skill_count: usize,
    pub db_filename: String,
    pub db_sha256: String,
    pub zst_filename: String,
    pub zst_sha256: String,
    pub zst_bytes: u64,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct BuiltSnapshot {
    pub db_path: PathBuf,
    pub zst_path: PathBuf,
    pub sha256_path: PathBuf,
    pub manifest_path: PathBuf,
    pub manifest: SnapshotManifest,
}

pub fn build_signed_snapshot(
    out_dir: &Path,
    skills: &[IndexedSkill],
    embedder: &dyn Embedder,
    warnings: Vec<String>,
) -> Result<BuiltSnapshot> {
    if skills.is_empty() {
        return Err(IndexerError::EmptyCatalog);
    }

    fs::create_dir_all(out_dir).map_err(|source| IndexerError::Io {
        path: out_dir.to_path_buf(),
        source,
    })?;

    // Deduplicate deterministically by skill id (later entries override earlier ones).
    let mut deduped: BTreeMap<&str, &IndexedSkill> = BTreeMap::new();
    for skill in skills {
        deduped.insert(skill.id.as_str(), skill);
    }

    let db_path = out_dir.join("catalog.db");
    if db_path.exists() {
        fs::remove_file(&db_path).map_err(|source| IndexerError::Io {
            path: db_path.clone(),
            source,
        })?;
    }

    {
        let conn = open_catalog_db(&db_path)?;
        conn.execute_batch("BEGIN IMMEDIATE;")
            .map_err(ag_explorer::AgExplorerError::from)?;
        for skill in deduped.values() {
            let embed_text = format!(
                "{} {} {}",
                skill.name,
                skill.description,
                skill.topics.join(" ")
            );
            let vec = embedder.embed(&embed_text)?;
            upsert_skill(&conn, skill, &vec)?;
        }
        conn.execute_batch(
            "COMMIT;
             PRAGMA wal_checkpoint(TRUNCATE);
             PRAGMA journal_mode = DELETE;",
        )
        .map_err(ag_explorer::AgExplorerError::from)?;
    }

    let db_bytes = fs::read(&db_path).map_err(|source| IndexerError::Io {
        path: db_path.clone(),
        source,
    })?;
    let db_sha256 = sha256_hex(&db_bytes);

    let zst_bytes =
        zstd::encode_all(db_bytes.as_slice(), 6).map_err(|source| IndexerError::Io {
            path: out_dir.join("catalog.db.zst"),
            source,
        })?;
    let zst_sha256 = sha256_hex(&zst_bytes);

    let zst_path = out_dir.join("catalog.db.zst");
    fs::write(&zst_path, &zst_bytes).map_err(|source| IndexerError::Io {
        path: zst_path.clone(),
        source,
    })?;

    let sha256_path = out_dir.join("catalog.sha256");
    let sha_contents = format!("{zst_sha256}  catalog.db.zst\n{db_sha256}  catalog.db\n");
    fs::write(&sha256_path, sha_contents).map_err(|source| IndexerError::Io {
        path: sha256_path.clone(),
        source,
    })?;

    let generated_epoch_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1_760_000_000);

    let manifest = SnapshotManifest {
        schema_version: "1.0.0".to_string(),
        generated_epoch_secs,
        skill_count: deduped.len(),
        db_filename: "catalog.db".to_string(),
        db_sha256,
        zst_filename: "catalog.db.zst".to_string(),
        zst_sha256,
        zst_bytes: zst_bytes.len() as u64,
        warnings,
    };

    let manifest_path = out_dir.join("manifest.json");
    let manifest_json = serde_json::to_string_pretty(&manifest)?;
    fs::write(&manifest_path, manifest_json).map_err(|source| IndexerError::Io {
        path: manifest_path.clone(),
        source,
    })?;

    Ok(BuiltSnapshot {
        db_path,
        zst_path,
        sha256_path,
        manifest_path,
        manifest,
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut s = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}
