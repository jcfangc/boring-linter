pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_IGNORE_DATABASE_WORDS_IN_SOURCE: &str = "ignore-database-words-in-source";
const CHECK_COMMAND: &str = "check";
const EXTERN_RS: &str = "extern.rs";
const FILE_MACRO_RS: &str = "file_macro.rs";
const IMPORTS_RS: &str = "imports.rs";
const LIST_SQL: &str = "list.sql";
const MIGRATIONS: &str = "migrations";
const MIGRATIONS_0001_INIT_SQL: &str = "migrations/0001_init.sql";
const RULES_55_62: &str = "55,62";
const RULE_67: &str = "67";
const RUNTIME_RS: &str = "runtime.rs";
const SRC_DATABASES_QUERY_APPLES_FIND_RS: &str = "src/databases/query/apples/find.rs";
const TEST_RS: &str = "test.rs";
const TWO_SPACES: &str = "  ";

const DATABASE: &str = "one-reminder-for-database-evidence";
const REASON: &str = "CI runs tests with disposable databases, separate credentials and synthetic data. Deploy only reads the results.";

fn diagnostics(project: &Fixture, command: &str, args: &[&str], status: i32) -> Vec<Value> {
    let output = project.run(command, &[args, cli::JSON_OUTPUT].concat());
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

// boring:reason[50] Option<&str> is Copy. Passing it by value keeps the optional borrowed explanation without allocating.
fn assert_reminder(rows: &[Value], reason: Option<&str>) {
    const ISOLATION: u64 = 67;
    let row = {
        // Detect duplicate reminders even when multiple database signals are present.
        let mut matches = rows
            .iter()
            .filter(|row| row[cli::RULE_NUMBER_KEY] == ISOLATION);
        let row = matches.next().unwrap_or_else(|| panic!("{rows:?}"));
        assert!(matches.next().is_none(), "{rows:?}");
        row
    }; // boring:reason[51] Keep the cursor only until the second lookup proves the reminder is unique.
    assert_eq!(row["rule"], "DATABASE_TEST_ISOLATION");
    assert_eq!(row["path"], ".");
    assert!(
        row["remedy"]
            .as_str()
            .unwrap()
            .contains("Deploy may gate on results but must not run tests or manage their database")
    );
    assert_eq!(
        row["severity"],
        if reason.is_some() { "exempt" } else { "review" }
    );
    assert_eq!(row["exemption_reason"].as_str(), reason);
}

#[test]
fn each_database_signal_activates_one_repository_reminder() {
    let project = Fixture::from_project(DATABASE);
    // Exercise each activation signal without relying on any other database file.
    for path in [
        LIST_SQL,
        RUNTIME_RS,
        IMPORTS_RS,
        EXTERN_RS,
        FILE_MACRO_RS,
        TEST_RS,
        SRC_DATABASES_QUERY_APPLES_FIND_RS,
        MIGRATIONS_0001_INIT_SQL,
    ] {
        // A single source must trigger the repository reminder without selecting the runtime query rule.
        let rows = diagnostics(&project, CHECK_COMMAND, &[path], cli::FINDINGS);
        assert_reminder(&rows, None);
        assert!(rows.iter().all(|row| row["rule_number"] != 66));
    }
    assert_reminder(
        &diagnostics(&project, CHECK_COMMAND, &[], cli::FINDINGS),
        None,
    );
    let selected = diagnostics(
        &project,
        CHECK_COMMAND,
        &[cli::RULE_FLAG, RULES_55_62],
        cli::FINDINGS,
    );
    assert!(selected.iter().all(|row| row["rule_number"] != 67));
}

#[test]
fn source_text_does_not_trigger_isolation_but_explicit_selection_does() {
    let project = Fixture::from_project(CASE_IGNORE_DATABASE_WORDS_IN_SOURCE);
    let output = project.run(cli::CHECK, cli::JSON_OUTPUT);
    assert!(matches!(output.status.code(), Some(0 | 1)), "{output:?}");
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert!(rows.iter().all(|row| row["rule_number"] != 67));
    // Explicit selection should work through both command entry points.
    for command in [CHECK_COMMAND, cli::CHECK_REVIEW_WORKFLOW] {
        // Request the reminder even though automatic discovery found no database.
        let rows = diagnostics(&project, command, &[cli::RULE_FLAG, RULE_67], cli::FINDINGS);
        assert_reminder(&rows, None);
    }
    let staged = project.run(
        cli::CHECK,
        &[
            cli::STAGED_FLAG,
            cli::RULE_FLAG,
            RULE_67,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert_eq!(staged.status.code(), Some(2), "{staged:?}");
    assert!(staged.stdout.is_empty());
}

#[test]
fn isolation_requires_a_repository_reason_and_never_waives_sql_or_migration_tests() {
    let project = Fixture::from_project(DATABASE);
    // File scopes and empty explanations cannot establish repository isolation.
    for args in [
        &[
            RULE_67,
            cli::DIRECTORY_FLAG,
            MIGRATIONS,
            cli::REASON_FLAG,
            REASON,
        ][..],
        &[RULE_67, cli::FILE_FLAG, LIST_SQL, cli::REASON_FLAG, REASON],
        &[RULE_67, cli::REPOSITORY_FLAG, cli::REASON_FLAG, TWO_SPACES],
    ] {
        // A rejected request must leave no lock for the next attempt.
        let rejected = project.run(cli::EXEMPT, args);
        assert_eq!(rejected.status.code(), Some(2), "{rejected:?}");
        assert!(!project.path().join("boring.lock").exists());
    }
    let accepted = project.run(
        cli::EXEMPT,
        &[RULE_67, cli::REPOSITORY_FLAG, cli::REASON_FLAG, REASON],
    );
    assert!(accepted.status.success(), "{accepted:?}");
    // Both commands must honor the same repository decision.
    for command in [CHECK_COMMAND, cli::CHECK_REVIEW_WORKFLOW] {
        // A valid decision preserves the explanation in the report.
        let rows = diagnostics(&project, command, &[cli::RULE_FLAG, RULE_67], cli::SUCCESS);
        assert_reminder(&rows, Some(REASON));
    }
    let rows = diagnostics(&project, CHECK_COMMAND, &[], cli::FINDINGS);
    assert_reminder(&rows, Some(REASON));
    const INDEPENDENT_RULES: [u64; 4] = [55, 61, 62, 63];
    // Isolation review must not hide schema and test obligations.
    for rule in INDEPENDENT_RULES {
        // Require a live review for every independent obligation.
        assert!(
            rows.iter()
                .any(|row| row["rule_number"] == rule && row["severity"] == "review"),
            "{rows:?}"
        );
    }

    // Drop the owning fixture before checking that the next run starts clean.
    let path = project.path().to_owned();
    drop(project);
    assert!(!path.exists());
    let fresh = Fixture::from_project(DATABASE);
    assert!(!fresh.path().join("boring.lock").exists());
    assert_reminder(
        &diagnostics(&fresh, CHECK_COMMAND, &[], cli::FINDINGS),
        None,
    );
}
