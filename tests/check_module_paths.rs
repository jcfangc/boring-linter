mod test_support_for_cli;

use std::process::Command;

use serde_json::Value;
use test_support_for_cli::Fixture;

const REDIRECTED: &str = "redirected-library-and-test-modules";

#[test]
fn scans_direct_raw_and_nested_conditional_module_attributes() {
    let project = Fixture::from_project(REDIRECTED);
    let output = project.run("check", &["--rule", "64", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let expected = [
        ("src/lib.rs", 1, "records"),
        ("src/lib.rs", 7, "totals"),
        ("src/lib.rs", 13, "optional"),
        ("tests/operations/main.rs", 1, "reads"),
    ];
    assert_eq!(findings.len(), expected.len(), "{findings:?}");
    for (finding, (path, line, name)) in findings.iter().zip(expected) {
        assert_eq!(finding["rule_number"], 64);
        assert_eq!(finding["path"], path);
        assert_eq!(finding["line"], line);
        assert!(finding["cause"].as_str().unwrap().contains(name));
    }
    for scope in [
        &["--file", "src/lib.rs"][..],
        &["--directory", "src"],
        &["--repository"],
    ] {
        let result = project.run(
            "exempt",
            &[&["64"], scope, &["--reason", "The target exists"]].concat(),
        );
        assert_eq!(result.status.code(), Some(2), "{result:?}");
        assert!(String::from_utf8_lossy(&result.stderr).contains("does not allow exemptions"));
    }
    assert!(!project.path().join("boring.lock").exists());
}

#[test]
fn default_staged_check_uses_the_index_and_leaves_path_data_alone() {
    let project = Fixture::from_project(REDIRECTED);
    assert!(
        Command::new("git")
            .current_dir(project.path())
            .args(["add", "src/lib.rs"])
            .status()
            .unwrap()
            .success()
    );
    project.write("src/lib.rs", "pub mod catalog;");
    let result = project.run("check", &["--staged", "--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(
        findings.iter().filter(|r| r["rule_number"] == 64).count(),
        3
    );
    let current = project.run("check", &["--rule", "64", "src/lib.rs"]);
    assert!(current.status.success(), "{current:?}");

    let ordinary = Fixture::from_project("ordinary-modules-and-path-data");
    let clean = ordinary.run("check", &["--rule", "64", "--format", "json"]);
    assert!(clean.status.success(), "{clean:?}");
    assert_eq!(String::from_utf8_lossy(&clean.stdout).trim(), "[]");
}
