pub mod cli;

use cli::Fixture;

const CLOCK_SRC: &str = "clock/src";
const DISABLED_PROPERTY: &str =
    "#[cfg(any())] proptest! { #[test] fn disabled(value in 0..10) {} }";
const EXAMPLES_EXERCISE_THE_CONVERSION: &str = "Examples exercise the conversion.";
const EXPLAINED_UNIT_TEST_EXCEPTION: &str =
    "// boring:reason[94] The public examples cover seconds to minutes.
pub fn minutes(seconds: u32) -> u32 { seconds / 60 }
// boring:reason[95] The fixed number of seconds has no variable input.
pub fn seconds_per_minute() -> u32 { 60 }";
const IGNORED_PROPERTY: &str = "proptest! { #[test] #[ignore] fn skipped(value in 0..10) {} }";
const PROPTEST_FN_HELPER_VALUE_IN_0_10: &str = "proptest! { fn helper(value in 0..10) {} }";
const QUOTED_TEST: &str = r#"const EXAMPLE: &str = "proptest! { #[test] fn looks_real() {} }";"#;
const RULE_94: &str = "94";
const RULE_95: &str = "95";
const THE_CLOCK_MODEL_IS_CHECKED_SEPARATELY: &str = "The clock model is checked separately.";

const PROJECT: &str = "timekeeping";
const SOURCE: &str = "clock/src/lib.rs";
const EXTERNAL: &str = "clock/src/tests_for_whole_minutes.rs";
const BOTH: &[&str] = &["--rule", "94,95"];

#[test]
fn ordinary_tests_and_properties_are_independent_in_a_workspace_member() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(SOURCE);
    let rows = project.check_json(BOTH, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(94, 1), cli::site(95, 5)],
        "{rows:#?}"
    );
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
        QUOTED_TEST,
        PROPTEST_FN_HELPER_VALUE_IN_0_10,
        IGNORED_PROPERTY,
        DISABLED_PROPERTY,
    ] {
        // Change only the property declaration, leaving the production functions intact.
        project.revise(EXTERNAL, body);
        let rows = project.check_json(&[cli::RULE_FLAG, RULE_95], cli::FINDINGS);
        assert_eq!(
            Fixture::sites(&rows),
            [cli::site(95, 1), cli::site(95, 5)],
            "{body}: {rows:#?}"
        );
    }
}

#[test]
fn local_reasons_only_explain_the_matching_kind_of_test() {
    let project = Fixture::from_project(PROJECT);
    let source = EXPLAINED_UNIT_TEST_EXCEPTION;
    project.revise(SOURCE, source);
    let rows = project.check_json(BOTH, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(95, 2), cli::site(94, 4)],
        "{rows:#?}"
    );
}

#[test]
fn file_and_directory_exemptions_apply_to_the_production_function() {
    let project = Fixture::from_project(PROJECT);
    let file = project.run(
        cli::EXEMPT,
        &[
            RULE_94,
            cli::FILE_FLAG,
            SOURCE,
            cli::REASON_FLAG,
            EXAMPLES_EXERCISE_THE_CONVERSION,
        ],
    );
    assert!(file.status.success(), "{file:?}");
    let rows = project.check_json(BOTH, cli::FINDINGS);
    assert_eq!(rows[0]["severity"], "exempt");
    assert_eq!(rows[1]["severity"], "review");
    let directory = project.run(
        cli::EXEMPT,
        &[
            RULE_95,
            cli::DIRECTORY_FLAG,
            CLOCK_SRC,
            cli::REASON_FLAG,
            THE_CLOCK_MODEL_IS_CHECKED_SEPARATELY,
        ],
    );
    assert!(directory.status.success(), "{directory:?}");
    let exempt = project.check_json(BOTH, cli::SUCCESS);
    assert_eq!(
        Fixture::sites(&exempt),
        [cli::site(94, 1), cli::site(95, 5)]
    );
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}

#[test]
fn partial_scans_cannot_establish_property_test_coverage() {
    let project = Fixture::from_project(PROJECT);
    // A partial snapshot may omit either the test or its production module.
    for selector in [cli::STAGED_FLAG, SOURCE] {
        // Incomplete module discovery must not produce a property coverage verdict.
        let output = project.run(
            cli::CHECK,
            &[
                cli::RULE_FLAG,
                RULE_95,
                cli::FORMAT_FLAG,
                cli::JSON,
                selector,
            ],
        );
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("95"));
    }
}
