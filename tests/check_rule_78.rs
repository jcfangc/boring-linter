mod test_support_for_cli;

use serde_json::Value;
use std::process::Command;
use test_support_for_cli::Fixture;

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let result = project.run(
        "check",
        &[args, &["--rule", "78", "--format", "json"]].concat(),
    );
    assert_eq!(result.status.code(), Some(status), "{result:?}");
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert!(rows.iter().all(|row| row["rule_number"] == 78));
    rows
}

fn lines(rows: &[Value]) -> Vec<u64> {
    rows.iter()
        .map(|row| row["line"].as_u64().unwrap())
        .collect()
}

fn stage(project: &Fixture, paths: &[&str]) {
    let result = Command::new("git")
        .current_dir(project.path())
        .args(["-c", "core.autocrlf=false", "add"])
        .args(paths)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}

#[test]
fn each_direct_access_chain_reports_its_first_crossing() {
    let project = Fixture::from_project("direct-field-projections");
    let expected = [
        39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 50, 52, 52, 57, 71, 75,
    ];
    let rows = check(&project, &[], 1);
    assert_eq!(lines(&rows), expected, "{rows:#?}");
    assert!(rows.iter().all(|row| row["path"] == "src/access.rs"));
    let nested_index: Vec<_> = rows
        .iter()
        .filter(|row| row["line"] == 52)
        .map(|row| row["cause"].as_str().unwrap())
        .collect();
    assert!(nested_index.contains(&"Field value is accessed through field children."));
    assert!(nested_index.contains(&"Field index is accessed through field cursor."));

    let result = project.run("check", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let field_rows: Vec<_> = rows
        .into_iter()
        .filter(|row| row["rule_number"] == 78)
        .collect();
    assert_eq!(lines(&field_rows), expected);
}

#[test]
fn local_reasons_and_scope_exemptions_follow_the_checked_snapshot() {
    let project = Fixture::from_project("reasons-and-staged-snapshot");
    let source = "src/reasons.rs";
    assert_eq!(lines(&check(&project, &[], 1)), [13, 15, 22, 28]);
    assert!(check(&project, &["unrelated.py"], 0).is_empty());

    // A script shebang, BOM and CRLF must preserve original diagnostic lines.
    project.use_crlf(source);
    project.write(
        source,
        format!(
            "\u{feff}#!/usr/bin/env rust-script\r\n{}",
            project.read(source)
        ),
    );
    assert_eq!(lines(&check(&project, &[], 1)), [14, 16, 23, 29]);
    stage(&project, &[source]);
    project.write(source, "struct Empty;\n");
    assert!(check(&project, &[], 0).is_empty());
    assert_eq!(lines(&check(&project, &["--staged"], 1)), [14, 16, 23, 29]);

    let reason = "The compatibility fixture needs direct access to the nested data layout.";
    let saved = project.run("exempt", &["78", "--file", source, "--reason", reason]);
    assert!(saved.status.success(), "{saved:?}");
    assert!(
        check(&project, &["--staged"], 1)
            .iter()
            .all(|row| row["severity"] == "review")
    );
    stage(&project, &["boring.lock"]);
    let rows = check(&project, &["--staged"], 0);
    assert_eq!(lines(&rows), [14, 16, 23, 29]);
    assert!(
        rows.iter()
            .all(|row| row["severity"] == "exempt" && row["exemption_reason"] == reason)
    );

    let directory = project.path().to_owned();
    drop(project);
    assert!(!directory.exists());
}
