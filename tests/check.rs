use std::fs;
use std::path::PathBuf;

mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

const NESTED: &str = "fn run() { if a { if b { if c {} } } }\n";

#[test]
fn config_order_and_output_formats() {
    let fixture = Fixture::new("formats");
    fs::create_dir(fixture.0.join("cfg")).unwrap();
    fixture.write("cfg/a.rs", NESTED);
    fixture.write("cfg/z.rs", NESTED);
    fixture.write("cfg/check.json", r#"{"files":["z.rs","a.rs","z.rs"]}"#);
    let args = ["--config", "cfg/check.json"];
    let human = fixture.run_nesting_check(&args);
    let json = fixture.run_nesting_check(&[&args[..], &["--format", "json"]].concat());
    assert_eq!(human.status.code(), Some(1));
    assert_eq!(json.status.code(), Some(1));
    let data: Vec<Value> = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(data.len(), 2);
    assert!(data[0]["path"].as_str().unwrap().ends_with("a.rs"));
    assert!(data[1]["path"].as_str().unwrap().ends_with("z.rs"));
    let human = String::from_utf8(human.stdout).unwrap();
    assert_eq!(human.lines().count(), data.len() + 3);
    assert!(human.lines().last().unwrap().ends_with("/issues/new"));
    for (line, item) in human.lines().zip(data) {
        let escaped_path = item["path"].as_str().unwrap().replace('\\', "\\\\");
        assert!(line.contains(&escaped_path));
        for field in ["severity", "rule", "cause", "remedy"] {
            assert!(line.contains(item[field].as_str().unwrap()));
        }
    }
}

#[test]
fn invalid_input_has_execution_exit_code() {
    let fixture = Fixture::new("errors");
    fixture.write("invalid.json", r#"{"files":[],"typo":true}"#);
    for args in [
        vec!["--config", "invalid.json"],
        vec!["sample.rs", "--exempt", "LENGTH"],
        vec!["sample.rs", "--reason", "Standalone"],
        vec!["sample.rs", "--exempt", "LENGTH", "--reason", "  "],
    ] {
        let output = fixture.run_nesting_check(&args);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn ci_merges_config_and_cli_inputs_in_stable_order() {
    let fixture = Fixture::new("ci-order");
    fs::create_dir(fixture.0.join("cfg")).unwrap();
    fixture.write("cfg/check.json", r#"{"files":["middle.rs","short.rs"]}"#);
    fixture.write("cfg/middle.rs", NESTED);
    fixture.write("cfg/short.rs", "fn simple() {}\n");
    fixture.write("a space.rs", NESTED);
    fixture.write("z.rs", NESTED);

    let args = [
        "z.rs",
        "--config",
        "cfg/check.json",
        "cfg/middle.rs",
        "a space.rs",
        "--format",
        "json",
    ];
    let first = fixture.run_nesting_check(&args);
    let second = fixture.run_nesting_check(&args);
    assert_eq!(first.status.code(), Some(1));
    assert_eq!(second.status.code(), Some(1));
    assert!(first.stderr.is_empty());
    assert_eq!(first.stdout, second.stdout);
    let data: Vec<Value> = serde_json::from_slice(&first.stdout).unwrap();
    let paths: Vec<PathBuf> = data
        .iter()
        .map(|item| PathBuf::from(item["path"].as_str().unwrap()))
        .collect();
    assert_eq!(
        paths,
        [
            PathBuf::from("a space.rs"),
            PathBuf::from("cfg").join("middle.rs"),
            PathBuf::from("z.rs")
        ]
    );
    for item in data {
        assert_eq!(item["severity"], "review");
        assert!(item["exemption_reason"].is_null());
    }
}

#[test]
fn ci_can_distinguish_clean_json_from_an_execution_failure() {
    let fixture = Fixture::new("ci-failure");
    fixture.write("clean.rs", "");
    fixture.write("a-review.rs", NESTED);
    fixture.write("z-invalid.rs", [0xff]);

    let clean = fixture.run_nesting_check(&["clean.rs", "--format", "json"]);
    assert_eq!(clean.status.code(), Some(0));
    assert!(clean.stderr.is_empty());
    assert_eq!(
        serde_json::from_slice::<Value>(&clean.stdout).unwrap(),
        serde_json::json!([])
    );

    let failed = fixture.run_nesting_check(&["a-review.rs", "z-invalid.rs", "--format", "json"]);
    assert_eq!(failed.status.code(), Some(2));
    assert!(
        failed.stdout.is_empty(),
        "an execution error must not publish partial JSON"
    );
    assert!(
        String::from_utf8(failed.stderr)
            .unwrap()
            .contains("z-invalid.rs")
    );
}

#[cfg(unix)]
#[test]
fn filename_with_newline_cannot_forge_a_human_diagnostic() {
    let fixture = Fixture::new("newline-path");
    let name = "real.rs\nforged.rs:1: review NESTING_DEPTH.rs";
    fixture.write(name, NESTED);

    let json = fixture.run_nesting_check(&[name, "--format", "json"]);
    assert_eq!(json.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(data[0]["path"], name);

    let human = fixture.run_nesting_check(&[name]);
    assert_eq!(human.status.code(), Some(1));
    let rendered = String::from_utf8(human.stdout).unwrap();
    assert_eq!(
        rendered.lines().count(),
        4,
        "ambiguous output: {rendered:?}"
    );
    assert!(rendered.contains("real.rs\\nforged.rs"));
}

#[test]
fn clean_human_output_ends_with_plain_feedback_links_without_changing_json() {
    let fixture = Fixture::new("feedback-footer");
    fixture.write("clean.rs", "// short\n");
    let human = fixture.run_nesting_check(&[]);
    assert_eq!(human.status.code(), Some(0));
    assert!(human.stderr.is_empty());
    assert!(!human.stdout.contains(&0x1b));
    let output = String::from_utf8(human.stdout).unwrap();
    assert_eq!(output.lines().count(), 3);
    assert!(output.contains("Repository: https://github.com/jcfangc/boring-linter"));
    assert!(
        output
            .trim_end()
            .ends_with("https://github.com/jcfangc/boring-linter/issues/new")
    );
    let json = fixture.run_nesting_check(&["--format", "json"]);
    assert_eq!(json.stdout, b"[]\n");
}

#[cfg(unix)]
#[test]
fn non_utf8_paths_fail_before_any_diagnostic_is_written() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let fixture = Fixture::new("non-utf8-path");
    let raw = OsStr::from_bytes(b"z\xff.rs");
    fixture.write("a.rs", NESTED);
    fs::write(fixture.0.join(raw), NESTED).unwrap();

    for format in ["human", "json"] {
        // Git discovery must preserve the raw name until the path check rejects it.
        let output = fixture.run_nesting_check(&["--format", format]);
        assert_eq!(output.status.code(), Some(2), "{format}");
        assert!(output.stdout.is_empty(), "{format}: {:?}", output.stdout);
        assert!(String::from_utf8_lossy(&output.stderr).contains("UTF-8"));
    }
}

#[test]
fn unsupported_source_encoding_is_not_miscounted() {
    let fixture = Fixture::new("encoding");
    let content = "// comment\r\n".repeat(300);
    fixture.write("utf8.rs", &content);
    let mut utf16_le = vec![0xff, 0xfe];
    utf16_le.extend(content.encode_utf16().flat_map(u16::to_le_bytes));
    fixture.write("utf16-le.rs", utf16_le);
    let mut utf16_be = vec![0xfe, 0xff];
    utf16_be.extend(content.encode_utf16().flat_map(u16::to_be_bytes));
    fixture.write("utf16-be.py", utf16_be);
    assert_eq!(
        fixture.run_nesting_check(&["utf8.rs"]).status.code(),
        Some(0)
    );

    for file in ["utf16-le.rs", "utf16-be.py"] {
        for format in ["human", "json"] {
            let result = fixture.run_nesting_check(&[file, "--format", format]);
            assert_eq!(result.status.code(), Some(2), "{file}, {format}");
            assert!(result.stdout.is_empty());
            assert!(String::from_utf8_lossy(&result.stderr).contains("UTF-8"));
        }
    }
}

#[test]
fn default_check_runs_applicable_rules_together_and_summarizes_in_order() {
    let fixture = Fixture::new("single-check-with-concurrent-rule-results");
    fixture.write(
        "sample.rs",
        "fn f() { let pair = (3, 9); let values = Vec::new(); }",
    );
    let json = fixture.run("check", &["--format", "json"]);
    assert_eq!(json.status.code(), Some(1), "{json:?}");
    let findings: Vec<Value> = serde_json::from_slice(&json.stdout).unwrap();
    for rule in [22, 24, 26] {
        assert!(
            findings
                .iter()
                .any(|finding| finding["rule_number"] == rule)
        );
    }
    assert!(!findings.iter().any(|finding| finding["rule_number"] == 6));

    let human = fixture.run("check", &[]);
    let output = String::from_utf8(human.stdout).unwrap();
    assert!(
        output
            .lines()
            .any(|line| line.starts_with("[22]") && line.ends_with("warning"))
    );
    assert!(
        output
            .lines()
            .any(|line| line.starts_with("[26]") && line.ends_with("warning"))
    );
    assert!(output.contains("Summary:"));
}
