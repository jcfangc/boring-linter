mod test_support_for_cli;

use test_support_for_cli::Fixture;

const PROJECT: &str = "reservations";
const TARGETS: &str = "queries/targets.sql";
const INLINE: &str = "worker.rs";

#[test]
fn predicates_need_a_reference_to_rows_of_the_locking_query() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf("queries/claim.SQL");
    let rows = project.check_json(&["--rule", "60,90", "queries/claim.SQL"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4, 5, 6, 7, 8, 9].map(|line| (90, line)),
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
    let mut default = project.check_json(&[], 1);
    default.retain(|row| row["rule_number"] == 90);
    assert_eq!(default, project.check_json(&["--rule", "90"], 1));
}

#[test]
fn each_where_alternative_needs_a_row_condition_unless_it_is_literal_false() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,90", "queries/alternatives.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4, 5].map(|line| (90, line)),
        "{rows:#?}"
    );
}

#[test]
fn each_multi_source_query_needs_of_on_every_clause_and_reports_both_issues_once() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,90", TARGETS], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4, 6].map(|line| (90, line)),
        "{rows:#?}"
    );
    let causes = rows.iter().map(|row| row["cause"].as_str().unwrap());
    let issues = causes.map(|cause| (cause.contains("WHERE"), cause.contains("without OF")));
    assert!(issues.eq([
        (true, true),
        (false, true),
        (false, true),
        (false, true),
        (true, false)
    ]));
}

#[test]
fn parenthesized_locks_share_one_select_and_preserve_missing_targets_on_either_side() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,90", "queries/grouped.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4].map(|line| (90, line)),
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
    let rows = project.check_json(&["--rule", "60,90", "queries/nested.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [2, 9, 11, 14, 16, 19].map(|line| (90, line)),
        "{rows:#?}"
    );
}

#[test]
fn local_reasons_for_lock_scope_and_atomicity_are_independent() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "58,60,90", "queries/reasons.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(90, 2), (58, 4), (58, 8), (58, 11)],
        "{rows:#?}"
    );
}

#[test]
fn sqlx_uses_rust_reasons_and_distinguishes_the_embedded_queries() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,90", INLINE], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [3, 5, 7, 7].map(|line| (90, line)),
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
    let rows = project.check_json(&["--rule", "60,90", "recovery.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(60, 1), (60, 2), (60, 3), (90, 4)],
        "{rows:#?}"
    );
}

#[test]
fn staged_reviews_use_the_index_for_both_locks_and_scoped_exemptions() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&[TARGETS, INLINE]);
    project.write(TARGETS, "SELECT id FROM jobs WHERE id = $1 FOR UPDATE;");
    project.write(INLINE, "fn reserve() {}");
    assert!(
        project
            .check_json(&["--rule", "90", TARGETS, INLINE], 0)
            .is_empty()
    );
    // Staged rows remain visible until the matching exemptions also reach the index.
    for (scope, path) in [("--file", INLINE), ("--directory", "queries")] {
        let output = project.run(
            "exempt",
            &[
                "90",
                scope,
                path,
                "--reason",
                "Pause all queues during maintenance.",
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let args = ["--staged", "--rule", "90"];
    let rows = project.check_json(&args, 1);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4, 6, 3, 5, 7, 7].map(|line| (90, line))
    );
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    project.stage(&["boring.lock"]);
    let exempt = project.check_json(&args, 0);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}
