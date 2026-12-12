mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;

#[test]
fn reports_type_suppression_comments_in_python_source() {
    let fixture = Fixture::new("report-real-python-type-ignore-comment-tokens");
    fixture.write(
        "fixture.py",
        concat!(
            "\u{feff}#type:ignore\r\n",
            "value = 1 # type: ignore[assignment]\r\n",
            "value = 2 # pyright: ignore[reportAssignmentType]\r\n",
            "value = 3 # noqa #pyright: ignore\r\n",
            "value = 4 # type: ignore_tag\r\n",
            "value = 5 # type: int\r\n",
            "value = 6 # type: ignoreValue\r\n",
            "value = 7 # pyright: ignore[\r\n",
            "description = '# type: ignore'\r\n",
            "example = \"\"\"source example\r\n# pyright: ignore\r\n\"\"\"\r\n",
            "# Explain that type: ignore should be removed.\r\n",
        ),
    );
    fixture.write("other.rs", [0xff]);
    let output = fixture.run("check-python-types", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 5);
    for (line, item) in findings.iter().enumerate() {
        assert_eq!(item["line"], line + 1);
        assert_eq!(item["rule"], "PYTHON_TYPE_IGNORE");
        assert_eq!(item["severity"], "error");
        assert_eq!(item["path"], "fixture.py");
    }
}

#[test]
fn keeps_json_empty_if_a_later_python_file_cannot_be_lexed() {
    let fixture = Fixture::new("reject-partial-type-policy-output-after-lexer-error");
    fixture.write("a.py", "# type: ignore\n");
    fixture.write("z.py", "x = \"unterminated\n");
    for command in ["check", "check-python-types"] {
        let output = fixture.run(command, &["--format", "json"]);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("z.py"));
    }
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn reviews_any_import_alias_alongside_type_suppression() {
    let fixture = Fixture::new("review-python-any-alias-and-type-suppression");
    fixture.write(
        "boundary.py",
        concat!(
            "from typing import Any as Dynamic\n",
            "def load(value: Dynamic) -> object:  # type: ignore\n",
            "    return value\n",
        ),
    );
    let ruff = std::env::var("BORING_LINTER_TEST_RUFF").unwrap_or_else(|_| "ruff".into());
    let output = fixture.run(
        "check-python-types",
        &["--ruff", &ruff, "--format", "json", "boundary.py"],
    );
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0]["rule"], "PYTHON_ANY_TYPE");
    assert_eq!(findings[0]["severity"], "review");
    assert_eq!(findings[0]["line"], 2);
    assert_eq!(findings[1]["rule"], "PYTHON_TYPE_IGNORE");
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn accepts_user_type_called_any() {
    let fixture = Fixture::new("accept-python-user-type-called-any");
    fixture.write(
        "boundary.py",
        "class Any: pass\ndef load(value: Any) -> Any:\n    return value\n",
    );
    let ruff = std::env::var("BORING_LINTER_TEST_RUFF").unwrap_or_else(|_| "ruff".into());
    let output = fixture.run(
        "check-python-types",
        &["--ruff", &ruff, "--format", "json", "boundary.py"],
    );
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
fn default_check_reports_only_real_type_suppression_comment_tokens() {
    let fixture = Fixture::new("default-check-reports-python-suppressions-with-string-controls");
    fixture.write(
        "example.py",
        r##"x = 1  # type: ignore[assignment]
y = 2  # pyright: ignore[reportAssignmentType]
example = "# type: ignore"
doc = """
# pyright: ignore
"""
escaped = "\" # type: ignore"
message = f"example {x} # pyright: ignore"
"##,
    );
    let result = fixture.run("check", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0]["line"], 1);
    assert_eq!(findings[1]["line"], 2);
    assert!(
        findings
            .iter()
            .all(|item| item["rule"] == "PYTHON_TYPE_IGNORE")
    );
}

#[test]
fn length_exemption_does_not_suppress_python_type_ignores() {
    let fixture = Fixture::new("keep-type-policy-active-with-length-exemption");
    fixture.write(
        "example.py",
        format!("# type: ignore\n{}", "# retained\n".repeat(501)),
    );
    let result = fixture.run(
        "check",
        &[
            "--exempt",
            "LENGTH",
            "--reason",
            "Generated table",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0]["severity"], "exempt");
    assert_eq!(findings[1]["rule"], "PYTHON_TYPE_IGNORE");
}
