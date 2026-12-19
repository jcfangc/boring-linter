mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::{Fixture, cli};

fn diagnostics(output: &std::process::Output) -> Vec<Value> {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|_| panic!("{output:?}"))
}

#[test]
fn workspace_roles_derive_prefixes_from_groups_under_crates() {
    let fixture = Fixture::from_project("workspace-crate-role-prefixes");
    let output = fixture.run("check", &["--rule", "45", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let rows = diagnostics(&output);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["path"], "crates/bbb/billing/Cargo.toml");
    assert!(rows[0]["cause"].as_str().unwrap().contains("bbb-"));
    assert_eq!(rows[1]["path"], "crates/ungrouped/Cargo.toml");
}

#[test]
#[ignore = "requires rust-analyzer and rust-src"]
fn shared_constants_and_errors_count_actual_uses_in_distinct_modules() {
    let fixture = Fixture::from_project("semantic-shared-constants-and-errors");
    let output = cli()
        .current_dir(fixture.path())
        .env("CARGO_NET_OFFLINE", "true")
        .args(["check", "--rule", "46,47,48", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let rows = diagnostics(&output);
    let actual: Vec<_> = rows
        .iter()
        .map(|row| {
            (
                row["line"].as_u64().unwrap(),
                row["rule_number"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(actual, [(5, 46), (8, 47), (8, 48), (3, 47)], "{rows:?}");
}
