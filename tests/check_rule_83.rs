mod test_support_for_cli;

use serde_json::Value;
use std::process::Command;
use test_support_for_cli::Fixture;

fn project() -> Fixture {
    Fixture::from_project("independent-write-filters")
}

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let output = project.run("check", &[args, &["--format", "json"]].concat());
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn sites(rows: &[Value]) -> Vec<(&str, u64)> {
    assert!(rows.iter().all(|row| row["rule_number"] == 83), "{rows:?}");
    rows.iter()
        .map(|row| (row["path"].as_str().unwrap(), row["line"].as_u64().unwrap()))
        .collect()
}

#[test]
fn default_and_targeted_scans_review_each_unfiltered_write() {
    let project = project();
    let mut default = check(&project, &[], 1);
    default.retain(|row| row["rule_number"] == 83);
    assert_eq!(default, check(&project, &["--rule", "83"], 1));

    let rows = check(&project, &["--rule", "60,83", "writes.sql"], 1);
    assert_eq!(
        sites(&rows),
        [1, 2, 3, 4, 5, 6, 10, 10].map(|line| ("writes.sql", line))
    );
    assert_eq!(rows[0]["cause"], "UPDATE has no WHERE clause.");
    assert_eq!(rows[5]["cause"], "DELETE uses WHERE TRUE.");
    assert!(rows.iter().all(|row| row["severity"] == "review"));
}

#[test]
fn ctes_and_executing_plans_report_each_keyword_line() {
    let project = project();
    project.use_crlf("nested.sql");
    let rows = check(&project, &["--rule", "60,83", "nested.sql"], 1);
    assert_eq!(
        sites(&rows),
        [2, 5, 9, 12, 14, 18, 21, 23].map(|line| ("nested.sql", line))
    );
}

#[test]
fn other_predicates_actions_and_plans_parse_without_findings() {
    let project = project();
    assert!(check(&project, &["--rule", "60,83", "filtered.sql"], 0).is_empty());
}

#[test]
fn inline_sqlx_uses_the_argument_line_and_rust_reasons() {
    let project = project();
    let rows = check(&project, &["--rule", "60,83", "inline.rs"], 1);
    assert_eq!(
        sites(&rows),
        [2, 5, 7, 7, 16].map(|line| ("inline.rs", line))
    );
    assert_eq!(rows[2]["cause"], "DELETE has no WHERE clause.");
    assert_eq!(rows[3]["cause"], "UPDATE has no WHERE clause.");

    // Explaining the full refresh leaves the SQLx file-pairing rule independent.
    let pairing = check(&project, &["--rule", "73", "inline.rs"], 1);
    assert!(pairing.iter().all(|row| row["rule_number"] == 73));
    assert!(pairing.iter().any(|row| row["line"] == 13));
}

#[test]
fn parse_gaps_belong_to_rule_60_and_do_not_hide_later_writes() {
    let project = project();
    let rows = check(&project, &["--rule", "60,83", "incomplete.sql"], 1);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["rule_number"], 60);
    assert_eq!(rows[0]["line"], 1);
    assert_eq!(sites(&rows[1..]), [("incomplete.sql", 2)]);
}

#[test]
fn local_reasons_and_scoped_exemptions_stay_with_their_writes() {
    let project = project();
    let args = ["--rule", "83", "backfill/logs.sql", "backfill/reset.sql"];
    assert_eq!(
        sites(&check(&project, &args, 1)),
        [
            ("backfill/logs.sql", 1),
            ("backfill/reset.sql", 5),
            ("backfill/reset.sql", 7),
        ]
    );
    let file = project.run(
        "exempt",
        &[
            "83",
            "--file",
            "backfill/reset.sql",
            "--reason",
            "Reset every counter.",
        ],
    );
    assert!(file.status.success(), "{file:?}");
    let rows = check(&project, &args, 1);
    assert_eq!(rows[0]["severity"], "review");
    assert_eq!(rows[1]["severity"], "exempt");

    let directory = project.run(
        "exempt",
        &[
            "83",
            "--directory",
            "backfill",
            "--reason",
            "Rebuild every table.",
        ],
    );
    assert!(directory.status.success(), "{directory:?}");
    let rows = check(&project, &args, 0);
    assert_eq!(rows[0]["exemption_reason"], "Rebuild every table.");
    assert_eq!(rows[1]["exemption_reason"], "Reset every counter.");
    let outside = check(&project, &["--rule", "83", "writes.sql"], 1);
    assert!(outside.iter().all(|row| row["severity"] == "review"));
}

#[test]
fn staged_sql_and_rust_ignore_unstaged_fixes_and_unselected_files() {
    let project = project();
    let output = Command::new("git")
        .current_dir(project.path())
        .args(["add", "backfill/logs.sql", "inline.rs"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    project.write("backfill/logs.sql", "DELETE FROM logs WHERE expired;");
    project.write("inline.rs", "fn refresh() {}");
    let rows = check(&project, &["--staged", "--rule", "83"], 1);
    assert_eq!(
        sites(&rows),
        [
            ("backfill/logs.sql", 1),
            ("inline.rs", 2),
            ("inline.rs", 5),
            ("inline.rs", 7),
            ("inline.rs", 7),
            ("inline.rs", 16),
        ]
    );
}
