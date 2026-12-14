mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn rust_checks_calls_conditions_patterns_and_numbers_outside_named_definitions() {
    let fixture = Fixture::new("rust-literals-across-source-constructs");
    fixture.write(
        "rules.rs",
        r#"#![allow(dead_code)]
/// Example: "ready" and 42.
const LIMIT: i32 = 42;
static LABEL: &str = "ready";
enum Priority { High = 8 }
struct Job;
impl Job { const CODE: i32 = 11; }
fn handle(label: &str, count: i32) {
    if label == "ready" { retry(count); }
    while count < -12 { break; }
    match label { "hold" if count > 9 => retry(count), _ => {} };
    retry(0xff);
    send(r"raw", b"binary", 'x');
    some_macro!("unparsed", 903);
    retry(LIMIT);
}
"#,
    );
    let output = fixture.run("check-literals", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|item| {
            assert_eq!(item["rule_number"], 22);
            assert_eq!(item["severity"], "review");
            item["line"].as_u64().unwrap()
        })
        .collect();
    assert_eq!(lines, [9, 10, 11, 11, 12, 13, 13, 13]);
}

#[test]
fn python_checks_nested_expressions_without_counting_named_values_or_docstrings() {
    let fixture = Fixture::new("python-literals-across-source-constructs");
    fixture.write(
        "rules.py",
        r#"'''Module documentation: 12 and "words".'''
from enum import Enum as BaseEnum
LIMIT = 12
READY: str = "ready"
class State(BaseEnum):
    enabled = 'enabled'
    disabled = "disabled"
def handle(value: "State", limit=8):
    """Function documentation."""
    if value == 'enabled':
        retry(limit=10)
    while limit < -12:
        break
    match value:
        case "hold" if limit > 5:
            return {"status": "pending"}
    return [item for item in range(70) if item != 20]
"#,
    );
    let output = fixture.run("check-literals", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|item| {
            assert_eq!(item["rule_number"], 23);
            assert_eq!(item["severity"], "review");
            item["line"].as_u64().unwrap()
        })
        .collect();
    assert_eq!(lines, [8, 10, 11, 12, 15, 15, 16, 16, 17, 17]);
}

#[test]
fn selected_files_and_numeric_rule_exemptions_keep_languages_independent() {
    let fixture = Fixture::new("literal-rules-select-files-and-match-language-exemptions");
    fixture.write("keep.rs", "fn check() { f(42); }");
    fixture.write("keep.py", "f('status')\n");
    fixture.write("unselected.rs", "not valid Rust");
    let exemption = fixture.run(
        "exempt",
        &[
            "22",
            "--file",
            "keep.rs",
            "--reason",
            "Protocol-defined value",
        ],
    );
    assert!(exemption.status.success(), "{exemption:?}");
    let output = fixture.run(
        "check-literals",
        &["keep.rs", "keep.py", "--format", "json"],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0]["rule_number"], 23);
    assert_eq!(findings[0]["severity"], "review");
    assert_eq!(findings[1]["rule_number"], 22);
    assert_eq!(findings[1]["severity"], "exempt");
    let rescanned = fixture.run("check-literals", &["--format", "json"]);
    assert_eq!(rescanned.status.code(), Some(2), "{rescanned:?}");
    assert!(rescanned.stdout.is_empty());
}

#[test]
fn python_recognizes_enum_and_final_imports_without_trusting_shadowed_names() {
    let fixture = Fixture::new("python-enum-aliases-final-declarations-and-shadowed-imports");
    fixture.write(
        "bindings.py",
        r#"import enum as en
from typing import Final
timeout: Final[int] = 23
class Status(en.Enum):
    ready = "ready"
def choose():
    from enum import Enum
    class Mode(Enum):
        pending = "pending"
def other(Enum):
    class Plain(Enum):
        wait = 11
en = Ordinary
class Conf(en.Enum):
    timeout = 35
class AlsoPlain(Enum):
    timeout = 56
"#,
    );
    let result = fixture.run("check-literals", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|item| item["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [12, 15, 17]);
}

#[test]
fn python_resolves_comprehension_and_method_names_in_the_correct_scope() {
    let fixture = Fixture::new("python-comprehension-and-method-binding-boundaries");
    fixture.write(
        "scopes.py",
        r#"import enum
from typing import Final
names = [enum for enum in members]
class Color(enum.Enum):
    red = 'red'
class Outer:
    Final = object()
    def method(self):
        retries: Final = 23
        return f(38)
"#,
    );
    let result = fixture.run("check-literals", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["line"], 10);
}
