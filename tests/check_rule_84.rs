pub mod cli;

use std::process::Command;

use cli::Fixture;

const CASE_OPERATION_BOUNDARIES: &str = "operation-boundaries";
const CASE_PARSE_RECOVERY: &str = "parse-recovery";
const DELETE_FROM_ORDERS_WHERE_EXPIRED_RETURNING_ID: &str =
    "DELETE FROM orders WHERE expired RETURNING id;\n";
const FN_CLEAR: &str = "fn clear() {}\n";
const MIGRATIONS_0001_RESET_SQL: &str = "migrations/0001_reset.sql";
const ONLY_THE_TOTAL_IS_DISPLAYED: &str = "Only the total is displayed.";
const REASON_83: &str = "reason[83]";
const REASON_84: &str = "reason[84]";
const RULES_60_82_83_84: &str = "60,82,83,84";
const RULES_60_84: &str = "60,84";
const RULE_84: &str = "84";
const SRC_DATABASES_MUTATION_ORDERS: &str = "src/databases/mutation/orders";
const THESE_BATCH_JOBS_COUNT_AFFECTED_ROWS: &str = "These batch jobs count affected rows.";

const PROJECT: &str = "returning-per-write";
const RECONCILE: &str = "src/databases/mutation/orders/reconcile.sql";
const BATCH: &str = "src/databases/mutation/orders/clear.sql";
const INLINE: &str = "src/databases/mutation/orders/clear.rs";
const MIXED: &str = "src/databases/mutation/orders/mixed.sql";

const CHECKED_RULE: u64 = 84;

#[test]
fn only_business_queries_and_mutations_are_in_scope_by_default() {
    let project = Fixture::from_project(CASE_OPERATION_BOUNDARIES);
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_84], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(84, 1), cli::site(84, 2)],
        "{rows:#?}"
    );
    assert_eq!(
        rows[0]["path"],
        "crates/shop/databases/query/stock/claim.SQL"
    );
    assert_eq!(rows[1]["path"], "src/databases/mutation/stock/clear.rs");
    assert!(
        rows.iter()
            .all(|row| row["rule"] == "SQL_WRITE_RETURNING" && row["severity"] == "review")
    );
    // The default run must report exactly the same findings as explicit selection.
    project.assert_default_findings(&[], CHECKED_RULE, &rows);
    let migration = project.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_84, MIGRATIONS_0001_RESET_SQL],
    );
    assert!(migration.status.success());
    assert!(
        !String::from_utf8(migration.stdout)
            .unwrap()
            .contains("[84]")
    );
}

#[test]
fn each_cte_and_executed_statement_is_reviewed_for_its_own_returning_clause() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(RECONCILE);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_84, RECONCILE], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [2, 6, 8, 13, 19, 21].map(|line| cli::site(84, line)),
        "{rows:#?}"
    );
}

#[test]
fn batch_cleanup_can_explain_zero_rows_and_count_only_reporting() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_84, BATCH], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [5, 6, 7, 7].map(|line| cli::site(84, line)),
        "{rows:#?}"
    );
    assert_ne!(rows[2]["cause"], rows[3]["cause"]);
    let unexplained = project.read(BATCH).replace(REASON_84, REASON_83);
    project.revise(BATCH, unexplained);
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_84, BATCH], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [2, 5, 6, 7, 7].map(|line| cli::site(84, line))
    );
}

#[test]
fn sqlx_anchors_static_writes_and_reasons_to_the_argument_line() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_84, INLINE], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [4, 6, 7, 7].map(|line| cli::site(84, line)),
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| row["path"] == INLINE));
    assert_ne!(rows[2]["cause"], rows[3]["cause"]);
}

#[test]
fn conflicts_filters_and_returning_are_independently_selectable() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_82_83_84, MIXED], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [
            cli::site(82, 1),
            cli::site(83, 6),
            cli::site(84, 6),
            cli::site(83, 7),
            cli::site(84, 9),
            cli::site(83, 11)
        ],
        "{rows:#?}"
    );
    // A local reason for one review must leave other checks in effect.
    const WRITE_POLICIES: [u64; 3] = [82, 83, 84];
    // Each policy owns a separate review obligation.
    for number in WRITE_POLICIES {
        // Compare each result policy with the corresponding subset of the combined scan.
        let selected =
            project.check_json(&[cli::RULE_FLAG, &number.to_string(), MIXED], cli::FINDINGS);
        let expected = rows
            .iter()
            .filter(|row| row[cli::RULE_NUMBER_KEY] == number);
        assert!(selected.iter().eq(expected), "{selected:#?}");
    }
}

#[test]
fn invalid_sql_is_left_to_rule_60_without_hiding_later_writes() {
    let project = Fixture::from_project(CASE_PARSE_RECOVERY);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_84], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(60, 1), cli::site(84, 2)],
        "{rows:#?}"
    );
}

fn stage(project: &Fixture, files: &[&str]) {
    let output = Command::new(cli::GIT)
        .current_dir(project.path())
        .arg(cli::GIT_ADD)
        .args(files)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn staged_sql_and_rust_use_scoped_exemptions_from_the_index() {
    let project = Fixture::from_project(PROJECT);
    let args = [cli::STAGED_FLAG, cli::RULE_FLAG, RULE_84];
    stage(&project, &[BATCH, INLINE]);
    project.revise(BATCH, DELETE_FROM_ORDERS_WHERE_EXPIRED_RETURNING_ID);
    project.revise(INLINE, FN_CLEAR);
    assert!(
        project
            .check_json(&["--rule", "84", BATCH, INLINE], 0)
            .is_empty()
    );
    // The file exception should win over its enclosing directory.
    // Exercise each scope with its own path so a swapped selector cannot pass.
    for cli::Exemption {
        flag: scope,
        path,
        reason,
    } in [
        cli::Exemption {
            flag: cli::FILE_FLAG,
            path: INLINE,
            reason: ONLY_THE_TOTAL_IS_DISPLAYED,
        },
        cli::Exemption {
            flag: cli::DIRECTORY_FLAG,
            path: SRC_DATABASES_MUTATION_ORDERS,
            reason: THESE_BATCH_JOBS_COUNT_AFFECTED_ROWS,
        },
    ] {
        // Register the exception against the exact source of the missing result clause.
        let output = project.run(
            cli::EXEMPT,
            &[RULE_84, scope, path, cli::REASON_FLAG, reason],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let rows = project.check_json(&args, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [4, 6, 7, 7, 5, 6, 7, 7].map(|line| cli::site(84, line))
    );
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    stage(&project, &[cli::LOCK_FILE]);
    let exempt = project.check_json(&args, cli::SUCCESS);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
    assert_eq!(
        exempt[0]["exemption_reason"],
        "Only the total is displayed."
    );
    assert_eq!(
        exempt[4]["exemption_reason"],
        "These batch jobs count affected rows."
    );
}
