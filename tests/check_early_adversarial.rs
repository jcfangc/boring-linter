pub mod cli;

use cli::Fixture;
use serde_json::Value;

const BAD_PY: &str = "bad.py";
const CASE_COUNT_UNGUARDED_STRING_ALTERNATIVES_INSIDE_BINDINGS: &str =
    "count-unguarded-string-alternatives-inside-bindings";
const CASE_ENGINEERING_SCRIPT_REJECTS_UNDECODABLE_INPUT: &str =
    "engineering-script-rejects-undecodable-input";
const CASE_NATIVE_ANY_PROBE_KEEPS_DIAGNOSTIC_OUTPUT: &str =
    "native-any-probe-keeps-diagnostic-output";
const CASE_RAW_IDENTIFIERS_IN_DIRECT_LIBRARY_PATHS: &str =
    "raw-identifiers-in-direct-library-paths";
const CASE_REPOSITORY_SCOPE_FOR_NATIVE_PROBE_WITHOUT_MANIFEST: &str =
    "repository-scope-for-native-probe-without-manifest";
const CASE_TEST_MODULE_SIMPLE_CFG_EQUIVALENT_SPELLINGS: &str =
    "test-module-simple-cfg-equivalent-spellings";
const CASE_TRAIT_SAFETY_MODIFIER_PRESERVES_DECLARATION_BOUNDARY: &str =
    "trait-safety-modifier-preserves-declaration-boundary";
const FIX: &str = "fix";
const FIX_ONLY: &str = "fix-only";
const REASON_STANDALONE_SNIPPETS_ARE_COMPILED_WITHOUT_CARGO: &str =
    "Standalone snippets are compiled without Cargo.";
const RUFF_TOML: &str = "ruff.toml";
const RULE_10: &str = "10";
const RULE_11: &str = "11";
const SNIPPET_RS: &str = "snippet.rs";

fn review_sites(project: &Fixture, rules: &str) -> Vec<cli::Site> {
    Fixture::sites(&project.check_json(&[cli::RULE_FLAG, rules], cli::FINDINGS))
}

#[test]
fn rust_string_dispatch_survives_binding_and_reference_patterns() {
    let project = Fixture::from_project(CASE_COUNT_UNGUARDED_STRING_ALTERNATIVES_INSIDE_BINDINGS);
    assert_eq!(
        review_sites(&project, "5"),
        [cli::site(5, 2), cli::site(5, 8)]
    );
}

#[test]
fn raw_identifier_spelling_preserves_explicit_result_and_sqlx_paths() {
    let project = Fixture::from_project(CASE_RAW_IDENTIFIERS_IN_DIRECT_LIBRARY_PATHS);
    assert_eq!(
        review_sites(&project, "8,16"),
        [cli::site(8, 1), cli::site(16, 2)]
    );
}

#[test]
fn unsafe_traits_still_need_intent_comments() {
    let project = Fixture::from_project(CASE_TRAIT_SAFETY_MODIFIER_PRESERVES_DECLARATION_BOUNDARY);
    assert_eq!(review_sites(&project, "17"), [cli::site(17, 1)]);
}

#[test]
fn simple_test_cfg_accepts_rusts_optional_comma_and_raw_identifiers() {
    let project = Fixture::from_project(CASE_TEST_MODULE_SIMPLE_CFG_EQUIVALENT_SPELLINGS);
    assert_eq!(
        review_sites(&project, "13"),
        [cli::site(13, 3), cli::site(13, 5)]
    );
}

#[test]
fn missing_native_configuration_still_allows_a_repository_exemption() {
    let project = Fixture::from_project(CASE_REPOSITORY_SCOPE_FOR_NATIVE_PROBE_WITHOUT_MANIFEST);
    let check = || {
        // Keep the selected rule fixed while changing only its repository decision.
        project.run(
            cli::CHECK,
            &[cli::RULE_FLAG, RULE_10, cli::FORMAT_FLAG, cli::JSON],
        )
    };
    assert_eq!(check().status.code(), Some(1));
    let reason = REASON_STANDALONE_SNIPPETS_ARE_COMPILED_WITHOUT_CARGO;
    let local = project.run(
        cli::EXEMPT,
        &[
            RULE_10,
            cli::FILE_FLAG,
            SNIPPET_RS,
            cli::REASON_FLAG,
            reason,
        ],
    );
    assert!(local.status.success(), "{local:?}");
    assert_eq!(check().status.code(), Some(1));
    let global = project.run(
        cli::EXEMPT,
        &[RULE_10, cli::REPOSITORY_FLAG, cli::REASON_FLAG, reason],
    );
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
    let project = Fixture::from_project(CASE_NATIVE_ANY_PROBE_KEEPS_DIAGNOSTIC_OUTPUT);
    let ruff = std::env::var_os(cli::TEST_RUFF_ENV).unwrap_or_else(|| cli::RUFF.into());
    // Both automatic fix modes must preserve the diagnostic probe.
    for mode in [FIX, FIX_ONLY] {
        // Replace the Ruff settings rather than accumulating options across invocations.
        project.write(
            RUFF_TOML,
            format!("{mode} = true\n[lint]\nselect = ['ANN401']\n"),
        );
        let result = cli::command()
            .current_dir(project.path())
            .env(cli::CHECK_RUFF_ENV, &ruff)
            .args([
                cli::CHECK,
                cli::RULE_FLAG,
                RULE_11,
                cli::FORMAT_FLAG,
                cli::JSON,
            ])
            .output()
            .unwrap();
        assert!(result.status.success(), "{mode}: {result:?}");
        assert_eq!(result.stdout, b"[]\n");
    }
}

#[test]
#[ignore = "requires Ruff"]
fn invalid_python_script_bytes_cannot_disappear_from_ruff_output() {
    let project = Fixture::empty(CASE_ENGINEERING_SCRIPT_REJECTS_UNDECODABLE_INPUT);
    project.write(BAD_PY, [cli::INVALID_UTF8]);
    let ruff = std::env::var(cli::TEST_RUFF_ENV).unwrap_or_else(|_| cli::RUFF.into());
    let result = project.run(
        cli::CHECK_PYTHON_SCRIPTS,
        &[cli::RUFF_FLAG, &ruff, cli::FORMAT_FLAG, cli::JSON, BAD_PY],
    );
    assert_eq!(result.status.code(), Some(2), "{result:?}");
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("bad.py"));
}
