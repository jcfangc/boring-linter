pub mod cli;

use cli::Fixture;

const APPLY_ONLY_THE_STOCK_CORRECTIONS: &str = "Apply only the stock corrections.";
const CASE_PARSE_RECOVERY: &str = "parse-recovery";
const FN_RECONCILE: &str = "fn reconcile() {}\n";
const MERGE_SQL: &str = "merge.sql";
const ORIGINAL_QUERY: &str = "SELECT 1;\n";
const PURGE_ONLY_OBSOLETE_STAGING_ROWS: &str = "Purge only obsolete staging rows.";
const RECONCILE_SQL: &str = "reconcile.sql";
const RULES_60_85: &str = "60,85";
const RULE_85: &str = "85";
const SRC_DATABASES_MUTATION_STOCK: &str = "src/databases/mutation/stock";
const TESTS_REASONS_SQL: &str = "tests/reasons.sql";

const PROJECT: &str = "stock-reconciliation";
const APPLY: &str = "src/databases/mutation/stock/apply.sql";
const INLINE: &str = "src/databases/mutation/stock/apply.rs";
const MIGRATION: &str = "migrations/0002_clear_staging.SQL";

const CHECKED_RULE: u64 = 85;

const FILTERED_WRITES: &[u64] = &[3, 4, 9];
const CTE_WRITES: &[u64] = &[2, 7, 9, 11, 13, 15, 19, 21];
const MERGE_ACTIONS: &[u64] = &[3, 5, 12];
const TRUNCATIONS: &[u64] = &[2, 7, 7];
const UNEXPLAINED_WRITES: &[u64] = &[2, 5, 7, 9, 12];
const INLINE_WRITES: &[u64] = &[4, 6, 7, 7, 16];
const PARSED_WRITES: &[u64] = &[2];
const STAGED_WRITES: &[u64] = &[4, 6, 7, 7, 16, 3, 4, 9];
#[test]
fn default_and_targeted_scans_review_even_filtered_writes_with_returning() {
    let project = Fixture::from_project(PROJECT);
    // The default run must report exactly the same findings as explicit selection.
    project.assert_default_findings(
        &[],
        CHECKED_RULE,
        &project.check_json(&[cli::RULE_FLAG, RULE_85], cli::FINDINGS),
    );
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_85, APPLY], cli::FINDINGS);
    cli::assert_lines(&rows, FILTERED_WRITES);
    assert!(rows.iter().all(|row| {
        row["rule"] == "SQL_MUTATION_REASON"
            && row["severity"] == "review"
            && row["remedy"]
                .as_str()
                .unwrap()
                .contains("boring:reason[85]")
    }));
}

#[test]
fn separate_reasons_for_each_cte_and_main_write_including_executed_plans() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(RECONCILE_SQL);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_85, RECONCILE_SQL], cli::FINDINGS);
    cli::assert_lines(&rows, CTE_WRITES);
    assert!(
        project
            .check_json(&["--rule", "60,85", "preserve.sql"], 0)
            .is_empty()
    );
}

#[test]
fn merge_uses_each_action_keyword_and_truncate_uses_the_first_token() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_85, MERGE_SQL], cli::FINDINGS);
    cli::assert_lines(&rows, MERGE_ACTIONS);
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .starts_with("MERGE DELETE")
    );
    assert!(
        rows[1]["cause"]
            .as_str()
            .unwrap()
            .starts_with("MERGE UPDATE")
    );
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_85, MIGRATION], cli::FINDINGS);
    cli::assert_lines(&rows, TRUNCATIONS);
    assert_ne!(rows[1]["cause"], rows[2]["cause"]);
}

#[test]
fn only_a_standalone_nonempty_adjacent_reason_at_matching_indent_applies() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(
        &[cli::RULE_FLAG, RULES_60_85, TESTS_REASONS_SQL],
        cli::FINDINGS,
    );
    cli::assert_lines(&rows, UNEXPLAINED_WRITES);
}

#[test]
fn sqlx_uses_argument_lines_and_rust_reasons_but_retains_distinct_sql_positions() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_85, INLINE], cli::FINDINGS);
    cli::assert_lines(&rows, INLINE_WRITES);
    assert!(rows.iter().all(|row| row["path"] == INLINE));
    assert_ne!(rows[2]["cause"], rows[3]["cause"]);
}

#[test]
fn unparsed_sql_goes_to_rule_60_and_the_next_statement_still_gets_reviewed() {
    let project = Fixture::from_project(CASE_PARSE_RECOVERY);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_85], cli::FINDINGS);
    assert_eq!(rows[0]["rule_number"], 60);
    assert_eq!(rows[0]["line"], 1);
    const PARSER_DIAGNOSTICS: usize = 1;
    cli::assert_lines(&rows[PARSER_DIAGNOSTICS..], PARSED_WRITES);
}

#[test]
fn staged_sql_rust_and_exemptions_use_the_same_snapshot() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&[INLINE, APPLY]);
    project.revise(INLINE, FN_RECONCILE);
    project.revise(APPLY, ORIGINAL_QUERY);
    assert!(
        project
            .check_json(&["--rule", "85", INLINE, APPLY], 0)
            .is_empty()
    );
    // The file exemption should win over its enclosing directory.
    // Exercise each scope with its own path so a swapped selector cannot pass.
    for cli::Exemption {
        flag: scope,
        path,
        reason,
    } in [
        cli::Exemption {
            flag: cli::FILE_FLAG,
            path: INLINE,
            reason: PURGE_ONLY_OBSOLETE_STAGING_ROWS,
        },
        cli::Exemption {
            flag: cli::DIRECTORY_FLAG,
            path: SRC_DATABASES_MUTATION_STOCK,
            reason: APPLY_ONLY_THE_STOCK_CORRECTIONS,
        },
    ] {
        // Keep inline deletion and batch correction decisions scoped to their own inputs.
        let output = project.run(
            cli::EXEMPT,
            &[RULE_85, scope, path, cli::REASON_FLAG, reason],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let args = [cli::STAGED_FLAG, cli::RULE_FLAG, RULE_85];
    let rows = project.check_json(&args, cli::FINDINGS);
    cli::assert_lines(&rows, STAGED_WRITES);
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    project.stage(&[cli::LOCK_FILE]);
    let exempt = project.check_json(&args, cli::SUCCESS);
    cli::assert_lines(&exempt, STAGED_WRITES);
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
    assert_eq!(
        exempt[0]["exemption_reason"],
        "Purge only obsolete staging rows."
    );
    assert_eq!(
        exempt[5]["exemption_reason"],
        "Apply only the stock corrections."
    );
}
