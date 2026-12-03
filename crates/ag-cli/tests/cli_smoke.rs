use std::process::Command;

#[test]
fn test_cli_version_and_schema_output() {
    let bin = env!("CARGO_BIN_EXE_ag-suite");

    let version_out = Command::new(bin)
        .arg("--version")
        .output()
        .expect("failed to execute ag-suite --version");
    assert!(
        version_out.status.success(),
        "ag-suite --version failed: stderr={}",
        String::from_utf8_lossy(&version_out.stderr)
    );
    let version_stdout = String::from_utf8_lossy(&version_out.stdout);
    assert!(
        version_stdout.contains("ag-suite"),
        "expected version output to mention ag-suite, got: {version_stdout}"
    );

    let schema_out = Command::new(bin)
        .arg("--print-schema")
        .output()
        .expect("failed to execute ag-suite --print-schema");
    assert!(
        schema_out.status.success(),
        "ag-suite --print-schema failed: stderr={}",
        String::from_utf8_lossy(&schema_out.stderr)
    );

    let schema_json: serde_json::Value = serde_json::from_slice(&schema_out.stdout)
        .expect("ag-suite --print-schema must output valid JSON");
    let obj = schema_json
        .as_object()
        .expect("schema root must be a JSON object");
    assert!(
        obj.contains_key("schema_version"),
        "schema JSON missing 'schema_version'"
    );
    assert!(
        obj.contains_key("commands"),
        "schema JSON missing 'commands'"
    );
}
