use std::fs;
use std::path::PathBuf;

use ag_prompt::{
    compile_prompt, count_tokens_offline, CompileRequest, HarnessStrategy, TargetMode,
    TokenProvider,
};
use tempfile::TempDir;

fn base_req(goal: &str) -> CompileRequest {
    CompileRequest {
        raw_goal: goal.to_string(),
        workspace_root: None,
        selected_files: Vec::new(),
        mode: TargetMode::AntigravityAgent,
        installed_skills: Vec::new(),
        provider_hint: TokenProvider::Gemini,
    }
}

#[test]
fn test_harness_routing_maps_all_five_task_patterns() {
    // 1. Underspecified / risky -> PlanGrillMe (/plan + /grill-me)
    let risky = compile_prompt(&base_req(
        "Redesign our authentication and billing migration architecture — requirements are still ambiguous and risky.",
    ))
    .expect("compile risky goal");
    assert_eq!(risky.strategy, HarnessStrategy::PlanGrillMe);
    assert!(
        risky.prompt_text.contains("/plan") && risky.prompt_text.contains("/grill-me"),
        "expected /plan and /grill-me directives:\n{}",
        risky.prompt_text
    );

    // 2. Broad multi-module -> Swarm (/swarm + disjoint @worker slices + @verifier)
    let swarm = compile_prompt(&CompileRequest {
        raw_goal: "Refactor across all modules in parallel: frontend, backend API, and database schema migrations.".to_string(),
        selected_files: vec![
            PathBuf::from("apps/web/src/app.tsx"),
            PathBuf::from("services/api/src/routes.rs"),
            PathBuf::from("crates/db/src/schema.rs"),
            PathBuf::from("crates/auth/src/jwt.rs"),
        ],
        ..base_req("")
    })
    .expect("compile swarm goal");
    assert_eq!(swarm.strategy, HarnessStrategy::Swarm);
    assert!(
        swarm.prompt_text.contains("/swarm")
            && swarm.prompt_text.contains("@worker")
            && swarm.prompt_text.contains("@verifier"),
        "expected /swarm with @worker and @verifier:\n{}",
        swarm.prompt_text
    );

    // 3. Targeted bug fix -> SingleAgent (@file + MUST/NEVER + verify command)
    let bugfix = compile_prompt(&CompileRequest {
        raw_goal: "Fix the off-by-one bug in pagination offset calculation.".to_string(),
        selected_files: vec![PathBuf::from("src/pagination.rs")],
        ..base_req("")
    })
    .expect("compile single-agent bugfix");
    assert_eq!(bugfix.strategy, HarnessStrategy::SingleAgent);
    assert!(
        bugfix.prompt_text.contains("@src/pagination.rs")
            && bugfix.prompt_text.contains("MUST")
            && bugfix.prompt_text.contains("NEVER"),
        "expected @file + MUST/NEVER constraints:\n{}",
        bugfix.prompt_text
    );

    // 4. Long thread / context rollover -> CompactHandoff (/compact / /handoff)
    let handoff = compile_prompt(&base_req(
        "This thread is getting very long and hitting the context window limit; compact and create a handoff summary to continue cleanly.",
    ))
    .expect("compile compact/handoff goal");
    assert_eq!(handoff.strategy, HarnessStrategy::CompactHandoff);
    assert!(
        handoff.prompt_text.contains("/compact") && handoff.prompt_text.contains("/handoff"),
        "expected /compact and /handoff directives:\n{}",
        handoff.prompt_text
    );

    // 5. Domain workflow matching installed skill -> SkillWorkflow
    let skill = compile_prompt(&CompileRequest {
        raw_goal: "Deploy the static SPA using firebase-hosting-basics workflow.".to_string(),
        installed_skills: vec![
            "firebase-hosting-basics".to_string(),
            "flutter-add-widget-test".to_string(),
        ],
        ..base_req("")
    })
    .expect("compile skill workflow");
    assert_eq!(skill.strategy, HarnessStrategy::SkillWorkflow);
    assert!(
        skill.prompt_text.contains("firebase-hosting-basics"),
        "expected explicit installed skill identifier:\n{}",
        skill.prompt_text
    );
}

#[test]
fn test_cache_prefix_ordering_places_static_before_dynamic_and_bans_timestamps() {
    let dir = TempDir::new().expect("tempdir");
    fs::write(
        dir.path().join("AGENTS.md"),
        "# Project Rules\nTimestamp: 2026-12-04T03:00:00Z\nSession ID: sess_9876543210\nMUST run cargo test before finishing.\nNEVER commit secrets.\n",
    )
    .expect("write AGENTS.md");
    fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .expect("write Cargo.toml");
    fs::create_dir_all(dir.path().join("src")).expect("mkdir src");
    fs::write(
        dir.path().join("src/lib.rs"),
        "pub fn add(a: i32, b: i32) -> i32 { a + b }\n",
    )
    .expect("write lib.rs");

    let compiled = compile_prompt(&CompileRequest {
        raw_goal: "Fix integer overflow check in add() at 2026-12-04T03:15:22Z.".to_string(),
        workspace_root: Some(dir.path().to_path_buf()),
        selected_files: vec![dir.path().join("src/lib.rs")],
        mode: TargetMode::AntigravityAgent,
        installed_skills: Vec::new(),
        provider_hint: TokenProvider::Claude,
    })
    .expect("compile with workspace");

    assert!(compiled.cache_prefix_valid, "cache prefix must be valid");

    let text = &compiled.prompt_text;
    let idx_rules = text
        .find("## Static Rules & Architecture")
        .expect("static rules section");
    let idx_refs = text
        .find("## Target References")
        .expect("target references section");
    let idx_constraints = text
        .find("## Constraints & Verification")
        .expect("constraints section");
    let idx_delta = text
        .find("## User Task Delta")
        .expect("user task delta section");

    assert!(
        idx_rules < idx_refs && idx_refs < idx_constraints && idx_constraints < idx_delta,
        "strict cache-prefix ordering violated:\n{text}"
    );

    // Critical constraints header / rules must appear within the first 30% of the prompt.
    let first_30_pct = &text[..(text.len() * 30 / 100).max(1)];
    assert!(
        first_30_pct.contains("MUST") || first_30_pct.contains("Static Rules"),
        "expected critical static constraints in first 30% of prompt:\n{first_30_pct}"
    );

    // Volatile timestamps & session IDs must be stripped from the cacheable prefix (everything before User Task Delta).
    let prefix = &text[..idx_delta];
    assert!(
        !prefix.contains("2026-12-04T03:00:00Z"),
        "ISO timestamp leaked into cacheable prefix:\n{prefix}"
    );
    assert!(
        !prefix.contains("sess_9876543210"),
        "session ID leaked into cacheable prefix:\n{prefix}"
    );
}

#[test]
fn test_dual_mode_emits_at_mentions_for_agent_and_redacted_ast_skeletons_for_no_agent() {
    let dir = TempDir::new().expect("tempdir");
    fs::create_dir_all(dir.path().join("src")).expect("mkdir src");
    let ts_path = dir.path().join("src/client.ts");
    let fake_secret = "AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY";
    fs::write(
        &ts_path,
        format!(
            r#"/**
 * Fetches billing invoices from the API.
 */
export async function fetchInvoices(accountId: string): Promise<string[]> {{
    const secret = "{fake_secret}";
    const res = await fetch(`/api/${{accountId}}`, {{ headers: {{ Authorization: secret }} }});
    const rows = await res.json();
    return rows.map((r: any) => String(r.id));
}}
"#
        ),
    )
    .expect("write client.ts");

    // 1. AntigravityAgent mode -> @file mentions, no raw function body paste.
    let agent = compile_prompt(&CompileRequest {
        raw_goal: "Fix retry handling in fetchInvoices.".to_string(),
        workspace_root: Some(dir.path().to_path_buf()),
        selected_files: vec![ts_path.clone()],
        mode: TargetMode::AntigravityAgent,
        installed_skills: Vec::new(),
        provider_hint: TokenProvider::Gemini,
    })
    .expect("compile agent mode");
    assert!(
        agent.prompt_text.contains("@src/client.ts"),
        "Agent mode must emit @file mention:\n{}",
        agent.prompt_text
    );
    assert!(
        !agent.prompt_text.contains("wJalrXUtnFEMI"),
        "Agent mode must never leak secret"
    );

    // 2. NoAgentDesktop mode -> AST skeleton + mandatory secret redaction (including raw_goal secrets!).
    let no_agent = compile_prompt(&CompileRequest {
        raw_goal: format!("Fix retry handling in fetchInvoices using {fake_secret}"),
        workspace_root: Some(dir.path().to_path_buf()),
        selected_files: vec![ts_path],
        mode: TargetMode::NoAgentDesktop,
        installed_skills: Vec::new(),
        provider_hint: TokenProvider::OpenAi,
    })
    .expect("compile no-agent mode");

    assert!(
        no_agent
            .prompt_text
            .contains("export async function fetchInvoices(accountId: string): Promise<string[]>"),
        "No-Agent mode must preserve AST signature:\n{}",
        no_agent.prompt_text
    );
    assert!(
        !no_agent.prompt_text.contains("rows.map"),
        "No-Agent mode must elide function body:\n{}",
        no_agent.prompt_text
    );
    assert!(
        !no_agent.prompt_text.contains("wJalrXUtnFEMI"),
        "No-Agent mode must redact secrets before output:\n{}",
        no_agent.prompt_text
    );
    assert!(
        no_agent.prompt_text.contains("[REDACTED_SECRET]"),
        "No-Agent mode must substitute [REDACTED_SECRET]:\n{}",
        no_agent.prompt_text
    );
    assert!(
        no_agent.redaction_count >= 1,
        "expected redaction_count >= 1, got {}",
        no_agent.redaction_count
    );
}

#[test]
fn test_offline_token_counter_marks_claude_and_gemini_as_estimates_and_tracks_cache_minimums() {
    let short_text = "Fix the bug in src/lib.rs and run cargo test.";

    let openai_short = count_tokens_offline(short_text, TokenProvider::OpenAi);
    assert!(!openai_short.is_estimate, "OpenAI o200k_base is exact");
    assert_eq!(openai_short.cache_window.min_tokens, 1024);
    assert_eq!(openai_short.cache_window.max_min_tokens, 1024);
    assert!(!openai_short.meets_cache_minimum);
    assert!(openai_short.tokens > 0);

    let claude_short = count_tokens_offline(short_text, TokenProvider::Claude);
    assert!(
        claude_short.is_estimate,
        "Claude offline count must be marked as estimate"
    );
    assert!(claude_short.disclaimer.is_some());
    assert_eq!(claude_short.cache_window.min_tokens, 512);
    assert_eq!(claude_short.cache_window.max_min_tokens, 4096);
    assert!(!claude_short.meets_cache_minimum);

    let gemini_short = count_tokens_offline(short_text, TokenProvider::Gemini);
    assert!(
        gemini_short.is_estimate,
        "Gemini offline count must be marked as estimate"
    );
    assert!(gemini_short.disclaimer.is_some());
    assert_eq!(gemini_short.cache_window.min_tokens, 2048);
    assert_eq!(gemini_short.cache_window.max_min_tokens, 4096);
    assert!(!gemini_short.meets_cache_minimum);

    // Long prompt crossing all vendor cache minimums (> 2,048 tokens).
    let long_text =
        "architecture constraint verification deterministic prompt caching ".repeat(400);
    let openai_long = count_tokens_offline(&long_text, TokenProvider::OpenAi);
    let claude_long = count_tokens_offline(&long_text, TokenProvider::Claude);
    let gemini_long = count_tokens_offline(&long_text, TokenProvider::Gemini);
    assert!(openai_long.meets_cache_minimum);
    assert!(claude_long.meets_cache_minimum);
    assert!(gemini_long.meets_cache_minimum);
}
