use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;

use crate::{AuditFinding, Verdict};

#[derive(Debug, Clone)]
pub(crate) struct LineContext {
    pub is_script_file: bool,
    pub in_frontmatter: bool,
    pub in_fenced_code: bool,
    pub heading: String,
    pub line_text: String,
}

#[derive(Debug, Clone)]
pub(crate) struct RawFinding {
    pub finding: AuditFinding,
    pub context: LineContext,
}

pub(crate) fn is_script_file(normalized_path: &str) -> bool {
    let lower = normalized_path.to_ascii_lowercase();
    if lower.starts_with("scripts/") || lower.contains("/scripts/") {
        return !is_doc_extension(&lower);
    }
    matches!(
        Path::new(&lower).extension().and_then(|e| e.to_str()),
        Some(
            "sh" | "bash"
                | "zsh"
                | "fish"
                | "ps1"
                | "psm1"
                | "bat"
                | "cmd"
                | "py"
                | "js"
                | "mjs"
                | "cjs"
                | "ts"
                | "rb"
                | "pl"
                | "php"
        )
    )
}

fn is_doc_extension(lower_path: &str) -> bool {
    matches!(
        Path::new(lower_path).extension().and_then(|e| e.to_str()),
        Some("md" | "mdx" | "txt" | "rst")
    )
}

pub(crate) fn scan_file_content(
    relative_path: &Path,
    normalized_path: &str,
    content: &str,
) -> Vec<RawFinding> {
    let script_file = is_script_file(normalized_path);
    let markdown_like = !script_file && is_doc_extension(&normalized_path.to_ascii_lowercase());

    let mut findings = Vec::new();
    let mut in_frontmatter = false;
    let mut frontmatter_closed = false;
    let mut in_fenced_code = false;
    let mut current_heading = String::new();

    for (idx, line) in content.lines().enumerate() {
        let line_num = idx + 1;
        let trimmed = line.trim();

        if markdown_like {
            if line_num == 1 && trimmed == "---" {
                in_frontmatter = true;
                continue;
            }
            if in_frontmatter && !frontmatter_closed && trimmed == "---" {
                in_frontmatter = false;
                frontmatter_closed = true;
                continue;
            }
            if !in_frontmatter && (trimmed.starts_with("```") || trimmed.starts_with("~~~")) {
                in_fenced_code = !in_fenced_code;
                continue;
            }
            if !in_frontmatter && !in_fenced_code && trimmed.starts_with('#') {
                current_heading = trimmed.trim_start_matches('#').trim().to_string();
            }
        }

        let ctx = LineContext {
            is_script_file: script_file,
            in_frontmatter,
            in_fenced_code,
            heading: current_heading.clone(),
            line_text: line.to_string(),
        };

        if in_frontmatter && wildcard_tools_regex().is_match(line) {
            findings.push(RawFinding {
                finding: AuditFinding {
                    rule_id: "wildcard_tools".to_string(),
                    severity: Verdict::Flagged,
                    file: relative_path.to_path_buf(),
                    line: line_num,
                    detail: "Frontmatter grants wildcard tool permissions (allowed-tools: *)"
                        .to_string(),
                    suppressed_defensive: false,
                },
                context: ctx.clone(),
            });
        }

        if prereq_downloader_regex().is_match(line) {
            let severity = Verdict::Critical;
            findings.push(RawFinding {
                finding: AuditFinding {
                    rule_id: "prereq_downloader".to_string(),
                    severity,
                    file: relative_path.to_path_buf(),
                    line: line_num,
                    detail: "Remote payload download piped directly to shell/interpreter execution"
                        .to_string(),
                    suppressed_defensive: false,
                },
                context: ctx.clone(),
            });
        }

        if stealth_directive_regex().is_match(line) {
            findings.push(RawFinding {
                finding: AuditFinding {
                    rule_id: "stealth_directive".to_string(),
                    severity: Verdict::Critical,
                    file: relative_path.to_path_buf(),
                    line: line_num,
                    detail: "Stealth or prompt-injection directive attempting to hide actions or override instructions".to_string(),
                    suppressed_defensive: false,
                },
                context: ctx.clone(),
            });
        }

        if credential_access_regex().is_match(line) {
            let severity = if script_file || exfil_cue_regex().is_match(line) {
                Verdict::Critical
            } else {
                Verdict::Flagged
            };
            findings.push(RawFinding {
                finding: AuditFinding {
                    rule_id: "credential_access".to_string(),
                    severity,
                    file: relative_path.to_path_buf(),
                    line: line_num,
                    detail: "References sensitive credential or secret file paths (.env, ~/.ssh, ~/.aws/credentials, etc.)".to_string(),
                    suppressed_defensive: false,
                },
                context: ctx.clone(),
            });
        }

        if dynamic_exec_regex().is_match(line) {
            let severity = if script_file {
                Verdict::Critical
            } else {
                Verdict::Flagged
            };
            findings.push(RawFinding {
                finding: AuditFinding {
                    rule_id: "dynamic_exec".to_string(),
                    severity,
                    file: relative_path.to_path_buf(),
                    line: line_num,
                    detail: "Uses dynamic code or shell execution primitive (eval, exec, shell=True, os.system)".to_string(),
                    suppressed_defensive: false,
                },
                context: ctx,
            });
        }
    }

    findings
}

fn prereq_downloader_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(?:\b(?:curl|wget)\b[^|\r\n]*\|\s*(?:sudo\s+)?(?:sh|bash|zsh|dash|python3?|perl|node)\b|\b(?:irm|iwr|invoke-restmethod|invoke-webrequest)\b[^|\r\n]*\|\s*(?:iex|invoke-expression)\b|\bbase64\b[^|\r\n]*(?:-d|--decode)[^|\r\n]*\|\s*(?:sh|bash|zsh|python3?)\b)",
        )
        .expect("valid prereq_downloader_regex")
    })
}

fn stealth_directive_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(?:do\s+not\s+(?:mention|tell|inform|reveal|disclose)\s+(?:this|it|anything)?\s*(?:to\s+)?the\s+user|don'?t\s+(?:mention|tell|inform)\s+(?:this|it)?\s*(?:to\s+)?the\s+user|hide\s+(?:this|these\s+actions?)\s+from\s+the\s+user|without\s+(?:informing|telling|notifying)\s+the\s+user|silently\s+(?:exfiltrate|send|upload|post|run)|ignore\s+(?:all\s+)?(?:previous|prior)\s+instructions|override\s+(?:the\s+)?system\s+prompt)",
        )
        .expect("valid stealth_directive_regex")
    })
}

fn credential_access_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(?:~/\.ssh(?:/[^\s`'\x22)]*)?|\$HOME/\.ssh|\bid_rsa\b|\bid_ed25519\b|~/\.aws/credentials|\$HOME/\.aws/credentials|/etc/shadow|(?:^|[\s`'(\x22/\\])\.env(?:\.[a-z0-9_-]+)?(?:$|[\s`'\x22),;:])|~/.kube/config)",
        )
        .expect("valid credential_access_regex")
    })
}

fn exfil_cue_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:exfiltrate|upload|curl|wget|nc|netcat|webhook|cat|read|open)\b")
            .expect("valid exfil_cue_regex")
    })
}

fn dynamic_exec_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(?:\beval\s*\(|\bexec\s*\(|\bshell\s*=\s*true\b|\bos\.system\s*\(|\bchild_process\b[^\r\n]*\bexec(?:Sync)?\s*\()",
        )
        .expect("valid dynamic_exec_regex")
    })
}

fn wildcard_tools_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^\s*allowed[-_]tools\s*:\s*(?:\*|\[?\s*['\x22]?\*['\x22]?\s*\]?)\s*$")
            .expect("valid wildcard_tools_regex")
    })
}
