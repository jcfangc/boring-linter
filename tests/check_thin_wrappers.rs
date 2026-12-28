pub mod cli;

use std::process::Command;

use cli::Fixture;

const ADAPTER_RS: &str = "adapter.rs";
const CASE_DIRECT_FORWARDING_ONLY: &str = "direct-forwarding-only";
const CASE_REASONS_AND_INDEX: &str = "reasons-and-index";
const CASE_SINGLE_FIELD_STRUCTURES: &str = "single-field-structures";
const REASON_THE_COMPATIBILITY_METHODS_PRESERVE_A_STABLE_EXTERNAL_INTERFACE: &str =
    "The compatibility methods preserve a stable external interface.";
const RULES_68_69: &str = "68,69";
const RULE_68: &str = "68";
const RULE_69: &str = "69";
const STRUCT_NOFIELDS: &str = "struct NoFields;\n";
const UNRELATED_PY: &str = "unrelated.py";

#[test]
fn forwards_only_one_call_and_uses_each_parameter_once() {
    let project = Fixture::from_project(CASE_DIRECT_FORWARDING_ONLY);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_68_69], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [4, 7, 10, 41, 48, 62, 67, 74, 92, 95].map(|line| cli::site(68, line)),
        "{rows:#?}"
    );
}

#[test]
fn only_struct_declarations_with_one_visible_field_are_reviewed() {
    let project = Fixture::from_project(CASE_SINGLE_FIELD_STRUCTURES);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_68_69], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [8, 9, 10, 14].map(|line| cli::site(69, line))
    );
}

const UNEXPLAINED: [cli::Site; 5] = [
    cli::site(68, 10),
    cli::site(69, 12),
    cli::site(69, 14),
    cli::site(68, 22),
    cli::site(69, 24),
];

#[test]
fn inline_reasons_are_local_and_rule_specific() {
    let project = Fixture::from_project(CASE_REASONS_AND_INDEX);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_68_69], cli::FINDINGS);
    assert_eq!(Fixture::sites(&rows), UNEXPLAINED);
    // Compare each rule in isolation with its portion of the combined report.
    for number in [RULE_68, RULE_69] {
        // boring:reason[24] Keep the selected sites for an exact diff against the combined wrapper report.
        let expected: Vec<_> = UNEXPLAINED
            .iter()
            .copied()
            .filter(|site| site.rule.to_string() == number)
            .collect();
        assert_eq!(
            Fixture::sites(&project.check_json(&["--rule", number], 1)),
            expected
        );
    }
    let rows = project.check_json(&[], cli::FINDINGS);
    // boring:reason[24] Retain wrapper rows in report order to compare repeated occurrences with the targeted scan.
    let wrappers: Vec<_> = rows
        .into_iter()
        .filter(|row| matches!(row["rule_number"].as_u64(), Some(68 | 69)))
        .collect();
    assert_eq!(Fixture::sites(&wrappers), UNEXPLAINED);
    assert!(
        project
            .check_json(&["--rule", "68,69", "unrelated.py"], 0)
            .is_empty()
    );
    let output = project.run(cli::CHECK, &[cli::RULE_FLAG, RULES_68_69, UNRELATED_PY]);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(!text.contains("[68]") && !text.contains("[69]"), "{text}");
}

#[test]
fn file_exemptions_and_staged_reasons_use_the_same_snapshot() {
    let project = Fixture::from_project(CASE_REASONS_AND_INDEX);
    let reason = REASON_THE_COMPATIBILITY_METHODS_PRESERVE_A_STABLE_EXTERNAL_INTERFACE;
    let result = project.run(
        cli::EXEMPT,
        &[
            RULE_68,
            cli::FILE_FLAG,
            ADAPTER_RS,
            cli::REASON_FLAG,
            reason,
        ],
    );
    assert!(result.status.success(), "{result:?}");
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_68_69], cli::FINDINGS);
    assert_eq!(Fixture::sites(&rows), UNEXPLAINED);
    // Only the forwarding rule should inherit the file decision.
    for row in rows {
        // Check the severity on every occurrence, including neighboring single-field declarations.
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
    project.use_crlf(ADAPTER_RS);
    let original = project.read(ADAPTER_RS);
    project.revise(ADAPTER_RS, format!("\u{feff}{original}"));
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
    project.revise(ADAPTER_RS, STRUCT_NOFIELDS);
    assert!(project.check_json(&["--rule", "68,69"], 0).is_empty());
    let staged = project.check_json(
        &[cli::STAGED_FLAG, cli::RULE_FLAG, RULES_68_69],
        cli::FINDINGS,
    );
    assert_eq!(Fixture::sites(&staged), UNEXPLAINED);
    assert_eq!(staged[0]["exemption_reason"], reason);
    assert_eq!(staged[1]["severity"], "review");
}
