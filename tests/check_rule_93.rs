mod test_support_for_cli;

use test_support_for_cli::Fixture;

const PROJECT: &str = "event-import";
const REPLAY: &str = "ingest/replay.SQL";
const WORKER: &str = "worker.rs";

#[test]
fn default_and_targeted_scans_review_each_unexplained_insert() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(REPLAY);
    let rows = project.check_json(&["--rule", "60,82,93", REPLAY], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(93, 1), (93, 5), (93, 12)],
        "{rows:#?}"
    );
    assert!(
        rows.iter().all(|row| {
            row["rule"] == "SQL_UNTARGETED_DO_NOTHING" && row["severity"] == "review"
        })
    );
    let mut default = project.check_json(&[], 1);
    default.retain(|row| row["rule_number"] == 93);
    assert_eq!(default, project.check_json(&["--rule", "93"], 1));
}

#[test]
fn explicit_targets_pass_and_reasons_do_not_cross_between_conflict_actions() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,82,93", "targets.sql"], 1);
    assert_eq!(Fixture::sites(&rows), [(93, 7), (82, 9)], "{rows:#?}");
}

#[test]
fn only_executing_plans_count_and_parse_gaps_leave_later_inserts_visible() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,93", "plans.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(93, 6), (60, 7), (93, 8)],
        "{rows:#?}"
    );
}

#[test]
fn sqlx_uses_rust_reasons_and_keeps_two_inserts_in_one_argument_distinct() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,93", WORKER], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(93, 3), (93, 8), (93, 8)],
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| row["path"] == WORKER));
    assert_ne!(rows[1]["cause"], rows[2]["cause"]);
}

#[test]
fn staged_sources_only_use_staged_file_and_directory_exemptions() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&[REPLAY, WORKER]);
    project.write(
        REPLAY,
        "INSERT INTO events VALUES (1) ON CONFLICT (event_id) DO NOTHING;",
    );
    project.write(WORKER, "fn replay() {}");
    assert!(
        project
            .check_json(&["--rule", "93", REPLAY, WORKER], 0)
            .is_empty()
    );
    // Both exemptions must reach the index before the staged findings change.
    for (scope, path) in [("--directory", "ingest"), ("--file", WORKER)] {
        let output = project.run(
            "exempt",
            &[
                "93",
                scope,
                path,
                "--reason",
                "All unique keys identify the same event.",
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let args = ["--staged", "--rule", "93"];
    let rows = project.check_json(&args, 1);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 5, 12, 3, 8, 8].map(|line| (93, line))
    );
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    project.stage(&["boring.lock"]);
    let exempt = project.check_json(&args, 0);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}
