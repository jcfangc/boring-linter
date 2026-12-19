mod test_support_for_cli;

use std::process::Command;

use serde_json::Value;
use test_support_for_cli::Fixture;

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let result = project.run("check", &[args, &["--format", "json"]].concat());
    assert_eq!(result.status.code(), Some(status), "{result:?}");
    serde_json::from_slice(&result.stdout).unwrap()
}

fn sites(rows: &[Value]) -> Vec<(u64, u64)> {
    rows.iter()
        .map(|row| {
            (
                row["rule_number"].as_u64().unwrap(),
                row["line"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn forwards_only_one_call_and_uses_each_parameter_once() {
    let project = Fixture::from_project("direct-forwarding-only");
    let rows = check(&project, &["--rule", "68,69"], 1);
    assert_eq!(
        sites(&rows),
        [4, 7, 10, 41, 48, 62, 67, 74, 92, 95].map(|line| (68, line)),
        "{rows:#?}"
    );
}

#[test]
fn only_struct_declarations_with_one_visible_field_are_reviewed() {
    let project = Fixture::from_project("single-field-structures");
    let rows = check(&project, &["--rule", "68,69"], 1);
    assert_eq!(sites(&rows), [8, 9, 10, 14].map(|line| (69, line)));
}

const UNEXPLAINED: [(u64, u64); 5] = [(68, 10), (69, 12), (69, 14), (68, 22), (69, 24)];

#[test]
fn inline_reasons_are_local_and_rule_specific() {
    let project = Fixture::from_project("reasons-and-index");
    let rows = check(&project, &["--rule", "68,69"], 1);
    assert_eq!(sites(&rows), UNEXPLAINED);
    for number in ["68", "69"] {
        let expected: Vec<_> = UNEXPLAINED
            .iter()
            .copied()
            .filter(|(rule, _)| rule.to_string() == number)
            .collect();
        assert_eq!(sites(&check(&project, &["--rule", number], 1)), expected);
    }
    let rows = check(&project, &[], 1);
    let wrappers: Vec<_> = rows
        .into_iter()
        .filter(|row| matches!(row["rule_number"].as_u64(), Some(68 | 69)))
        .collect();
    assert_eq!(sites(&wrappers), UNEXPLAINED);
    assert!(check(&project, &["--rule", "68,69", "unrelated.py"], 0).is_empty());
    let output = project.run("check", &["--rule", "68,69", "unrelated.py"]);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(!text.contains("[68]") && !text.contains("[69]"), "{text}");
}

#[test]
fn file_exemptions_and_staged_reasons_use_the_same_snapshot() {
    let project = Fixture::from_project("reasons-and-index");
    let reason = "The compatibility methods preserve a stable external interface.";
    let result = project.run(
        "exempt",
        &["68", "--file", "adapter.rs", "--reason", reason],
    );
    assert!(result.status.success(), "{result:?}");
    let rows = check(&project, &["--rule", "68,69"], 1);
    assert_eq!(sites(&rows), UNEXPLAINED);
    for row in rows {
        assert_eq!(
            row["severity"],
            if row["rule_number"] == 68 {
                "exempt"
            } else {
                "review"
            }
        );
    }

    // Store the original explanations with CRLF and a BOM in the index.
    project.use_crlf("adapter.rs");
    let original = project.read("adapter.rs");
    project.write("adapter.rs", format!("\u{feff}{original}"));
    assert!(
        Command::new("git")
            .current_dir(project.path())
            .args([
                "-c",
                "core.autocrlf=false",
                "add",
                "adapter.rs",
                "boring.lock"
            ])
            .status()
            .unwrap()
            .success()
    );

    // Worktree changes cannot suppress diagnostics from the staged source.
    project.write("adapter.rs", "struct NoFields;\n");
    assert!(check(&project, &["--rule", "68,69"], 0).is_empty());
    let staged = check(&project, &["--staged", "--rule", "68,69"], 1);
    assert_eq!(sites(&staged), UNEXPLAINED);
    assert_eq!(staged[0]["exemption_reason"], reason);
    assert_eq!(staged[1]["severity"], "review");
}
