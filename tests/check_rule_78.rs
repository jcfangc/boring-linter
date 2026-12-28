pub mod cli;

use cli::Fixture;
use serde_json::Value;
use std::process::Command;

const CASE_DIRECT_FIELD_PROJECTIONS: &str = "direct-field-projections";
const CASE_REASONS_AND_STAGED_SNAPSHOT: &str = "reasons-and-staged-snapshot";
const DISABLE_AUTO_CRLF: &str = "core.autocrlf=false";
const GIT_CONFIG_OPTION: &str = "-c";
const REASON_THE_COMPATIBILITY_FIXTURE_NEEDS_DIRECT_ACCESS_TO: &str =
    "The compatibility fixture needs direct access to the nested data layout.";
const RULE_78: &str = "78";
const SRC_REASONS_RS: &str = "src/reasons.rs";
const STRUCT_EMPTY: &str = "struct Empty;\n";

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let result = project.run(
        cli::CHECK,
        &[
            args,
            &[cli::RULE_FLAG, RULE_78, cli::FORMAT_FLAG, cli::JSON],
        ]
        .concat(),
    );
    assert_eq!(result.status.code(), Some(status), "{result:?}");
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert!(rows.iter().all(|row| row["rule_number"] == 78));
    rows
}

fn stage(project: &Fixture, paths: &[&str]) {
    let result = Command::new(cli::GIT)
        .current_dir(project.path())
        .args([GIT_CONFIG_OPTION, DISABLE_AUTO_CRLF, cli::GIT_ADD])
        .args(paths)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}

const ORIGINAL_LINES: &[u64] = &[13, 15, 22, 28];
const SHIFTED_LINES: &[u64] = &[14, 16, 23, 29];
#[test]
fn each_direct_access_chain_reports_its_first_crossing() {
    let project = Fixture::from_project(CASE_DIRECT_FIELD_PROJECTIONS);
    const FIELD_ACCESS_RULE: u64 = 78;
    const NESTED_INDEX_LINE: u64 = 52;
    const CROSSINGS: &[u64] = &[
        39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 50, 52, 52, 57, 71, 75,
    ];
    let rows = check(&project, &[], cli::FINDINGS);
    cli::assert_lines(&rows, CROSSINGS);
    assert!(rows.iter().all(|row| row["path"] == "src/access.rs"));
    // boring:reason[24] Reuse the two causes on the nested indexing line for independent membership assertions.
    let nested_index: Vec<_> = rows
        .iter()
        .filter(|row| row[cli::LINE_KEY] == NESTED_INDEX_LINE)
        .map(|row| row[cli::CAUSE_KEY].as_str().unwrap())
        .collect();
    assert!(nested_index.contains(&"Field value is accessed through field children."));
    assert!(nested_index.contains(&"Field index is accessed through field cursor."));

    // Default selection must preserve the causes as well as the crossing lines.
    project.assert_default_findings(&[], FIELD_ACCESS_RULE, &rows);
}

#[test]
fn local_reasons_and_scope_exemptions_follow_the_checked_snapshot() {
    let project = Fixture::from_project(CASE_REASONS_AND_STAGED_SNAPSHOT);
    let source = SRC_REASONS_RS;
    cli::assert_lines(&check(&project, &[], cli::FINDINGS), ORIGINAL_LINES);
    assert!(check(&project, &["unrelated.py"], 0).is_empty());

    // A script shebang, BOM and CRLF must preserve original diagnostic lines.
    project.use_crlf(source);
    project.revise(
        source,
        format!(
            "\u{feff}#!/usr/bin/env rust-script\r\n{}",
            project.read(source)
        ),
    );
    cli::assert_lines(&check(&project, &[], cli::FINDINGS), SHIFTED_LINES);
    stage(&project, &[source]);
    project.revise(source, STRUCT_EMPTY);
    assert!(check(&project, &[], 0).is_empty());
    cli::assert_lines(
        &check(&project, &[cli::STAGED_FLAG], cli::FINDINGS),
        SHIFTED_LINES,
    );

    // The compatibility exception must apply only to the chosen file.
    let reason = REASON_THE_COMPATIBILITY_FIXTURE_NEEDS_DIRECT_ACCESS_TO;
    let saved = project.run(
        cli::EXEMPT,
        &[RULE_78, cli::FILE_FLAG, source, cli::REASON_FLAG, reason],
    );
    assert!(saved.status.success(), "{saved:?}");
    assert!(
        check(&project, &["--staged"], 1)
            .iter()
            .all(|row| row["severity"] == "review")
    );
    stage(&project, &[cli::LOCK_FILE]);
    let rows = check(&project, &[cli::STAGED_FLAG], cli::SUCCESS);
    cli::assert_lines(&rows, SHIFTED_LINES);
    assert!(
        rows.iter()
            .all(|row| row["severity"] == "exempt" && row["exemption_reason"] == reason)
    );

    // Keep the path after dropping the fixture to verify lock cleanup.
    let directory = project.path().to_owned();
    drop(project);
    assert!(!directory.exists());
}
