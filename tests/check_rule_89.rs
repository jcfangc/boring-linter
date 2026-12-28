pub mod cli;

use cli::Fixture;

const BYPASSES_SQL: &str = "bypasses.sql";
const FN_RESERVE: &str = "fn reserve() {}\n";
const ORIGINAL_QUERY: &str = "SELECT 1;\n";
const REASONS_SQL: &str = "reasons.sql";
const RESERVE_RS: &str = "reserve.rs";
const RESERVE_SQL: &str = "reserve.sql";
const RULES_60_89: &str = "60,89";
const RULE_89: &str = "89";

const PROJECT: &str = "reservations";

const CHECKED_RULE: u64 = 89;

#[test]
fn default_and_targeted_scans_review_each_calculation_against_its_own_column() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_89, RESERVE_SQL], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4, 5, 6, 7].map(|line| cli::site(89, line)),
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| {
        row["rule"] == "SQL_UPDATE_UNGUARDED_CALCULATION"
            && row["severity"] == "review"
            && row["remedy"]
                .as_str()
                .unwrap()
                .contains("boring:reason[89]")
    }));
    assert!(rows[2]["cause"].as_str().unwrap().contains("reserved"));
    assert!(rows[3]["cause"].as_str().unwrap().contains("qty, reserved"));
    assert!(rows[4]["cause"].as_str().unwrap().contains("\"Qty\""));
    assert!(!rows[5]["cause"].as_str().unwrap().contains("rev"));
    // The default run must report exactly the same findings as explicit selection.
    project.assert_default_findings(
        &[],
        CHECKED_RULE,
        &project.check_json(&[cli::RULE_FLAG, RULE_89], cli::FINDINGS),
    );
}

#[test]
fn accept_required_bounds_and_ignore_other_columns_and_queries() {
    let project = Fixture::from_project(PROJECT);
    assert!(
        project
            .check_json(&["--rule", "60,89", "allowed.sql"], 0)
            .is_empty()
    );
}

#[test]
fn reject_optional_bounds_joins_and_unrelated_predicates() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_89, BYPASSES_SQL], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        (1..=15).map(|line| cli::site(89, line)).collect::<Vec<_>>(),
        "{rows:#?}"
    );
}

#[test]
fn updates_in_ctes_and_executed_plans_use_their_own_where_and_reason() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(REASONS_SQL);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_89, REASONS_SQL], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [2, 8, 10, 12, 14].map(|line| cli::site(89, line)),
        "{rows:#?}"
    );
}

#[test]
fn staged_sql_and_rust_keep_their_own_reasons() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&[RESERVE_RS, REASONS_SQL]);
    project.revise(RESERVE_RS, FN_RESERVE);
    project.revise(REASONS_SQL, ORIGINAL_QUERY);
    assert!(
        project
            .check_json(&["--rule", "89", "reserve.rs", "reasons.sql"], 0)
            .is_empty()
    );
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_89, cli::STAGED_FLAG], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [2, 8, 10, 12, 14, 2, 9].map(|line| cli::site(89, line)),
        "{rows:#?}"
    );
    assert_eq!(rows[0]["path"], "reasons.sql");
    assert_eq!(rows[5]["path"], "reserve.rs");
}
