use std::collections::HashMap;
use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

pub const REDACTED_PLACEHOLDER: &str = "[REDACTED_SECRET]";
pub const DEFAULT_ENTROPY_THRESHOLD: f64 = 4.75;

/// Category of secret pattern detected by [`redact_secrets`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RedactionKind {
    PrivateKeyBlock,
    BearerToken,
    ProviderKey,
    EnvAssignment,
    HighEntropyToken,
}

/// Byte span and classification of a single secret redaction in the original input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactionMatch {
    pub kind: RedactionKind,
    pub start: usize,
    pub end: usize,
}

/// Result returned by [`redact_secrets`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RedactionReport {
    pub sanitized_text: String,
    pub redaction_count: usize,
    pub matches: Vec<RedactionMatch>,
}

/// Computes Shannon entropy `H(s) = -sum(p_i * log2(p_i))` over characters of `input`.
pub fn shannon_entropy(input: &str) -> f64 {
    let mut counts = HashMap::<char, usize>::new();
    let mut total = 0usize;
    for ch in input.chars() {
        *counts.entry(ch).or_insert(0) += 1;
        total += 1;
    }
    if total <= 1 {
        return 0.0;
    }
    let total_f = total as f64;
    let entropy: f64 = counts
        .values()
        .map(|&count| {
            let p = count as f64 / total_f;
            -p * p.log2()
        })
        .sum();
    entropy.max(0.0)
}

/// Redacts `.env`/credential patterns, private keys, bearer tokens, provider keys, and high-entropy tokens (`H >= 4.75`).
pub fn redact_secrets(input: &str) -> RedactionReport {
    let mut candidates: Vec<RedactionMatch> = Vec::new();

    // 1. Private key blocks
    for m in private_key_regex().find_iter(input) {
        push_non_overlapping(
            &mut candidates,
            RedactionKind::PrivateKeyBlock,
            m.start(),
            m.end(),
        );
    }
    for m in unterminated_private_key_regex().find_iter(input) {
        push_non_overlapping(
            &mut candidates,
            RedactionKind::PrivateKeyBlock,
            m.start(),
            m.end(),
        );
    }

    // 2. Bearer authorization tokens
    for caps in bearer_regex().captures_iter(input) {
        if let Some(tok) = caps.get(1) {
            if tok.as_str().len() >= 6 && tok.as_str() != "REDACTED_SECRET" {
                push_non_overlapping(
                    &mut candidates,
                    RedactionKind::BearerToken,
                    tok.start(),
                    tok.end(),
                );
            }
        }
    }

    // 3. Common provider keys and JWTs
    for m in provider_key_regex().find_iter(input) {
        if is_likely_provider_key(m.as_str()) {
            push_non_overlapping(
                &mut candidates,
                RedactionKind::ProviderKey,
                m.start(),
                m.end(),
            );
        }
    }

    // 4. `.env` and credential literal assignments
    for caps in env_assignment_regex().captures_iter(input) {
        let key = caps.get(1).map_or("", |m| m.as_str());
        if let Some(val) = caps.get(2).or_else(|| caps.get(3)).or_else(|| caps.get(4)) {
            if is_redactable_assignment_value(key, val.as_str()) {
                push_non_overlapping(
                    &mut candidates,
                    RedactionKind::EnvAssignment,
                    val.start(),
                    val.end(),
                );
            }
        }
    }
    for caps in quoted_secret_assignment_regex().captures_iter(input) {
        if let Some(val) = caps.get(1).or_else(|| caps.get(2)) {
            if is_redactable_quoted_value(val.as_str()) {
                push_non_overlapping(
                    &mut candidates,
                    RedactionKind::EnvAssignment,
                    val.start(),
                    val.end(),
                );
            }
        }
    }

    // 5. High-entropy candidate tokens (`H >= 4.75`)
    for m in high_entropy_candidate_regex().find_iter(input) {
        let token = m.as_str();
        if token.chars().count() < 27 {
            continue;
        }
        if overlaps_any(&candidates, m.start(), m.end()) {
            continue;
        }
        if is_false_positive_token(input, m.start(), m.end(), token) {
            continue;
        }
        if shannon_entropy(token) >= DEFAULT_ENTROPY_THRESHOLD {
            candidates.push(RedactionMatch {
                kind: RedactionKind::HighEntropyToken,
                start: m.start(),
                end: m.end(),
            });
        }
    }

    candidates.sort_by_key(|m| m.start);

    let mut sanitized_text = String::with_capacity(input.len());
    let mut last = 0usize;
    for m in &candidates {
        if m.start < last || m.end > input.len() {
            continue;
        }
        sanitized_text.push_str(&input[last..m.start]);
        sanitized_text.push_str(REDACTED_PLACEHOLDER);
        last = m.end;
    }
    sanitized_text.push_str(&input[last..]);

    RedactionReport {
        sanitized_text,
        redaction_count: candidates.len(),
        matches: candidates,
    }
}

fn overlaps_any(matches: &[RedactionMatch], start: usize, end: usize) -> bool {
    matches.iter().any(|m| start < m.end && end > m.start)
}

fn push_non_overlapping(
    matches: &mut Vec<RedactionMatch>,
    kind: RedactionKind,
    start: usize,
    end: usize,
) {
    if start < end && !overlaps_any(matches, start, end) {
        matches.push(RedactionMatch { kind, start, end });
    }
}

fn is_likely_provider_key(token: &str) -> bool {
    if let Some(rest) = token.strip_prefix("sk-") {
        // Avoid matching CSS/Tailwind hyphenated lowercase class names like `sk-loading-indicator-bar`.
        token
            .bytes()
            .any(|b| b.is_ascii_digit() || b.is_ascii_uppercase())
            || token.starts_with("sk-proj-")
            || token.starts_with("sk-ant-")
            || token.starts_with("sk-svcacct-")
            || token.starts_with("sk-live-")
            || token.starts_with("sk-test-")
            || (!rest.contains('-') && rest.len() >= 20)
    } else {
        true
    }
}

fn is_placeholder_or_template(trimmed: &str) -> bool {
    trimmed.is_empty()
        || trimmed == REDACTED_PLACEHOLDER
        || trimmed.starts_with('$')
        || trimmed.starts_with('<')
        || trimmed.starts_with('{')
}

fn is_redactable_assignment_value(key: &str, value: &str) -> bool {
    let trimmed = value.trim();
    if is_placeholder_or_template(trimmed)
        || trimmed.starts_with('=')
        || trimmed.starts_with('>')
        || trimmed.contains('(')
    {
        return false;
    }

    if matches!(
        trimmed.to_ascii_lowercase().as_str(),
        "true"
            | "false"
            | "null"
            | "none"
            | "undefined"
            | "string"
            | "str"
            | "number"
            | "bool"
            | "boolean"
            | "int"
            | "usize"
    ) {
        return false;
    }

    if trimmed.starts_with("process.env.")
        || trimmed.starts_with("os.environ")
        || trimmed.starts_with("std::env")
        || trimmed.starts_with("env::var")
    {
        return false;
    }

    if key == "DATABASE_URL" {
        return trimmed.contains("://") && trimmed.contains('@');
    }

    true
}

fn is_redactable_quoted_value(value: &str) -> bool {
    let trimmed = value.trim();
    !is_placeholder_or_template(trimmed) && !trimmed.chars().any(char::is_whitespace)
}

fn is_false_positive_token(input: &str, start: usize, end: usize, token: &str) -> bool {
    if token.contains("REDACTED_SECRET") {
        return true;
    }

    // Pure lowercase + `-` / `_` identifiers are never treated as high-entropy secrets.
    if token
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b == b'_' || b == b'-')
    {
        return true;
    }

    // Inspect surrounding text on the same line to avoid flagging URLs or file paths.
    let line_prefix = match input[..start].rfind('\n') {
        Some(idx) => &input[idx + 1..start],
        None => &input[..start],
    };
    let tail = &input[end..];

    // Preceded by a URL scheme or path prefix without whitespace/quotes.
    let contiguous_prefix = line_prefix
        .rsplit(|c: char| {
            c.is_whitespace() || matches!(c, '"' | '\'' | '`' | '(' | '[' | '{' | '=')
        })
        .next()
        .unwrap_or("");
    if contiguous_prefix.contains("://")
        || contiguous_prefix.ends_with('/')
        || contiguous_prefix.ends_with('\\')
    {
        return true;
    }

    if token.contains('/') {
        if token.starts_with('/') || token.contains("//") {
            return true;
        }
        // Followed by a file extension like `.rs`, `.ts`, `.tsx`, `.py`, etc.
        if let Some(after_dot) = tail.strip_prefix('.') {
            let ext_len = after_dot
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric())
                .count();
            if (1..=8).contains(&ext_len) {
                return true;
            }
        }
        // Check whether slash-separated segments look like typical directory/file names.
        let segments: Vec<&str> = token.split('/').filter(|s| !s.is_empty()).collect();
        let has_lowercase_dir = segments.iter().any(|s| {
            s.len() >= 2
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b == b'_' || b == b'-')
        });
        if has_lowercase_dir
            && !token.contains('+')
            && !token.ends_with('=')
            && segments.iter().all(|s| shannon_entropy(s) < 4.4)
        {
            return true;
        }
    }

    false
}

fn private_key_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?s)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----",
        )
        .expect("valid private_key_regex")
    })
}

fn unterminated_private_key_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----(?:\r?\n[A-Za-z0-9+/=]{16,})+")
            .expect("valid unterminated_private_key_regex")
    })
}

fn bearer_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\bBearer[ \t]+([A-Za-z0-9\-._~+/]+=*)").expect("valid bearer_regex")
    })
}

fn provider_key_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"\b(?:sk-[A-Za-z0-9_-]{16,}|AIza[0-9A-Za-z\-_]{20,}|gh[pousr]_[A-Za-z0-9_]{16,}|github_pat_[A-Za-z0-9_]{20,}|(?:AKIA|ASIA)[0-9A-Z]{16}|xox[baprs]-[0-9A-Za-z-]{10,}|eyJ[A-Za-z0-9_-]{8,}\.eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,})\b",
        )
        .expect("valid provider_key_regex")
    })
}

fn env_assignment_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?m)\b(?:export[ \t]+)?([A-Z][A-Z0-9_]*(?:_KEY|_SECRET|_TOKEN|_PASSWORD|_PASSWD|_PWD|_CREDENTIAL)|AWS_SECRET_ACCESS_KEY|AWS_ACCESS_KEY_ID|AWS_SESSION_TOKEN|API_KEY|API_SECRET|DATABASE_URL|DB_PASSWORD|PASSWORD|TOKEN|SECRET)[ \t]*(?:!?={1,3}[ \t]*(?:"([^"\r\n]+)"|'([^'\r\n]+)')|=[ \t]*([^\s#\r\n;'"=>][^\s#\r\n;'"]*))"#,
        )
        .expect("valid env_assignment_regex")
    })
}

fn quoted_secret_assignment_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?i)\b(?:aws_secret_access_key|aws_access_key_id|aws_session_token|api_key|api_secret|secret_key|access_token|auth_token|private_key|client_secret|db_password|openai_api_key|anthropic_api_key|gemini_api_key|google_api_key|github_token|stripe_secret_key|[a-z0-9_]*_(?:api_key|secret_key|access_key|client_secret|auth_token|access_token|password))\b"?[ \t]*(?::|!?={1,3})[ \t]*(?:"([^"\r\n]{6,})"|'([^'\r\n]{6,})')"#,
        )
        .expect("valid quoted_secret_assignment_regex")
    })
}

fn high_entropy_candidate_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"[A-Za-z0-9+/_-]{25,}={0,2}").expect("valid high_entropy_candidate_regex")
    })
}
