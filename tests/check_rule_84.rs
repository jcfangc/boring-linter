mod test_support_for_cli;

use std::process::Command;

use serde_json::Value;
use test_support_for_cli::Fixture;

const PROJECT: &str = "returning-per-write";
const RECONCILE: &str = "src/databases/mutation/orders/reconcile.sql";
const BATCH: &str = "src/databases/mutation/orders/clear.sql";
const INLINE: &str = "src/databases/mutation/orders/clear.rs";
const MIXED: &str = "src/databases/mutation/orders/mixed.sql";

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
fn only_business_queries_and_mutations_are_in_scope_by_default() {
    let project = Fixture::from_project("operation-boundaries");
    let rows = check(&project, &["--rule", "84"], 1);
    assert_eq!(sites(&rows), [(84, 1), (84, 2)], "{rows:#?}");
    assert_eq!(
        rows[0]["path"],
        "crates/shop/databases/query/stock/claim.SQL"
    );
    assert_eq!(rows[1]["path"], "src/databases/mutation/stock/clear.rs");
    assert!(
        rows.iter()
            .all(|row| row["rule"] == "SQL_WRITE_RETURNING" && row["severity"] == "review")
    );
    let mut default = check(&project, &[], 1);
    default.retain(|row| row["rule_number"] == 84);
    assert_eq!(default, rows);
    let migration = project.run("check", &["--rule", "84", "migrations/0001_reset.sql"]);
    assert!(migration.status.success());
    assert!(
        !String::from_utf8(migration.stdout)
            .unwrap()
            .contains("[84]")
    );
}

#[test]
fn each_cte_and_executed_statement_is_reviewed_for_its_own_returning_clause() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(RECONCILE);
    let rows = check(&project, &["--rule", "60,84", RECONCILE], 1);
    assert_eq!(
        sites(&rows),
        [2, 6, 8, 13, 19, 21].map(|line| (84, line)),
        "{rows:#?}"
    );
}

#[test]
fn batch_cleanup_can_explain_zero_rows_and_count_only_reporting() {
    let project = Fixture::from_project(PROJECT);
    let rows = check(&project, &["--rule", "60,84", BATCH], 1);
    assert_eq!(
        sites(&rows),
        [5, 6, 7, 7].map(|line| (84, line)),
        "{rows:#?}"
    );
    assert_ne!(rows[2]["cause"], rows[3]["cause"]);
    let unexplained = project.read(BATCH).replace("reason[84]", "reason[83]");
    project.write(BATCH, unexplained);
    let rows = check(&project, &["--rule", "84", BATCH], 1);
    assert_eq!(sites(&rows), [2, 5, 6, 7, 7].map(|line| (84, line)));
}

#[test]
fn sqlx_anchors_static_writes_and_reasons_to_the_argument_line() {
    let project = Fixture::from_project(PROJECT);
    let rows = check(&project, &["--rule", "60,84", INLINE], 1);
    assert_eq!(
        sites(&rows),
        [4, 6, 7, 7].map(|line| (84, line)),
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| row["path"] == INLINE));
    assert_ne!(rows[2]["cause"], rows[3]["cause"]);
}

#[test]
fn conflicts_filters_and_returning_are_independently_selectable() {
    let project = Fixture::from_project(PROJECT);
    let rows = check(&project, &["--rule", "60,82,83,84", MIXED], 1);
    assert_eq!(
        sites(&rows),
        [(82, 1), (83, 6), (84, 6), (83, 7), (84, 9), (83, 11)],
        "{rows:#?}"
    );
    // A local reason for one review must leave other checks in effect.
    for number in [82, 83, 84] {
        let selected = check(&project, &["--rule", &number.to_string(), MIXED], 1);
        let expected = rows.iter().filter(|row| row["rule_number"] == number);
        assert!(selected.iter().eq(expected), "{selected:#?}");
    }
}

#[test]
fn invalid_sql_is_left_to_rule_60_without_hiding_later_writes() {
    let project = Fixture::from_project("parse-recovery");
    let rows = check(&project, &["--rule", "60,84"], 1);
    assert_eq!(sites(&rows), [(60, 1), (84, 2)], "{rows:#?}");
}

fn stage(project: &Fixture, files: &[&str]) {
    let output = Command::new("git")
        .current_dir(project.path())
        .arg("add")
        .args(files)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn staged_sql_and_rust_use_scoped_exemptions_from_the_index() {
    let project = Fixture::from_project(PROJECT);
    let args = ["--staged", "--rule", "84"];
    stage(&project, &[BATCH, INLINE]);
    project.write(BATCH, "DELETE FROM orders WHERE expired RETURNING id;\n");
    project.write(INLINE, "fn clear() {}\n");
    assert!(check(&project, &["--rule", "84", BATCH, INLINE], 0).is_empty());
    // The file exception should win over its enclosing directory.
    for (scope, path, reason) in [
        ("--file", INLINE, "Only the total is displayed."),
        (
            "--directory",
            "src/databases/mutation/orders",
            "These batch jobs count affected rows.",
        ),
    ] {
        let output = project.run("exempt", &["84", scope, path, "--reason", reason]);
        assert!(output.status.success(), "{output:?}");
    }
    let rows = check(&project, &args, 1);
    assert_eq!(
        sites(&rows),
        [4, 6, 7, 7, 5, 6, 7, 7].map(|line| (84, line))
    );
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    stage(&project, &["boring.lock"]);
    let exempt = check(&project, &args, 0);
    assert_eq!(sites(&exempt), sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
    assert_eq!(
        exempt[0]["exemption_reason"],
        "Only the total is displayed."
    );
    assert_eq!(
        exempt[4]["exemption_reason"],
        "These batch jobs count affected rows."
    );
}
