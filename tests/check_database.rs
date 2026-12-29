pub mod cli;

use cli::Fixture;
use std::process::Command;

const CASE_EXPLAIN_STATE_AND_NULLABILITY_INDEPENDENTLY: &str =
    "explain-state-and-nullability-independently";
const CASE_FINAL_AND_MUTABLE_SQL_MATERIALIZATIONS: &str = "final-and-mutable-sql-materializations";
const CASE_KEEP_STAGED_MATERIALIZATION_SEPARATE_FROM_WORKTREE: &str =
    "keep-staged-materialization-separate-from-worktree";
const CASE_RESUME_POSTGRES_REVIEW_AFTER_UNPARSED_STATEMENT: &str =
    "resume-postgres-review-after-unparsed-statement";
const CASE_SQLX_CHECKED_AND_RUNTIME_LOCKS_WITH_LOCAL_REASONS: &str =
    "sqlx-checked-and-runtime-locks-with-local-reasons";
const CASE_SQL_TABLE_HEADER_MATCHES_CURRENT_COLUMN_SET: &str =
    "sql-table-header-matches-current-column-set";
const CONFIG_JSON: &str = "config.json";
const CREATE_VIEW_DAILY_AS_SELECT_SUM_AMOUNT: &str =
    "CREATE VIEW daily AS SELECT sum(amount) FROM ledger;";
const DAILY_AS: &str = "daily AS";
const DAILY_TOTALS_AS: &str = "daily_totals AS";
const DERIVED_STATE: &str = r#""derived":["state"]"#;
const DOMAIN_SQL: &str = "domain.SQL";
const EMPTY: &str = "";
const IGNORED: &str = "ignored";
const INVALIDATE: &str = "invalidate";
const LEDGER_GROSS: &str = "ledger.gross";
const LEDGER_OLD_NAME: &str = "ledger.old_name";
const LEDGER_SQL: &str = "ledger.sql";
const NO_DERIVED_COLUMNS: &str = r#""derived":[]"#;
const NO_REFERENCES: &str = r#""references":[]"#;
const OTHER: &str = r#""other""#;
const PHASE_TEXT: &str = "phase text";
const PURPOSE: &str = "purpose";
const PURPSOE: &str = "purpsoe";
const REASON_CLOSING_PREVENTS_LATER_CHANGES_TO_RECORDED_TAX: &str =
    "Closing prevents later changes to recorded tax and net.";
const RECORD_DEVICE_READINGS: &str = "Record device readings";
const REFERENCES_FIELD: &str = r#","references":[]"#;
const REPLAY_LEDGER_ENTRIES: &str = "Replay ledger entries";
const REPORT_SQL: &str = "report.sql";
const RULES_58_60: &str = "58,60";
const RULE_53: &str = "53";
const RULE_59: &str = "59";
const SIGNALS: &str = r#""signals""#;
const SPACE: &str = " ";
const STATE_TEXT: &str = "state text";
const UNKNOWN_REFERENCE: &str = r#""references":["unknown"]"#;

#[test]
fn header_classifications_are_explicit_and_bidirectional() {
    let project = Fixture::from_project(CASE_SQL_TABLE_HEADER_MATCHES_CURRENT_COLUMN_SET);
    let valid = project.read(DOMAIN_SQL);
    let args = [cli::CONFIG_FLAG, CONFIG_JSON, cli::RULE_FLAG, RULE_53];
    assert!(project.check_json(&args, 0).is_empty());
    project.revise(DOMAIN_SQL, valid.replace(STATE_TEXT, PHASE_TEXT));
    let rows = project.check_json(&args, cli::FINDINGS);
    assert_eq!(rows.len(), 1);
    let message = rows.first().unwrap()[cli::CAUSE_KEY].as_str().unwrap();
    assert!(
        message.contains("state") && message.contains("phase"),
        "{message}"
    );
    // Vary one required field at a time against the original table definition.
    for broken in [
        valid.replace(REFERENCES_FIELD, EMPTY),
        valid.replace(NO_DERIVED_COLUMNS, DERIVED_STATE),
        valid.replace(RECORD_DEVICE_READINGS, SPACE),
        valid.replace(NO_REFERENCES, UNKNOWN_REFERENCE),
        valid.replace(SIGNALS, OTHER),
        valid.replace(PURPOSE, PURPSOE),
    ] {
        // A malformed or stale declaration must restore the table warning.
        project.revise(DOMAIN_SQL, broken);
        assert!(!project.check_json(&args, 1).is_empty());
    }
    let header = valid.lines().next().unwrap();
    project.revise(DOMAIN_SQL, format!("{header}\nSELECT 1;"));
    let stale = project.check_json(&args, cli::FINDINGS);
    assert_eq!(stale.len(), 1);
    assert_eq!(stale[0]["line"], 1);
}

#[test]
fn materializations_require_a_final_condition_or_a_complete_refresh_contract() {
    let project = Fixture::from_project(CASE_FINAL_AND_MUTABLE_SQL_MATERIALIZATIONS);
    let sql = project.read(LEDGER_SQL);
    // Even a clean schema still needs the independent repository decision.
    let initial = project.check_json(&[], cli::FINDINGS);
    assert_eq!(initial.len(), 6);
    assert!(initial[4..].iter().all(|row| row["rule_number"] == 77));
    assert_eq!(initial[3]["rule_number"], 74);
    assert_eq!(initial[1]["rule_number"], 106);
    assert_eq!(initial[2]["rule_number"], 107);
    assert_eq!(initial[0]["rule_number"], 67);
    assert!(project.check_json(&["--rule", "59"], 0).is_empty());
    // Each edit breaks a different part of the derivation contract.
    for broken in [
        sql.replace(REPLAY_LEDGER_ENTRIES, SPACE),
        sql.replace(LEDGER_GROSS, LEDGER_OLD_NAME),
        sql.replace(INVALIDATE, IGNORED),
        sql.replace(REASON_CLOSING_PREVENTS_LATER_CHANGES_TO_RECORDED_TAX, EMPTY),
        sql.replace(DAILY_AS, DAILY_TOTALS_AS),
    ] {
        // Run the default catalog to verify independent repository reminders survive.
        project.revise(LEDGER_SQL, broken);
        let rows = project.check_json(&[], cli::FINDINGS);
        assert_eq!(rows[0]["rule_number"], 67);
        assert_eq!(rows[3]["rule_number"], 74);
        assert_eq!(
            rows.iter().filter(|row| row["rule_number"] == 77).count(),
            2
        );
        assert!(rows[4..].iter().any(|row| row["rule_number"] == 59));
        assert!(
            rows[4..]
                .iter()
                .all(|row| matches!(row["rule_number"].as_u64(), Some(59 | 77)))
        );
    }
}

#[test]
fn staged_review_reads_both_sql_and_its_exemption_from_the_index() {
    let project = Fixture::from_project(CASE_KEEP_STAGED_MATERIALIZATION_SEPARATE_FROM_WORKTREE);
    let stage = |name: &str| {
        // Stage the SQL and the exemption separately to exercise partial updates.
        assert!(
            Command::new("git")
                .current_dir(project.path())
                .args(["add", name])
                .status()
                .unwrap()
                .success()
        )
    };
    stage(REPORT_SQL);
    project.revise(REPORT_SQL, CREATE_VIEW_DAILY_AS_SELECT_SUM_AMOUNT);
    let args = [cli::STAGED_FLAG, cli::RULE_FLAG, RULE_59];
    assert!(project.check_json(&["--rule", "59"], 0).is_empty());
    assert!(
        project
            .run(
                "exempt",
                &[
                    "59",
                    "--file",
                    "report.sql",
                    "--reason",
                    "The monthly ledger is frozen after close."
                ]
            )
            .status
            .success()
    );
    assert_eq!(project.check_json(&args, 1)[0]["severity"], "review");
    stage(cli::LOCK_FILE);
    assert_eq!(project.check_json(&args, 0)[0]["severity"], "exempt");
}

#[test]
fn inline_sqlx_checks_use_the_rust_literal_site_and_real_line_comments() {
    let project = Fixture::from_project(CASE_SQLX_CHECKED_AND_RUNTIME_LOCKS_WITH_LOCAL_REASONS);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_58_60], cli::FINDINGS);
    const EXPECTED_LINES: &[u64] = &[2, 3, 4];
    cli::assert_lines(&rows, EXPECTED_LINES);
    assert!(rows.iter().all(|r| r["rule_number"] == 58));
}

#[test]
fn distinct_reasons_can_share_one_column_and_never_leak_to_the_next() {
    let project = Fixture::from_project(CASE_EXPLAIN_STATE_AND_NULLABILITY_INDEPENDENTLY);
    let rows = project.check_json(&[], cli::FINDINGS);
    assert_eq!(rows.len(), 6, "{rows:?}");
    assert_eq!(rows[0]["rule_number"], 67);
    assert_eq!(rows[3]["rule_number"], 74);
    assert_eq!(rows[4]["rule_number"], 77);
    assert_eq!(rows[5]["line"], 8);
    assert_eq!(rows[5]["rule_number"], 54);
}

#[test]
fn one_unsupported_statement_does_not_hide_other_reviews() {
    let project = Fixture::from_project(CASE_RESUME_POSTGRES_REVIEW_AFTER_UNPARSED_STATEMENT);
    let rows = project.check_json(&[], cli::FINDINGS);
    const EXPECTED_RULES: &[u64] = &[67, 106, 107, 74, 58, 60, 59, 77];
    assert!(
        rows.iter()
            .map(|row| row[cli::RULE_NUMBER_KEY].as_u64().unwrap())
            .eq(EXPECTED_RULES.iter().copied()),
        "{rows:?}"
    );
}

#[test]
fn rejected_duplicate_cannot_erase_reference_or_materialization_evidence() {
    const CASE: &str = "duplicate-headers-preserve-first-declaration";
    const RULES: &str = "53,56,59,60";
    const ALL: &[&str] = &["."];
    let project = Fixture::from_project(CASE);
    project.stage(ALL);
    // A rejected duplicate must leave the same evidence in both snapshots.
    for staged in [None, Some(cli::STAGED_FLAG)] {
        // Scope the same checks to each source snapshot.
        let args = [cli::RULE_FLAG, RULES];
        let rows = project.check_json(
            &[args.as_slice(), staged.as_slice()].concat(),
            cli::FINDINGS,
        );
        assert_eq!(
            Fixture::sites(&rows),
            [cli::site(53, 2), cli::site(56, 4), cli::site(59, 5)]
        );
    }
}
