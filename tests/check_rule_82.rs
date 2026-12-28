pub mod cli;

use std::process::Command;

use cli::Fixture;

const CASE_PARSE_RECOVERY: &str = "parse-recovery";
const EXPLAIN_SQL: &str = "explain.sql";
const FN_SAVE: &str = "fn save() {}\n";
const ONLY_THE_LATEST_COUNT_IS_RETAINED: &str = "Only the latest count is retained.";
const ORIGINAL_QUERY: &str = "SELECT 1;\n";
const QUERIES_RS: &str = "queries.rs";
const RULES_58_70_82: &str = "58,70,82";
const RULES_60_82: &str = "60,82";
const RULE_82: &str = "82";
const SRC_DATABASES: &str = "src/databases";
const STOCK_SQL: &str = "stock.sql";

const PROJECT: &str = "conflict-updates";
const SAVE: &str = "src/databases/query/stock/save.SQL";

const CHECKED_RULE: u64 = 82;

#[test]
fn each_insert_in_a_cte_or_main_statement_has_its_own_location_and_reason() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(STOCK_SQL);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_82, STOCK_SQL], cli::FINDINGS);
    const INSERT_LINES: [u64; 7] = [1, 6, 11, 18, 21, 26, 33];
    let expected = INSERT_LINES.map(|line| cli::site(CHECKED_RULE, line));
    assert_eq!(Fixture::sites(&rows), expected, "{rows:#?}");
    assert!(
        rows.iter()
            .all(|row| row["rule"] == "SQL_UPSERT_OVERWRITE" && row["severity"] == "review")
    );
    // The default run must report exactly the same findings as explicit selection.
    project.assert_default_findings(&[STOCK_SQL], CHECKED_RULE, &rows);
}

#[test]
fn only_executed_plans_and_explicit_conflict_updates_trigger_review() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_82, EXPLAIN_SQL], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(82, 7), cli::site(82, 9), cli::site(82, 11)],
        "{rows:#?}"
    );
    assert!(
        project
            .check_json(&["--rule", "60,82", "append.sql"], 0)
            .is_empty()
    );
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_58_70_82, SAVE], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(70, 2), cli::site(82, 2)],
        "{rows:#?}"
    );
}

#[test]
fn sqlx_anchors_each_update_to_the_argument_without_following_query_file_paths() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_82, QUERIES_RS], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [
            cli::site(82, 3),
            cli::site(82, 5),
            cli::site(82, 6),
            cli::site(82, 6)
        ],
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| row["path"] == "queries.rs"));
    assert_ne!(rows[2]["cause"], rows[3]["cause"]);
}

#[test]
fn invalid_sql_is_left_to_rule_60_and_two_inserts_on_one_line_remain_distinct() {
    let project = Fixture::from_project(CASE_PARSE_RECOVERY);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_82], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(60, 1), cli::site(82, 2), cli::site(82, 2)],
        "{rows:#?}"
    );
    assert_ne!(rows[1]["cause"], rows[2]["cause"]);
}

fn stage(project: &Fixture, paths: &[&str]) {
    let output = Command::new(cli::GIT)
        .current_dir(project.path())
        .arg(cli::GIT_ADD)
        .args(paths)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn staged_sql_and_rust_use_only_staged_file_and_directory_exemptions() {
    let project = Fixture::from_project(PROJECT);
    stage(&project, &[SAVE, QUERIES_RS]);
    project.revise(SAVE, ORIGINAL_QUERY);
    project.revise(QUERIES_RS, FN_SAVE);
    assert!(
        project
            .check_json(&["--rule", "82", SAVE, "queries.rs"], 0)
            .is_empty()
    );
    // Staged SQL and Rust have independent exceptions in the working tree.
    // Exercise each scope with its own path so a swapped selector cannot pass.
    for cli::Scope { flag: scope, path } in [
        cli::Scope {
            flag: cli::FILE_FLAG,
            path: QUERIES_RS,
        },
        cli::Scope {
            flag: cli::DIRECTORY_FLAG,
            path: SRC_DATABASES,
        },
    ] {
        // Save the scoped overwrite decision before comparing worktree and staged evidence.
        let output = project.run(
            cli::EXEMPT,
            &[
                RULE_82,
                scope,
                path,
                cli::REASON_FLAG,
                ONLY_THE_LATEST_COUNT_IS_RETAINED,
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let args = [cli::STAGED_FLAG, cli::RULE_FLAG, RULE_82];
    let rows = project.check_json(&args, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [
            cli::site(82, 3),
            cli::site(82, 5),
            cli::site(82, 6),
            cli::site(82, 6),
            cli::site(82, 2)
        ]
    );
    assert_eq!(rows[4]["path"], SAVE);
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    stage(&project, &[cli::LOCK_FILE]);
    let exempt = project.check_json(&args, cli::SUCCESS);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}
