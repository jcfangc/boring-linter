pub mod cli;

use cli::Fixture;

const ALL_UNIQUE_KEYS_IDENTIFY_THE_SAME_EVENT: &str = "All unique keys identify the same event.";
const FN_REPLAY: &str = "fn replay() {}";
const INGEST: &str = "ingest";
const INSERT_INTO_EVENTS_VALUES_1_ON_CONFLICT: &str =
    "INSERT INTO events VALUES (1) ON CONFLICT (event_id) DO NOTHING;";
const PLANS_SQL: &str = "plans.sql";
const RULES_60_82_93: &str = "60,82,93";
const RULES_60_93: &str = "60,93";
const RULE_93: &str = "93";
const TARGETS_SQL: &str = "targets.sql";

const PROJECT: &str = "event-import";
const REPLAY: &str = "ingest/replay.SQL";
const WORKER: &str = "worker.rs";

const CHECKED_RULE: u64 = 93;

#[test]
fn default_and_targeted_scans_review_each_unexplained_insert() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(REPLAY);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_82_93, REPLAY], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(93, 1), cli::site(93, 5), cli::site(93, 12)],
        "{rows:#?}"
    );
    assert!(
        rows.iter().all(|row| {
            row["rule"] == "SQL_UNTARGETED_DO_NOTHING" && row["severity"] == "review"
        })
    );
    // The default run must report exactly the same findings as explicit selection.
    project.assert_default_findings(
        &[],
        CHECKED_RULE,
        &project.check_json(&[cli::RULE_FLAG, RULE_93], cli::FINDINGS),
    );
}

#[test]
fn explicit_targets_pass_and_reasons_do_not_cross_between_conflict_actions() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(
        &[cli::RULE_FLAG, RULES_60_82_93, TARGETS_SQL],
        cli::FINDINGS,
    );
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(93, 7), cli::site(82, 9)],
        "{rows:#?}"
    );
}

#[test]
fn only_executing_plans_count_and_parse_gaps_leave_later_inserts_visible() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_93, PLANS_SQL], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(93, 6), cli::site(60, 7), cli::site(93, 8)],
        "{rows:#?}"
    );
}

#[test]
fn sqlx_uses_rust_reasons_and_keeps_two_inserts_in_one_argument_distinct() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_93, WORKER], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(93, 3), cli::site(93, 8), cli::site(93, 8)],
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| row["path"] == WORKER));
    assert_ne!(rows[1]["cause"], rows[2]["cause"]);
}

#[test]
fn staged_sources_only_use_staged_file_and_directory_exemptions() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&[REPLAY, WORKER]);
    project.revise(REPLAY, INSERT_INTO_EVENTS_VALUES_1_ON_CONFLICT);
    project.revise(WORKER, FN_REPLAY);
    assert!(
        project
            .check_json(&["--rule", "93", REPLAY, WORKER], 0)
            .is_empty()
    );
    // Both exemptions must reach the index before the staged findings change.
    // Exercise each scope with its own path so a swapped selector cannot pass.
    for cli::Scope { flag: scope, path } in [
        cli::Scope {
            flag: cli::DIRECTORY_FLAG,
            path: INGEST,
        },
        cli::Scope {
            flag: cli::FILE_FLAG,
            path: WORKER,
        },
    ] {
        // Register the worker and ingestion decisions at their respective scopes.
        let output = project.run(
            cli::EXEMPT,
            &[
                RULE_93,
                scope,
                path,
                cli::REASON_FLAG,
                ALL_UNIQUE_KEYS_IDENTIFY_THE_SAME_EVENT,
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let args = [cli::STAGED_FLAG, cli::RULE_FLAG, RULE_93];
    let rows = project.check_json(&args, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 5, 12, 3, 8, 8].map(|line| cli::site(93, line))
    );
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    project.stage(&[cli::LOCK_FILE]);
    let exempt = project.check_json(&args, cli::SUCCESS);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}
