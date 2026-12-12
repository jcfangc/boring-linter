#![cfg(unix)]

mod lab_for_cli;

use std::os::unix::fs::PermissionsExt;
use std::process::Output;

use lab_for_cli::Fixture;
use serde_json::Value;

fn collect(name: &str, status: u8) -> Output {
    let fixture = Fixture::new(name);
    std::fs::create_dir(fixture.0.join(name)).unwrap();
    fixture.write(
        &format!("{name}/test_example.py"),
        "def test_example(): pass",
    );
    fixture.write(
        "test-python",
        format!(
            r#"#!/bin/sh
set -eu
[ -f test_example.py ]
[ "$*" = '-m pytest --collect-only -q -- test_example.py::test_example' ]
printf 'native collection output\n'
printf 'native collection error\n' >&2
exit {status}
"#
        ),
    );
    let interpreter = fixture.0.join("test-python");
    std::fs::set_permissions(interpreter, std::fs::Permissions::from_mode(0o755)).unwrap();
    fixture.run(
        "check-python-tests",
        &[
            "--project",
            name,
            "--python",
            "./test-python",
            "--format",
            "json",
            "test_example.py::test_example",
        ],
    )
}

#[test]
fn accepts_successful_pytest_collection_without_mixing_stdout() {
    let output = collect("accept-pytest-collection-in-selected-project", 0);
    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
fn reports_when_pytest_collects_no_tests() {
    let output = collect("report-project-with-no-pytest-tests", 5);
    assert_eq!(output.status.code(), Some(1));
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings[0]["rule"], "PYTEST_COLLECTION");
    assert_eq!(findings[0]["path"], "report-project-with-no-pytest-tests");
}

#[test]
fn reports_pytest_execution_failure_without_json_output() {
    let output = collect("keep-json-empty-after-pytest-collection-error", 2);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("native collection error"));
}

#[test]
fn reports_non_hypothesis_items_in_selected_property_tests() {
    let fixture = Fixture::new("reject-plain-tests-in-selected-property-suite");
    fixture.write("test-python", r#"#!/bin/sh
set -eu
[ "$1" = '-c' ]
[ "$3" = 'tests/properties' ]
printf '%s' '[{"path":"tests/properties/z.py","line":7,"node_id":"z.py::test_z"},{"path":"tests/properties/a.py","line":2,"node_id":"a.py::test_a"}]'
"#);
    std::fs::set_permissions(
        fixture.0.join("test-python"),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    let result = fixture.run(
        "check-python-tests",
        &[
            "--require-hypothesis",
            "--python",
            "./test-python",
            "--format",
            "json",
            "tests/properties",
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0]["rule"], "PYTHON_HYPOTHESIS");
    assert_eq!(findings[0]["path"], "tests/properties/a.py");
    assert_eq!(findings[0]["line"], 2);
}

#[test]
#[ignore = "requires pytest and Hypothesis in the selected Python environment"]
fn accepts_native_hypothesis_function_and_state_machine() {
    let fixture = Fixture::new("accept-native-hypothesis-function-and-state-machine");
    fixture.write(
        "test_properties.py",
        r#"from hypothesis import given, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, rule

@given(st.integers())
def test_integer(value):
    raise AssertionError("collection must not run this test")

class Machine(RuleBasedStateMachine):
    @rule()
    def step(self):
        raise AssertionError("collection must not run this rule")

TestMachine = Machine.TestCase
"#,
    );
    let result = collect_with_native_hypothesis(&fixture);
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
#[ignore = "requires pytest and Hypothesis in the selected Python environment"]
fn rejects_pytest_mark_without_native_hypothesis_test() {
    let fixture = Fixture::new("reject-pytest-mark-without-native-hypothesis-test");
    fixture.write(
        "test_properties.py",
        r#"import pytest

@pytest.mark.hypothesis
def test_mark_only():
    pass
"#,
    );
    let result = collect_with_native_hypothesis(&fixture);
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "PYTHON_HYPOTHESIS");
    assert_eq!(findings[0]["path"], "test_properties.py");
}

fn collect_with_native_hypothesis(fixture: &Fixture) -> Output {
    let interpreter =
        std::env::var("BORING_LINTER_TEST_PYTHON").unwrap_or_else(|_| "python3".into());
    fixture.run(
        "check-python-tests",
        &[
            "--require-hypothesis",
            "--python",
            &interpreter,
            "--format",
            "json",
            "test_properties.py",
        ],
    )
}

#[test]
#[ignore = "requires pytest in the selected Python environment"]
fn collects_configured_tests_without_executing_test_bodies() {
    let fixture = Fixture::new("collect-configured-pytest-files-without-running-tests");
    fixture.write("pytest.ini", "[pytest]\npython_files = scenarios.py\n");
    fixture.write(
        "scenarios.py",
        "def test_never_run():\n    raise AssertionError('collection executed test')\n",
    );
    let interpreter =
        std::env::var("BORING_LINTER_TEST_PYTHON").unwrap_or_else(|_| "python3".into());
    let result = fixture.run(
        "check-python-tests",
        &["--python", &interpreter, "--format", "json"],
    );
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}
