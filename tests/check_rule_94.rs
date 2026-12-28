pub mod cli;

use cli::Fixture;

const COMMENTED_TEST: &str = "// #[test] fn example() {}";
const DISABLED_TEST: &str = "#[cfg(any())] #[test] fn disabled() {}";
const EMPTY: &str = "";
const FN_HELPER: &str = "fn helper() {}";
const IGNORED_TEST: &str = "#[ignore] #[test] fn skipped() {}";
const NESTED_FUNCTIONS: &str = r#"fn outer() {
    fn inner() {}
    inner();
}
#[cfg(test)]
mod tests_for_outer {
    fn helper() {}
    #[test] fn works() { super::outer(); }
}
#[cfg(test)] fn setup() {}
#[cfg(any())] fn never_built() {}
"#;
const RULE_94: &str = "94";
const TESTS_FOR_AVAILABLE: &str = "tests_for_available";
const TESTS_FOR_NIGHT_QUOTA_REMAINING: &str = "tests_for_night_quota_remaining";
const TESTS_FOR_PERMITS: &str = "tests_for_permits";
const TESTS_FOR_REMAINING: &str = "tests_for_remaining";
const WIRED_TEST_MODULE: &str = "#[cfg(test)]\nmod tests_for_capped;";

const PROJECT: &str = "quotas";
const LIMITS: &str = "src/limits.rs";
const EXTERNAL: &str = "src/limits/tests_for_capped.rs";
const RULE: &[&str] = &["--rule", "94"];

#[test]
fn inline_and_external_unit_tests_cover_only_their_declaring_module() {
    let project = Fixture::from_project(PROJECT);
    assert!(project.check_json(RULE, 0).is_empty());
    project.revise(
        LIMITS,
        project.read(LIMITS).replace(WIRED_TEST_MODULE, EMPTY),
    );
    project.revise(
        cli::LIBRARY_ROOT,
        format!(
            "{}\n#[cfg(test)] mod tests_for_capped {{ #[test] fn unrelated() {{}} }}",
            project.read("src/lib.rs")
        ),
    );
    let rows = project.check_json(RULE, cli::FINDINGS);
    assert_eq!(Fixture::sites(&rows), [cli::site(94, 1)], "{rows:#?}");
    assert_eq!(rows[0]["path"], LIMITS);
    assert!(rows[0]["cause"].as_str().unwrap().contains("capped"));
}

#[test]
fn trait_defaults_and_same_named_methods_require_distinct_test_modules() {
    let project = Fixture::from_project(PROJECT);
    project.revise(
        cli::LIBRARY_ROOT,
        project
            .read(cli::LIBRARY_ROOT)
            .replace(TESTS_FOR_PERMITS, TESTS_FOR_AVAILABLE),
    );
    project.revise(
        LIMITS,
        project
            .read(LIMITS)
            .replace(TESTS_FOR_NIGHT_QUOTA_REMAINING, TESTS_FOR_REMAINING),
    );
    let rows = project.check_json(RULE, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(94, 6), cli::site(94, 15)],
        "{rows:#?}"
    );
    assert_eq!(rows[0]["path"], "src/lib.rs");
    assert_eq!(rows[1]["path"], LIMITS);
    assert!(
        rows[1]["cause"]
            .as_str()
            .unwrap()
            .contains("night_quota_remaining")
    );
}

#[test]
fn test_helpers_comments_and_inactive_tests_do_not_cover_a_private_function() {
    let project = Fixture::from_project(PROJECT);
    // Keep the external module connected while changing the evidence inside it.
    for body in [FN_HELPER, COMMENTED_TEST, IGNORED_TEST, DISABLED_TEST] {
        // Replace the entire external module so an earlier active test cannot survive.
        project.revise(EXTERNAL, body);
        let rows = project.check_json(RULE, cli::FINDINGS);
        assert_eq!(
            Fixture::sites(&rows),
            [cli::site(94, 1)],
            "{body}: {rows:#?}"
        );
        assert_eq!(rows[0]["path"], LIMITS);
    }
}

#[test]
fn a_disabled_cargo_harness_cannot_run_the_declared_tests() {
    let project = Fixture::from_project(PROJECT);
    project.revise(
        cli::MANIFEST,
        format!("{}\n[lib]\nharness = false\n", project.read("Cargo.toml")),
    );
    let rows = project.check_json(RULE, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [
            cli::site(94, 6),
            cli::site(94, 1),
            cli::site(94, 9),
            cli::site(94, 15)
        ],
        "{rows:#?}"
    );
}

#[test]
fn partial_scans_cannot_establish_unit_test_coverage() {
    let project = Fixture::from_project(PROJECT);
    // Both selectors can omit the module containing the matching tests.
    for selector in [cli::STAGED_FLAG, LIMITS] {
        // A partial unit-test scan must fail before it emits any coverage verdict.
        let output = project.run(
            cli::CHECK,
            &[
                cli::RULE_FLAG,
                RULE_94,
                cli::FORMAT_FLAG,
                cli::JSON,
                selector,
            ],
        );
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("94"));
    }
}

#[test]
fn local_functions_and_private_helpers_create_their_own_obligations() {
    let project = Fixture::from_project(PROJECT);
    project.revise(cli::LIBRARY_ROOT, NESTED_FUNCTIONS);
    let rows = project.check_json(RULE, cli::FINDINGS);
    assert_eq!(Fixture::sites(&rows), [cli::site(94, 2)], "{rows:#?}");
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .contains("tests_for_inner")
    );
}

#[test]
#[ignore = "requires rust-analyzer"]
fn default_check_accepts_the_same_method_targets_as_the_ownership_check() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[], cli::FINDINGS);
    assert!(
        rows.iter()
            .all(|row| !matches!(row["rule_number"].as_u64(), Some(27 | 94))),
        "{rows:#?}"
    );
    assert_eq!(
        rows.iter().filter(|row| row["rule_number"] == 95).count(),
        4
    );
}

const CONDITIONAL_PRODUCTION: &str = "conditional-production";
const FUNCTION_RULES: &[&str] = &["--rule", "94,95"];

#[test]
fn conditional_attributes_exclude_only_provably_nonproduction_functions() {
    let project = Fixture::from_project(CONDITIONAL_PRODUCTION);
    let rows = project.check_json(FUNCTION_RULES, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [
            cli::site(95, 11),
            cli::site(94, 11),
            cli::site(95, 14),
            cli::site(94, 14)
        ],
        "{rows:#?}"
    );
}

const NESTED_UNWIRED: &str = "nested-unwired";
#[test]
fn a_local_function_inherits_its_parents_test_build_visibility() {
    let project = Fixture::from_project(NESTED_UNWIRED);
    let rows = project.check_json(RULE, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(94, 2), cli::site(94, 3)],
        "{rows:#?}"
    );
}
