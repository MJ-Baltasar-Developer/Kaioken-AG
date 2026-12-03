use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use ag_security::{build_uvx_command, Tier2Scanner};
use serde_json::{json, Value};
use tempfile::TempDir;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

fn ag_suite_bin() -> &'static str {
    env!("CARGO_BIN_EXE_ag-suite")
}

fn send_jsonrpc(
    stdin: &mut impl Write,
    reader: &mut BufReader<impl std::io::Read>,
    msg: Value,
) -> Value {
    let line = serde_json::to_string(&msg).expect("serialize jsonrpc");
    writeln!(stdin, "{line}").expect("write jsonrpc line");
    stdin.flush().expect("flush stdin");

    loop {
        let mut resp_line = String::new();
        let n = reader
            .read_line(&mut resp_line)
            .expect("read jsonrpc response");
        assert!(n > 0, "MCP server closed stdout unexpectedly");
        let trimmed = resp_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let val: Value = serde_json::from_str(trimmed)
            .unwrap_or_else(|e| panic!("invalid JSON-RPC response {trimmed:?}: {e}"));
        if val.get("id").is_some() {
            return val;
        }
    }
}

fn send_notification(stdin: &mut impl Write, msg: Value) {
    let line = serde_json::to_string(&msg).expect("serialize notification");
    writeln!(stdin, "{line}").expect("write notification");
    stdin.flush().expect("flush stdin");
}

fn extract_frontmatter_field(content: &str, key: &str) -> Option<String> {
    let normalized = content.replace("\r\n", "\n");
    let rest = normalized.strip_prefix("---\n")?;
    let end = rest.find("\n---\n").or_else(|| rest.find("\n---"))?;
    let fm = &rest[..end];

    let lines: Vec<&str> = fm.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let prefix = format!("{key}:");
        if let Some(after) = line.strip_prefix(&prefix) {
            let trimmed = after.trim();
            if trimmed == ">-" || trimmed == ">" || trimmed == "|-" || trimmed == "|" {
                let mut folded = Vec::new();
                i += 1;
                while i < lines.len() && (lines[i].starts_with(' ') || lines[i].starts_with('\t')) {
                    folded.push(lines[i].trim());
                    i += 1;
                }
                return Some(folded.join(" "));
            }
            return Some(trimmed.trim_matches('"').trim_matches('\'').to_string());
        }
        i += 1;
    }
    None
}

#[test]
fn test_mcp_server_lists_all_six_tools_and_sep2640_skills() {
    let data_dir = TempDir::new().expect("data dir");
    let mut child = Command::new(ag_suite_bin())
        .arg("mcp")
        .env("AG_DATA_DIR", data_dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ag-suite mcp");

    let mut stdin = child.stdin.take().expect("child stdin");
    let stdout = child.stdout.take().expect("child stdout");
    let mut reader = BufReader::new(stdout);

    let init_resp = send_jsonrpc(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": { "name": "test-cli", "version": "0.1.0" }
            }
        }),
    );
    assert!(
        init_resp.get("result").is_some(),
        "initialize must return result: {init_resp}"
    );

    send_notification(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        }),
    );

    let tools_resp = send_jsonrpc(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list",
            "params": {}
        }),
    );
    let tools = tools_resp["result"]["tools"]
        .as_array()
        .expect("tools array");
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    for expected in [
        "analyze_workspace_context",
        "compile_prompt",
        "estimate_tokens",
        "search_skills",
        "audit_skill",
        "simulate_budget",
    ] {
        assert!(
            names.contains(&expected),
            "MCP server missing tool '{expected}': got {names:?}"
        );
    }

    let resources_resp = send_jsonrpc(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "resources/list",
            "params": {}
        }),
    );
    let resources = resources_resp["result"]["resources"]
        .as_array()
        .expect("resources array");
    let uris: Vec<&str> = resources.iter().filter_map(|r| r["uri"].as_str()).collect();
    assert!(
        uris.iter().any(|u| u.contains("prompt-engineer")),
        "expected SEP-2640 prompt-engineer skill resource: {uris:?}"
    );
    assert!(
        uris.iter().any(|u| u.contains("skills-explorer")),
        "expected SEP-2640 skills-explorer skill resource: {uris:?}"
    );

    drop(stdin);
    let _ = child.wait();
}

#[test]
fn test_non_ui_mcp_client_receives_plain_text_tool_response_without_iframe() {
    let data_dir = TempDir::new().expect("data dir");
    let mut child = Command::new(ag_suite_bin())
        .arg("mcp")
        .env("AG_DATA_DIR", data_dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ag-suite mcp");

    let mut stdin = child.stdin.take().expect("child stdin");
    let stdout = child.stdout.take().expect("child stdout");
    let mut reader = BufReader::new(stdout);

    // Non-UI client (e.g. agy CLI / Antigravity IDE): does NOT advertise io.modelcontextprotocol/ui.
    let _ = send_jsonrpc(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": { "name": "agy-cli", "version": "1.0.0" }
            }
        }),
    );
    send_notification(
        &mut stdin,
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
    );

    let start = Instant::now();
    let search_resp = send_jsonrpc(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": "search_skills",
                "arguments": {
                    "query": "security audit",
                    "include_critical": false,
                    "limit": 5
                }
            }
        }),
    );
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_millis() < 100,
        "offline MCP search_skills took {}ms (expected < 100ms)",
        elapsed.as_millis()
    );

    let content = search_resp["result"]["content"]
        .as_array()
        .expect("tool content array");
    assert!(!content.is_empty());
    assert_eq!(content[0]["type"], "text");
    let text = content[0]["text"].as_str().expect("plain text response");
    assert!(
        !text.contains("<iframe") && !text.contains("ui://"),
        "non-UI client must receive clean plain-text without iframes or ui:// markup:\n{text}"
    );
    assert!(
        search_resp["result"].get("_meta").is_none()
            || !search_resp["result"]["_meta"].to_string().contains("ui://"),
        "non-UI client must not receive ui:// resource metadata"
    );

    // Also verify compile_prompt returns clean plain-text response.
    let compile_resp = send_jsonrpc(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "compile_prompt",
                "arguments": {
                    "raw_goal": "Fix null pointer dereference in auth middleware"
                }
            }
        }),
    );
    let compile_text = compile_resp["result"]["content"][0]["text"]
        .as_str()
        .expect("compile_prompt text");
    assert!(compile_text.contains("## Static Rules & Architecture"));
    assert!(!compile_text.contains("<iframe"));

    drop(stdin);
    let _ = child.wait();
}

#[test]
fn test_skills_explorer_skill_meets_token_hygiene_limits() {
    let skill_path = workspace_root().join("plugin/skills/skills-explorer/SKILL.md");
    assert!(
        skill_path.is_file(),
        "expected SKILL.md at {}",
        skill_path.display()
    );

    let content = fs::read_to_string(&skill_path).expect("read skills-explorer SKILL.md");
    assert!(
        content.lines().count() < 250,
        "SKILL.md must be < 250 lines"
    );
    assert!(content.len() < 10_240, "SKILL.md must be < 10,240 bytes");

    let name = extract_frontmatter_field(&content, "name").expect("frontmatter name");
    assert_eq!(name, "skills-explorer");

    let description =
        extract_frontmatter_field(&content, "description").expect("frontmatter description");
    assert!(
        !description.is_empty() && description.chars().count() < 250,
        "YAML description must be < 250 chars, got {} chars: {description:?}",
        description.chars().count()
    );

    let desc_lower = description.to_ascii_lowercase();
    assert!(
        desc_lower.contains("do not use")
            || desc_lower.contains("don't use")
            || desc_lower.contains("not for"),
        "YAML description must include an explicit negative trigger: {description:?}"
    );

    assert!(content.contains("search_skills"));
    assert!(content.contains("audit_skill"));
    assert!(content.contains("simulate_budget"));

    // Verify optional Tier-2 uvx bridge command builders.
    let bundle = Path::new("plugin/skills/skills-explorer");
    let spector = build_uvx_command(bundle, Tier2Scanner::NvidiaSkillSpector);
    assert_eq!(spector[0], "uvx");
    let snyk = build_uvx_command(bundle, Tier2Scanner::SnykAgentScan);
    assert!(snyk.iter().any(|a| a.contains("mcp-scan")));
    assert!(snyk.iter().any(|a| a == "--skills"));
}
