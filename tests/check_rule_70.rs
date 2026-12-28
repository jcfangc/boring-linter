pub mod cli;

use std::process::Command;

use cli::Fixture;
use serde_json::Value;

const CASE_AGGREGATE_READ_AND_WRITE_BY_OPERATION: &str = "aggregate-read-and-write-by-operation";
const CASE_CLASSIFY_EXPLICIT_SQL_WRITES: &str = "classify-explicit-sql-writes";
const CASE_STAGED_QUERY_WRITE_SURVIVES_WORKTREE_EDIT: &str =
    "staged-query-write-survives-worktree-edit";
const MIGRATIONS_0001_INIT_SQL: &str = "migrations/0001_init.sql";
const REASON_A_LEGACY_QUERY_ACKNOWLEDGES_THE_SELECTED_APPLE: &str =
    "A legacy query acknowledges the selected apple.";
const RULE_70: &str = "70";
const SELECT_ID_FROM_APPLES: &str = "SELECT id FROM apples;\n";
const SRC_DATABASES_MUTATION_APPLES_READ_SQL: &str = "src/databases/mutation/apples/read.sql";
const SRC_DATABASES_QUERY_APPLES_CHANGE_SQL: &str = "src/databases/query/apples/change.sql";
const SRC_DATABASES_QUERY_APPLES_READ_SQL: &str = "src/databases/query/apples/read.sql";
const SRC_DATABASES_QUERY_APPLES_WRITE_SQL: &str = "src/databases/query/apples/write.sql";
const SRC_DATABASES_READS_APPLES_FIND_SQL: &str = "src/databases/reads/apples/find.sql";

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let result = project.run(
        cli::CHECK,
        &[
            args,
            &[cli::RULE_FLAG, RULE_70, cli::FORMAT_FLAG, cli::JSON],
        ]
        .concat(),
    );
    assert_eq!(result.status.code(), Some(status), "{result:?}");
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert!(rows.iter().all(|row| row["rule_number"] == 70), "{rows:?}");
    rows
}

fn sites(rows: &[Value]) -> Vec<cli::Location<'_>> {
    // boring:reason[24] Preserve every write location, including duplicates, for ordered comparisons and failure diffs.
    rows.iter()
        .map(|row| {
            // An inline SQL location belongs to its Rust source file.
            cli::location(
                row[cli::PATH_KEY].as_str().unwrap(),
                row[cli::LINE_KEY].as_u64().unwrap(),
            )
        })
        .collect()
}

const CHECKED_RULE: u64 = 70;

#[test]
fn query_directories_report_explicit_writes_including_ctes_and_executed_explain() {
    let project = Fixture::from_project(CASE_CLASSIFY_EXPLICIT_SQL_WRITES);
    let rows = check(&project, &[], cli::FINDINGS);
    const INLINE: [cli::Location; 3] = [
        cli::location(
            "crates/services/service-orchard/databases/query/apples/change.SQL",
            1,
        ),
        cli::location("src/databases/query/apples/inline.rs", 2),
        cli::location("src/databases/query/apples/inline.rs", 5),
    ];
    const WRITE_LINES: &[u64] = &[
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 16, 17, 18, 19, 20, 21,
    ];
    const MISPLACED_READ: cli::Location = cli::location(SRC_DATABASES_READS_APPLES_FIND_SQL, 1);
    // boring:reason[24] Reuse the same ordered expectations for filtered and default checks.
    let expected: Vec<_> = INLINE
        .into_iter()
        .chain(
            WRITE_LINES
                .iter()
                .map(|&line| cli::location(SRC_DATABASES_QUERY_APPLES_WRITE_SQL, line)),
        )
        .chain(std::iter::once(MISPLACED_READ))
        .collect();
    assert_eq!(sites(&rows), expected, "{rows:#?}");
    let selected = check(
        &project,
        &[SRC_DATABASES_QUERY_APPLES_READ_SQL],
        cli::SUCCESS,
    );
    assert!(selected.is_empty());
    project.assert_default_findings(&[], CHECKED_RULE, &rows);
    let migrations = project.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_70, MIGRATIONS_0001_INIT_SQL],
    );
    assert!(migrations.status.success());
    assert!(
        !String::from_utf8(migrations.stdout)
            .unwrap()
            .contains("[70]")
    );
}

#[test]
fn mutation_classification_aggregates_same_stem_sql_and_rust() {
    let project = Fixture::from_project(CASE_AGGREGATE_READ_AND_WRITE_BY_OPERATION);
    let rows = check(&project, &[], cli::FINDINGS);
    assert_eq!(
        sites(&rows),
        [
            cli::location("src/databases/mutation/apples/inline_read.rs", 2),
            cli::location("src/databases/mutation/apples/partial_reason.sql", 3),
            cli::location("src/databases/mutation/apples/read_only.sql", 1),
            cli::location("src/databases/mutation/apples/transaction.sql", 2),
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
    let result = Command::new(cli::GIT)
        .current_dir(project.path())
        .arg(cli::GIT_ADD)
        .args(files)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}

#[test]
fn staged_classification_uses_positive_evidence_from_the_index() {
    let project = Fixture::from_project(CASE_STAGED_QUERY_WRITE_SURVIVES_WORKTREE_EDIT);
    let query = SRC_DATABASES_QUERY_APPLES_CHANGE_SQL;
    let mutation = SRC_DATABASES_MUTATION_APPLES_READ_SQL;
    stage(&project, &[query, mutation]);
    project.revise(query, SELECT_ID_FROM_APPLES);
    assert!(check(&project, &[query], 0).is_empty());
    assert_eq!(
        sites(&check(&project, &["--staged"], 1)),
        [cli::location(query, 1)]
    );
    let exempt = project.run(
        cli::EXEMPT,
        &[
            RULE_70,
            cli::FILE_FLAG,
            query,
            cli::REASON_FLAG,
            REASON_A_LEGACY_QUERY_ACKNOWLEDGES_THE_SELECTED_APPLE,
        ],
    );
    assert!(exempt.status.success(), "{exempt:?}");
    assert_eq!(check(&project, &["--staged"], 1)[0]["severity"], "review");
    stage(&project, &[cli::LOCK_FILE]);
    let staged = check(&project, &[cli::STAGED_FLAG], cli::SUCCESS);
    assert_eq!(staged[0]["severity"], "exempt");
    // A full worktree check still reviews the unrelated mutation.
    assert_eq!(
        sites(&check(&project, &[], 1)),
        [cli::location(mutation, 1)]
    );
}
