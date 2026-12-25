mod test_support_for_cli;

use std::process::Command;

use serde_json::Value;
use test_support_for_cli::Fixture;

const PROJECT: &str = "conflict-updates";
const SAVE: &str = "src/databases/query/stock/save.SQL";

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let output = project.run("check", &[args, &["--format", "json"]].concat());
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn sites(rows: &[Value]) -> Vec<(u64, u64)> {
    rows.iter()
        .map(|row| {
            (
                row["rule_number"].as_u64().unwrap(),
                row["line"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn each_insert_in_a_cte_or_main_statement_has_its_own_location_and_reason() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf("stock.sql");
    let rows = check(&project, &["--rule", "60,82", "stock.sql"], 1);
    let expected = [1, 6, 11, 18, 21, 26, 33].map(|line| (82, line));
    assert_eq!(sites(&rows), expected, "{rows:#?}");
    assert!(
        rows.iter()
            .all(|row| row["rule"] == "SQL_UPSERT_OVERWRITE" && row["severity"] == "review")
    );
    let mut default = check(&project, &["stock.sql"], 1);
    default.retain(|row| row["rule_number"] == 82);
    assert_eq!(default, rows);
}

#[test]
fn only_executed_plans_and_explicit_conflict_updates_trigger_review() {
    let project = Fixture::from_project(PROJECT);
    let rows = check(&project, &["--rule", "60,82", "explain.sql"], 1);
    assert_eq!(sites(&rows), [(82, 7), (82, 9), (82, 11)], "{rows:#?}");
    assert!(check(&project, &["--rule", "60,82", "append.sql"], 0).is_empty());
    let rows = check(&project, &["--rule", "58,70,82", SAVE], 1);
    assert_eq!(sites(&rows), [(70, 2), (82, 2)], "{rows:#?}");
}

#[test]
fn sqlx_anchors_each_update_to_the_argument_without_following_query_file_paths() {
    let project = Fixture::from_project(PROJECT);
    let rows = check(&project, &["--rule", "60,82", "queries.rs"], 1);
    assert_eq!(
        sites(&rows),
        [(82, 3), (82, 5), (82, 6), (82, 6)],
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| row["path"] == "queries.rs"));
    assert_ne!(rows[2]["cause"], rows[3]["cause"]);
}

#[test]
fn invalid_sql_is_left_to_rule_60_and_two_inserts_on_one_line_remain_distinct() {
    let project = Fixture::from_project("parse-recovery");
    let rows = check(&project, &["--rule", "60,82"], 1);
    assert_eq!(sites(&rows), [(60, 1), (82, 2), (82, 2)], "{rows:#?}");
    assert_ne!(rows[1]["cause"], rows[2]["cause"]);
}

fn stage(project: &Fixture, paths: &[&str]) {
    let output = Command::new("git")
        .current_dir(project.path())
        .arg("add")
        .args(paths)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn staged_sql_and_rust_use_only_staged_file_and_directory_exemptions() {
    let project = Fixture::from_project(PROJECT);
    stage(&project, &[SAVE, "queries.rs"]);
    project.write(SAVE, "SELECT 1;\n");
    project.write("queries.rs", "fn save() {}\n");
    assert!(check(&project, &["--rule", "82", SAVE, "queries.rs"], 0).is_empty());
    // Staged SQL and Rust have independent exceptions in the working tree.
    for (scope, path) in [("--file", "queries.rs"), ("--directory", "src/databases")] {
        let output = project.run(
            "exempt",
            &[
                "82",
                scope,
                path,
                "--reason",
                "Only the latest count is retained.",
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let args = ["--staged", "--rule", "82"];
    let rows = check(&project, &args, 1);
    assert_eq!(sites(&rows), [(82, 3), (82, 5), (82, 6), (82, 6), (82, 2)]);
    assert_eq!(rows[4]["path"], SAVE);
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    stage(&project, &["boring.lock"]);
    let exempt = check(&project, &args, 0);
    assert_eq!(sites(&exempt), sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}
