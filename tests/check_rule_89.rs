mod test_support_for_cli;

use test_support_for_cli::Fixture;

const PROJECT: &str = "reservations";

#[test]
fn default_and_targeted_scans_review_each_calculation_against_its_own_column() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,89", "reserve.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4, 5, 6, 7].map(|line| (89, line)),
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
    let mut default = project.check_json(&[], 1);
    default.retain(|row| row["rule_number"] == 89);
    assert_eq!(default, project.check_json(&["--rule", "89"], 1));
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
    let rows = project.check_json(&["--rule", "60,89", "bypasses.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        (1..=15).map(|line| (89, line)).collect::<Vec<_>>(),
        "{rows:#?}"
    );
}

#[test]
fn updates_in_ctes_and_executed_plans_use_their_own_where_and_reason() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf("reasons.sql");
    let rows = project.check_json(&["--rule", "60,89", "reasons.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [2, 8, 10, 12, 14].map(|line| (89, line)),
        "{rows:#?}"
    );
}

#[test]
fn staged_sql_and_rust_keep_their_own_reasons() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&["reserve.rs", "reasons.sql"]);
    project.write("reserve.rs", "fn reserve() {}\n");
    project.write("reasons.sql", "SELECT 1;\n");
    assert!(
        project
            .check_json(&["--rule", "89", "reserve.rs", "reasons.sql"], 0)
            .is_empty()
    );
    let rows = project.check_json(&["--rule", "89", "--staged"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [2, 8, 10, 12, 14, 2, 9].map(|line| (89, line)),
        "{rows:#?}"
    );
    assert_eq!(rows[0]["path"], "reasons.sql");
    assert_eq!(rows[5]["path"], "reserve.rs");
}
