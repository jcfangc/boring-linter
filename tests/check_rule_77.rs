pub mod cli;

use cli::Fixture;
use serde_json::Value;
use std::process::Command;

const CASE_SCHEMA_CHANGES_REQUIRE_MIGRATIONS: &str = "schema-changes-require-migrations";
const FN_CREATE: &str = "fn create() {}\n";
const MIGRATIONS_0001_CREATE_SQL: &str = "migrations/0001_create.sql";
const OPERATIONS_RS: &str = "operations.rs";
const OPERATIONS_SQL: &str = "operations.sql";
const REASON_THIS_FIXTURE_HOLDS_A_COMPATIBILITY_DDL_STATEMENT: &str =
    "This fixture holds a compatibility DDL statement.";
const RULE_77: &str = "77";
const SRC_DATABASES_MUTATION_MIGRATIONS_CREATE_SQL: &str =
    "src/databases/mutation/migrations/create.sql";
const TESTS_DATABASES_QUERY_MIGRATIONS_SETUP_SQL: &str =
    "tests/databases/query/migrations/setup.sql";
const TESTS_MIGRATIONS_SETUP_SQL: &str = "tests/migrations/setup.sql";

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let output = project.run(
        cli::CHECK,
        &[
            args,
            &[cli::RULE_FLAG, RULE_77, cli::FORMAT_FLAG, cli::JSON],
        ]
        .concat(),
    );
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

// Pair the DDL keyword line with the SQL or Rust source that contains it.
#[derive(Debug, PartialEq)]
struct Site<'a> {
    path: &'a str,
    line: u64,
}

const INLINE_DDL: Site = Site {
    path: OPERATIONS_RS,
    line: 2,
};
fn sites(rows: &[Value]) -> impl Iterator<Item = Site<'_>> {
    rows.iter().map(|row| Site {
        path: row[cli::PATH_KEY].as_str().unwrap(),
        line: row[cli::LINE_KEY].as_u64().unwrap(),
    })
}

#[test]
fn explicit_schema_changes_are_reviewed_at_their_actual_source() {
    let project = Fixture::from_project(CASE_SCHEMA_CHANGES_REQUIRE_MIGRATIONS);
    let rows = check(&project, &[], cli::FINDINGS);
    const SQL_LINES: &[u64] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 12, 21, 22, 23];
    const OUTSIDE_MIGRATIONS: [Site; 3] = [
        Site {
            path: SRC_DATABASES_MUTATION_MIGRATIONS_CREATE_SQL,
            line: 1,
        },
        Site {
            path: TESTS_DATABASES_QUERY_MIGRATIONS_SETUP_SQL,
            line: 1,
        },
        Site {
            path: TESTS_MIGRATIONS_SETUP_SQL,
            line: 1,
        },
    ];
    let expected = std::iter::once(INLINE_DDL)
        .chain(SQL_LINES.iter().map(|&line| Site {
            path: OPERATIONS_SQL,
            line,
        }))
        .chain(OUTSIDE_MIGRATIONS);
    assert!(sites(&rows).eq(expected), "{rows:?}");
    let reason = project.run(
        cli::EXEMPT,
        &[
            RULE_77,
            cli::FILE_FLAG,
            OPERATIONS_RS,
            cli::REASON_FLAG,
            REASON_THIS_FIXTURE_HOLDS_A_COMPATIBILITY_DDL_STATEMENT,
        ],
    );
    assert!(reason.status.success(), "{reason:?}");
    assert_eq!(check(&project, &[], 1)[0]["severity"], "exempt");
}

#[test]
fn staged_ddl_is_checked_without_reading_the_worktree_fix() {
    let project = Fixture::from_project(CASE_SCHEMA_CHANGES_REQUIRE_MIGRATIONS);
    let output = Command::new(cli::GIT)
        .current_dir(project.path())
        .args([cli::GIT_ADD, OPERATIONS_RS, MIGRATIONS_0001_CREATE_SQL])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    project.revise(OPERATIONS_RS, FN_CREATE);
    let rows = check(&project, &[cli::STAGED_FLAG], cli::FINDINGS);
    assert!(sites(&rows).eq([INLINE_DDL]), "{rows:?}");
}

const TESTS_MEMBER: &str = "tests-member";
#[test]
fn member_named_tests_keeps_its_production_layout() {
    let project = Fixture::from_project(TESTS_MEMBER);
    project.stage(&[cli::ROOT]);
    assert!(check(&project, &[], cli::SUCCESS).is_empty());
    const DECLARATION: &str = "crates/tests/Cargo.toml";
    const MIGRATION: &str = "crates/tests/migrations/0001_create.sql";
    const REMOVE: &str = "rm";
    const CACHED: &str = "--cached";
    const PATH_KEY: &str = "path";
    assert!(check(&project, &[MIGRATION], cli::SUCCESS).is_empty());
    assert!(check(&project, &[cli::STAGED_FLAG], cli::SUCCESS).is_empty());
    let removed = Command::new(cli::GIT)
        .current_dir(project.path())
        .args([REMOVE, CACHED, DECLARATION])
        .output()
        .unwrap();
    assert!(removed.status.success());
    let rows = check(&project, &[cli::STAGED_FLAG], cli::FINDINGS);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0][PATH_KEY], MIGRATION);
    assert!(check(&project, &[], cli::SUCCESS).is_empty());
}
