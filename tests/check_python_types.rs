mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;

#[test]
fn reports_type_suppression_comments_in_python_source() {
    let fixture = Fixture::new("python-type-ignores");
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
    let fixture = Fixture::new("python-type-lex-failure");
    fixture.write("a.py", "# type: ignore\n");
    fixture.write("z.py", "x = \"unterminated\n");
    let output = fixture.run("check-python-types", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("z.py"));
}
