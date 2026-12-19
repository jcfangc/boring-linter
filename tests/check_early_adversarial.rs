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
    let project = Fixture::new("count-unguarded-string-alternatives-inside-bindings");
    project.write(
        "status.rs",
        r#"fn length(s: &str) -> usize {
    match s {
        label @ ("draft" | "open" | "closed") => label.len(),
        _ => 0,
    }
}
fn active(s: &&str) -> bool {
    match s {
        &("draft" | "open" | "queued") => true,
        _ => false,
    }
}
fn guarded(s: &str, ready: bool) -> bool {
    match s {
        label @ ("draft" | "open" | "closed") if ready => !label.is_empty(),
        _ => false,
    }
}
"#,
    );
    assert_eq!(review_sites(&project, "5"), [(5, 2), (5, 8)]);
}

#[test]
fn raw_identifier_spelling_preserves_explicit_result_and_sqlx_paths() {
    let project = Fixture::new("raw-identifiers-in-direct-library-paths");
    project.write(
        "storage.rs",
        r#"fn load() -> r#std::r#result::r#Result<(u8, u8), ()> {
    let _ = r#sqlx::r#query("SELECT 1");
    Ok((1, 2))
}
fn named() -> r#Result<u8, (u8, u8)> { Ok(0) }
"#,
    );
    assert_eq!(review_sites(&project, "8,16"), [(8, 1), (16, 2)]);
}

#[test]
fn unsafe_traits_still_need_intent_comments() {
    let project = Fixture::new("trait-safety-modifier-preserves-declaration-boundary");
    project.write(
        "transport.rs",
        "pub unsafe trait Sendable {}
/// Implementors guarantee that messages can be shared across threads.
pub unsafe trait Shareable {}
",
    );
    assert_eq!(review_sites(&project, "17"), [(17, 1)]);
}

#[test]
fn simple_test_cfg_accepts_rusts_optional_comma_and_raw_identifiers() {
    let project = Fixture::new("test-module-simple-cfg-equivalent-spellings");
    project.write(
        "type_api.rs",
        "pub struct Api;
#[cfg(test,)]
mod tests_for_ping {}
#[r#cfg(r#test)]
mod tests_for_echo {}
#[cfg(all(test, unix))]
mod tests_for_unix {}
",
    );
    assert_eq!(review_sites(&project, "13"), [(13, 3), (13, 5)]);
}

#[test]
fn missing_native_configuration_still_allows_a_repository_exemption() {
    let project = Fixture::new("repository-scope-for-native-probe-without-manifest");
    project.write("snippet.rs", "fn main() {}");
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
    let project = Fixture::new("native-any-probe-keeps-diagnostic-output");
    project.write("boundary.py", "def read() -> int: return 1\n");
    let ruff = std::env::var_os("BORING_LINTER_TEST_RUFF").unwrap_or_else(|| "ruff".into());
    for mode in ["fix", "fix-only"] {
        project.write(
            "ruff.toml",
            format!("{mode} = true\n[lint]\nselect = ['ANN401']\n"),
        );
        let result = test_support_for_cli::cli()
            .current_dir(&project.0)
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
    let project = Fixture::new("engineering-script-rejects-undecodable-input");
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
