pub mod cli;

use cli::Fixture;

const FN_RESERVE: &str = "fn reserve() {}";
const PAUSE_ALL_QUEUES_DURING_MAINTENANCE: &str = "Pause all queues during maintenance.";
const QUERIES: &str = "queries";
const QUERIES_ALTERNATIVES_SQL: &str = "queries/alternatives.sql";
const QUERIES_CLAIM_SQL: &str = "queries/claim.SQL";
const QUERIES_GROUPED_SQL: &str = "queries/grouped.sql";
const QUERIES_NESTED_SQL: &str = "queries/nested.sql";
const QUERIES_REASONS_SQL: &str = "queries/reasons.sql";
const RECOVERY_SQL: &str = "recovery.sql";
const RULES_58_60_90: &str = "58,60,90";
const RULES_60_90: &str = "60,90";
const RULE_90: &str = "90";
const SELECT_ID_FROM_JOBS_WHERE_ID_1: &str = "SELECT id FROM jobs WHERE id = $1 FOR UPDATE;";
const WHERE: &str = "WHERE";
const WITHOUT_OF: &str = "without OF";

const PROJECT: &str = "reservations";
const TARGETS: &str = "queries/targets.sql";
const INLINE: &str = "worker.rs";

const CHECKED_RULE: u64 = 90;

#[test]
fn predicates_need_a_reference_to_rows_of_the_locking_query() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(QUERIES_CLAIM_SQL);
    let rows = project.check_json(
        &[cli::RULE_FLAG, RULES_60_90, QUERIES_CLAIM_SQL],
        cli::FINDINGS,
    );
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4, 5, 6, 7, 8, 9].map(|line| cli::site(90, line)),
        "{rows:#?}"
    );
    assert!(rows[0]["cause"].as_str().unwrap().contains("no WHERE"));
    assert!(rows[1]["cause"].as_str().unwrap().contains("WHERE TRUE"));
    assert!(
        rows[2]["cause"]
            .as_str()
            .unwrap()
            .contains("no visible reference")
    );
    assert!(
        rows.iter()
            .all(|row| row["rule"] == "SQL_LOCK_SCOPE" && row["severity"] == "review")
    );
    // The default run must report exactly the same findings as explicit selection.
    project.assert_default_findings(
        &[],
        CHECKED_RULE,
        &project.check_json(&[cli::RULE_FLAG, RULE_90], cli::FINDINGS),
    );
}

#[test]
fn each_where_alternative_needs_a_row_condition_unless_it_is_literal_false() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(
        &[cli::RULE_FLAG, RULES_60_90, QUERIES_ALTERNATIVES_SQL],
        cli::FINDINGS,
    );
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4, 5].map(|line| cli::site(90, line)),
        "{rows:#?}"
    );
}

#[test]
fn each_multi_source_query_needs_of_on_every_clause_and_reports_both_issues_once() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_90, TARGETS], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4, 6].map(|line| cli::site(90, line)),
        "{rows:#?}"
    );
    let causes = rows.iter().map(|row| row[cli::CAUSE_KEY].as_str().unwrap());
    const MISSING_WHERE: &[bool] = &[true, false, false, false, true];
    const MISSING_TARGET: &[bool] = &[true, true, true, true, false];
    assert!(
        causes
            .clone()
            .map(|cause| cause.contains(WHERE))
            .eq(MISSING_WHERE.iter().copied())
    );
    assert!(
        causes
            .map(|cause| cause.contains(WITHOUT_OF))
            .eq(MISSING_TARGET.iter().copied())
    );
}

#[test]
fn parenthesized_locks_share_one_select_and_preserve_missing_targets_on_either_side() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(
        &[cli::RULE_FLAG, RULES_60_90, QUERIES_GROUPED_SQL],
        cli::FINDINGS,
    );
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4].map(|line| cli::site(90, line)),
        "{rows:#?}"
    );
    assert!(
        rows[1..]
            .iter()
            .all(|row| row["cause"].as_str().unwrap().contains("without OF"))
    );
    assert!(rows[3]["cause"].as_str().unwrap().contains("no WHERE"));
}

#[test]
fn only_executed_locks_use_their_own_select_and_predicate() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(
        &[cli::RULE_FLAG, RULES_60_90, QUERIES_NESTED_SQL],
        cli::FINDINGS,
    );
    assert_eq!(
        Fixture::sites(&rows),
        [2, 9, 11, 14, 16, 19].map(|line| cli::site(90, line)),
        "{rows:#?}"
    );
}

#[test]
fn local_reasons_for_lock_scope_and_atomicity_are_independent() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(
        &[cli::RULE_FLAG, RULES_58_60_90, QUERIES_REASONS_SQL],
        cli::FINDINGS,
    );
    assert_eq!(
        Fixture::sites(&rows),
        [
            cli::site(90, 2),
            cli::site(58, 4),
            cli::site(58, 8),
            cli::site(58, 11)
        ],
        "{rows:#?}"
    );
}

#[test]
fn sqlx_uses_rust_reasons_and_distinguishes_the_embedded_queries() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_90, INLINE], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [3, 5, 7, 7].map(|line| cli::site(90, line)),
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| row["path"] == INLINE));
    assert!(
        rows[2]["cause"]
            .as_str()
            .unwrap()
            .contains("SQL line 3, column 9")
    );
    assert!(
        rows[3]["cause"]
            .as_str()
            .unwrap()
            .contains("SQL line 4, column 9")
    );
}

#[test]
fn unsupported_lock_strengths_and_lists_are_parse_gaps_without_hiding_later_locks() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_90, RECOVERY_SQL], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [
            cli::site(60, 1),
            cli::site(60, 2),
            cli::site(60, 3),
            cli::site(90, 4)
        ],
        "{rows:#?}"
    );
}

#[test]
fn staged_reviews_use_the_index_for_both_locks_and_scoped_exemptions() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&[TARGETS, INLINE]);
    project.revise(TARGETS, SELECT_ID_FROM_JOBS_WHERE_ID_1);
    project.revise(INLINE, FN_RESERVE);
    assert!(
        project
            .check_json(&["--rule", "90", TARGETS, INLINE], 0)
            .is_empty()
    );
    // Staged rows remain visible until the matching exemptions also reach the index.
    // Exercise each scope with its own path so a swapped selector cannot pass.
    for cli::Scope { flag: scope, path } in [
        cli::Scope {
            flag: cli::FILE_FLAG,
            path: INLINE,
        },
        cli::Scope {
            flag: cli::DIRECTORY_FLAG,
            path: QUERIES,
        },
    ] {
        // Bind each locking exception to the source containing the lock clause.
        let output = project.run(
            cli::EXEMPT,
            &[
                RULE_90,
                scope,
                path,
                cli::REASON_FLAG,
                PAUSE_ALL_QUEUES_DURING_MAINTENANCE,
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let args = [cli::STAGED_FLAG, cli::RULE_FLAG, RULE_90];
    let rows = project.check_json(&args, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4, 6, 3, 5, 7, 7].map(|line| cli::site(90, line))
    );
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    project.stage(&[cli::LOCK_FILE]);
    let exempt = project.check_json(&args, cli::SUCCESS);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}
