pub mod cli;

use cli::Fixture;

const FN_REPORT: &str = "fn report() {}";
const INLINE_RS: &str = "inline.rs";
const PLANS_SQL: &str = "plans.sql";
const RECOVERY_SQL: &str = "recovery.sql";
const REPORTS: &str = "reports";
const RULES_59_60_86: &str = "59,60,86";
const RULES_60_86: &str = "60,86";
const RULE_86: &str = "86";
const SELECT_ID_FROM_SHIPMENTS: &str = "SELECT id FROM shipments;";
const SHIPMENTS_MUST_BE_STABLE_ACROSS_AUDIT_PASSES: &str =
    "Shipments must be stable across audit passes.";
const UNCHANGED_SQL: &str = "unchanged.sql";

const PROJECT: &str = "shipment-report";
const PICK: &str = "reports/pick.SQL";
const MATERIALIZATION: u64 = 86;
const MONTHLY: &str = "reports/monthly.sql";

#[test]
fn nested_and_data_modifying_ctes_have_independent_names_and_reasons() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(PICK);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_86, PICK], cli::FINDINGS);
    const MATERIALIZED_LINES: &[u64] = &[2, 7, 12, 18, 22, 22];
    assert!(
        rows.iter()
            .all(|row| row[cli::RULE_NUMBER_KEY] == MATERIALIZATION),
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .map(|row| row[cli::LINE_KEY].as_u64().unwrap())
            .eq(MATERIALIZED_LINES.iter().copied()),
        "{rows:#?}"
    );
    assert!(rows[0]["cause"].as_str().unwrap().contains(r#""Ready""#));
    assert_ne!(rows[4]["cause"], rows[5]["cause"]);
    assert!(
        rows.iter()
            .all(|row| row["rule"] == "SQL_QUERY_MATERIALIZATION" && row["severity"] == "review")
    );
    // The default run must report exactly the same findings as explicit selection.
    project.assert_default_findings(
        &[],
        MATERIALIZATION,
        &project.check_json(&[cli::RULE_FLAG, RULE_86], cli::FINDINGS),
    );
}

#[test]
fn create_table_as_and_select_into_review_each_result_including_the_source_cte() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_86, MONTHLY], cli::FINDINGS);
    const MATERIALIZED_LINES: &[u64] = &[1, 3, 4, 6, 9, 12, 19, 20];
    assert!(
        rows.iter()
            .all(|row| row[cli::RULE_NUMBER_KEY] == MATERIALIZATION),
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .map(|row| row[cli::LINE_KEY].as_u64().unwrap())
            .eq(MATERIALIZED_LINES.iter().copied()),
        "{rows:#?}"
    );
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
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_86, PLANS_SQL], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(86, 6), cli::site(86, 8), cli::site(86, 9)],
        "{rows:#?}"
    );
}

#[test]
fn implicit_plans_and_empty_tables_are_skipped_and_views_stay_with_rule_59() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(
        &[cli::RULE_FLAG, RULES_59_60_86, UNCHANGED_SQL],
        cli::FINDINGS,
    );
    assert_eq!(Fixture::sites(&rows), [cli::site(59, 11)], "{rows:#?}");
}

#[test]
fn sqlx_uses_the_rust_argument_and_keeps_each_embedded_site_distinct() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_86, INLINE_RS], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [
            cli::site(86, 4),
            cli::site(86, 7),
            cli::site(86, 12),
            cli::site(86, 12)
        ],
        "{rows:#?}"
    );
    assert_ne!(rows[2]["cause"], rows[3]["cause"]);
    assert!(rows.iter().all(|row| row["path"] == "inline.rs"));
}

#[test]
fn parse_failures_belong_to_rule_60_and_leave_later_statements_visible() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_86, RECOVERY_SQL], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(60, 1), cli::site(86, 2)],
        "{rows:#?}"
    );
}

#[test]
fn staged_checks_read_both_source_and_exemptions_from_the_index() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&[INLINE_RS, PICK]);
    project.revise(INLINE_RS, FN_REPORT);
    project.revise(PICK, SELECT_ID_FROM_SHIPMENTS);
    assert!(
        project
            .check_json(&["--rule", "86", "inline.rs", PICK], 0)
            .is_empty()
    );
    // Neither scoped exception can affect the staged scan until its lockfile is staged.
    // Exercise each scope with its own path so a swapped selector cannot pass.
    for cli::Scope { flag: scope, path } in [
        cli::Scope {
            flag: cli::DIRECTORY_FLAG,
            path: REPORTS,
        },
        cli::Scope {
            flag: cli::FILE_FLAG,
            path: INLINE_RS,
        },
    ] {
        // A materialization decision should affect only the selected report or inline source.
        let output = project.run(
            cli::EXEMPT,
            &[
                RULE_86,
                scope,
                path,
                cli::REASON_FLAG,
                SHIPMENTS_MUST_BE_STABLE_ACROSS_AUDIT_PASSES,
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let args = [cli::STAGED_FLAG, cli::RULE_FLAG, RULE_86];
    let rows = project.check_json(&args, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [4, 7, 12, 12, 2, 7, 12, 18, 22, 22].map(|line| cli::site(86, line))
    );
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    project.stage(&[cli::LOCK_FILE]);
    let exempt = project.check_json(&args, cli::SUCCESS);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}
