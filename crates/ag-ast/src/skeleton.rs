use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tree_sitter::{Language, Node, Parser};

use crate::{AgAstError, Result};

const BRACE_BODY_PLACEHOLDER: &str = "{ ... }";

/// Programming languages supported by the native tree-sitter skeletonizer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LanguageKind {
    TypeScript,
    Tsx,
    JavaScript,
    Python,
    Rust,
    Go,
    Java,
}

impl LanguageKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::TypeScript => "typescript",
            Self::Tsx => "tsx",
            Self::JavaScript => "javascript",
            Self::Python => "python",
            Self::Rust => "rust",
            Self::Go => "go",
            Self::Java => "java",
        }
    }

    fn tree_sitter_language(self) -> Language {
        match self {
            Self::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Self::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Self::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
            Self::Python => tree_sitter_python::LANGUAGE.into(),
            Self::Rust => tree_sitter_rust::LANGUAGE.into(),
            Self::Go => tree_sitter_go::LANGUAGE.into(),
            Self::Java => tree_sitter_java::LANGUAGE.into(),
        }
    }
}

/// AST-skeletonized representation of a source file and compression statistics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkeletonResult {
    pub path: PathBuf,
    pub language: LanguageKind,
    pub skeleton: String,
    pub original_chars: usize,
    pub skeleton_chars: usize,
    pub original_lines: usize,
    pub skeleton_lines: usize,
    pub original_tokens_est: usize,
    pub skeleton_tokens_est: usize,
    pub reduction_ratio: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Replacement {
    start: usize,
    end: usize,
    text: String,
}

/// Detects the supported language for `path` based on its file extension.
pub fn detect_language(path: &Path) -> Option<LanguageKind> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "ts" | "mts" | "cts" => Some(LanguageKind::TypeScript),
        "tsx" => Some(LanguageKind::Tsx),
        "js" | "mjs" | "cjs" | "jsx" => Some(LanguageKind::JavaScript),
        "py" | "pyi" => Some(LanguageKind::Python),
        "rs" => Some(LanguageKind::Rust),
        "go" => Some(LanguageKind::Go),
        "java" => Some(LanguageKind::Java),
        _ => None,
    }
}

/// Extracts exports, structs, classes, signatures, type annotations, and docstrings while eliding bodies.
pub fn skeletonize_file(path: &Path, source: &str) -> Result<SkeletonResult> {
    let language = detect_language(path).ok_or_else(|| AgAstError::UnsupportedLanguage {
        extension: path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_string(),
        path: path.to_path_buf(),
    })?;

    let mut parser = Parser::new();
    parser
        .set_language(&language.tree_sitter_language())
        .map_err(|_| AgAstError::ParseFailed {
            language: language.as_str().to_string(),
            path: path.to_path_buf(),
        })?;

    let tree = parser
        .parse(source, None)
        .ok_or_else(|| AgAstError::ParseFailed {
            language: language.as_str().to_string(),
            path: path.to_path_buf(),
        })?;

    let mut replacements = Vec::new();
    collect_replacements(language, tree.root_node(), source, &mut replacements);
    replacements.sort_by_key(|r| r.start);

    let raw = apply_replacements(source, &replacements);
    let skeleton = normalize_blank_lines(&raw);

    let original_chars = source.chars().count();
    let skeleton_chars = skeleton.chars().count();
    let original_lines = count_lines(source);
    let skeleton_lines = count_lines(&skeleton);
    let original_tokens_est = original_chars.div_ceil(4);
    let skeleton_tokens_est = skeleton_chars.div_ceil(4);
    let reduction_ratio = if original_chars == 0 {
        0.0
    } else {
        ((original_chars as f64 - skeleton_chars as f64) / original_chars as f64).max(0.0)
    };

    Ok(SkeletonResult {
        path: path.to_path_buf(),
        language,
        skeleton,
        original_chars,
        skeleton_chars,
        original_lines,
        skeleton_lines,
        original_tokens_est,
        skeleton_tokens_est,
        reduction_ratio,
    })
}

fn collect_replacements(
    lang: LanguageKind,
    node: Node<'_>,
    source: &str,
    out: &mut Vec<Replacement>,
) {
    match lang {
        LanguageKind::Python => collect_python(node, source, out),
        LanguageKind::TypeScript | LanguageKind::Tsx | LanguageKind::JavaScript => {
            collect_ts_js(node, out)
        }
        LanguageKind::Rust => collect_rust(node, out),
        LanguageKind::Go => collect_go(node, out),
        LanguageKind::Java => collect_java(node, out),
    }
}

fn replace_body_field(
    node: Node<'_>,
    expected_kind: &str,
    placeholder: &str,
    out: &mut Vec<Replacement>,
) -> bool {
    if let Some(body) = node.child_by_field_name("body") {
        if body.kind() == expected_kind {
            out.push(Replacement {
                start: body.start_byte(),
                end: body.end_byte(),
                text: placeholder.to_string(),
            });
            return true;
        }
    }
    false
}

fn collect_ts_js(node: Node<'_>, out: &mut Vec<Replacement>) {
    match node.kind() {
        "function_declaration"
        | "generator_function_declaration"
        | "function_expression"
        | "generator_function"
        | "method_definition"
        | "class_static_block" => {
            if replace_body_field(node, "statement_block", BRACE_BODY_PLACEHOLDER, out) {
                return;
            }
        }
        "arrow_function" => {
            if replace_body_field(node, "statement_block", BRACE_BODY_PLACEHOLDER, out) {
                return;
            }
            if let Some(body) = node.child_by_field_name("body") {
                if body.end_position().row > body.start_position().row {
                    out.push(Replacement {
                        start: body.start_byte(),
                        end: body.end_byte(),
                        text: "/* ... */".to_string(),
                    });
                    return;
                }
            }
        }
        _ => {}
    }

    recurse_children(node, |child| collect_ts_js(child, out));
}

fn collect_rust(node: Node<'_>, out: &mut Vec<Replacement>) {
    if node.kind() == "function_item"
        && replace_body_field(node, "block", BRACE_BODY_PLACEHOLDER, out)
    {
        return;
    }

    recurse_children(node, |child| collect_rust(child, out));
}

fn collect_go(node: Node<'_>, out: &mut Vec<Replacement>) {
    if matches!(
        node.kind(),
        "function_declaration" | "method_declaration" | "func_literal"
    ) && replace_body_field(node, "block", BRACE_BODY_PLACEHOLDER, out)
    {
        return;
    }

    recurse_children(node, |child| collect_go(child, out));
}

fn collect_java(node: Node<'_>, out: &mut Vec<Replacement>) {
    match node.kind() {
        "method_declaration" | "compact_constructor_declaration"
            if replace_body_field(node, "block", BRACE_BODY_PLACEHOLDER, out) =>
        {
            return;
        }
        "constructor_declaration"
            if replace_body_field(node, "constructor_body", BRACE_BODY_PLACEHOLDER, out) =>
        {
            return;
        }
        "static_initializer" => {
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if child.kind() == "block" {
                    out.push(Replacement {
                        start: child.start_byte(),
                        end: child.end_byte(),
                        text: BRACE_BODY_PLACEHOLDER.to_string(),
                    });
                    return;
                }
            }
        }
        _ => {}
    }

    recurse_children(node, |child| collect_java(child, out));
}

fn collect_python(node: Node<'_>, source: &str, out: &mut Vec<Replacement>) {
    if node.kind() == "function_definition" {
        if let Some(body) = node.child_by_field_name("body") {
            if body.kind() == "block" {
                if let Some(doc_node) = find_python_docstring(body) {
                    let doc_end = doc_node.end_byte();
                    let body_end = body.end_byte();
                    if body_end > doc_end && !source[doc_end..body_end].trim().is_empty() {
                        let indent = line_indent_before(source, doc_node.start_byte());
                        out.push(Replacement {
                            start: doc_end,
                            end: body_end,
                            text: format!("\n{indent}..."),
                        });
                    }
                } else {
                    out.push(Replacement {
                        start: body.start_byte(),
                        end: body.end_byte(),
                        text: "...".to_string(),
                    });
                }
                return;
            }
        }
    }

    recurse_children(node, |child| collect_python(child, source, out));
}

fn find_python_docstring(block: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = block.walk();
    for child in block.named_children(&mut cursor) {
        if child.kind() == "comment" {
            continue;
        }
        if child.kind() == "expression_statement"
            && child
                .named_child(0)
                .is_some_and(|first| first.kind() == "string")
        {
            return Some(child);
        }
        break;
    }
    None
}

fn line_indent_before(source: &str, byte_idx: usize) -> &str {
    let prefix = &source[..byte_idx];
    let line_start = prefix.rfind('\n').map_or(0, |idx| idx + 1);
    let slice = &source[line_start..byte_idx];
    if slice.chars().all(|c| c == ' ' || c == '\t') {
        slice
    } else {
        "    "
    }
}

fn recurse_children<'a>(node: Node<'a>, mut f: impl FnMut(Node<'a>)) {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        f(child);
    }
}

fn apply_replacements(source: &str, replacements: &[Replacement]) -> String {
    let mut out = String::with_capacity(source.len());
    let mut last_idx = 0usize;
    for rep in replacements {
        if rep.start < last_idx || rep.end > source.len() || rep.start > rep.end {
            continue;
        }
        out.push_str(&source[last_idx..rep.start]);
        out.push_str(&rep.text);
        last_idx = rep.end;
    }
    out.push_str(&source[last_idx..]);
    out
}

fn normalize_blank_lines(input: &str) -> String {
    let normalized = input.replace("\r\n", "\n");
    let mut result = String::with_capacity(normalized.len());
    let mut empty_run = 0usize;
    for line in normalized.split('\n') {
        let trimmed_end = line.trim_end();
        if trimmed_end.is_empty() {
            empty_run += 1;
            if empty_run <= 1 {
                result.push('\n');
            }
        } else {
            empty_run = 0;
            result.push_str(trimmed_end);
            result.push('\n');
        }
    }
    while result.ends_with("\n\n") {
        result.pop();
    }
    result
}

fn count_lines(text: &str) -> usize {
    if text.is_empty() {
        0
    } else {
        text.lines().count()
    }
}
