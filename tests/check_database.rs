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
    let project = Fixture::new("sql-table-header-matches-current-column-set");
    project.write("config.json", r#"{"files":["domain.SQL"]}"#);
    let valid = r#"{"name":"signals","purpose":"Record device readings","facts":["id","state"],"derived":[],"references":[]}"#;
    let write = |doc: &str, field: &str| {
        project.write("domain.SQL",format!("-- boring:table {doc}\nCREATE TABLE signals (id bigint PRIMARY KEY, {field} text NOT NULL);"))
    };
    let args = ["--config", "config.json", "--rule", "53"];
    write(valid, "state");
    assert!(check(&project, &args, 0).is_empty());
    write(valid, "phase");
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
        valid.replace("signals", "other"),
        valid.replace("purpose", "purpsoe"),
    ] {
        write(&broken, "state");
        assert!(!check(&project, &args, 1).is_empty());
    }
    project.write("domain.SQL", format!("-- boring:table {valid}\nSELECT 1;"));
    let stale = check(&project, &args, 1);
    assert_eq!(stale.len(), 1);
    assert_eq!(stale[0]["line"], 1);
}

#[test]
fn materializations_require_a_final_condition_or_a_complete_refresh_contract() {
    let project = Fixture::new("final-and-mutable-sql-materializations");
    let sql = r#"-- boring:table {"name":"ledger","purpose":"Record frozen entries","facts":["id","net"],"derived":["gross"],"references":[]}
-- boring:materialization {"name":"ledger.gross","final":"Closing prevents later changes to recorded tax and net."}
-- boring:materialization {"name":"daily","why":"Dashboard reads","maintain":"Refresh nightly","invalidate":"Invalidate after corrections","rebuild":"Replay ledger entries"}
CREATE TABLE ledger (
    id BIGINT PRIMARY KEY,
    net BIGINT NOT NULL,
    gross BIGINT NOT NULL
);
CREATE MATERIALIZED VIEW daily AS SELECT sum(gross) FROM ledger;"#;
    project.write("ledger.sql", sql);
    assert!(check(&project, &[], 0).is_empty());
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
        assert!(
            check(&project, &[], 1)
                .iter()
                .all(|row| row["rule_number"] == 59)
        );
    }
}

#[test]
fn staged_review_reads_both_sql_and_its_exemption_from_the_index() {
    let project = Fixture::new("keep-staged-materialization-separate-from-worktree");
    let stage = |name: &str| {
        assert!(
            Command::new("git")
                .current_dir(&project.0)
                .args(["add", name])
                .status()
                .unwrap()
                .success()
        )
    };
    project.write(
        "report.sql",
        "CREATE MATERIALIZED VIEW daily AS SELECT sum(amount) FROM ledger;",
    );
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
    let project = Fixture::new("sqlx-checked-and-runtime-locks-with-local-reasons");
    project.write(
        "query.rs",
        r##"fn query(sql: &str) {
    let _ = sqlx::query!(r#"SELECT id FROM jobs FOR UPDATE"#);
    let _ = sqlx::query_as!(Job, "SELECT id FROM jobs FOR SHARE");
    let _ = sqlx::query_scalar("SELECT id FROM jobs FOR UPDATE");
    // boring:reason[58] Claim one task before updating the lease in the same transaction.
    let _ = sqlx::query!("SELECT id FROM jobs FOR UPDATE SKIP LOCKED");
    let _ = other::query!("SELECT id FROM jobs FOR UPDATE");
    let _ = sqlx::query(sql);
    let _ = sqlx::query!("UPDATE jobs SET claimed=true WHERE id = $1 AND NOT claimed", id);
}"##,
    );
    let rows = check(&project, &["--rule", "58,60"], 1);
    let lines: Vec<_> = rows.iter().map(|r| r["line"].as_u64().unwrap()).collect();
    assert_eq!(lines, [2, 3, 4], "{rows:?}");
    assert!(rows.iter().all(|r| r["rule_number"] == 58));
}

#[test]
fn distinct_reasons_can_share_one_column_and_never_leak_to_the_next() {
    let project = Fixture::new("explain-state-and-nullability-independently");
    project.write(
        "billing.sql",
        r#"-- boring:table {"name":"billing","purpose":"Store provider decisions","facts":["id","external_state","is_approved","account_id"],"derived":[],"references":["account_id"]}
CREATE TABLE billing (
    id BIGINT PRIMARY KEY,
    -- boring:reason[56] Provider state is supplied externally.
    -- boring:reason[54] Missing until the first callback.
    external_state TEXT,
    -- boring:reason[56] The local decision belongs here.
    is_approved BOOLEAN,
    account_id BIGINT NOT NULL REFERENCES accounts(id)
);
-- boring:reason[58] Transfer debit and credit commit together.
BEGIN;
COMMIT;
"#,
    );
    let rows = check(&project, &[], 1);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["line"], 8);
    assert_eq!(rows[0]["rule_number"], 54);
}

#[test]
fn one_unsupported_statement_does_not_hide_other_reviews() {
    let project = Fixture::new("resume-postgres-review-after-unparsed-statement");
    project.write(
        "import.sql",
        "BEGIN;\nSELECT * FROM ;\nCREATE MATERIALIZED VIEW fees AS SELECT sum(fee) FROM charges;",
    );
    let rows = check(&project, &[], 1);
    let numbers: Vec<_> = rows
        .iter()
        .map(|r| r["rule_number"].as_u64().unwrap())
        .collect();
    assert_eq!(numbers, [58, 60, 59], "{rows:?}");
}
