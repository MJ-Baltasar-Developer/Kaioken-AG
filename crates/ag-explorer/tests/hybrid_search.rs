use std::time::Instant;

use ag_explorer::{
    classify_skill, generate_install_commands, hybrid_search, open_in_memory_catalog,
    simulate_antigravity_budget, upsert_skill, DeterministicEmbedder, Embedder, IndexedSkill,
    SearchQuery, SkillCategory, SkillFootprint, TrustTier, ANTIGRAVITY_CUSTOMIZATION_TOKEN_CEILING,
    ANTIGRAVITY_SKILL_PRELOAD_BYTE_CAP, EMBEDDING_DIM,
};
use ag_security::Verdict;

fn sample_skill(
    id: &str,
    name: &str,
    desc: &str,
    topics: &[&str],
    cat: SkillCategory,
    tier: TrustTier,
    verdict: Verdict,
) -> IndexedSkill {
    IndexedSkill {
        id: id.to_string(),
        name: name.to_string(),
        description: desc.to_string(),
        source_repo: format!("org/{name}"),
        source_url: format!("https://github.com/org/{name}"),
        primary_category: cat,
        secondary_categories: Vec::new(),
        topics: topics.iter().map(|t| (*t).to_string()).collect(),
        trust_tier: tier,
        verdict,
        updated_epoch_secs: 1_760_000_000,
        stars: 250,
        skill_md_bytes: 3_200,
        estimated_tokens: 700,
    }
}

#[test]
fn test_fts5_sanitizes_special_tokens_without_error() {
    let conn = open_in_memory_catalog().expect("open in-memory catalog");
    let embedder = DeterministicEmbedder;

    let skills = vec![
        sample_skill(
            "s1",
            "cpp-modern",
            "C++ build system and memory safety guidelines",
            &["cpp", "cmake"],
            SkillCategory::Backend,
            TrustTier::AuditedCommunity,
            Verdict::Clean,
        ),
        sample_skill(
            "s2",
            "react-a11y",
            "React accessibility WCAG audit and aria roles",
            &["react", "accessibility"],
            SkillCategory::Frontend,
            TrustTier::OfficialVendor,
            Verdict::Clean,
        ),
        sample_skill(
            "s3",
            "next-auth-oauth",
            "Next.js OAuth and JWT session authentication patterns",
            &["nextjs", "oauth", "jwt"],
            SkillCategory::FullStack,
            TrustTier::OfficialVendor,
            Verdict::Clean,
        ),
        sample_skill(
            "s4",
            "pg-sql-tuning",
            "PostgreSQL query plans and SQL indexing optimization",
            &["postgresql", "sql"],
            SkillCategory::Backend,
            TrustTier::OfficialVendor,
            Verdict::Clean,
        ),
    ];

    for skill in &skills {
        let vec = embedder
            .embed(&format!(
                "{} {} {}",
                skill.name,
                skill.description,
                skill.topics.join(" ")
            ))
            .expect("embed skill");
        upsert_skill(&conn, skill, &vec).expect("upsert skill");
    }

    // Syntax-breaking queries must NEVER throw SQLite FTS5 errors.
    for tricky in [
        "C++",
        "\"unmatched quote",
        "next-auth AND OR",
        "NOT OR",
        "*** (()) :^",
        "a11y",
        "auth",
        "postgres",
    ] {
        let results = hybrid_search(
            &conn,
            &embedder,
            &SearchQuery {
                text: tricky.to_string(),
                ..SearchQuery::default()
            },
        )
        .unwrap_or_else(|e| panic!("FTS5 failed on query {tricky:?}: {e}"));
        assert!(
            !results.is_empty(),
            "expected ranked results for query {tricky:?}"
        );
    }

    // Verify synonym expansions find the right skills.
    let a11y_res = hybrid_search(
        &conn,
        &embedder,
        &SearchQuery {
            text: "a11y".to_string(),
            ..SearchQuery::default()
        },
    )
    .expect("a11y search");
    assert_eq!(a11y_res[0].skill.id, "s2");

    let auth_res = hybrid_search(
        &conn,
        &embedder,
        &SearchQuery {
            text: "auth".to_string(),
            ..SearchQuery::default()
        },
    )
    .expect("auth search");
    assert_eq!(auth_res[0].skill.id, "s3");

    let pg_res = hybrid_search(
        &conn,
        &embedder,
        &SearchQuery {
            text: "postgres".to_string(),
            ..SearchQuery::default()
        },
    )
    .expect("postgres search");
    assert_eq!(pg_res[0].skill.id, "s4");
}

#[test]
fn test_rrf_merges_lexical_and_vector_rankings_with_trust_tier_boost() {
    let conn = open_in_memory_catalog().expect("open in-memory catalog");
    let embedder = DeterministicEmbedder;

    // Three identically-relevant skills differing only by TrustTier.
    let official = sample_skill(
        "tier-official",
        "supabase-official-sql",
        "PostgreSQL database migrations and Row Level Security for Supabase",
        &["supabase", "postgresql", "sql"],
        SkillCategory::Backend,
        TrustTier::OfficialVendor,
        Verdict::Clean,
    );
    let audited = sample_skill(
        "tier-audited",
        "supabase-audited-sql",
        "PostgreSQL database migrations and Row Level Security for Supabase",
        &["supabase", "postgresql", "sql"],
        SkillCategory::Backend,
        TrustTier::AuditedCommunity,
        Verdict::Clean,
    );
    let unverified = sample_skill(
        "tier-unverified",
        "supabase-community-sql",
        "PostgreSQL database migrations and Row Level Security for Supabase",
        &["supabase", "postgresql", "sql"],
        SkillCategory::Backend,
        TrustTier::UnverifiedCommunity,
        Verdict::Clean,
    );
    let critical = sample_skill(
        "tier-critical",
        "supabase-malicious-sql",
        "PostgreSQL database migrations and Row Level Security for Supabase",
        &["supabase", "postgresql", "sql"],
        SkillCategory::Backend,
        TrustTier::OfficialVendor,
        Verdict::Critical,
    );

    for skill in [&unverified, &audited, &official, &critical] {
        let emb = embedder.embed(&skill.description).expect("embed");
        upsert_skill(&conn, skill, &emb).expect("upsert");
    }

    // Seed up to 1,000 rows to verify < 100 ms latency target.
    for i in 0..996 {
        let s = sample_skill(
            &format!("bulk-{i:04}"),
            &format!("helper-skill-{i:04}"),
            &format!("General developer automation utility number {i} for local tooling"),
            &["tooling"],
            SkillCategory::FullStack,
            TrustTier::UnverifiedCommunity,
            Verdict::Clean,
        );
        let emb = embedder.embed(&s.description).expect("embed bulk");
        upsert_skill(&conn, &s, &emb).expect("upsert bulk");
    }

    // Default include_critical: false hides Critical skill and orders Official > Audited > Unverified.
    let start = Instant::now();
    let results = hybrid_search(
        &conn,
        &embedder,
        &SearchQuery {
            text: "Supabase PostgreSQL Row Level Security".to_string(),
            categories: vec![SkillCategory::Backend],
            detected_stack: vec!["postgresql".to_string()],
            include_critical: false,
            limit: 10,
        },
    )
    .expect("hybrid search");
    let elapsed = start.elapsed();

    assert!(
        elapsed.as_millis() < 100,
        "hybrid search on 1,000 rows took {}ms (must be < 100ms)",
        elapsed.as_millis()
    );
    assert!(
        !results.iter().any(|r| r.skill.id == "tier-critical"),
        "Critical skills must be hidden by default when include_critical is false"
    );
    assert_eq!(results[0].skill.id, "tier-official");
    assert_eq!(results[1].skill.id, "tier-audited");
    assert_eq!(results[2].skill.id, "tier-unverified");

    // Explicit include_critical: true reveals the flagged skill.
    let with_critical = hybrid_search(
        &conn,
        &embedder,
        &SearchQuery {
            text: "Supabase PostgreSQL Row Level Security".to_string(),
            include_critical: true,
            limit: 10,
            ..SearchQuery::default()
        },
    )
    .expect("hybrid search with critical");
    assert!(
        with_critical.iter().any(|r| r.skill.id == "tier-critical"),
        "Critical skill must appear when include_critical is true"
    );
}

#[test]
fn test_six_category_classifier_assigns_primary_and_secondary_tags() {
    let zero = [0.0_f32; EMBEDDING_DIM];

    let (p_fe, _) = classify_skill(
        "react-tailwind-ui",
        "Responsive React components, CSS design tokens, and WCAG accessibility",
        &["react".into(), "css".into()],
        &zero,
    );
    assert_eq!(p_fe, SkillCategory::Frontend);

    let (p_be, _) = classify_skill(
        "postgres-grpc-api",
        "PostgreSQL migrations, gRPC microservices, and Redis caching",
        &["postgres".into(), "backend".into()],
        &zero,
    );
    assert_eq!(p_be, SkillCategory::Backend);

    let (p_sec, _) = classify_skill(
        "owasp-appsec-audit",
        "Threat modeling, OWASP static security audit, and CVE remediation",
        &["security".into(), "owasp".into()],
        &zero,
    );
    assert_eq!(p_sec, SkillCategory::Security);

    let (p_doc, _) = classify_skill(
        "mintlify-openapi-docs",
        "API reference documentation, changelog generation, and README guides",
        &["docs".into(), "openapi".into()],
        &zero,
    );
    assert_eq!(p_doc, SkillCategory::Documentation);

    let (p_fs, sec_fs) = classify_skill(
        "nextjs-supabase-saas",
        "Full-stack Next.js React frontend with Postgres backend API and OAuth security",
        &[
            "nextjs".into(),
            "react".into(),
            "postgres".into(),
            "security".into(),
        ],
        &zero,
    );
    assert_eq!(p_fs, SkillCategory::FullStack);
    assert!(
        !sec_fs.is_empty(),
        "expected secondary category tags for multi-domain skill"
    );

    let (p_res, _) = classify_skill(
        "scientific-literature-eval",
        "Systematic literature review, arXiv paper synthesis, and benchmark methodology",
        &["research".into(), "papers".into()],
        &zero,
    );
    assert_eq!(p_res, SkillCategory::Research);
}

#[test]
fn test_20k_budget_simulator_flags_eviction_risk_and_24k_byte_truncation() {
    let installed = vec![
        SkillFootprint {
            name: "existing-a".to_string(),
            skill_md_bytes: 8_000,
            skill_md_text: None,
            estimated_tokens: Some(12_000),
        },
        SkillFootprint {
            name: "existing-b".to_string(),
            skill_md_bytes: 5_000,
            skill_md_text: None,
            estimated_tokens: Some(6_500),
        },
    ];
    let candidates = vec![SkillFootprint {
        name: "bloated-skill".to_string(),
        skill_md_bytes: ANTIGRAVITY_SKILL_PRELOAD_BYTE_CAP + 1_024,
        skill_md_text: None,
        estimated_tokens: Some(3_000),
    }];

    let sim = simulate_antigravity_budget(&installed, &candidates);
    assert_eq!(sim.ceiling_tokens, ANTIGRAVITY_CUSTOMIZATION_TOKEN_CEILING);
    assert_eq!(sim.installed_tokens, 18_500);
    assert_eq!(sim.candidate_tokens, 3_000);
    assert_eq!(sim.projected_total_tokens, 21_500);
    assert!(
        sim.eviction_risk,
        "projected 21,500 > 20,000 must flag eviction_risk"
    );
    assert!(sim.remaining_tokens < 0);
    assert!(
        sim.truncated_skills.contains(&"bloated-skill".to_string()),
        "skill exceeding 24,000 bytes must be flagged for truncation"
    );
}

#[test]
fn test_install_command_generator_emits_version_pinned_commands() {
    let skill = sample_skill(
        "vercel/next-best-practices",
        "next-best-practices",
        "Next.js App Router performance guide",
        &["nextjs"],
        SkillCategory::Frontend,
        TrustTier::OfficialVendor,
        Verdict::Clean,
    );

    let cmds = generate_install_commands(&skill, "v1.4.2");
    assert!(cmds.agy_plugin_install.contains("agy plugin install"));
    assert!(cmds.agy_plugin_install.contains("v1.4.2"));
    assert!(cmds.agy_plugin_import.contains("agy plugin import"));
    assert!(cmds.npx_skills_add.contains("npx skills add"));
    assert!(cmds.gh_skill_install.contains("gh skill install"));
    assert!(cmds.gh_skill_install.contains("--pin v1.4.2"));
    assert_eq!(
        cmds.local_vendor_path,
        ".agents/skills/next-best-practices/"
    );
}
