pub mod cli;

use cli::Fixture;

const CASE_ASSIGNMENT_ACTIONS: &str = "assignment-actions";
const CASE_MEMBER_NAMED_SRC: &str = "member-named-src";
const CASE_ONE_OPERATION_TWO_FILES: &str = "one-operation-two-files";
const FN_RELEASE: &str = "fn release() {}";
const REASON_85: &str = "reason[85]";
const REASON_91: &str = "reason[91]";
const REASON_THE_TWO_OPERATIONS_COORDINATE_ON_THE_SAME: &str =
    "The two operations coordinate on the same guarded balance.";
const RULES_60_91: &str = "60,91";
const RULES_60_91_92: &str = "60,91,92";
const RULES_91_92: &str = "91,92";
const RULE_91: &str = "91";
const SRC_DATABASES_MUTATION_STOCK: &str = "src/databases/mutation/stock";

const OVERLAP: &str = "overlapping-columns";
const RESERVE: &str = "src/databases/mutation/stock/reserve.sql";
const RELEASE: &str = "src/databases/mutation/stock/release.rs";
const RECONCILE: &str = "src/databases/mutation/stock/reconcile.SQL";

const CHECKED_RULE: u64 = 91;

#[test]
fn a_companion_is_not_a_second_owner_and_unrelated_scopes_stay_separate() {
    let project = Fixture::from_project(CASE_ONE_OPERATION_TWO_FILES);
    assert!(project.check_json(&["--rule", "60,91,92"], 0).is_empty());
}

#[test]
fn a_package_named_src_owns_both_its_operation_roots_but_not_its_parent() {
    let project = Fixture::from_project(CASE_MEMBER_NAMED_SRC);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_91_92], cli::FINDINGS);
    assert_eq!(rows.len(), 4, "{rows:#?}");
    assert!(
        rows.iter()
            .all(|r| r["path"].as_str().unwrap().starts_with("src/"))
    );
    assert_eq!(rows.iter().filter(|r| r["rule_number"] == 91).count(), 2);
    assert_eq!(rows.iter().filter(|r| r["rule_number"] == 92).count(), 2);
    project.stage(&[cli::ROOT]);
    assert!(
        project
            .check_json(&["--rule", "91", "--staged"], 0)
            .is_empty()
    );
}

#[test]
fn both_sides_see_the_other_operation_once_per_shared_column_and_site() {
    let project = Fixture::from_project(OVERLAP);
    project.use_crlf(RESERVE);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_91_92], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(91, 5), cli::site(91, 3), cli::site(91, 2)],
        "{rows:#?}"
    );
    assert_eq!(rows[0]["path"], RECONCILE);
    assert_eq!(rows[1]["path"], RELEASE);
    assert_eq!(rows[2]["path"], RESERVE);
    assert!(rows.iter().all(|row| {
        row["rule"] == "SQL_SHARED_COLUMN_WRITE"
            && row["cause"]
                .as_str()
                .unwrap()
                .contains("\"stock\".\"quantity\"")
    }));
    // The default run must report exactly the same findings as explicit selection.
    project.assert_default_findings(&[], CHECKED_RULE, &rows);
}

#[test]
fn an_explained_write_still_supplies_peer_evidence() {
    let project = Fixture::from_project(OVERLAP);
    let sql = project.read(RECONCILE);
    project.revise(RECONCILE, sql.replace(REASON_85, REASON_91));
    let rows = project.check_json(
        &[cli::RULE_FLAG, RULE_91, RECONCILE, RELEASE],
        cli::FINDINGS,
    );
    assert_eq!(Fixture::sites(&rows), [cli::site(91, 3)]);
    assert!(rows[0]["cause"].as_str().unwrap().contains("/reconcile"));
    assert!(project.check_json(&["--rule", "91", RELEASE], 0).is_empty());
}

#[test]
fn writes_in_query_directories_merge_actions_and_conflict_updates_share_the_index() {
    let project = Fixture::from_project(CASE_ASSIGNMENT_ACTIONS);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_91], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(91, 4), cli::site(91, 1), cli::site(91, 1)],
        "{rows:#?}"
    );
    assert!(rows.iter().all(|r| {
        r["cause"]
            .as_str()
            .unwrap()
            .contains("\"inventory\".\"price\"")
    }));
}

#[test]
fn the_staged_snapshot_never_borrows_unstaged_writers_or_reasons() {
    let project = Fixture::from_project(OVERLAP);
    let args = [cli::RULE_FLAG, RULE_91, cli::STAGED_FLAG];
    project.stage(&[RESERVE]);
    assert!(project.check_json(&args, 0).is_empty());
    project.stage(&[RELEASE]);
    project.revise(RELEASE, FN_RELEASE);
    let rows = project.check_json(&args, cli::FINDINGS);
    assert_eq!(Fixture::sites(&rows), [cli::site(91, 3), cli::site(91, 2)]);
    let lock = project.run(
        cli::EXEMPT,
        &[
            RULE_91,
            cli::DIRECTORY_FLAG,
            SRC_DATABASES_MUTATION_STOCK,
            cli::REASON_FLAG,
            REASON_THE_TWO_OPERATIONS_COORDINATE_ON_THE_SAME,
        ],
    );
    assert!(lock.status.success(), "{lock:?}");
    assert_eq!(project.check_json(&args, 1), rows);
    project.stage(&[cli::LOCK_FILE]);
    let exempt = project.check_json(&args, cli::SUCCESS);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}

const TESTS_MEMBER: &str = "tests-member";
#[test]
fn member_named_tests_keeps_its_production_layout() {
    let project = Fixture::from_project(TESTS_MEMBER);
    project.stage(&[cli::ROOT]);
    const REAL_ROOT: &str = "crates/tests/databases/";
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_91_92], cli::FINDINGS);
    assert_eq!(rows.len(), 4, "{rows:?}");
    assert!(
        rows.iter()
            .all(|row| row["path"].as_str().unwrap().starts_with(REAL_ROOT))
    );
    assert_eq!(
        rows.iter().filter(|row| row["rule_number"] == 91).count(),
        2
    );
    assert_eq!(
        rows.iter().filter(|row| row["rule_number"] == 92).count(),
        2
    );
}
