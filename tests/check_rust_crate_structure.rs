pub mod cli;

use cli::{Fixture, command};
use serde_json::Value;

const CARGO_NET_OFFLINE: &str = "CARGO_NET_OFFLINE";
const CASE_SEMANTIC_SHARED_CONSTANTS_AND_ERRORS: &str = "semantic-shared-constants-and-errors";
const CASE_WORKSPACE_CRATE_ROLE_PREFIXES: &str = "workspace-crate-role-prefixes";
const RULES_46_47_48: &str = "46,47,48";
const RULE_45: &str = "45";
const TRUE_TEXT: &str = "true";

fn diagnostics(output: &std::process::Output) -> Vec<Value> {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|_| panic!("{output:?}"))
}

#[test]
fn workspace_roles_derive_prefixes_from_groups_under_crates() {
    let fixture = Fixture::from_project(CASE_WORKSPACE_CRATE_ROLE_PREFIXES);
    let output = fixture.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_45, cli::FORMAT_FLAG, cli::JSON],
    );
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
    let fixture = Fixture::from_project(CASE_SEMANTIC_SHARED_CONSTANTS_AND_ERRORS);
    let output = command()
        .current_dir(fixture.path())
        .env(CARGO_NET_OFFLINE, TRUE_TEXT)
        .args([
            cli::CHECK,
            cli::RULE_FLAG,
            RULES_46_47_48,
            cli::FORMAT_FLAG,
            cli::JSON,
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let rows = diagnostics(&output);
    let actual = Fixture::sites(&rows);
    assert_eq!(
        actual,
        [
            cli::site(46, 5),
            cli::site(47, 8),
            cli::site(48, 8),
            cli::site(47, 3)
        ],
        "{rows:?}"
    );
}
