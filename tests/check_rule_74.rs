pub mod cli;

use cli::Fixture;

const AGENTS_MD: &str = "AGENTS.md";
const CASE_SHARED_MODULE_RESPONSIBILITIES: &str = "shared-module-responsibilities";
const COMMON: &str = "common";
const RESPONSIBILITY_POLICY: &str =
    "AGENTS.md records concrete shared responsibilities and placement.";
const RULE_74: &str = "74";

#[test]
fn shared_responsibility_reminder_requires_a_repository_reason() {
    let project = Fixture::from_project(CASE_SHARED_MODULE_RESPONSIBILITIES);
    let rows = project.check_json(&[], cli::FINDINGS);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(rows[1]["rule_number"], 74);
    assert_eq!(rows[1]["path"], ".");
    assert_eq!(rows[1]["severity"], "review");
    assert!(rows[1]["remedy"].as_str().unwrap().contains("AGENTS.md"));
    assert_eq!(project.check_json(&["--rule", "74"], 1), rows[1..]);
    assert!(project.check_json(&["common/lib.rs"], 0).is_empty());
    assert_eq!(
        project.check_json(&["--rule", "74", "common/lib.rs"], 1),
        rows[1..]
    );
    let reason = RESPONSIBILITY_POLICY;
    project.create(AGENTS_MD, reason);
    assert_eq!(
        project.check_json(&["--rule", "74"], 1)[0]["severity"],
        "review"
    );
    let invalid = project.run(
        cli::EXEMPT,
        &[
            RULE_74,
            cli::DIRECTORY_FLAG,
            COMMON,
            cli::REASON_FLAG,
            reason,
        ],
    );
    assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
    let saved = project.run(
        cli::EXEMPT,
        &[RULE_74, cli::REPOSITORY_FLAG, cli::REASON_FLAG, reason],
    );
    assert!(saved.status.success(), "{saved:?}");
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_74], cli::SUCCESS);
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
    let fresh = Fixture::from_project(CASE_SHARED_MODULE_RESPONSIBILITIES);
    assert_eq!(
        fresh.check_json(&["--rule", "74"], 1)[0]["severity"],
        "review"
    );
}
