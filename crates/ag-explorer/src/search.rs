use std::collections::{BTreeSet, HashMap};

use ag_security::Verdict;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::db::{embedding_to_le_bytes, load_fallback_skills, load_skills_by_rowids};
use crate::{IndexedSkill, Result, SkillCategory, TrustTier, EMBEDDING_DIM};

const RRF_K: f64 = 60.0;

pub trait Embedder: Send + Sync {
    fn embed(&self, text: &str) -> Result<[f32; EMBEDDING_DIM]>;
}

/// Deterministic offline 384d feature-hashing embedder (zero model downloads).
#[derive(Debug, Default, Clone, Copy)]
pub struct DeterministicEmbedder;

impl Embedder for DeterministicEmbedder {
    fn embed(&self, text: &str) -> Result<[f32; EMBEDDING_DIM]> {
        let mut vec = [0.0_f32; EMBEDDING_DIM];
        let tokens = expanded_query_tokens(text);

        if tokens.is_empty() {
            vec[0] = 1.0;
            return Ok(vec);
        }

        for token in &tokens {
            let h1 = fnv1a_hash(token.as_bytes());
            let idx1 = (h1 as usize) % EMBEDDING_DIM;
            let sign1 = if (h1 >> 63) == 0 { 1.0_f32 } else { -1.0_f32 };
            vec[idx1] += 2.0 * sign1;

            // Character trigrams capture morphological similarity (e.g., postgres/postgresql).
            let bytes = token.as_bytes();
            if bytes.len() >= 3 {
                for win in bytes.windows(3) {
                    let h = fnv1a_hash(win);
                    let idx = (h as usize) % EMBEDDING_DIM;
                    let sign = if (h >> 63) == 0 { 1.0_f32 } else { -1.0_f32 };
                    vec[idx] += 0.5 * sign;
                }
            }
        }

        let norm = vec
            .iter()
            .map(|v| (*v as f64) * (*v as f64))
            .sum::<f64>()
            .sqrt();
        if norm > 0.0 {
            for v in &mut vec {
                *v = (*v as f64 / norm) as f32;
            }
        } else {
            vec[0] = 1.0;
        }
        Ok(vec)
    }
}

#[cfg(feature = "onnx-embed")]
pub struct FastEmbedder {
    model: std::sync::Mutex<fastembed::TextEmbedding>,
}

#[cfg(feature = "onnx-embed")]
impl FastEmbedder {
    pub fn try_new_default() -> Result<Self> {
        let opts = fastembed::InitOptions::new(fastembed::EmbeddingModel::AllMiniLML6V2)
            .with_show_download_progress(false);
        let model = fastembed::TextEmbedding::try_new(opts)
            .map_err(|e| crate::AgExplorerError::Embedding(e.to_string()))?;
        Ok(Self {
            model: std::sync::Mutex::new(model),
        })
    }
}

#[cfg(feature = "onnx-embed")]
impl Embedder for FastEmbedder {
    fn embed(&self, text: &str) -> Result<[f32; EMBEDDING_DIM]> {
        let mut guard = self
            .model
            .lock()
            .map_err(|e| crate::AgExplorerError::Embedding(e.to_string()))?;
        let mut embeddings = guard
            .embed(vec![text.to_string()], None)
            .map_err(|e| crate::AgExplorerError::Embedding(e.to_string()))?;
        let first = embeddings
            .pop()
            .ok_or_else(|| crate::AgExplorerError::Embedding("empty embedding result".into()))?;
        if first.len() != EMBEDDING_DIM {
            return Err(crate::AgExplorerError::Embedding(format!(
                "expected {EMBEDDING_DIM}d embedding, got {}d",
                first.len()
            )));
        }
        let mut out = [0.0_f32; EMBEDDING_DIM];
        out.copy_from_slice(&first);
        Ok(out)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchQuery {
    pub text: String,
    pub categories: Vec<SkillCategory>,
    pub detected_stack: Vec<String>,
    pub include_critical: bool,
    pub limit: usize,
}

impl Default for SearchQuery {
    fn default() -> Self {
        Self {
            text: String::new(),
            categories: Vec::new(),
            detected_stack: Vec::new(),
            include_critical: false,
            limit: 20,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RankedSkill {
    pub skill: IndexedSkill,
    pub score: f64,
    pub fts_rank: Option<usize>,
    pub vec_rank: Option<usize>,
}

/// Sanitizes arbitrary user text into a safe FTS5 MATCH query with domain synonym expansion.
/// Never emits unmatched quotes, stray FTS5 operators, or syntax-breaking punctuation.
pub fn sanitize_fts5_query(raw: &str) -> String {
    let tokens = expanded_query_tokens(raw);
    if tokens.is_empty() {
        return String::new();
    }
    tokens
        .into_iter()
        .map(|tok| format!("\"{tok}\""))
        .collect::<Vec<_>>()
        .join(" OR ")
}

pub fn hybrid_search(
    conn: &Connection,
    embedder: &dyn Embedder,
    q: &SearchQuery,
) -> Result<Vec<RankedSkill>> {
    let limit = q.limit.max(1);
    let candidate_pool = (limit * 8).max(80);

    let sanitized_fts = sanitize_fts5_query(&q.text);
    let mut fts_ranks: HashMap<i64, usize> = HashMap::new();

    if !sanitized_fts.is_empty() {
        let mut stmt = conn.prepare(
            "SELECT rowid, bm25(skills_fts) AS rank
             FROM skills_fts
             WHERE skills_fts MATCH ?1
             ORDER BY rank
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![sanitized_fts, candidate_pool as i64], |row| {
            row.get::<_, i64>(0)
        })?;
        for (rank_idx, rowid_res) in rows.enumerate() {
            fts_ranks.insert(rowid_res?, rank_idx);
        }
    }

    let mut vec_ranks: HashMap<i64, usize> = HashMap::new();
    if !q.text.trim().is_empty() {
        let query_vec = embedder.embed(&q.text)?;
        let query_bytes = embedding_to_le_bytes(&query_vec);
        let mut stmt = conn.prepare(
            "SELECT rowid, distance
             FROM skills_vec
             WHERE embedding MATCH ?1 AND k = ?2
             ORDER BY distance",
        )?;
        let rows = stmt.query_map(params![query_bytes, candidate_pool as i64], |row| {
            row.get::<_, i64>(0)
        })?;
        for (rank_idx, rowid_res) in rows.enumerate() {
            vec_ranks.insert(rowid_res?, rank_idx);
        }
    }

    let mut candidate_ids: BTreeSet<i64> = BTreeSet::new();
    candidate_ids.extend(fts_ranks.keys().copied());
    candidate_ids.extend(vec_ranks.keys().copied());

    let skills_by_rowid: HashMap<i64, IndexedSkill> = if candidate_ids.is_empty() {
        load_fallback_skills(conn, candidate_pool)?
            .into_iter()
            .collect()
    } else {
        let ids: Vec<i64> = candidate_ids.iter().copied().collect();
        load_skills_by_rowids(conn, &ids)?
    };

    let stack_lower: Vec<String> = q
        .detected_stack
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    let mut ranked = Vec::new();
    for (rowid, skill) in skills_by_rowid {
        // Locked Decision #4: Critical skills are hidden by default.
        if !q.include_critical && skill.verdict == Verdict::Critical {
            continue;
        }

        if !q.categories.is_empty() {
            let matches_cat = q.categories.contains(&skill.primary_category)
                || skill
                    .secondary_categories
                    .iter()
                    .any(|c| q.categories.contains(c));
            if !matches_cat {
                continue;
            }
        }

        let fts_rank = fts_ranks.get(&rowid).copied();
        let vec_rank = vec_ranks.get(&rowid).copied();

        let rrf_fts = fts_rank
            .map(|r| 1.0 / (RRF_K + r as f64 + 1.0))
            .unwrap_or(0.0);
        let rrf_vec = vec_rank
            .map(|r| 1.0 / (RRF_K + r as f64 + 1.0))
            .unwrap_or(0.0);

        let trust_boost = match skill.trust_tier {
            TrustTier::OfficialVendor => 0.018,
            TrustTier::AuditedCommunity => 0.009,
            TrustTier::UnverifiedCommunity => 0.0,
        };

        let stack_boost = compute_stack_boost(&skill, &stack_lower);

        let security_adj = match skill.verdict {
            Verdict::Clean => 0.0,
            Verdict::Caution => -0.001,
            Verdict::Flagged => -0.012,
            Verdict::Critical => -0.025,
        };

        let popularity_tiebreak = ((skill.stars as f64 + 1.0).ln() * 0.0002).min(0.002);
        let score =
            rrf_fts + rrf_vec + trust_boost + stack_boost + security_adj + popularity_tiebreak;

        ranked.push(RankedSkill {
            skill,
            score,
            fts_rank,
            vec_rank,
        });
    }

    ranked.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.skill.id.cmp(&b.skill.id))
    });
    ranked.truncate(limit);
    Ok(ranked)
}

fn compute_stack_boost(skill: &IndexedSkill, stack_lower: &[String]) -> f64 {
    if stack_lower.is_empty() {
        return 0.0;
    }
    let haystack = format!(
        "{} {} {}",
        skill.name.to_ascii_lowercase(),
        skill.description.to_ascii_lowercase(),
        skill
            .topics
            .iter()
            .map(|t| t.to_ascii_lowercase())
            .collect::<Vec<_>>()
            .join(" ")
    );
    let matches = stack_lower
        .iter()
        .filter(|needle| haystack.contains(needle.as_str()))
        .count();
    (matches as f64 * 0.005).min(0.015)
}

fn expanded_query_tokens(raw: &str) -> Vec<String> {
    let pre = raw
        .to_ascii_lowercase()
        .replace("c++", " cpp ")
        .replace("c#", " csharp ")
        .replace("f#", " fsharp ")
        .replace("node.js", " nodejs ")
        .replace("next.js", " nextjs ");

    let mut seen = BTreeSet::new();
    let mut out = Vec::new();

    for part in pre.split(|c: char| !c.is_ascii_alphanumeric()) {
        if part.is_empty() {
            continue;
        }
        // Filter standalone FTS5 boolean operators.
        if matches!(part, "and" | "or" | "not" | "near") {
            continue;
        }
        if seen.insert(part.to_string()) {
            out.push(part.to_string());
        }
        for &syn in synonyms_for(part) {
            if seen.insert(syn.to_string()) {
                out.push(syn.to_string());
            }
        }
    }

    out
}

fn synonyms_for(token: &str) -> &'static [&'static str] {
    match token {
        "auth" | "authn" | "authz" => &["oauth", "jwt", "authentication"],
        "postgres" | "pg" => &["postgresql", "sql"],
        "a11y" => &["accessibility", "wcag", "aria"],
        "ts" => &["typescript"],
        "js" => &["javascript"],
        "k8s" => &["kubernetes"],
        "cpp" => &["cmake", "cxx"],
        "docs" => &["documentation", "readme", "openapi"],
        "sec" | "appsec" => &["security", "owasp", "audit"],
        _ => &[],
    }
}

fn fnv1a_hash(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
