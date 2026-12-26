mod test_support_for_cli;

use test_support_for_cli::Fixture;

const OVERLAP: &str = "overlapping-columns";
const RESERVE: &str = "src/databases/mutation/stock/reserve.sql";
const RELEASE: &str = "src/databases/mutation/stock/release.rs";
const RECONCILE: &str = "src/databases/mutation/stock/reconcile.SQL";

#[test]
fn a_companion_is_not_a_second_owner_and_unrelated_scopes_stay_separate() {
    let project = Fixture::from_project("one-operation-two-files");
    assert!(project.check_json(&["--rule", "60,91,92"], 0).is_empty());
}

#[test]
fn a_package_named_src_owns_both_its_operation_roots_but_not_its_parent() {
    let project = Fixture::from_project("member-named-src");
    let rows = project.check_json(&["--rule", "91,92"], 1);
    assert_eq!(rows.len(), 4, "{rows:#?}");
    assert!(
        rows.iter()
            .all(|r| r["path"].as_str().unwrap().starts_with("src/"))
    );
    assert_eq!(rows.iter().filter(|r| r["rule_number"] == 91).count(), 2);
    assert_eq!(rows.iter().filter(|r| r["rule_number"] == 92).count(), 2);
    project.stage(&["."]);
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
    let rows = project.check_json(&["--rule", "60,91,92"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(91, 5), (91, 3), (91, 2)],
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
    let mut all = project.check_json(&[], 1);
    all.retain(|row| row["rule_number"] == 91);
    assert_eq!(all, rows);
}

#[test]
fn an_explained_write_still_supplies_peer_evidence() {
    let project = Fixture::from_project(OVERLAP);
    let sql = project.read(RECONCILE);
    project.write(RECONCILE, sql.replace("reason[85]", "reason[91]"));
    let rows = project.check_json(&["--rule", "91", RECONCILE, RELEASE], 1);
    assert_eq!(Fixture::sites(&rows), [(91, 3)]);
    assert!(rows[0]["cause"].as_str().unwrap().contains("/reconcile"));
    assert!(project.check_json(&["--rule", "91", RELEASE], 0).is_empty());
}

#[test]
fn writes_in_query_directories_merge_actions_and_conflict_updates_share_the_index() {
    let project = Fixture::from_project("assignment-actions");
    let rows = project.check_json(&["--rule", "60,91"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(91, 4), (91, 1), (91, 1)],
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
    let args = ["--rule", "91", "--staged"];
    project.stage(&[RESERVE]);
    assert!(project.check_json(&args, 0).is_empty());
    project.stage(&[RELEASE]);
    project.write(RELEASE, "fn release() {}");
    let rows = project.check_json(&args, 1);
    assert_eq!(Fixture::sites(&rows), [(91, 3), (91, 2)]);
    let lock = project.run(
        "exempt",
        &[
            "91",
            "--directory",
            "src/databases/mutation/stock",
            "--reason",
            "The two operations coordinate on the same guarded balance.",
        ],
    );
    assert!(lock.status.success(), "{lock:?}");
    assert_eq!(project.check_json(&args, 1), rows);
    project.stage(&["boring.lock"]);
    let exempt = project.check_json(&args, 0);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}
