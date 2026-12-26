mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

const PROJECT: &str = "stock-reconciliation";
const APPLY: &str = "src/databases/mutation/stock/apply.sql";
const INLINE: &str = "src/databases/mutation/stock/apply.rs";
const MIGRATION: &str = "migrations/0002_clear_staging.SQL";

fn lines(rows: &[Value]) -> Vec<u64> {
    assert!(rows.iter().all(|row| row["rule_number"] == 85), "{rows:#?}");
    rows.iter()
        .map(|row| row["line"].as_u64().unwrap())
        .collect()
}

#[test]
fn default_and_targeted_scans_review_even_filtered_writes_with_returning() {
    let project = Fixture::from_project(PROJECT);
    let mut default = project.check_json(&[], 1);
    default.retain(|row| row["rule_number"] == 85);
    assert_eq!(default, project.check_json(&["--rule", "85"], 1));
    let rows = project.check_json(&["--rule", "60,85", APPLY], 1);
    assert_eq!(lines(&rows), [3, 4, 9]);
    assert!(rows.iter().all(|row| {
        row["rule"] == "SQL_MUTATION_REASON"
            && row["severity"] == "review"
            && row["remedy"]
                .as_str()
                .unwrap()
                .contains("boring:reason[85]")
    }));
}

#[test]
fn separate_reasons_for_each_cte_and_main_write_including_executed_plans() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf("reconcile.sql");
    let rows = project.check_json(&["--rule", "60,85", "reconcile.sql"], 1);
    assert_eq!(lines(&rows), [2, 7, 9, 11, 13, 15, 19, 21]);
    assert!(
        project
            .check_json(&["--rule", "60,85", "preserve.sql"], 0)
            .is_empty()
    );
}

#[test]
fn merge_uses_each_action_keyword_and_truncate_uses_the_first_token() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,85", "merge.sql"], 1);
    assert_eq!(lines(&rows), [3, 5, 12]);
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .starts_with("MERGE DELETE")
    );
    assert!(
        rows[1]["cause"]
            .as_str()
            .unwrap()
            .starts_with("MERGE UPDATE")
    );
    let rows = project.check_json(&["--rule", "60,85", MIGRATION], 1);
    assert_eq!(lines(&rows), [2, 7, 7]);
    assert_ne!(rows[1]["cause"], rows[2]["cause"]);
}

#[test]
fn only_a_standalone_nonempty_adjacent_reason_at_matching_indent_applies() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,85", "tests/reasons.sql"], 1);
    assert_eq!(lines(&rows), [2, 5, 7, 9, 12]);
}

#[test]
fn sqlx_uses_argument_lines_and_rust_reasons_but_retains_distinct_sql_positions() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,85", INLINE], 1);
    assert_eq!(lines(&rows), [4, 6, 7, 7, 16]);
    assert!(rows.iter().all(|row| row["path"] == INLINE));
    assert_ne!(rows[2]["cause"], rows[3]["cause"]);
}

#[test]
fn unparsed_sql_goes_to_rule_60_and_the_next_statement_still_gets_reviewed() {
    let project = Fixture::from_project("parse-recovery");
    let rows = project.check_json(&["--rule", "60,85"], 1);
    assert_eq!(rows[0]["rule_number"], 60);
    assert_eq!(rows[0]["line"], 1);
    assert_eq!(lines(&rows[1..]), [2]);
}

#[test]
fn staged_sql_rust_and_exemptions_use_the_same_snapshot() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&[INLINE, APPLY]);
    project.write(INLINE, "fn reconcile() {}\n");
    project.write(APPLY, "SELECT 1;\n");
    assert!(
        project
            .check_json(&["--rule", "85", INLINE, APPLY], 0)
            .is_empty()
    );
    // The file exemption should win over its enclosing directory.
    for (scope, path, reason) in [
        ("--file", INLINE, "Purge only obsolete staging rows."),
        (
            "--directory",
            "src/databases/mutation/stock",
            "Apply only the stock corrections.",
        ),
    ] {
        let output = project.run("exempt", &["85", scope, path, "--reason", reason]);
        assert!(output.status.success(), "{output:?}");
    }
    let args = ["--staged", "--rule", "85"];
    let rows = project.check_json(&args, 1);
    assert_eq!(lines(&rows), [4, 6, 7, 7, 16, 3, 4, 9]);
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    project.stage(&["boring.lock"]);
    let exempt = project.check_json(&args, 0);
    assert_eq!(lines(&exempt), lines(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
    assert_eq!(
        exempt[0]["exemption_reason"],
        "Purge only obsolete staging rows."
    );
    assert_eq!(
        exempt[5]["exemption_reason"],
        "Apply only the stock corrections."
    );
}
