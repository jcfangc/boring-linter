mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn reviews_only_direct_wrappers_in_cargo_entry_files() {
    let fixture = Fixture::from_project("review-direct-domain-wrapper-in-cargo-entry");
    let result = fixture.run("check-rust-single-domain", &["--format", "json"]);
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
    let fixture = Fixture::from_project("ignore-conventional-lib-path-with-custom-cargo-entry");
    let result = fixture.run("check-rust-single-domain", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}

#[cfg(unix)]
#[test]
fn reviews_the_actual_entry_of_a_symlinked_member_directory() {
    let fixture = Fixture::from_project("cargo-domain-entry-member-directory-symlink");
    std::os::unix::fs::symlink("../source", fixture.path().join("workspace/member")).unwrap();

    let output = fixture.run(
        "check-rust-single-domain",
        &["workspace/member/Cargo.toml", "--format", "json"],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "RUST_DOMAIN_WRAPPER");
    assert_eq!(findings[0]["path"], "workspace/member/src/lib.rs");
}
