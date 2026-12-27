mod test_support_for_cli;

use test_support_for_cli::Fixture;

const PROJECT: &str = "timekeeping";
const SOURCE: &str = "clock/src/lib.rs";
const EXTERNAL: &str = "clock/src/tests_for_whole_minutes.rs";
const BOTH: &[&str] = &["--rule", "94,95"];

#[test]
fn ordinary_tests_and_properties_are_independent_in_a_workspace_member() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(SOURCE);
    let rows = project.check_json(BOTH, 1);
    assert_eq!(Fixture::sites(&rows), [(94, 1), (95, 5)], "{rows:#?}");
    assert_eq!(rows[0]["rule"], "RUST_FUNCTION_UNIT_TEST");
    assert_eq!(rows[1]["rule"], "RUST_FUNCTION_PROPERTY_TEST");
    assert!(
        rows.iter()
            .all(|row| row["path"] == SOURCE && row["severity"] == "review")
    );
    assert_eq!(project.check_json(&["--rule", "95"], 1), rows[1..]);
}

#[test]
fn only_an_enabled_test_inside_the_property_macro_counts() {
    let project = Fixture::from_project(PROJECT);
    // Neither a macro name in text nor an inactive declaration runs a property.
    for body in [
        r#"const EXAMPLE: &str = "proptest! { #[test] fn looks_real() {} }";"#,
        "proptest! { fn helper(value in 0..10) {} }",
        "proptest! { #[test] #[ignore] fn skipped(value in 0..10) {} }",
        "#[cfg(any())] proptest! { #[test] fn disabled(value in 0..10) {} }",
    ] {
        project.write(EXTERNAL, body);
        let rows = project.check_json(&["--rule", "95"], 1);
        assert_eq!(
            Fixture::sites(&rows),
            [(95, 1), (95, 5)],
            "{body}: {rows:#?}"
        );
    }
}

#[test]
fn local_reasons_only_explain_the_matching_kind_of_test() {
    let project = Fixture::from_project(PROJECT);
    let source = "// boring:reason[94] The public examples cover seconds to minutes.
pub fn minutes(seconds: u32) -> u32 { seconds / 60 }
// boring:reason[95] The fixed number of seconds has no variable input.
pub fn seconds_per_minute() -> u32 { 60 }";
    project.write(SOURCE, source);
    let rows = project.check_json(BOTH, 1);
    assert_eq!(Fixture::sites(&rows), [(95, 2), (94, 4)], "{rows:#?}");
}

#[test]
fn file_and_directory_exemptions_apply_to_the_production_function() {
    let project = Fixture::from_project(PROJECT);
    let file = project.run(
        "exempt",
        &[
            "94",
            "--file",
            SOURCE,
            "--reason",
            "Examples exercise the conversion.",
        ],
    );
    assert!(file.status.success(), "{file:?}");
    let rows = project.check_json(BOTH, 1);
    assert_eq!(rows[0]["severity"], "exempt");
    assert_eq!(rows[1]["severity"], "review");
    let directory = project.run(
        "exempt",
        &[
            "95",
            "--directory",
            "clock/src",
            "--reason",
            "The clock model is checked separately.",
        ],
    );
    assert!(directory.status.success(), "{directory:?}");
    let exempt = project.check_json(BOTH, 0);
    assert_eq!(Fixture::sites(&exempt), [(94, 1), (95, 5)]);
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}

#[test]
fn partial_scans_cannot_establish_property_test_coverage() {
    let project = Fixture::from_project(PROJECT);
    // A partial snapshot may omit either the test or its production module.
    for selector in ["--staged", SOURCE] {
        let output = project.run("check", &["--rule", "95", "--format", "json", selector]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("95"));
    }
}
