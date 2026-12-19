mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let output = project.run("check", &[args, &["--format", "json"]].concat());
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn shared_responsibility_reminder_requires_a_repository_reason() {
    let project = Fixture::from_project("shared-module-responsibilities");
    let rows = check(&project, &[], 1);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["rule_number"], 74);
    assert_eq!(rows[0]["path"], ".");
    assert_eq!(rows[0]["severity"], "review");
    assert!(rows[0]["remedy"].as_str().unwrap().contains("AGENTS.md"));
    assert_eq!(check(&project, &["--rule", "74"], 1), rows);
    assert!(check(&project, &["common/lib.rs"], 0).is_empty());
    assert_eq!(check(&project, &["--rule", "74", "common/lib.rs"], 1), rows);
    let reason = "AGENTS.md records concrete shared responsibilities and placement.";
    project.write("AGENTS.md", reason);
    assert_eq!(
        check(&project, &["--rule", "74"], 1)[0]["severity"],
        "review"
    );
    let invalid = project.run(
        "exempt",
        &["74", "--directory", "common", "--reason", reason],
    );
    assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
    let saved = project.run("exempt", &["74", "--repository", "--reason", reason]);
    assert!(saved.status.success(), "{saved:?}");
    let rows = check(&project, &[], 0);
    assert_eq!(rows[0]["severity"], "exempt");
    assert_eq!(rows[0]["exemption_reason"], reason);
    assert_eq!(
        project
            .run("check", &["--staged", "--rule", "74"])
            .status
            .code(),
        Some(2)
    );
    let path = project.path().to_owned();
    drop(project);
    assert!(!path.exists());
    let fresh = Fixture::from_project("shared-module-responsibilities");
    assert_eq!(check(&fresh, &["--rule", "74"], 1)[0]["severity"], "review");
}
