mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn reviews_any_import_alias() {
    let fixture = Fixture::from_project("review-python-any-alias-and-type-suppression");
    let ruff = std::env::var("BORING_LINTER_TEST_RUFF").unwrap_or_else(|_| "ruff".into());
    let output = fixture.run(
        "check-python-types",
        &["--ruff", &ruff, "--format", "json", "boundary.py"],
    );
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "PYTHON_ANY_TYPE");
    assert_eq!(findings[0]["severity"], "review");
    assert_eq!(findings[0]["line"], 2);
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn accepts_user_type_called_any() {
    let fixture = Fixture::from_project("accept-python-user-type-called-any");
    let ruff = std::env::var("BORING_LINTER_TEST_RUFF").unwrap_or_else(|_| "ruff".into());
    let output = fixture.run(
        "check-python-types",
        &["--ruff", &ruff, "--format", "json", "boundary.py"],
    );
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}

#[cfg(unix)]
#[test]
fn ruff_batches_long_path_lists_and_never_outputs_partial_findings() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = Fixture::from_project("review-ruff-batches-long-paths-with-atomic-json");
    let stem = "a".repeat(185);
    let files: Vec<_> = (0..96)
        .map(|index| format!("{index:02}-{stem}.py"))
        .collect();
    for file in &files {
        fixture.write(file, "pass\n");
    }
    let ruff = fixture.path().join("ruff");
    std::fs::set_permissions(&ruff, std::fs::Permissions::from_mode(0o755)).unwrap();
    let args = ["--ruff", ruff.to_str().unwrap(), "--format", "json"];
    let result = fixture.run("check-python-types", &args);
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let paths: Vec<_> = findings
        .iter()
        .map(|finding| finding["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, [&files[0], &files[50], &files[95]]);

    fixture.write("fail", "");
    let result = fixture.run("check-python-types", &args);
    assert_eq!(result.status.code(), Some(2), "{:?}", result.stderr);
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("last batch failed"));
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn real_ruff_preserves_diagnostics_across_batches() {
    let fixture = Fixture::empty("compare-batched-and-individual-ruff-diagnostics");
    let stem = "x".repeat(185);
    let files: Vec<_> = (0..96)
        .map(|index| format!("{index:02}-{stem}.py"))
        .collect();
    let flagged = [0, 50, 95];
    for (index, file) in files.iter().enumerate() {
        let source = if flagged.contains(&index) {
            "from typing import Any\ndef read(value: Any) -> object:\n    return value\n"
        } else {
            "pass\n"
        };
        fixture.write(file, source);
    }
    let ruff = std::env::var("BORING_LINTER_TEST_RUFF").unwrap_or_else(|_| "ruff".into());
    let args = ["--ruff", &ruff, "--format", "json"];
    let result = fixture.run("check-python-types", &args);
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), flagged.len());
    for (finding, index) in findings.iter().zip(flagged) {
        let result = fixture.run(
            "check-python-types",
            &["--ruff", &ruff, "--format", "json", &files[index]],
        );
        assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
        let expected: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(expected, std::slice::from_ref(finding));
    }
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn unified_check_detects_disabled_and_suppressed_ann401() {
    let fixture = Fixture::from_project("any-native-ruff-policy");
    let ruff = std::env::var("BORING_LINTER_TEST_RUFF").unwrap_or_else(|_| "ruff".into());
    for (config, status) in [
        ("[lint]\nselect = [\"F\"]\n", 1),
        (
            "[lint]\nselect = [\"ANN401\"]\n[lint.per-file-ignores]\n\"*.py\" = [\"ANN401\"]\n",
            1,
        ),
        ("[lint]\nselect = [\"ANN401\"]\n", 0),
    ] {
        fixture.write("ruff.toml", config);
        let output = test_support_for_cli::cli()
            .current_dir(fixture.path())
            .env("BORING_LINTER_CHECK_RUFF", &ruff)
            .args(["check", "--rule", "11", "--format", "json"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        if status == 0 {
            assert!(findings.is_empty());
        } else {
            assert_eq!(findings[0]["rule"], "PYTHON_ANY_TYPE");
            assert!(
                findings[0]["cause"]
                    .as_str()
                    .unwrap()
                    .contains("Missing diagnostics")
            );
        }
    }
}
