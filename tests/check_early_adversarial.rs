mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

fn review_sites(project: &Fixture, rules: &str) -> Vec<(u64, u64)> {
    let result = project.run("check", &["--rule", rules, "--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let diagnostics: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    diagnostics
        .iter()
        .map(|row| {
            (
                row["rule_number"].as_u64().unwrap(),
                row["line"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn rust_string_dispatch_survives_binding_and_reference_patterns() {
    let project = Fixture::from_project("count-unguarded-string-alternatives-inside-bindings");
    assert_eq!(review_sites(&project, "5"), [(5, 2), (5, 8)]);
}

#[test]
fn raw_identifier_spelling_preserves_explicit_result_and_sqlx_paths() {
    let project = Fixture::from_project("raw-identifiers-in-direct-library-paths");
    assert_eq!(review_sites(&project, "8,16"), [(8, 1), (16, 2)]);
}

#[test]
fn unsafe_traits_still_need_intent_comments() {
    let project = Fixture::from_project("trait-safety-modifier-preserves-declaration-boundary");
    assert_eq!(review_sites(&project, "17"), [(17, 1)]);
}

#[test]
fn simple_test_cfg_accepts_rusts_optional_comma_and_raw_identifiers() {
    let project = Fixture::from_project("test-module-simple-cfg-equivalent-spellings");
    assert_eq!(review_sites(&project, "13"), [(13, 3), (13, 5)]);
}

#[test]
fn missing_native_configuration_still_allows_a_repository_exemption() {
    let project = Fixture::from_project("repository-scope-for-native-probe-without-manifest");
    let check = || project.run("check", &["--rule", "10", "--format", "json"]);
    assert_eq!(check().status.code(), Some(1));
    let reason = "Standalone snippets are compiled without Cargo.";
    let local = project.run(
        "exempt",
        &["10", "--file", "snippet.rs", "--reason", reason],
    );
    assert!(local.status.success(), "{local:?}");
    assert_eq!(check().status.code(), Some(1));
    let global = project.run("exempt", &["10", "--repository", "--reason", reason]);
    assert!(global.status.success(), "{global:?}");
    let result = check();
    assert!(result.status.success(), "{result:?}");
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(rows[0]["severity"], "exempt");
    assert_eq!(rows[0]["exemption_reason"], reason);
}

#[test]
#[ignore = "requires Ruff"]
fn ruff_auto_fix_options_leave_the_any_probe_in_diagnostic_mode() {
    let project = Fixture::from_project("native-any-probe-keeps-diagnostic-output");
    let ruff = std::env::var_os("BORING_LINTER_TEST_RUFF").unwrap_or_else(|| "ruff".into());
    for mode in ["fix", "fix-only"] {
        project.write(
            "ruff.toml",
            format!("{mode} = true\n[lint]\nselect = ['ANN401']\n"),
        );
        let result = test_support_for_cli::cli()
            .current_dir(project.path())
            .env("BORING_LINTER_CHECK_RUFF", &ruff)
            .args(["check", "--rule", "11", "--format", "json"])
            .output()
            .unwrap();
        assert!(result.status.success(), "{mode}: {result:?}");
        assert_eq!(result.stdout, b"[]\n");
    }
}

#[test]
#[ignore = "requires Ruff"]
fn invalid_python_script_bytes_cannot_disappear_from_ruff_output() {
    let project = Fixture::empty("engineering-script-rejects-undecodable-input");
    project.write("bad.py", [0xff]);
    let ruff = std::env::var("BORING_LINTER_TEST_RUFF").unwrap_or_else(|_| "ruff".into());
    let result = project.run(
        "check-python-scripts",
        &["--ruff", &ruff, "--format", "json", "bad.py"],
    );
    assert_eq!(result.status.code(), Some(2), "{result:?}");
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("bad.py"));
}
