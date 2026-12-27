pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_CARGO_DOMAIN_ENTRY_MEMBER_DIRECTORY_SYMLINK: &str =
    "cargo-domain-entry-member-directory-symlink";
const CASE_IGNORE_CONVENTIONAL_LIB_PATH_WITH_CUSTOM_CARGO_ENTRY: &str =
    "ignore-conventional-lib-path-with-custom-cargo-entry";
const CASE_REVIEW_DIRECT_DOMAIN_WRAPPER_IN_CARGO_ENTRY: &str =
    "review-direct-domain-wrapper-in-cargo-entry";
const SOURCE: &str = "../source";
const WORKSPACE_MEMBER: &str = "workspace/member";
const WORKSPACE_MEMBER_CARGO_TOML: &str = "workspace/member/Cargo.toml";

#[test]
fn reviews_only_direct_wrappers_in_cargo_entry_files() {
    let fixture = Fixture::from_project(CASE_REVIEW_DIRECT_DOMAIN_WRAPPER_IN_CARGO_ENTRY);
    let result = fixture.run(cli::CHECK_RUST_SINGLE_DOMAIN, cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "RUST_DOMAIN_WRAPPER");
    assert_eq!(findings[0]["severity"], "review");
    assert_eq!(findings[0]["path"], "src/lib.rs");
    assert_eq!(findings[0]["line"], 2);
}

#[test]
fn ignores_conventional_source_path_when_cargo_selects_another_entry() {
    let fixture = Fixture::from_project(CASE_IGNORE_CONVENTIONAL_LIB_PATH_WITH_CUSTOM_CARGO_ENTRY);
    let result = fixture.run(cli::CHECK_RUST_SINGLE_DOMAIN, cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}

#[cfg(unix)]
#[test]
fn reviews_the_actual_entry_of_a_symlinked_member_directory() {
    let fixture = Fixture::from_project(CASE_CARGO_DOMAIN_ENTRY_MEMBER_DIRECTORY_SYMLINK);
    std::os::unix::fs::symlink(SOURCE, fixture.path().join(WORKSPACE_MEMBER)).unwrap();

    // Cargo must resolve the member entry through the workspace symlink.
    let output = fixture.run(
        cli::CHECK_RUST_SINGLE_DOMAIN,
        &[WORKSPACE_MEMBER_CARGO_TOML, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "RUST_DOMAIN_WRAPPER");
    assert_eq!(findings[0]["path"], "workspace/member/src/lib.rs");
}
