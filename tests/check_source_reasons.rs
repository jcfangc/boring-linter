mod test_support_for_cli;

use std::process::Command;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn inline_reason_and_lock_are_alternatives_with_inline_precedence() {
    let fixture = Fixture::from_project("inline-source-reasons-and-lock-exemptions");
    let first = fixture.run("check-loop-usage", &["--format", "json"]);
    assert_eq!(first.status.code(), Some(1), "{first:?}");
    let findings: Vec<Value> = serde_json::from_slice(&first.stdout).unwrap();
    let sites: Vec<_> = findings
        .iter()
        .map(|item| {
            (
                item["rule_number"].as_u64().unwrap(),
                item["line"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(sites, [(25, 5), (24, 7)]);
    for (rule, reason) in [("24", "Container cache"), ("25", "Per-item condition")] {
        let write = fixture.run("exempt", &[rule, "--file", "loops.rs", "--reason", reason]);
        assert!(write.status.success(), "{write:?}");
    }
    let second = fixture.run("check-loop-usage", &["--format", "json"]);
    assert_eq!(second.status.code(), Some(0), "{second:?}");
    let findings: Vec<Value> = serde_json::from_slice(&second.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert!(findings.iter().all(|item| item["severity"] == "exempt"));
}

#[test]
fn tuple_review_uses_ast_and_only_accepts_real_local_comments() {
    let fixture = Fixture::from_project("tuple-review-ignores-pretend-reasons");
    let output = fixture.run("check-tuples", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 3);
    assert_eq!(findings[0]["line"], 5);
    assert_eq!(findings[1]["path"], "tuples.py");
    assert_eq!(findings[1]["line"], 6);
    assert_eq!(findings[2]["path"], "tuples.rs");
    assert_eq!(findings[2]["line"], 6);
    assert!(findings.iter().all(|item| item["rule_number"] == 26));
}

#[test]
fn owned_rust_parameters_use_their_own_inline_reason() {
    let fixture = Fixture::from_project("borrow-parameters-by-default");
    let output = fixture.run("check", &["--rule", "50", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|row| row["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [4, 10]);
}

#[test]
fn unresolved_copy_types_are_review_candidates() {
    let fixture = Fixture::from_project("borrow-review-without-type-inference");
    let output = fixture.run("check", &["--rule", "50", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|row| row["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [3, 3, 4]);
    assert!(findings.iter().all(|row| {
        row["remedy"]
            .as_str()
            .unwrap()
            .contains("unless the parameter type implements Copy")
    }));
}

#[test]
fn mutable_scope_reasons_belong_to_the_nearest_closing_brace() {
    let fixture = Fixture::from_project("mutable-scope-closing-reasons");
    let output = fixture.run("check", &["--rule", "51", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|row| row["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [18, 22, 26, 28, 29]);
    assert!(findings.iter().all(|row| row["rule_number"] == 51));
}

#[test]
fn materialization_review_uses_standard_library_spellings() {
    let fixture = Fixture::from_project("standard-materialization-boundary");
    let output = fixture.run("check", &["--rule", "24", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|row| row["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [2, 3, 8, 9]);
}

fn assert_unexplained_neighbors(project: &Fixture, staged: bool) {
    let mut args = vec!["--rule", "24,25,26,50,58,66", "--format", "json"];
    if staged {
        args.push("--staged");
    }
    let result = project.run("check", &args);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let sites: Vec<_> = rows
        .iter()
        .map(|item| {
            (
                item["path"].as_str().unwrap(),
                item["line"].as_u64().unwrap(),
                item["rule_number"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        sites,
        [
            ("locks.rs", 3, 58),
            ("queries.rs", 3, 66),
            ("queue.rs", 12, 50),
            ("queue.rs", 13, 24),
            ("queue.rs", 15, 25),
            ("queue.rs", 16, 26),
        ],
        "staged={staged}"
    );
}

#[test]
fn rust_reasons_survive_bom_and_crlf_without_suppressing_neighbors() {
    const BOM: &str = "\u{feff}";
    for (prefix, eol) in [("", "\n"), (BOM, "\n"), ("", "\r\n"), (BOM, "\r\n")] {
        let project = Fixture::from_project("preserve-rust-reasons-across-encodings");
        for file in ["queue.rs", "queries.rs", "locks.rs"] {
            let text = project.read(file).replace("\r\n", "\n").replace('\n', eol);
            project.write(file, format!("{prefix}{text}"));
        }
        assert!(
            Command::new("git")
                .current_dir(project.path())
                .args(["-c", "core.autocrlf=false", "add", "."])
                .status()
                .unwrap()
                .success()
        );
        assert_unexplained_neighbors(&project, false);
        assert_unexplained_neighbors(&project, true);
    }
}
