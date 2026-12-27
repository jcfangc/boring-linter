mod test_support_for_cli;

use test_support_for_cli::Fixture;

const PROJECT: &str = "quotas";
const LIMITS: &str = "src/limits.rs";
const EXTERNAL: &str = "src/limits/tests_for_capped.rs";
const RULE: &[&str] = &["--rule", "94"];

#[test]
fn inline_and_external_unit_tests_cover_only_their_declaring_module() {
    let project = Fixture::from_project(PROJECT);
    assert!(project.check_json(RULE, 0).is_empty());
    project.write(
        LIMITS,
        project
            .read(LIMITS)
            .replace("#[cfg(test)]\nmod tests_for_capped;", ""),
    );
    project.write(
        "src/lib.rs",
        format!(
            "{}\n#[cfg(test)] mod tests_for_capped {{ #[test] fn unrelated() {{}} }}",
            project.read("src/lib.rs")
        ),
    );
    let rows = project.check_json(RULE, 1);
    assert_eq!(Fixture::sites(&rows), [(94, 1)], "{rows:#?}");
    assert_eq!(rows[0]["path"], LIMITS);
    assert!(rows[0]["cause"].as_str().unwrap().contains("capped"));
}

#[test]
fn trait_defaults_and_same_named_methods_require_distinct_test_modules() {
    let project = Fixture::from_project(PROJECT);
    project.write(
        "src/lib.rs",
        project
            .read("src/lib.rs")
            .replace("tests_for_permits", "tests_for_available"),
    );
    project.write(
        LIMITS,
        project
            .read(LIMITS)
            .replace("tests_for_night_quota_remaining", "tests_for_remaining"),
    );
    let rows = project.check_json(RULE, 1);
    assert_eq!(Fixture::sites(&rows), [(94, 6), (94, 15)], "{rows:#?}");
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
    for body in [
        "fn helper() {}",
        "// #[test] fn example() {}",
        "#[ignore] #[test] fn skipped() {}",
        "#[cfg(any())] #[test] fn disabled() {}",
    ] {
        project.write(EXTERNAL, body);
        let rows = project.check_json(RULE, 1);
        assert_eq!(Fixture::sites(&rows), [(94, 1)], "{body}: {rows:#?}");
        assert_eq!(rows[0]["path"], LIMITS);
    }
}

#[test]
fn a_disabled_cargo_harness_cannot_run_the_declared_tests() {
    let project = Fixture::from_project(PROJECT);
    project.write(
        "Cargo.toml",
        format!("{}\n[lib]\nharness = false\n", project.read("Cargo.toml")),
    );
    let rows = project.check_json(RULE, 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(94, 6), (94, 1), (94, 9), (94, 15)],
        "{rows:#?}"
    );
}

#[test]
fn partial_scans_cannot_establish_unit_test_coverage() {
    let project = Fixture::from_project(PROJECT);
    // Both selectors can omit the module containing the matching tests.
    for selector in ["--staged", LIMITS] {
        let output = project.run("check", &["--rule", "94", "--format", "json", selector]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("94"));
    }
}

#[test]
fn local_functions_and_private_helpers_create_their_own_obligations() {
    let project = Fixture::from_project(PROJECT);
    project.write(
        "src/lib.rs",
        r#"fn outer() {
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
"#,
    );
    let rows = project.check_json(RULE, 1);
    assert_eq!(Fixture::sites(&rows), [(94, 2)], "{rows:#?}");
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
    let rows = project.check_json(&[], 1);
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
