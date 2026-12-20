mod test_support_for_cli;

use serde_json::Value;
use std::process::Command;
use test_support_for_cli::Fixture;

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let output = project.run("check", &[args, &["--format", "json"]].concat());
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn header_classifications_are_explicit_and_bidirectional() {
    let project = Fixture::from_project("sql-table-header-matches-current-column-set");
    let valid = project.read("domain.SQL");
    let args = ["--config", "config.json", "--rule", "53"];
    assert!(check(&project, &args, 0).is_empty());
    project.write("domain.SQL", valid.replace("state text", "phase text"));
    let rows = check(&project, &args, 1);
    assert_eq!(rows.len(), 1);
    let message = rows[0]["cause"].as_str().unwrap();
    assert!(
        message.contains("state") && message.contains("phase"),
        "{message}"
    );
    for broken in [
        valid.replace(r#","references":[]"#, ""),
        valid.replace(r#""derived":[]"#, r#""derived":["state"]"#),
        valid.replace("Record device readings", " "),
        valid.replace(r#""references":[]"#, r#""references":["unknown"]"#),
        valid.replace(r#""signals""#, r#""other""#),
        valid.replace("purpose", "purpsoe"),
    ] {
        project.write("domain.SQL", broken);
        assert!(!check(&project, &args, 1).is_empty());
    }
    let header = valid.lines().next().unwrap();
    project.write("domain.SQL", format!("{header}\nSELECT 1;"));
    let stale = check(&project, &args, 1);
    assert_eq!(stale.len(), 1);
    assert_eq!(stale[0]["line"], 1);
}

#[test]
fn materializations_require_a_final_condition_or_a_complete_refresh_contract() {
    let project = Fixture::from_project("final-and-mutable-sql-materializations");
    let sql = project.read("ledger.sql");
    // Even a clean schema still needs the independent repository decision.
    let initial = check(&project, &[], 1);
    assert_eq!(initial.len(), 4);
    assert!(initial[2..].iter().all(|row| row["rule_number"] == 77));
    assert_eq!(initial[1]["rule_number"], 74);
    assert_eq!(initial[0]["rule_number"], 67);
    assert!(check(&project, &["--rule", "59"], 0).is_empty());
    for broken in [
        sql.replace("Replay ledger entries", " "),
        sql.replace("ledger.gross", "ledger.old_name"),
        sql.replace("invalidate", "ignored"),
        sql.replace(
            "Closing prevents later changes to recorded tax and net.",
            "",
        ),
        sql.replace("daily AS", "daily_totals AS"),
    ] {
        project.write("ledger.sql", broken);
        let rows = check(&project, &[], 1);
        assert_eq!(rows[0]["rule_number"], 67);
        assert_eq!(rows[1]["rule_number"], 74);
        assert_eq!(
            rows.iter().filter(|row| row["rule_number"] == 77).count(),
            2
        );
        assert!(rows[2..].iter().any(|row| row["rule_number"] == 59));
        assert!(
            rows[2..]
                .iter()
                .all(|row| matches!(row["rule_number"].as_u64(), Some(59 | 77)))
        );
    }
}

#[test]
fn staged_review_reads_both_sql_and_its_exemption_from_the_index() {
    let project = Fixture::from_project("keep-staged-materialization-separate-from-worktree");
    let stage = |name: &str| {
        assert!(
            Command::new("git")
                .current_dir(project.path())
                .args(["add", name])
                .status()
                .unwrap()
                .success()
        )
    };
    stage("report.sql");
    project.write(
        "report.sql",
        "CREATE VIEW daily AS SELECT sum(amount) FROM ledger;",
    );
    let args = ["--staged", "--rule", "59"];
    assert!(check(&project, &["--rule", "59"], 0).is_empty());
    assert!(
        project
            .run(
                "exempt",
                &[
                    "59",
                    "--file",
                    "report.sql",
                    "--reason",
                    "The monthly ledger is frozen after close."
                ]
            )
            .status
            .success()
    );
    assert_eq!(check(&project, &args, 1)[0]["severity"], "review");
    stage("boring.lock");
    assert_eq!(check(&project, &args, 0)[0]["severity"], "exempt");
}

#[test]
fn inline_sqlx_checks_use_the_rust_literal_site_and_real_line_comments() {
    let project = Fixture::from_project("sqlx-checked-and-runtime-locks-with-local-reasons");
    let rows = check(&project, &["--rule", "58,60"], 1);
    let lines: Vec<_> = rows.iter().map(|r| r["line"].as_u64().unwrap()).collect();
    assert_eq!(lines, [2, 3, 4], "{rows:?}");
    assert!(rows.iter().all(|r| r["rule_number"] == 58));
}

#[test]
fn distinct_reasons_can_share_one_column_and_never_leak_to_the_next() {
    let project = Fixture::from_project("explain-state-and-nullability-independently");
    let rows = check(&project, &[], 1);
    assert_eq!(rows.len(), 4, "{rows:?}");
    assert_eq!(rows[0]["rule_number"], 67);
    assert_eq!(rows[1]["rule_number"], 74);
    assert_eq!(rows[2]["rule_number"], 77);
    assert_eq!(rows[3]["line"], 8);
    assert_eq!(rows[3]["rule_number"], 54);
}

#[test]
fn one_unsupported_statement_does_not_hide_other_reviews() {
    let project = Fixture::from_project("resume-postgres-review-after-unparsed-statement");
    let rows = check(&project, &[], 1);
    let numbers: Vec<_> = rows
        .iter()
        .map(|r| r["rule_number"].as_u64().unwrap())
        .collect();
    assert_eq!(numbers, [67, 74, 58, 60, 59, 77], "{rows:?}");
}
