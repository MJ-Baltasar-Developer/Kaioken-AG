use std::collections::HashMap;
use std::path::Path;
use std::sync::Once;

use ag_security::Verdict;
use rusqlite::{params, Connection};

use crate::{IndexedSkill, Result, SkillCategory, TrustTier, EMBEDDING_DIM};

static SQLITE_VEC_INIT: Once = Once::new();

pub fn register_sqlite_vec() {
    SQLITE_VEC_INIT.call_once(|| unsafe {
        type AutoExtFn = unsafe extern "C" fn(
            *mut rusqlite::ffi::sqlite3,
            *mut *mut std::ffi::c_char,
            *const rusqlite::ffi::sqlite3_api_routines,
        ) -> std::ffi::c_int;

        let init_fn: AutoExtFn =
            std::mem::transmute::<*const (), AutoExtFn>(sqlite_vec::sqlite3_vec_init as *const ());
        rusqlite::ffi::sqlite3_auto_extension(Some(init_fn));
    });
}

pub fn open_catalog_db(path: &Path) -> Result<Connection> {
    register_sqlite_vec();
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;",
    )?;
    init_catalog_schema(&conn)?;
    Ok(conn)
}

pub fn open_in_memory_catalog() -> Result<Connection> {
    register_sqlite_vec();
    let conn = Connection::open_in_memory()?;
    init_catalog_schema(&conn)?;
    Ok(conn)
}

pub fn init_catalog_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS skills (
            rowid INTEGER PRIMARY KEY AUTOINCREMENT,
            id TEXT NOT NULL UNIQUE,
            name TEXT NOT NULL,
            description TEXT NOT NULL,
            source_repo TEXT NOT NULL,
            source_url TEXT NOT NULL,
            primary_category TEXT NOT NULL,
            secondary_categories_json TEXT NOT NULL,
            topics_json TEXT NOT NULL,
            trust_tier TEXT NOT NULL,
            verdict TEXT NOT NULL,
            updated_epoch_secs INTEGER NOT NULL,
            stars INTEGER NOT NULL,
            skill_md_bytes INTEGER NOT NULL,
            estimated_tokens INTEGER NOT NULL
        );

        CREATE VIRTUAL TABLE IF NOT EXISTS skills_fts USING fts5(
            name,
            description,
            topics,
            source_repo,
            tokenize='porter unicode61'
        );

        CREATE VIRTUAL TABLE IF NOT EXISTS skills_vec USING vec0(
            embedding float[{EMBEDDING_DIM}] distance_metric=cosine
        );

        CREATE TABLE IF NOT EXISTS ui_state (
            key TEXT PRIMARY KEY,
            value_json TEXT NOT NULL,
            updated_epoch_secs INTEGER NOT NULL
        );"
    ))?;
    Ok(())
}

pub fn upsert_skill(
    conn: &Connection,
    skill: &IndexedSkill,
    embedding: &[f32; EMBEDDING_DIM],
) -> Result<()> {
    let secondary_json = serde_json::to_string(&skill.secondary_categories)?;
    let topics_json = serde_json::to_string(&skill.topics)?;
    let topics_text = skill.topics.join(" ");
    let verdict_str = verdict_to_str(skill.verdict);

    let existing_rowid: Option<i64> = conn
        .query_row(
            "SELECT rowid FROM skills WHERE id = ?1",
            params![skill.id],
            |row| row.get(0),
        )
        .ok();

    let rowid = if let Some(id_row) = existing_rowid {
        conn.execute(
            "UPDATE skills SET
                name = ?1,
                description = ?2,
                source_repo = ?3,
                source_url = ?4,
                primary_category = ?5,
                secondary_categories_json = ?6,
                topics_json = ?7,
                trust_tier = ?8,
                verdict = ?9,
                updated_epoch_secs = ?10,
                stars = ?11,
                skill_md_bytes = ?12,
                estimated_tokens = ?13
             WHERE rowid = ?14",
            params![
                skill.name,
                skill.description,
                skill.source_repo,
                skill.source_url,
                skill.primary_category.as_str(),
                secondary_json,
                topics_json,
                skill.trust_tier.as_str(),
                verdict_str,
                skill.updated_epoch_secs,
                skill.stars as i64,
                skill.skill_md_bytes as i64,
                skill.estimated_tokens as i64,
                id_row,
            ],
        )?;
        conn.execute("DELETE FROM skills_fts WHERE rowid = ?1", params![id_row])?;
        conn.execute("DELETE FROM skills_vec WHERE rowid = ?1", params![id_row])?;
        id_row
    } else {
        conn.execute(
            "INSERT INTO skills (
                id, name, description, source_repo, source_url,
                primary_category, secondary_categories_json, topics_json,
                trust_tier, verdict, updated_epoch_secs, stars,
                skill_md_bytes, estimated_tokens
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                skill.id,
                skill.name,
                skill.description,
                skill.source_repo,
                skill.source_url,
                skill.primary_category.as_str(),
                secondary_json,
                topics_json,
                skill.trust_tier.as_str(),
                verdict_str,
                skill.updated_epoch_secs,
                skill.stars as i64,
                skill.skill_md_bytes as i64,
                skill.estimated_tokens as i64,
            ],
        )?;
        conn.last_insert_rowid()
    };

    conn.execute(
        "INSERT INTO skills_fts (rowid, name, description, topics, source_repo)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            rowid,
            skill.name,
            skill.description,
            topics_text,
            skill.source_repo
        ],
    )?;

    let vec_bytes = embedding_to_le_bytes(embedding);
    conn.execute(
        "INSERT INTO skills_vec (rowid, embedding) VALUES (?1, ?2)",
        params![rowid, vec_bytes],
    )?;

    Ok(())
}

pub fn save_ui_state(
    conn: &Connection,
    key: &str,
    value_json: &str,
    updated_epoch_secs: i64,
) -> Result<()> {
    conn.execute(
        "INSERT INTO ui_state (key, value_json, updated_epoch_secs)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET
            value_json = excluded.value_json,
            updated_epoch_secs = excluded.updated_epoch_secs",
        params![key, value_json, updated_epoch_secs],
    )?;
    Ok(())
}

pub fn load_ui_state(conn: &Connection, key: &str) -> Result<Option<String>> {
    match conn.query_row(
        "SELECT value_json FROM ui_state WHERE key = ?1",
        params![key],
        |row| row.get(0),
    ) {
        Ok(val) => Ok(Some(val)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(err) => Err(err.into()),
    }
}

pub(crate) fn load_skills_by_rowids(
    conn: &Connection,
    rowids: &[i64],
) -> Result<HashMap<i64, IndexedSkill>> {
    let mut map = HashMap::with_capacity(rowids.len());
    if rowids.is_empty() {
        return Ok(map);
    }

    let placeholders = vec!["?"; rowids.len()].join(", ");
    let sql = format!(
        "SELECT rowid, id, name, description, source_repo, source_url,
                primary_category, secondary_categories_json, topics_json,
                trust_tier, verdict, updated_epoch_secs, stars,
                skill_md_bytes, estimated_tokens
         FROM skills
         WHERE rowid IN ({placeholders})"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(rowids.iter()), row_to_skill)?;
    for row in rows {
        let (rowid, skill) = row?;
        map.insert(rowid, skill);
    }
    Ok(map)
}

pub(crate) fn load_fallback_skills(
    conn: &Connection,
    limit: usize,
) -> Result<Vec<(i64, IndexedSkill)>> {
    let mut stmt = conn.prepare(
        "SELECT rowid, id, name, description, source_repo, source_url,
                primary_category, secondary_categories_json, topics_json,
                trust_tier, verdict, updated_epoch_secs, stars,
                skill_md_bytes, estimated_tokens
         FROM skills
         ORDER BY stars DESC, updated_epoch_secs DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit as i64], row_to_skill)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub(crate) fn embedding_to_le_bytes(embedding: &[f32; EMBEDDING_DIM]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(EMBEDDING_DIM * 4);
    for &v in embedding {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    bytes
}

fn row_to_skill(row: &rusqlite::Row<'_>) -> rusqlite::Result<(i64, IndexedSkill)> {
    let rowid: i64 = row.get(0)?;
    let primary_str: String = row.get(6)?;
    let secondary_json: String = row.get(7)?;
    let topics_json: String = row.get(8)?;
    let trust_str: String = row.get(9)?;
    let verdict_str: String = row.get(10)?;

    let primary_category =
        SkillCategory::parse_label(&primary_str).unwrap_or(SkillCategory::FullStack);
    let secondary_categories: Vec<SkillCategory> =
        serde_json::from_str(&secondary_json).unwrap_or_default();
    let topics: Vec<String> = serde_json::from_str(&topics_json).unwrap_or_default();

    Ok((
        rowid,
        IndexedSkill {
            id: row.get(1)?,
            name: row.get(2)?,
            description: row.get(3)?,
            source_repo: row.get(4)?,
            source_url: row.get(5)?,
            primary_category,
            secondary_categories,
            topics,
            trust_tier: TrustTier::parse_label(&trust_str),
            verdict: str_to_verdict(&verdict_str),
            updated_epoch_secs: row.get(11)?,
            stars: row.get::<_, i64>(12)?.max(0) as u64,
            skill_md_bytes: row.get::<_, i64>(13)?.max(0) as usize,
            estimated_tokens: row.get::<_, i64>(14)?.max(0) as usize,
        },
    ))
}

fn verdict_to_str(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Clean => "clean",
        Verdict::Caution => "caution",
        Verdict::Flagged => "flagged",
        Verdict::Critical => "critical",
    }
}

fn str_to_verdict(s: &str) -> Verdict {
    match s.trim().to_ascii_lowercase().as_str() {
        "clean" => Verdict::Clean,
        "caution" => Verdict::Caution,
        "flagged" => Verdict::Flagged,
        "critical" => Verdict::Critical,
        _ => Verdict::Caution,
    }
}
