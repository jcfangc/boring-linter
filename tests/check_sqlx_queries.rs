mod test_support_for_cli;

use std::process::Command;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn reviews_string_literals_in_sqlx_runtime_query_functions() {
    let fixture = Fixture::from_project("review-literal-sql-in-sqlx-runtime-functions");
    let result = fixture.run("check-sqlx-queries", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 3);
    for (finding, line) in findings.iter().zip([2, 3, 5]) {
        assert_eq!(finding["rule"], "SQLX_STATIC_RUNTIME_QUERY");
        assert_eq!(finding["line"], line);
        assert_eq!(finding["severity"], "review");
    }
}

#[test]
fn accepts_checked_macros_and_flags_the_dynamic_call_for_review() {
    let fixture = Fixture::from_project("accept-checked-macros-and-avoid-classifying-dynamic-sql");
    let result = fixture.run("check-sqlx-queries", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["rule_number"], 66);
    assert_eq!(rows[0]["rule"], "SQLX_RUNTIME_QUERY");
    assert_eq!(rows[0]["line"], 4);
}

const RUNTIME: &str = "static-inputs-to-runtime-sqlx";
const UNCHECKED: &str = "unchecked-sqlx-macros-and-sql-locations";
const DYNAMIC: &str = "runtime-sqlx-calls-and-query-builders";
const STATIC_LINES: [u64; 6] = [2, 3, 4, 6, 9, 11];
const UNCHECKED_LINES: [u64; 6] = [2, 5, 6, 7, 8, 9];
const DYNAMIC_LINES: [u64; 10] = [2, 5, 6, 7, 8, 9, 10, 11, 12, 13];

fn assert_sites(project: &Fixture, args: &[&str], expected: &[(u16, &str, u64)]) {
    let output = project.run("check", &[args, &["--format", "json"]].concat());
    assert_eq!(
        output.status.code(),
        Some(i32::from(!expected.is_empty())),
        "{output:?}"
    );
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(rows.len(), expected.len(), "{rows:?}");
    for (row, &(number, path, line)) in rows.iter().zip(expected) {
        assert_eq!(row["rule_number"], number, "{row}");
        assert_eq!(row["path"], path, "{row}");
        assert_eq!(row["line"], line, "{row}");
        match number {
            16 => assert_eq!(row["rule"], "SQLX_STATIC_RUNTIME_QUERY"),
            65 => assert_eq!(row["rule"], "SQLX_UNCHECKED_QUERY"),
            66 => assert_eq!(row["rule"], "SQLX_RUNTIME_QUERY"),
            _ => {}
        }
    }
}

#[test]
fn static_arguments_to_runtime_functions_are_located_at_their_source() {
    let project = Fixture::from_project(RUNTIME);
    assert_sites(
        &project,
        &["--rule", "16"],
        &STATIC_LINES.map(|line| (16, "queries.rs", line)),
    );
    assert_sites(&project, &["--rule", "65,66"], &[]);
    // Both the direct query_with literal and the complete concat! expression lack a key.
    assert_sites(
        &project,
        &["--rule", "55,60"],
        &[(55, "queries.rs", 2), (55, "queries.rs", 6)],
    );
}

#[test]
fn unchecked_macros_are_distinct_from_runtime_calls_and_from_sql_diagnostics() {
    let project = Fixture::from_project(UNCHECKED);
    assert_sites(
        &project,
        &["--rule", "65"],
        &UNCHECKED_LINES.map(|line| (65, "queries.rs", line)),
    );
    assert_sites(&project, &["--rule", "16,66"], &[]);
    // Each file macro points to the same SQL file. Its path must never be parsed as SQL.
    assert_sites(
        &project,
        &["--rule", "55,58,60"],
        &[
            (58, "find.sql", 1),
            (55, "queries.rs", 3),
            (58, "queries.rs", 5),
            (58, "queries.rs", 6),
        ],
    );
}

#[test]
fn checked_macros_and_unrelated_functions_have_no_sqlx_warnings() {
    let project = Fixture::from_project("checked-sqlx-and-unrelated-lookalikes");
    assert_sites(&project, &["--rule", "16,65,66"], &[]);
    // The lock appears in the full concatenated statement. A bind value is never SQL.
    assert_sites(&project, &["--rule", "58,60"], &[(58, "queries.rs", 14)]);
}

#[test]
fn runtime_queries_raw_sql_and_builders_are_located_at_the_call() {
    let project = Fixture::from_project(DYNAMIC);
    assert_sites(
        &project,
        &["--rule", "66"],
        &DYNAMIC_LINES.map(|line| (66, "queries.rs", line)),
    );
    assert_sites(&project, &["--rule", "16,65"], &[]);
}

#[test]
fn reasons_follow_the_call_and_leave_the_sql_structure_checks_intact() {
    let project = Fixture::from_project("sqlx-reasons-apply-only-to-matching-call");
    assert_sites(
        &project,
        &["--rule", "16,65,66"],
        &[
            (16, "queries.rs", 12),
            (65, "queries.rs", 14),
            (66, "queries.rs", 16),
            (66, "queries.rs", 19),
            (65, "queries.rs", 22),
        ],
    );
    assert_sites(
        &project,
        &["--rule", "55,58"],
        &[(55, "queries.rs", 4), (58, "queries.rs", 7)],
    );
}

#[test]
fn staged_sqlx_review_uses_the_original_calls_when_the_worktree_is_fixed() {
    for (name, rule, lines) in [
        (RUNTIME, 16, STATIC_LINES.as_slice()),
        (UNCHECKED, 65, UNCHECKED_LINES.as_slice()),
        (DYNAMIC, 66, DYNAMIC_LINES.as_slice()),
    ] {
        let project = Fixture::from_project(name);
        assert!(
            Command::new("git")
                .current_dir(project.path())
                .args(["add", "."])
                .status()
                .unwrap()
                .success()
        );
        project.write("queries.rs", "fn load() {}\n");
        assert_sites(&project, &["--rule", "16,65,66"], &[]);
        let expected: Vec<_> = lines
            .iter()
            .map(|&line| (rule, "queries.rs", line))
            .collect();
        assert_sites(&project, &["--staged", "--rule", "16,65,66"], &expected);
    }
}

#[test]
fn default_check_reports_each_query_policy_and_keeps_exemptions_independent() {
    let project = Fixture::from_project("sqlx-reasons-apply-only-to-matching-call");
    let output = project.run("check", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    for rule in [16, 65, 66] {
        assert!(
            rows.iter().any(|row| row["rule_number"] == rule),
            "{rows:?}"
        );
    }
    let saved = project.run(
        "exempt",
        &[
            "66",
            "--file",
            "queries.rs",
            "--reason",
            "These generated calls use a runtime schema.",
        ],
    );
    assert!(saved.status.success(), "{saved:?}");
    let result = project.run("check", &["--rule", "16,65,66", "--format", "json"]);
    assert_eq!(result.status.code(), Some(1));
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 5);
    for row in findings {
        assert_eq!(row["severity"] == "exempt", row["rule_number"] == 66);
    }
}

#[test]
fn qualified_builder_constructors_require_an_explicit_sqlx_owner() {
    let project = Fixture::from_project("qualified-query-builder-constructors");
    assert_sites(
        &project,
        &["--rule", "16,60,65,66"],
        &[
            (66, "queries.rs", 2),
            (66, "queries.rs", 3),
            (66, "queries.rs", 9),
        ],
    );
}
