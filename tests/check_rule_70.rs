mod test_support_for_cli;

use std::process::Command;

use serde_json::Value;
use test_support_for_cli::Fixture;

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let result = project.run(
        "check",
        &[args, &["--rule", "70", "--format", "json"]].concat(),
    );
    assert_eq!(result.status.code(), Some(status), "{result:?}");
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert!(rows.iter().all(|row| row["rule_number"] == 70), "{rows:?}");
    rows
}

fn sites(rows: &[Value]) -> Vec<(&str, u64)> {
    rows.iter()
        .map(|row| (row["path"].as_str().unwrap(), row["line"].as_u64().unwrap()))
        .collect()
}

#[test]
fn query_directories_report_explicit_writes_including_ctes_and_executed_explain() {
    let project = Fixture::from_project("classify-explicit-sql-writes");
    let rows = check(&project, &[], 1);
    let mut expected = vec![
        (
            "crates/services/service-orchard/databases/query/apples/change.SQL",
            1,
        ),
        ("src/databases/query/apples/inline.rs", 2),
        ("src/databases/query/apples/inline.rs", 5),
    ];
    expected.extend(
        (1..=13)
            .chain(16..=21)
            .map(|line| ("src/databases/query/apples/write.sql", line)),
    );
    expected.push(("src/databases/reads/apples/find.sql", 1));
    assert_eq!(sites(&rows), expected, "{rows:#?}");
    let selected = check(&project, &["src/databases/query/apples/read.sql"], 0);
    assert!(selected.is_empty());
    let full = project.run("check", &["--format", "json"]);
    assert_eq!(full.status.code(), Some(1), "{full:?}");
    let all: Vec<Value> = serde_json::from_slice(&full.stdout).unwrap();
    let kind_rows: Vec<_> = all
        .into_iter()
        .filter(|row| row["rule_number"] == 70)
        .collect();
    assert_eq!(sites(&kind_rows), expected);
    let migrations = project.run("check", &["--rule", "70", "migrations/0001_init.sql"]);
    assert!(migrations.status.success());
    assert!(
        !String::from_utf8(migrations.stdout)
            .unwrap()
            .contains("[70]")
    );
}

#[test]
fn mutation_classification_aggregates_same_stem_sql_and_rust() {
    let project = Fixture::from_project("aggregate-read-and-write-by-operation");
    let rows = check(&project, &[], 1);
    assert_eq!(
        sites(&rows),
        [
            ("src/databases/mutation/apples/inline_read.rs", 2),
            ("src/databases/mutation/apples/read_only.sql", 1),
            ("src/databases/mutation/apples/transaction.sql", 2),
        ],
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .all(|row| row["cause"].as_str().unwrap().contains("no explicit write"))
    );
    // A restricted scan is not evidence of the absence of an operation's writes.
    assert!(check(&project, &["src/databases/mutation/apples/paired.rs"], 0).is_empty());
    assert!(
        check(
            &project,
            &["src/databases/mutation/apples/read_only.sql"],
            0
        )
        .is_empty()
    );
}

fn stage(project: &Fixture, files: &[&str]) {
    let result = Command::new("git")
        .current_dir(project.path())
        .arg("add")
        .args(files)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}

#[test]
fn staged_classification_uses_positive_evidence_from_the_index() {
    let project = Fixture::from_project("staged-query-write-survives-worktree-edit");
    let query = "src/databases/query/apples/change.sql";
    let mutation = "src/databases/mutation/apples/read.sql";
    stage(&project, &[query, mutation]);
    project.write(query, "SELECT id FROM apples;\n");
    assert!(check(&project, &[query], 0).is_empty());
    assert_eq!(sites(&check(&project, &["--staged"], 1)), [(query, 1)]);
    let exempt = project.run(
        "exempt",
        &[
            "70",
            "--file",
            query,
            "--reason",
            "A legacy query acknowledges the selected apple.",
        ],
    );
    assert!(exempt.status.success(), "{exempt:?}");
    assert_eq!(check(&project, &["--staged"], 1)[0]["severity"], "review");
    stage(&project, &["boring.lock"]);
    let staged = check(&project, &["--staged"], 0);
    assert_eq!(staged[0]["severity"], "exempt");
    // A full worktree check still reviews the unrelated mutation.
    assert_eq!(sites(&check(&project, &[], 1)), [(mutation, 1)]);
}
