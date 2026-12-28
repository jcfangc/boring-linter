pub mod cli;

use cli::Fixture;
use serde_json::Value;
use std::process::Command;

const BACKFILL: &str = "backfill";
const BACKFILL_LOGS_SQL: &str = "backfill/logs.sql";
const BACKFILL_RESET_SQL: &str = "backfill/reset.sql";
const CASE_INDEPENDENT_WRITE_FILTERS: &str = "independent-write-filters";
const DELETE_FROM_LOGS_WHERE_EXPIRED: &str = "DELETE FROM logs WHERE expired;";
const FN_REFRESH: &str = "fn refresh() {}";
const INCOMPLETE_SQL: &str = "incomplete.sql";
const INLINE_RS: &str = "inline.rs";
const NESTED_SQL: &str = "nested.sql";
const REBUILD_EVERY_TABLE: &str = "Rebuild every table.";
const RESET_EVERY_COUNTER: &str = "Reset every counter.";
const RULES_60_83: &str = "60,83";
const RULE_73: &str = "73";
const RULE_83: &str = "83";
const WRITES_SQL: &str = "writes.sql";

fn project() -> Fixture {
    Fixture::from_project(CASE_INDEPENDENT_WRITE_FILTERS)
}

fn sites(rows: &[Value]) -> Vec<cli::Location<'_>> {
    assert!(rows.iter().all(|row| row["rule_number"] == 83), "{rows:?}");
    // boring:reason[24] Keep duplicate writes on a single line visible in the ordered assertion diff.
    rows.iter()
        .map(|row| {
            // Identify the containing source for each unguarded statement.
            cli::location(
                row[cli::PATH_KEY].as_str().unwrap(),
                row[cli::LINE_KEY].as_u64().unwrap(),
            )
        })
        .collect()
}

const CHECKED_RULE: u64 = 83;

#[test]
fn default_and_targeted_scans_review_each_unfiltered_write() {
    let project = project();
    // The default run must report exactly the same findings as explicit selection.
    project.assert_default_findings(
        &[],
        CHECKED_RULE,
        &project.check_json(&[cli::RULE_FLAG, RULE_83], cli::FINDINGS),
    );

    // Check each write directly after comparing the default report.
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_83, WRITES_SQL], cli::FINDINGS);
    assert_eq!(
        sites(&rows),
        [1, 2, 3, 4, 5, 6, 10, 10].map(|line| cli::location("writes.sql", line))
    );
    assert_eq!(rows[0]["cause"], "UPDATE has no WHERE clause.");
    assert_eq!(rows[5]["cause"], "DELETE uses WHERE TRUE.");
    assert!(rows.iter().all(|row| row["severity"] == "review"));
}

#[test]
fn ctes_and_executing_plans_report_each_keyword_line() {
    let project = project();
    project.use_crlf(NESTED_SQL);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_83, NESTED_SQL], cli::FINDINGS);
    assert_eq!(
        sites(&rows),
        [2, 5, 9, 12, 14, 18, 21, 23].map(|line| cli::location("nested.sql", line))
    );
}

#[test]
fn other_predicates_actions_and_plans_parse_without_findings() {
    let project = project();
    assert!(
        project
            .check_json(&["--rule", "60,83", "filtered.sql"], 0)
            .is_empty()
    );
}

#[test]
fn inline_sqlx_uses_the_argument_line_and_rust_reasons() {
    let project = project();
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_83, INLINE_RS], cli::FINDINGS);
    assert_eq!(
        sites(&rows),
        [2, 5, 7, 7, 16].map(|line| cli::location("inline.rs", line))
    );
    assert_eq!(rows[2]["cause"], "DELETE has no WHERE clause.");
    assert_eq!(rows[3]["cause"], "UPDATE has no WHERE clause.");

    // Explaining the full refresh leaves the SQLx file-pairing rule independent.
    let pairing = project.check_json(&[cli::RULE_FLAG, RULE_73, INLINE_RS], cli::FINDINGS);
    assert!(pairing.iter().all(|row| row["rule_number"] == 73));
    assert!(pairing.iter().any(|row| row["line"] == 13));
}

#[test]
fn parse_gaps_belong_to_rule_60_and_do_not_hide_later_writes() {
    let project = project();
    let rows = project.check_json(
        &[cli::RULE_FLAG, RULES_60_83, INCOMPLETE_SQL],
        cli::FINDINGS,
    );
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["rule_number"], 60);
    assert_eq!(rows[0]["line"], 1);
    assert_eq!(sites(&rows[1..]), [cli::location("incomplete.sql", 2)]);
}

#[test]
fn local_reasons_and_scoped_exemptions_stay_with_their_writes() {
    let project = project();
    let args = [
        cli::RULE_FLAG,
        RULE_83,
        BACKFILL_LOGS_SQL,
        BACKFILL_RESET_SQL,
    ];
    assert_eq!(
        sites(&project.check_json(&args, 1)),
        [
            cli::location("backfill/logs.sql", 1),
            cli::location("backfill/reset.sql", 5),
            cli::location("backfill/reset.sql", 7),
        ]
    );
    let file = project.run(
        cli::EXEMPT,
        &[
            RULE_83,
            cli::FILE_FLAG,
            BACKFILL_RESET_SQL,
            cli::REASON_FLAG,
            RESET_EVERY_COUNTER,
        ],
    );
    assert!(file.status.success(), "{file:?}");
    let rows = project.check_json(&args, cli::FINDINGS);
    assert_eq!(rows[0]["severity"], "review");
    assert_eq!(rows[1]["severity"], "exempt");

    // Cover the backfill directory separately from the inline Rust operation.
    let directory = project.run(
        cli::EXEMPT,
        &[
            RULE_83,
            cli::DIRECTORY_FLAG,
            BACKFILL,
            cli::REASON_FLAG,
            REBUILD_EVERY_TABLE,
        ],
    );
    assert!(directory.status.success(), "{directory:?}");
    let rows = project.check_json(&args, cli::SUCCESS);
    assert_eq!(rows[0]["exemption_reason"], "Rebuild every table.");
    assert_eq!(rows[1]["exemption_reason"], "Reset every counter.");
    let outside = project.check_json(&[cli::RULE_FLAG, RULE_83, WRITES_SQL], cli::FINDINGS);
    assert!(outside.iter().all(|row| row["severity"] == "review"));
}

#[test]
fn staged_sql_and_rust_ignore_unstaged_fixes_and_unselected_files() {
    let project = project();
    let output = Command::new(cli::GIT)
        .current_dir(project.path())
        .args([cli::GIT_ADD, BACKFILL_LOGS_SQL, INLINE_RS])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    project.revise(BACKFILL_LOGS_SQL, DELETE_FROM_LOGS_WHERE_EXPIRED);
    project.revise(INLINE_RS, FN_REFRESH);
    let rows = project.check_json(&[cli::STAGED_FLAG, cli::RULE_FLAG, RULE_83], cli::FINDINGS);
    assert_eq!(
        sites(&rows),
        [
            cli::location("backfill/logs.sql", 1),
            cli::location("inline.rs", 2),
            cli::location("inline.rs", 5),
            cli::location("inline.rs", 7),
            cli::location("inline.rs", 7),
            cli::location("inline.rs", 16),
        ]
    );
}
