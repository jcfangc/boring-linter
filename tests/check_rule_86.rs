mod test_support_for_cli;

use test_support_for_cli::Fixture;

const PROJECT: &str = "shipment-report";
const PICK: &str = "reports/pick.SQL";
const MONTHLY: &str = "reports/monthly.sql";

#[test]
fn nested_and_data_modifying_ctes_have_independent_names_and_reasons() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(PICK);
    let rows = project.check_json(&["--rule", "60,86", PICK], 1);
    let expected = [2, 7, 12, 18, 22, 22].map(|line| (86, line));
    assert_eq!(Fixture::sites(&rows), expected, "{rows:#?}");
    assert!(rows[0]["cause"].as_str().unwrap().contains(r#""Ready""#));
    assert_ne!(rows[4]["cause"], rows[5]["cause"]);
    assert!(
        rows.iter()
            .all(|row| row["rule"] == "SQL_QUERY_MATERIALIZATION" && row["severity"] == "review")
    );
    let mut default = project.check_json(&[], 1);
    default.retain(|row| row["rule_number"] == 86);
    assert_eq!(default, project.check_json(&["--rule", "86"], 1));
}

#[test]
fn create_table_as_and_select_into_review_each_result_including_the_source_cte() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,86", MONTHLY], 1);
    let expected = [1, 3, 4, 6, 9, 12, 19, 20].map(|line| (86, line));
    assert_eq!(Fixture::sites(&rows), expected, "{rows:#?}");
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .contains("CREATE TABLE AS at SQL line 1, column 1")
    );
    assert!(rows[2]["cause"].as_str().unwrap().contains("open_orders"));
    assert!(rows[4]["cause"].as_str().unwrap().contains("SELECT INTO"));
}

#[test]
fn only_executing_explain_plans_reach_their_nested_queries() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,86", "plans.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(86, 6), (86, 8), (86, 9)],
        "{rows:#?}"
    );
}

#[test]
fn implicit_plans_and_empty_tables_are_skipped_and_views_stay_with_rule_59() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "59,60,86", "unchanged.sql"], 1);
    assert_eq!(Fixture::sites(&rows), [(59, 11)], "{rows:#?}");
}

#[test]
fn sqlx_uses_the_rust_argument_and_keeps_each_embedded_site_distinct() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,86", "inline.rs"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(86, 4), (86, 7), (86, 12), (86, 12)],
        "{rows:#?}"
    );
    assert_ne!(rows[2]["cause"], rows[3]["cause"]);
    assert!(rows.iter().all(|row| row["path"] == "inline.rs"));
}

#[test]
fn parse_failures_belong_to_rule_60_and_leave_later_statements_visible() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,86", "recovery.sql"], 1);
    assert_eq!(Fixture::sites(&rows), [(60, 1), (86, 2)], "{rows:#?}");
}

#[test]
fn staged_checks_read_both_source_and_exemptions_from_the_index() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&["inline.rs", PICK]);
    project.write("inline.rs", "fn report() {}");
    project.write(PICK, "SELECT id FROM shipments;");
    assert!(
        project
            .check_json(&["--rule", "86", "inline.rs", PICK], 0)
            .is_empty()
    );
    // Neither scoped exception can affect the staged scan until its lockfile is staged.
    for (scope, path) in [("--directory", "reports"), ("--file", "inline.rs")] {
        let output = project.run(
            "exempt",
            &[
                "86",
                scope,
                path,
                "--reason",
                "Shipments must be stable across audit passes.",
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let args = ["--staged", "--rule", "86"];
    let rows = project.check_json(&args, 1);
    assert_eq!(
        Fixture::sites(&rows),
        [4, 7, 12, 12, 2, 7, 12, 18, 22, 22].map(|line| (86, line))
    );
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    project.stage(&["boring.lock"]);
    let exempt = project.check_json(&args, 0);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}
