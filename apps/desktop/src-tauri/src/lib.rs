use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ag_ast::{scan_workspace, WorkspaceSnapshot};
use ag_explorer::{
    hybrid_search, load_ui_state, open_catalog_db, save_ui_state, simulate_antigravity_budget,
    upsert_skill, BudgetSimulation, Connection, DeterministicEmbedder, Embedder, RankedSkill,
    SearchQuery, SkillFootprint,
};
use ag_indexer::sources::github::curated_seed_skills;
use ag_prompt::{compile_prompt, CompileRequest, CompiledPrompt};
use ag_security::{audit_skill_bundle, AuditReport};

/// Direct Rust IPC state backing the Tauri v2 desktop shell (zero stdio overhead, 100% offline).
pub struct DesktopState {
    catalog: Mutex<Connection>,
}

impl DesktopState {
    pub fn open_offline(db_path: &Path) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = open_catalog_db(db_path).map_err(|e| e.to_string())?;
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM skills", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if count == 0 {
            let embedder = DeterministicEmbedder;
            conn.execute_batch("BEGIN IMMEDIATE;")
                .map_err(|e| e.to_string())?;
            for skill in curated_seed_skills() {
                let text = format!(
                    "{} {} {}",
                    skill.name,
                    skill.description,
                    skill.topics.join(" ")
                );
                let vec = embedder.embed(&text).map_err(|e| e.to_string())?;
                upsert_skill(&conn, &skill, &vec).map_err(|e| e.to_string())?;
            }
            conn.execute_batch("COMMIT;").map_err(|e| e.to_string())?;
        }
        Ok(Self {
            catalog: Mutex::new(conn),
        })
    }

    pub fn compile_prompt_ipc(&self, req: &CompileRequest) -> Result<CompiledPrompt, String> {
        compile_prompt(req).map_err(|e| e.to_string())
    }

    pub fn scan_workspace_ipc(&self, root: &Path) -> Result<WorkspaceSnapshot, String> {
        scan_workspace(root).map_err(|e| e.to_string())
    }

    pub fn search_skills_ipc(&self, query: &SearchQuery) -> Result<Vec<RankedSkill>, String> {
        let conn = self
            .catalog
            .lock()
            .map_err(|e| format!("catalog lock poisoned: {e}"))?;
        let embedder = DeterministicEmbedder;
        hybrid_search(&conn, &embedder, query).map_err(|e| e.to_string())
    }

    pub fn audit_skill_ipc(
        &self,
        bundle_dir: &Path,
        category_hint: Option<&str>,
    ) -> Result<AuditReport, String> {
        audit_skill_bundle(bundle_dir, category_hint).map_err(|e| e.to_string())
    }

    pub fn simulate_budget_ipc(
        &self,
        installed: &[SkillFootprint],
        candidates: &[SkillFootprint],
    ) -> BudgetSimulation {
        simulate_antigravity_budget(installed, candidates)
    }

    pub fn persist_state_ipc(&self, key: &str, value_json: &str) -> Result<(), String> {
        let conn = self
            .catalog
            .lock()
            .map_err(|e| format!("catalog lock poisoned: {e}"))?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        save_ui_state(&conn, key, value_json, now).map_err(|e| e.to_string())
    }

    pub fn load_state_ipc(&self, key: &str) -> Result<Option<String>, String> {
        let conn = self
            .catalog
            .lock()
            .map_err(|e| format!("catalog lock poisoned: {e}"))?;
        load_ui_state(&conn, key).map_err(|e| e.to_string())
    }
}

pub fn default_desktop_db_path() -> PathBuf {
    std::env::var("AG_DATA_DIR")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("ag-suite-desktop"))
        .join("catalog.db")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ag_prompt::{TargetMode, TokenProvider};
    use tempfile::TempDir;

    #[test]
    fn desktop_runs_100_percent_offline_no_agent_mode_and_persists_state() {
        let dir = TempDir::new().expect("tempdir");
        let db_path = dir.path().join("catalog.db");
        let state = DesktopState::open_offline(&db_path).expect("open offline desktop state");

        // 1. Offline No-Agent Mode prompt compilation with secret redaction.
        let src_file = dir.path().join("service.rs");
        std::fs::write(
            &src_file,
            "pub fn connect() -> bool {\n    let key = \"AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY\";\n    !key.is_empty()\n}\n",
        )
        .expect("write fixture");

        let compiled = state
            .compile_prompt_ipc(&CompileRequest {
                raw_goal: "Fix connection retry loop in connect()".to_string(),
                workspace_root: Some(dir.path().to_path_buf()),
                selected_files: vec![src_file],
                mode: TargetMode::NoAgentDesktop,
                installed_skills: Vec::new(),
                provider_hint: TokenProvider::Gemini,
            })
            .expect("compile offline");
        assert!(compiled.cache_prefix_valid);
        assert!(compiled.prompt_text.contains("pub fn connect() -> bool"));
        assert!(!compiled.prompt_text.contains("wJalrXUtnFEMI"));

        // 2. Offline catalog search works immediately on seeded catalog.db.
        let hits = state
            .search_skills_ipc(&SearchQuery {
                text: "security audit".to_string(),
                ..SearchQuery::default()
            })
            .expect("offline search");
        assert!(!hits.is_empty());

        // 3. Eager SQLite persistence round-trip.
        state
            .persist_state_ipc("desktop.theme", "\"dark\"")
            .expect("persist state");
        assert_eq!(
            state.load_state_ipc("desktop.theme").expect("load state"),
            Some("\"dark\"".to_string())
        );
    }
}
