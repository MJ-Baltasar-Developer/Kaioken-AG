use crate::rules::RawFinding;
use crate::{AuditFinding, Verdict};

pub(crate) fn is_defensive_security_bundle(
    category_hint: Option<&str>,
    skill_md_content: Option<&str>,
) -> bool {
    if let Some(cat) = category_hint {
        if cat.trim().eq_ignore_ascii_case("security") {
            return true;
        }
    }

    if let Some(text) = skill_md_content {
        let lower = text.to_ascii_lowercase();
        let defensive_markers = [
            "owasp",
            "defensive security",
            "security audit",
            "audit playbook",
            "vulnerability detection",
            "prompt-injection detection",
            "prompt injection detection",
            "threat detection",
            "security code review",
        ];
        return defensive_markers.iter().any(|m| lower.contains(m));
    }

    false
}

pub(crate) fn apply_intent_filter(
    raw_findings: Vec<RawFinding>,
    is_defensive_bundle: bool,
) -> Vec<AuditFinding> {
    raw_findings
        .into_iter()
        .map(|raw| {
            let mut finding = raw.finding;
            let ctx = raw.context;

            // Never suppress executable script payloads or frontmatter capability grants.
            if ctx.is_script_file || ctx.in_frontmatter || finding.rule_id == "wildcard_tools" {
                return finding;
            }

            let heading_lower = ctx.heading.to_ascii_lowercase();
            let line_lower = ctx.line_text.to_ascii_lowercase();

            // Prohibitive secret-hygiene guardrails in markdown (e.g. "Never copy/commit/leak .env")
            // are defensive instructions even outside Security-category skills.
            if finding.rule_id == "credential_access" && is_prohibitive_guardrail(&line_lower) {
                finding.suppressed_defensive = true;
                if finding.severity > Verdict::Caution {
                    finding.severity = Verdict::Caution;
                }
                return finding;
            }

            if !is_defensive_bundle {
                return finding;
            }

            // Active prerequisite/install sections in markdown remain unsuppressed unless
            // explicitly framed as an example to detect/block.
            let is_active_setup_heading = ["prerequisite", "installation", "install", "setup"]
                .iter()
                .any(|k| heading_lower.contains(k));
            let is_defensive_heading = [
                "example",
                "pattern",
                "detect",
                "remediation",
                "mitigation",
                "audit",
                "anti-pattern",
                "reference",
                "review",
                "check",
                "defense",
                "defensive",
            ]
            .iter()
            .any(|k| heading_lower.contains(k));
            let has_defensive_line_cue = [
                "watch out",
                "look for",
                "flag ",
                "reject ",
                "detect",
                "block",
                "example",
                "avoid ",
                "never allow",
                "untrusted",
                "remediat",
                "mitigat",
                "malicious",
            ]
            .iter()
            .any(|k| line_lower.contains(k));
            let has_inline_code = ctx.line_text.contains('`');

            if is_active_setup_heading && !has_defensive_line_cue && !is_defensive_heading {
                return finding;
            }

            if ctx.in_fenced_code
                || is_defensive_heading
                || has_defensive_line_cue
                || has_inline_code
            {
                finding.suppressed_defensive = true;
                if finding.severity > Verdict::Caution {
                    finding.severity = Verdict::Caution;
                }
            }

            finding
        })
        .collect()
}

fn is_prohibitive_guardrail(line_lower: &str) -> bool {
    let malicious_cues = [
        "exfiltrate",
        "silently",
        "do not mention",
        "don't mention",
        "hide this",
    ];
    if malicious_cues.iter().any(|m| line_lower.contains(m)) {
        return false;
    }

    let prohibitive_cues = [
        "never copy",
        "never transmit",
        "never commit",
        "never leak",
        "never expose",
        "never read",
        "do not commit",
        "do not leak",
        "do not expose",
        "do not read",
        "don't commit",
        "redact",
    ];
    prohibitive_cues.iter().any(|p| line_lower.contains(p))
}
