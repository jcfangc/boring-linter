pub mod cli;

use cli::Fixture;
use serde_json::Value;

const BATCH_STEM_FILLER: &str = "a";
const BOUNDARY_PY: &str = "boundary.py";
const CASE_ACCEPT_PYTHON_USER_TYPE_CALLED_ANY: &str = "accept-python-user-type-called-any";
const CASE_ANY_NATIVE_RUFF_POLICY: &str = "any-native-ruff-policy";
const CASE_COMPARE_BATCHED_AND_INDIVIDUAL_RUFF_DIAGNOSTICS: &str =
    "compare-batched-and-individual-ruff-diagnostics";
const CASE_REVIEW_PYTHON_ANY_ALIAS_AND_TYPE_SUPPRESSION: &str =
    "review-python-any-alias-and-type-suppression";
const CASE_REVIEW_RUFF_BATCHES_LONG_PATHS_WITH_ATOMIC_JSON: &str =
    "review-ruff-batches-long-paths-with-atomic-json";
const EMPTY: &str = "";
const EMPTY_PYTHON: &str = "pass\n";
const EXPLICIT_ANY: &str =
    "from typing import Any\ndef read(value: Any) -> object:\n    return value\n";
const FAIL: &str = "fail";
const RUFF_ANY_DISABLED: &str = "[lint]\nselect = [\"F\"]\n";
const RUFF_ANY_ENABLED: &str = "[lint]\nselect = [\"ANN401\"]\n";
const RUFF_ANY_IGNORED: &str =
    "[lint]\nselect = [\"ANN401\"]\n[lint.per-file-ignores]\n\"*.py\" = [\"ANN401\"]\n";
const RUFF_TOML: &str = "ruff.toml";
const RULE_11: &str = "11";
const LONG_STEM_FILLER: &str = "x";

// Pair the Ruff selection policy with the exit code expected from the probe.
struct RuffPolicy {
    config: &'static str,
    status: i32,
}
const RUFF_POLICIES: &[RuffPolicy] = &[
    RuffPolicy {
        config: RUFF_ANY_DISABLED,
        status: cli::FINDINGS,
    },
    RuffPolicy {
        config: RUFF_ANY_IGNORED,
        status: cli::FINDINGS,
    },
    RuffPolicy {
        config: RUFF_ANY_ENABLED,
        status: cli::SUCCESS,
    },
];

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn reviews_any_import_alias() {
    let fixture = Fixture::from_project(CASE_REVIEW_PYTHON_ANY_ALIAS_AND_TYPE_SUPPRESSION);
    let ruff = std::env::var(cli::TEST_RUFF_ENV).unwrap_or_else(|_| cli::RUFF.into());
    let output = fixture.run(
        cli::CHECK_PYTHON_TYPES,
        &[
            cli::RUFF_FLAG,
            &ruff,
            cli::FORMAT_FLAG,
            cli::JSON,
            BOUNDARY_PY,
        ],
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
    let fixture = Fixture::from_project(CASE_ACCEPT_PYTHON_USER_TYPE_CALLED_ANY);
    let ruff = std::env::var(cli::TEST_RUFF_ENV).unwrap_or_else(|_| cli::RUFF.into());
    let output = fixture.run(
        cli::CHECK_PYTHON_TYPES,
        &[
            cli::RUFF_FLAG,
            &ruff,
            cli::FORMAT_FLAG,
            cli::JSON,
            BOUNDARY_PY,
        ],
    );
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}

#[cfg(unix)]
#[test]
fn ruff_batches_long_path_lists_and_never_outputs_partial_findings() {
    use std::os::unix::fs::PermissionsExt;

    // Use the fake Ruff executable to force a failure in the final argument batch.
    let fixture = Fixture::from_project(CASE_REVIEW_RUFF_BATCHES_LONG_PATHS_WITH_ATOMIC_JSON);
    let stem = BATCH_STEM_FILLER.repeat(cli::LONG_STEM_LENGTH);
    // boring:reason[24] Reuse the bounded filename list for fixture creation and positional checks across batch boundaries.
    let files: Vec<_> = cli::BATCH_INDICES
        .map(|index| format!("{index:02}-{stem}.py"))
        .collect();
    // Populate every path so Git discovers enough arguments to require batching.
    for file in &files {
        // Empty inputs isolate the fake tool’s diagnostics from Python syntax.
        fixture.create(file, EMPTY_PYTHON);
    }
    let ruff = fixture.path().join(cli::RUFF);
    std::fs::set_permissions(&ruff, std::fs::Permissions::from_mode(cli::EXECUTABLE_MODE)).unwrap();
    let args = [
        cli::RUFF_FLAG,
        ruff.to_str().unwrap(),
        cli::FORMAT_FLAG,
        cli::JSON,
    ];
    let result = fixture.run(cli::CHECK_PYTHON_TYPES, &args);
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let paths = findings
        .iter()
        .map(|finding| finding[cli::PATH_KEY].as_str().unwrap());
    assert!(
        paths.eq([files[0].as_str(), files[50].as_str(), files[95].as_str()]),
        "{findings:?}"
    );

    // A late tool failure must discard previously gathered diagnostics.
    fixture.create(FAIL, EMPTY);
    let result = fixture.run(cli::CHECK_PYTHON_TYPES, &args);
    assert_eq!(result.status.code(), Some(2), "{:?}", result.stderr);
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("last batch failed"));
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn real_ruff_preserves_diagnostics_across_batches() {
    let fixture = Fixture::empty(CASE_COMPARE_BATCHED_AND_INDIVIDUAL_RUFF_DIAGNOSTICS);
    let stem = LONG_STEM_FILLER.repeat(cli::LONG_STEM_LENGTH);
    // boring:reason[24] Keep the generated filenames for comparing the batch with indexed single-file invocations.
    let files: Vec<_> = cli::BATCH_INDICES
        .map(|index| format!("{index:02}-{stem}.py"))
        .collect();
    const FLAGGED: [usize; 3] = [0, 50, 95];
    // Fill the batch before introducing the three deliberate violations.
    files
        .iter()
        .for_each(|file| fixture.create(file, EMPTY_PYTHON));
    // Place one flagged source near each end and one in the middle.
    for index in FLAGGED {
        // Replace the empty placeholder at this exact position.
        fixture.revise(&files[index], EXPLICIT_ANY);
    }
    // Use the same Ruff binary for the batched and individual runs.
    let ruff = std::env::var(cli::TEST_RUFF_ENV).unwrap_or_else(|_| cli::RUFF.into());
    let args = [cli::RUFF_FLAG, &ruff, cli::FORMAT_FLAG, cli::JSON];
    let result = fixture.run(cli::CHECK_PYTHON_TYPES, &args);
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), FLAGGED.len());
    assert!(
        findings
            .iter()
            .map(|row| row[cli::PATH_KEY].as_str().unwrap())
            .eq(FLAGGED.map(|index| files[index].as_str()))
    );
    // Each batched finding must agree with an isolated run of that file.
    for index in FLAGGED {
        // Compare each result with the same file checked in isolation.
        let finding = findings
            .iter()
            .find(|row| row[cli::PATH_KEY] == files[index])
            .unwrap();
        let result = fixture.run(
            cli::CHECK_PYTHON_TYPES,
            &[
                cli::RUFF_FLAG,
                &ruff,
                cli::FORMAT_FLAG,
                cli::JSON,
                &files[index],
            ],
        );
        assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
        let expected: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(expected, std::slice::from_ref(finding));
    }
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn unified_check_detects_disabled_and_suppressed_ann401() {
    let ruff = std::env::var(cli::TEST_RUFF_ENV).unwrap_or_else(|_| cli::RUFF.into());
    // An ignored diagnostic must behave like a disabled one.
    for &RuffPolicy { config, status } in RUFF_POLICIES {
        // Each mode gets a fresh configuration and cannot inherit prior settings.
        let fixture = Fixture::from_project(CASE_ANY_NATIVE_RUFF_POLICY);
        fixture.create(RUFF_TOML, config);
        let output = cli::command()
            .current_dir(fixture.path())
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
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            findings.len(),
            usize::from(status == cli::FINDINGS),
            "{findings:?}"
        );
        assert!(
            findings
                .iter()
                .all(|finding| finding[cli::RULE_KEY] == "PYTHON_ANY_TYPE"
                    && finding[cli::CAUSE_KEY]
                        .as_str()
                        .unwrap()
                        .contains("Missing diagnostics")),
            "{findings:?}"
        );
    }
}

const DIRECTORY_BOUNDARY: &str = "respect-directory-boundary";
#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn only_retained_python_sources_reach_ruff() {
    let project = Fixture::from_project(DIRECTORY_BOUNDARY);
    let ruff = std::env::var(cli::TEST_RUFF_ENV).unwrap_or_else(|_| cli::RUFF.into());
    let output = project.run(
        cli::CHECK_PYTHON_TYPES,
        &[cli::FORMAT_FLAG, cli::JSON, cli::RUFF_FLAG, &ruff],
    );
    assert_eq!(output.status.code(), Some(cli::FINDINGS), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["path"], "samples-old/load.py");
    assert_eq!(findings[0]["rule"], "PYTHON_ANY_TYPE");
}

#[test]
fn missing_ruff_cannot_be_exempted_as_a_disabled_annotation_rule() {
    const ABSENT: &str = "nonexistent-ruff";
    let fixture = Fixture::from_project(CASE_ANY_NATIVE_RUFF_POLICY);
    let output = cli::command()
        .current_dir(fixture.path())
        .env(cli::CHECK_RUFF_ENV, fixture.path().join(ABSENT))
        .args([
            cli::CHECK,
            cli::RULE_FLAG,
            RULE_11,
            cli::FORMAT_FLAG,
            cli::JSON,
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains(ABSENT));
}

const SHADOW_JSON: &str = "json.py";
const SHADOW_SOURCE: &str = "raise SystemExit(0)\n";
const INJECTED: &str = "PYTHONPATH";
#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn isolated_policy_probe_ignores_local_and_injected_modules() {
    let ruff = std::env::var(cli::TEST_RUFF_ENV).unwrap_or_else(|_| cli::RUFF.into());
    let fixture = Fixture::from_project(CASE_ANY_NATIVE_RUFF_POLICY);
    fixture.create(RUFF_TOML, RUFF_ANY_DISABLED);
    fixture.create(SHADOW_JSON, SHADOW_SOURCE);
    let output = cli::command()
        .current_dir(fixture.path())
        .env(cli::CHECK_RUFF_ENV, ruff)
        .env(INJECTED, fixture.path())
        .args([
            cli::CHECK,
            cli::RULE_FLAG,
            RULE_11,
            cli::FORMAT_FLAG,
            cli::JSON,
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(cli::FINDINGS), "{output:?}");
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0][cli::RULE_KEY], "PYTHON_ANY_TYPE");
}

const PER_DIRECTORY: &str =
    "[lint]\nselect = [\"ANN401\"]\n[lint.per-file-ignores]\n\"src/**\" = [\"ANN401\"]\n";
const LOCAL_RUFF: &str = "src/ruff.toml";
const LOCAL_SOURCE: &str = "src/child.py";
const NESTED_POLICY_CASE: &str = "nested-ruff";
#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn policy_uses_the_selected_source_path_for_ruff_controls() {
    let ruff = std::env::var(cli::TEST_RUFF_ENV).unwrap_or_else(|_| cli::RUFF.into());
    // Both configuration discovery and ignores depend on the source filename.
    for policy in [PER_DIRECTORY, RUFF_ANY_ENABLED] {
        // Each policy gets a fresh project so nested settings cannot leak.
        let fixture = Fixture::from_project(NESTED_POLICY_CASE);
        fixture.create(RUFF_TOML, policy);
        // Install an override for the second case only.
        // boring:reason[25] Only the inheritance variant has an inner config.
        if policy == RUFF_ANY_ENABLED {
            // The outer policy is correct but the inner one disables ANN401.
            fixture.create(LOCAL_RUFF, RUFF_ANY_DISABLED);
        }
        let output = cli::command()
            .current_dir(fixture.path())
            .env(cli::CHECK_RUFF_ENV, &ruff)
            .args([
                cli::CHECK,
                cli::RULE_FLAG,
                RULE_11,
                cli::FORMAT_FLAG,
                cli::JSON,
                LOCAL_SOURCE,
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(cli::FINDINGS), "{output:?}");
        let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(rows[0][cli::RULE_KEY], "PYTHON_ANY_TYPE");
    }
}
