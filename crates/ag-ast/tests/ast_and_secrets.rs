use std::fs;
use std::path::Path;

use ag_ast::{
    redact_secrets, scan_workspace_with_home, shannon_entropy, skeletonize_file, AgAstError,
    LanguageKind, RedactionKind, REDACTED_PLACEHOLDER,
};
use tempfile::TempDir;

#[test]
fn test_skeletonize_ts_python_rust_go_preserves_signatures_and_drops_bodies() {
    // TypeScript multi-function sample
    let ts_src = r#"/**
 * Billing domain summary returned by invoice services.
 */
export interface BillingSummary {
    userId: string;
    totalCents: number;
}

/**
 * Compute final invoice total including tax and discounts.
 */
export async function calculateTotal(items: Array<{ priceCents: number; qty: number }>, taxRate: number): Promise<number> {
    let subtotal = 0;
    for (const item of items) {
        if (item.qty <= 0) {
            throw new Error("quantity must be positive");
        }
        subtotal += item.priceCents * item.qty;
    }
    const tax = Math.round(subtotal * taxRate);
    const discount = subtotal > 10000 ? 500 : 0;
    console.log("computed invoice total", { subtotal, tax, discount });
    return subtotal + tax - discount;
}

export class InvoiceService {
    private readonly currency: string;

    /** Create an invoice service bound to a currency. */
    constructor(currency: string) {
        if (!currency) {
            throw new Error("currency required");
        }
        this.currency = currency.toUpperCase();
        console.log("initialized service for", this.currency);
    }

    public async createInvoice(userId: string, totalCents: number): Promise<BillingSummary> {
        const auditRecord = { userId, totalCents, currency: this.currency };
        const serialized = JSON.stringify(auditRecord);
        if (serialized.length === 0) {
            throw new Error("serialization error");
        }
        return { userId, totalCents };
    }
}
"#;
    let ts_res = skeletonize_file(Path::new("src/billing.ts"), ts_src).expect("ts skeletonize");
    assert_eq!(ts_res.language, LanguageKind::TypeScript);
    assert!(ts_res.skeleton.contains("export interface BillingSummary"));
    assert!(ts_res
        .skeleton
        .contains("export async function calculateTotal"));
    assert!(ts_res.skeleton.contains("Promise<number>"));
    assert!(ts_res.skeleton.contains("Compute final invoice total"));
    assert!(ts_res.skeleton.contains("export class InvoiceService"));
    assert!(ts_res.skeleton.contains("public async createInvoice"));
    assert!(!ts_res.skeleton.contains("quantity must be positive"));
    assert!(!ts_res.skeleton.contains("computed invoice total"));
    assert!(!ts_res.skeleton.contains("serialization error"));
    assert!(
        ts_res.reduction_ratio >= 0.50,
        "TS reduction ratio {} < 0.50\nskeleton:\n{}",
        ts_res.reduction_ratio,
        ts_res.skeleton
    );

    // Python multi-function sample
    let py_src = r#""""Workspace prompt budget utilities."""

from typing import List, Optional

class BudgetPlanner:
    """Calculates prompt token budgets across repository files."""

    def __init__(self, max_tokens: int, reserve_ratio: float = 0.15) -> None:
        """Initialize planner with token limits."""
        if max_tokens <= 0:
            raise ValueError("max_tokens must be positive")
        self.max_tokens = max_tokens
        self.reserve_ratio = reserve_ratio
        self._allocated = 0
        self._history: List[int] = []

    def allocate_slice(self, file_paths: List[str], priority: int) -> Optional[int]:
        """Allocate tokens for a priority tier."""
        available = int(self.max_tokens * (1.0 - self.reserve_ratio)) - self._allocated
        if available <= 0:
            return None
        requested = sum(len(path) * 4 for path in file_paths) + priority * 32
        granted = min(available, requested)
        self._allocated += granted
        self._history.append(granted)
        return granted
"#;
    let py_res = skeletonize_file(Path::new("planner.py"), py_src).expect("py skeletonize");
    assert_eq!(py_res.language, LanguageKind::Python);
    assert!(py_res.skeleton.contains("class BudgetPlanner:"));
    assert!(py_res
        .skeleton
        .contains("Calculates prompt token budgets across repository files."));
    assert!(py_res
        .skeleton
        .contains("def __init__(self, max_tokens: int, reserve_ratio: float = 0.15) -> None:"));
    assert!(py_res.skeleton.contains(
        "def allocate_slice(self, file_paths: List[str], priority: int) -> Optional[int]:"
    ));
    assert!(py_res
        .skeleton
        .contains("Allocate tokens for a priority tier."));
    assert!(!py_res.skeleton.contains("max_tokens must be positive"));
    assert!(!py_res.skeleton.contains("self._history.append"));
    assert!(
        py_res.reduction_ratio >= 0.50,
        "Python reduction ratio {} < 0.50\nskeleton:\n{}",
        py_res.reduction_ratio,
        py_res.skeleton
    );

    // Rust multi-function sample
    let rs_src = r#"/// Configuration for repository scanning.
#[derive(Debug, Clone)]
pub struct ScanConfig {
    pub max_depth: usize,
    pub follow_symlinks: bool,
}

impl ScanConfig {
    /// Build a default scan configuration with safe limits.
    pub fn with_max_depth(max_depth: usize) -> Self {
        let clamped = max_depth.clamp(1, 64);
        let follow = false;
        let _debug_banner = format!("depth={clamped}, follow={follow}");
        Self {
            max_depth: clamped,
            follow_symlinks: follow,
        }
    }

    /// Validate configuration invariants before scanning.
    pub fn validate(&self) -> Result<(), String> {
        if self.max_depth == 0 {
            return Err("max_depth cannot be zero".to_string());
        }
        if self.follow_symlinks && self.max_depth > 16 {
            return Err("deep symlink traversal disabled".to_string());
        }
        Ok(())
    }
}
"#;
    let rs_res = skeletonize_file(Path::new("src/config.rs"), rs_src).expect("rs skeletonize");
    assert_eq!(rs_res.language, LanguageKind::Rust);
    assert!(rs_res.skeleton.contains("pub struct ScanConfig"));
    assert!(rs_res
        .skeleton
        .contains("Build a default scan configuration with safe limits."));
    assert!(rs_res
        .skeleton
        .contains("pub fn with_max_depth(max_depth: usize) -> Self"));
    assert!(rs_res
        .skeleton
        .contains("pub fn validate(&self) -> Result<(), String>"));
    assert!(!rs_res.skeleton.contains("max_depth cannot be zero"));
    assert!(!rs_res.skeleton.contains("deep symlink traversal disabled"));
    assert!(
        rs_res.reduction_ratio >= 0.50,
        "Rust reduction ratio {} < 0.50\nskeleton:\n{}",
        rs_res.reduction_ratio,
        rs_res.skeleton
    );

    // Go multi-function sample
    let go_src = r#"package engine

// TokenBudget tracks allocated model tokens.
type TokenBudget struct {
	Limit int
	Used  int
}

// Remaining returns unused tokens clamped at zero.
func (b *TokenBudget) Remaining() int {
	if b == nil {
		println("nil budget receiver")
		return 0
	}
	left := b.Limit - b.Used
	if left < 0 {
		left = 0
		println("budget exhausted; clamping to zero")
	}
	return left
}

// TryConsume attempts to reserve delta tokens and reports success.
func (b *TokenBudget) TryConsume(delta int) bool {
	if b == nil {
		panic("nil budget receiver")
	}
	if delta < 0 {
		panic("negative token consumption")
	}
	if b.Used+delta > b.Limit {
		println("token limit exceeded for request")
		return false
	}
	b.Used += delta
	println("consumed tokens:", delta, "remaining:", b.Limit-b.Used)
	return true
}

// Reset clears used counters and records audit metadata.
func (b *TokenBudget) Reset(reason string) int {
	if b == nil {
		return 0
	}
	previous := b.Used
	if reason == "" {
		reason = "manual_reset"
	}
	println("resetting budget:", reason, "previous usage:", previous)
	b.Used = 0
	return previous
}
"#;
    let go_res = skeletonize_file(Path::new("budget.go"), go_src).expect("go skeletonize");
    assert_eq!(go_res.language, LanguageKind::Go);
    assert!(go_res.skeleton.contains("type TokenBudget struct"));
    assert!(go_res
        .skeleton
        .contains("Remaining returns unused tokens clamped at zero."));
    assert!(go_res
        .skeleton
        .contains("func (b *TokenBudget) Remaining() int"));
    assert!(go_res
        .skeleton
        .contains("func (b *TokenBudget) TryConsume(delta int) bool"));
    assert!(go_res
        .skeleton
        .contains("func (b *TokenBudget) Reset(reason string) int"));
    assert!(!go_res.skeleton.contains("negative token consumption"));
    assert!(!go_res.skeleton.contains("token limit exceeded"));
    assert!(!go_res.skeleton.contains("manual_reset"));
    assert!(
        go_res.reduction_ratio >= 0.50,
        "Go reduction ratio {} < 0.50\nskeleton:\n{}",
        go_res.reduction_ratio,
        go_res.skeleton
    );
}

#[test]
fn test_skeletonize_rust_traits_and_python_async_decorators() {
    let rs_trait = r#"pub trait ContextCompressor {
    fn language_name(&self) -> &'static str;

    fn compress_default(&self, source: &str) -> String {
        let trimmed = source.trim();
        let lines: Vec<&str> = trimmed.lines().collect();
        lines.join("\n")
    }
}
"#;
    let rs_res = skeletonize_file(Path::new("compressor.rs"), rs_trait).expect("rust trait");
    assert!(rs_res
        .skeleton
        .contains("fn language_name(&self) -> &'static str;"));
    assert!(rs_res
        .skeleton
        .contains("fn compress_default(&self, source: &str) -> String { ... }"));
    assert!(!rs_res.skeleton.contains("trimmed.lines()"));

    let py_async = r#"from dataclasses import dataclass

@dataclass
class SkillSummary:
    name: str
    tokens: int

@cached_result
async def load_skill_async(skill_path: str) -> SkillSummary:
    """Load skill asynchronously."""
    raw = open(skill_path, "r", encoding="utf-8").read()
    lines = raw.splitlines()
    return SkillSummary(name=skill_path, tokens=len(lines))
"#;
    let py_res = skeletonize_file(Path::new("loader.py"), py_async).expect("py async");
    assert!(py_res.skeleton.contains("@dataclass"));
    assert!(py_res.skeleton.contains("@cached_result"));
    assert!(py_res
        .skeleton
        .contains("async def load_skill_async(skill_path: str) -> SkillSummary:"));
    assert!(py_res.skeleton.contains("Load skill asynchronously."));
    assert!(!py_res.skeleton.contains("raw.splitlines()"));
}

#[test]
fn test_skeletonize_java_tsx_js_and_unsupported_extension() {
    let java_src = r#"package dev.antigravity.ast;

/**
 * Summarizes prompt compilation telemetry.
 */
public class TelemetryRecorder {
    private final String workspaceId;

    public TelemetryRecorder(String workspaceId) {
        if (workspaceId == null || workspaceId.isBlank()) {
            throw new IllegalArgumentException("workspaceId required");
        }
        this.workspaceId = workspaceId.trim();
    }

    public int recordTokens(int promptTokens, int completionTokens) {
        int total = Math.max(0, promptTokens) + Math.max(0, completionTokens);
        System.out.println(this.workspaceId + ":" + total);
        return total;
    }
}
"#;
    let java_res =
        skeletonize_file(Path::new("TelemetryRecorder.java"), java_src).expect("java skeletonize");
    assert_eq!(java_res.language, LanguageKind::Java);
    assert!(java_res.skeleton.contains("public class TelemetryRecorder"));
    assert!(java_res
        .skeleton
        .contains("public TelemetryRecorder(String workspaceId)"));
    assert!(java_res
        .skeleton
        .contains("public int recordTokens(int promptTokens, int completionTokens)"));
    assert!(!java_res.skeleton.contains("workspaceId required"));
    assert!(!java_res.skeleton.contains("System.out.println"));

    let tsx_src = r#"export interface CardProps {
    title: string;
}

export function Card(props: CardProps): JSX.Element {
    const label = props.title.trim().toUpperCase();
    return <div className="card">{label}</div>;
}
"#;
    let tsx_res = skeletonize_file(Path::new("Card.tsx"), tsx_src).expect("tsx skeletonize");
    assert_eq!(tsx_res.language, LanguageKind::Tsx);
    assert!(tsx_res.skeleton.contains("export interface CardProps"));
    assert!(tsx_res
        .skeleton
        .contains("export function Card(props: CardProps): JSX.Element"));
    assert!(!tsx_res.skeleton.contains("toUpperCase"));

    let js_src = r#"export function greetUser(name) {
    const cleaned = String(name).trim();
    return `Hello, ${cleaned}!`;
}
"#;
    let js_res = skeletonize_file(Path::new("greet.js"), js_src).expect("js skeletonize");
    assert_eq!(js_res.language, LanguageKind::JavaScript);
    assert!(js_res.skeleton.contains("export function greetUser(name)"));
    assert!(!js_res.skeleton.contains("cleaned"));

    let err = skeletonize_file(Path::new("README.md"), "# Hello").unwrap_err();
    assert!(matches!(err, AgAstError::UnsupportedLanguage { .. }));
}

#[test]
fn test_secret_redactor_catches_env_and_high_entropy_preserves_code() {
    let random_high_entropy = "aB3dE6gH9jK2mN5pQ8sT1vW4yZ7cF0iL3oR6uX9a";
    assert_eq!(random_high_entropy.len(), 40);
    assert!(
        shannon_entropy(random_high_entropy) >= 4.75,
        "test fixture entropy was {}",
        shannon_entropy(random_high_entropy)
    );

    let input = format!(
        r#"AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY
API_KEY=demo-secret-key-987654321
const RUNTIME_TOKEN = "{random_high_entropy}";

// Normal code signatures and paths must remain intact:
pub fn build_workspace_snapshot(root_dir: &str) -> Result<WorkspaceSnapshot, SnapshotError> {{
    let config_path = "crates/ag-ast/src/skeleton.rs";
    let api_key: String = load_from_keyring("workspace_default_profile");
    Ok(WorkspaceSnapshot::from_path(root_dir, config_path, api_key))
}}
"#
    );

    let report = redact_secrets(&input);
    assert!(
        report.redaction_count >= 3,
        "expected >= 3 redactions, got {}: {:?}",
        report.redaction_count,
        report.matches
    );
    assert!(report.sanitized_text.contains(REDACTED_PLACEHOLDER));
    assert!(!report
        .sanitized_text
        .contains("wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"));
    assert!(!report.sanitized_text.contains("demo-secret-key-987654321"));
    assert!(!report.sanitized_text.contains(random_high_entropy));

    // Normal AST signatures, type names, file paths, and low-entropy identifiers stay intact.
    assert!(report
        .sanitized_text
        .contains("pub fn build_workspace_snapshot(root_dir: &str) -> Result<WorkspaceSnapshot, SnapshotError>"));
    assert!(report
        .sanitized_text
        .contains("crates/ag-ast/src/skeleton.rs"));
    assert!(report.sanitized_text.contains("workspace_default_profile"));
    assert!(report
        .sanitized_text
        .contains("let api_key: String = load_from_keyring"));
}

#[test]
fn test_secret_redactor_catches_bearer_private_key_provider_keys_without_false_positives() {
    let input = r#"Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U
OPENAI_TOKEN="sk-proj-abc123def456ghi789jkl012mno345"
GEMINI_TOKEN=AIzaSyDummyKeyValue1234567890abcdefg
GITHUB_PAT=ghp_1234567890abcdef1234567890abcdef1234
AWS_KEY=AKIAIOSFODNN7EXAMPLE

-----BEGIN RSA PRIVATE KEY-----
MIIEowIBAAKCAQEAv7FakeKeyDataNotReal1234567890abcdef
-----END RSA PRIVATE KEY-----

export interface SkeletonOptions {
    preserveComments: boolean;
    sourceFilePath: string;
    endpointUrl: string;
    longIdentifierName: string;
}
export function computeCharacterReductionRatio(originalChars: number, skeletonChars: number): number {
    const endpoint = "https://api.example.com/v1/workspaces/default/snapshots";
    const filePath = "crates/ag-ast/src/very_long_submodule_name/skeleton.rs";
    const className = "AbstractSingletonProxyFactoryBeanImplementation";
    return 1 - skeletonChars / originalChars;
}
"#;

    let report = redact_secrets(input);
    assert!(report.redaction_count >= 6);
    assert!(!report.sanitized_text.contains("dozjgNryP4J3jVmNHl0w5N"));
    assert!(!report
        .sanitized_text
        .contains("sk-proj-abc123def456ghi789jkl012mno345"));
    assert!(!report
        .sanitized_text
        .contains("AIzaSyDummyKeyValue1234567890abcdefg"));
    assert!(!report
        .sanitized_text
        .contains("ghp_1234567890abcdef1234567890abcdef1234"));
    assert!(!report.sanitized_text.contains("AKIAIOSFODNN7EXAMPLE"));
    assert!(!report
        .sanitized_text
        .contains("MIIEowIBAAKCAQEAv7FakeKeyDataNotReal"));
    assert!(report
        .sanitized_text
        .contains("export interface SkeletonOptions"));
    assert!(report
        .sanitized_text
        .contains("export function computeCharacterReductionRatio(originalChars: number, skeletonChars: number): number"));
    assert!(report
        .sanitized_text
        .contains("https://api.example.com/v1/workspaces/default/snapshots"));
    assert!(report
        .sanitized_text
        .contains("crates/ag-ast/src/very_long_submodule_name/skeleton.rs"));
    assert!(report
        .sanitized_text
        .contains("AbstractSingletonProxyFactoryBeanImplementation"));
    assert!(report
        .matches
        .iter()
        .any(|m| m.kind == RedactionKind::PrivateKeyBlock));
    assert!(report
        .matches
        .iter()
        .any(|m| m.kind == RedactionKind::BearerToken));
    assert!(report
        .matches
        .iter()
        .any(|m| m.kind == RedactionKind::ProviderKey));
}

#[test]
fn test_workspace_scanner_respects_gitignore_and_discovers_antigravity_files() {
    let workspace = TempDir::new().expect("temp workspace");
    let home = TempDir::new().expect("temp home");
    let root = workspace.path();

    // .gitignore rules (tested WITHOUT .git directory to ensure require_git(false) works)
    fs::write(root.join(".gitignore"), "ignored_dir/\n*.secret\n").unwrap();

    // Ignored files that MUST NOT appear
    fs::create_dir_all(root.join("ignored_dir")).unwrap();
    fs::write(root.join("ignored_dir/hidden.rs"), "pub fn skipped() {}").unwrap();
    fs::write(root.join("credentials.secret"), "TOP_SECRET=123").unwrap();

    // Normal source files
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();

    // Antigravity & instruction files + dependency manifests
    fs::write(root.join("GEMINI.md"), "# Gemini Instructions").unwrap();
    fs::write(root.join("AGENTS.md"), "# Agent Instructions").unwrap();
    fs::create_dir_all(root.join("plugin")).unwrap();
    fs::write(root.join("plugin/mcp_config.json"), "{}").unwrap();
    fs::write(root.join("Cargo.toml"), "[package]\nname = \"demo\"").unwrap();
    fs::write(root.join("package.json"), "{\"name\":\"demo\"}").unwrap();
    fs::write(root.join("pyproject.toml"), "[project]\nname = \"demo\"").unwrap();

    // Workspace skill under .agents/skills/
    fs::create_dir_all(root.join(".agents/skills/prompt-engineer")).unwrap();
    fs::write(
        root.join(".agents/skills/prompt-engineer/SKILL.md"),
        "---\nname: prompt-engineer\n---\n",
    )
    .unwrap();

    // Global skill under ~/.gemini/config/skills/
    fs::create_dir_all(home.path().join(".gemini/config/skills/rust-expert")).unwrap();
    fs::write(
        home.path()
            .join(".gemini/config/skills/rust-expert/SKILL.md"),
        "---\nname: rust-expert\n---\n",
    )
    .unwrap();

    let snapshot =
        scan_workspace_with_home(root, Some(home.path())).expect("scan workspace should succeed");

    // Ignored files excluded
    assert!(!snapshot
        .files
        .iter()
        .any(|p| p.to_string_lossy().contains("ignored_dir")));
    assert!(!snapshot
        .files
        .iter()
        .any(|p| p.to_string_lossy().contains("credentials.secret")));

    // Non-ignored files included
    assert!(snapshot
        .files
        .iter()
        .any(|p| p == Path::new("src/main.rs") || p == Path::new("src\\main.rs")));

    // Antigravity files discovered
    let ag_strs: Vec<String> = snapshot
        .antigravity_files
        .iter()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .collect();
    assert!(ag_strs.contains(&"GEMINI.md".to_string()));
    assert!(ag_strs.contains(&"AGENTS.md".to_string()));
    assert!(ag_strs.contains(&"plugin/mcp_config.json".to_string()));

    // Manifests discovered
    let manifest_strs: Vec<String> = snapshot
        .manifests
        .iter()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .collect();
    assert!(manifest_strs.contains(&"Cargo.toml".to_string()));
    assert!(manifest_strs.contains(&"package.json".to_string()));
    assert!(manifest_strs.contains(&"pyproject.toml".to_string()));

    // Workspace skills discovered
    let ws_skill_strs: Vec<String> = snapshot
        .workspace_skills
        .iter()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .collect();
    assert!(ws_skill_strs.contains(&".agents/skills/prompt-engineer/SKILL.md".to_string()));

    // Global skills discovered
    assert_eq!(snapshot.global_skills.len(), 1);
    assert!(snapshot.global_skills[0]
        .to_string_lossy()
        .replace('\\', "/")
        .ends_with(".gemini/config/skills/rust-expert/SKILL.md"));
}

#[test]
fn test_secret_redactor_preserves_comparison_and_arrow_operators() {
    let safe_ops = r#"if (TOKEN === expected) {
    return matchToken(TOKEN => TOKEN);
}
if (API_KEY == expected_key) {
    return true;
}
"#;
    let safe_report = redact_secrets(safe_ops);
    assert_eq!(
        safe_report.redaction_count, 0,
        "unexpected redactions in comparison/arrow expressions: {:?}",
        safe_report.matches
    );
    assert_eq!(safe_report.sanitized_text, safe_ops);

    let literal_cmp = r#"if API_KEY == "my_secret_123" {
    return true;
}
if (api_key === "another_secret_456") {
    return true;
}
"#;
    let cmp_report = redact_secrets(literal_cmp);
    assert_eq!(cmp_report.redaction_count, 2);
    assert!(!cmp_report.sanitized_text.contains("my_secret_123"));
    assert!(!cmp_report.sanitized_text.contains("another_secret_456"));
    assert!(cmp_report
        .sanitized_text
        .contains("if API_KEY == \"[REDACTED_SECRET]\""));
    assert!(cmp_report
        .sanitized_text
        .contains("if (api_key === \"[REDACTED_SECRET]\")"));
}

#[test]
fn test_public_structs_serialize_to_json() {
    let report = ag_ast::RedactionReport {
        sanitized_text: "ok".to_string(),
        redaction_count: 0,
        matches: vec![],
    };
    let json = serde_json::to_string(&report).expect("serialize report");
    assert!(json.contains("\"sanitized_text\":\"ok\""));

    let missing = ag_ast::scan_workspace(Path::new("/nonexistent/ag-ast-workspace-path"));
    assert!(matches!(missing, Err(AgAstError::Io { .. })));
}
