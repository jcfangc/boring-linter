use std::fs;
use std::path::PathBuf;

mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;

#[test]
fn boundaries_and_unterminated_line() {
    let fixture = Fixture::new("boundaries");
    fixture.write("sample.rs", "x\n".repeat(400));
    assert_eq!(fixture.run("check", &["sample.rs"]).status.code(), Some(0));

    for (lines, threshold) in [(401, 400), (500, 400), (501, 500)] {
        fixture.write("sample.rs", format!("{}x", "x\r\n".repeat(lines - 1)));
        let output = fixture.run("check", &["sample.rs", "--format", "json"]);
        assert_eq!(output.status.code(), Some(1));
        let data: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(data[0]["rule"], "LENGTH");
        assert_eq!(data[0]["line"], 1);
        assert_eq!(
            data[0]["cause"],
            format!("{lines} lines exceed the {threshold}-line threshold.")
        );
    }
}

#[test]
fn config_order_formats_and_visible_exemptions() {
    let fixture = Fixture::new("formats");
    fs::create_dir(fixture.0.join("cfg")).unwrap();
    fixture.write("cfg/a.rs", "\n".repeat(401));
    fixture.write("cfg/z.rs", "\n".repeat(501));
    fixture.write("cfg/check.json", r#"{"files":["z.rs","a.rs","z.rs"]}"#);
    let args = [
        "--config",
        "cfg/check.json",
        "--exempt",
        "LENGTH",
        "--reason",
        "Generated table",
    ];
    let human = fixture.run("check", &args);
    let json = fixture.run("check", &[&args[..], &["--format", "json"]].concat());
    assert_eq!(human.status.code(), Some(0));
    assert_eq!(json.status.code(), Some(0));
    let data: Vec<Value> = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(data.len(), 2);
    assert!(data[0]["path"].as_str().unwrap().ends_with("a.rs"));
    assert!(data[1]["path"].as_str().unwrap().ends_with("z.rs"));
    let human = String::from_utf8(human.stdout).unwrap();
    assert_eq!(human.lines().count(), data.len() + 1);
    assert!(human.lines().last().unwrap().ends_with("/issues/new"));
    for (line, item) in human.lines().zip(data) {
        let escaped_path = item["path"].as_str().unwrap().replace('\\', "\\\\");
        assert!(line.contains(&escaped_path));
        for field in ["severity", "rule", "cause", "remedy", "exemption_reason"] {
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
        let output = fixture.run("check", &args);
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
    fixture.write("cfg/middle.rs", "x\n".repeat(500));
    fixture.write("cfg/short.rs", "x\n".repeat(400));
    fixture.write("a space.rs", "x\n".repeat(401));
    fixture.write("z.rs", "x\n".repeat(501));

    let args = [
        "z.rs",
        "--config",
        "cfg/check.json",
        "cfg/middle.rs",
        "a space.rs",
        "--format",
        "json",
    ];
    let first = fixture.run("check", &args);
    let second = fixture.run("check", &args);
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
    fixture.write("a-review.rs", "x\n".repeat(501));
    fixture.write("z-invalid.rs", [0xff]);

    let clean = fixture.run("check", &["clean.rs", "--format", "json"]);
    assert_eq!(clean.status.code(), Some(0));
    assert!(clean.stderr.is_empty());
    assert_eq!(
        serde_json::from_slice::<Value>(&clean.stdout).unwrap(),
        serde_json::json!([])
    );

    let failed = fixture.run(
        "check",
        &["a-review.rs", "z-invalid.rs", "--format", "json"],
    );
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

#[test]
fn exemption_does_not_create_a_finding_for_a_clean_file() {
    let fixture = Fixture::new("exempt-clean");
    fixture.write("clean.rs", "x\n".repeat(400));
    let output = fixture.run(
        "check",
        &[
            "clean.rs",
            "--exempt",
            "LENGTH",
            "--reason",
            "Generated",
            "--format",
            "json",
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).unwrap(),
        serde_json::json!([])
    );
}

#[test]
fn valid_python_with_bare_cr_newlines_cannot_bypass_length_check() {
    let fixture = Fixture::new("bare-cr");
    fixture.write("legacy.py", vec!["pass"; 501].join("\r"));
    let output = fixture.run("check", &["legacy.py", "--format", "json"]);
    let data: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "stdout: {data}");
    assert_eq!(data[0]["cause"], "501 lines exceed the 500-line threshold.");
}

#[cfg(unix)]
#[test]
fn filename_with_newline_cannot_forge_a_human_diagnostic() {
    let fixture = Fixture::new("newline-path");
    let name = "real.rs\nforged.rs:1: review LENGTH.rs";
    fixture.write(name, "x\n".repeat(501));

    let json = fixture.run("check", &[name, "--format", "json"]);
    assert_eq!(json.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(data[0]["path"], name);

    let human = fixture.run("check", &[name]);
    assert_eq!(human.status.code(), Some(1));
    let rendered = String::from_utf8(human.stdout).unwrap();
    assert_eq!(
        rendered.lines().count(),
        2,
        "ambiguous output: {rendered:?}"
    );
    assert!(rendered.contains("real.rs\\nforged.rs"));
}

#[test]
fn clean_human_output_ends_with_plain_feedback_links_without_changing_json() {
    let fixture = Fixture::new("feedback-footer");
    fixture.write("clean.rs", "// short\n");
    let human = fixture.run("check", &[]);
    assert_eq!(human.status.code(), Some(0));
    assert!(human.stderr.is_empty());
    assert!(!human.stdout.contains(&0x1b));
    let output = String::from_utf8(human.stdout).unwrap();
    assert_eq!(output.lines().count(), 1);
    assert!(output.contains("Repository: https://github.com/jcfangc/boring-linter"));
    assert!(
        output
            .trim_end()
            .ends_with("https://github.com/jcfangc/boring-linter/issues/new")
    );
    let json = fixture.run("check", &["--format", "json"]);
    assert_eq!(json.stdout, b"[]\n");
}

#[test]
fn equivalent_line_endings_have_the_same_result() {
    let fixture = Fixture::new("line-endings");
    for newline in ["\n", "\r\n", "\r"] {
        for (line_count, expected) in [(400, 0), (401, 1), (501, 1)] {
            let row = " ".repeat(8190) + "1" + newline;
            fixture.write("sample.py", row.repeat(line_count));
            let result = fixture.run("check", &["sample.py", "--format", "json"]);
            assert_eq!(result.status.code(), Some(expected), "{newline:?}");
            if expected == 1 {
                let data: Value = serde_json::from_slice(&result.stdout).unwrap();
                assert!(
                    data[0]["cause"]
                        .as_str()
                        .unwrap()
                        .starts_with(&format!("{line_count} lines "))
                );
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn non_utf8_paths_fail_before_any_diagnostic_is_written() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let fixture = Fixture::new("non-utf8-path");
    let raw = OsStr::from_bytes(b"z\xff.rs");
    let sample = "x\n".repeat(501);
    fixture.write("a.rs", &sample);
    fs::write(fixture.0.join(raw), &sample).unwrap();

    for format in ["human", "json"] {
        // The file is discovered through Git. OCI runtime argv is UTF-8;
        // the mounted worktree must still preserve and reject the raw name.
        let output = fixture.run("check", &["--format", format]);
        assert_eq!(output.status.code(), Some(2), "{format}");
        assert!(output.stdout.is_empty(), "{format}: {:?}", output.stdout);
        assert!(String::from_utf8_lossy(&output.stderr).contains("UTF-8"));
    }
}

#[test]
fn unsupported_source_encoding_is_not_miscounted() {
    let fixture = Fixture::new("encoding");
    let content = "# comment\r\n".repeat(300);
    fixture.write("utf8.rs", &content);
    let mut utf16_le = vec![0xff, 0xfe];
    utf16_le.extend(content.encode_utf16().flat_map(u16::to_le_bytes));
    fixture.write("utf16-le.rs", utf16_le);
    let mut utf16_be = vec![0xfe, 0xff];
    utf16_be.extend(content.encode_utf16().flat_map(u16::to_be_bytes));
    fixture.write("utf16-be.py", utf16_be);
    assert_eq!(fixture.run("check", &["utf8.rs"]).status.code(), Some(0));

    for file in ["utf16-le.rs", "utf16-be.py"] {
        for format in ["human", "json"] {
            let result = fixture.run("check", &[file, "--format", format]);
            assert_eq!(result.status.code(), Some(2), "{file}, {format}");
            assert!(result.stdout.is_empty());
            assert!(String::from_utf8_lossy(&result.stderr).contains("UTF-8"));
        }
    }
}

#[test]
fn utf8_bom_does_not_change_the_line_threshold() {
    let fixture = Fixture::new("utf8-bom");
    for (line_count, expected) in [(400, 0), (401, 1), (501, 1)] {
        let source = "# 注释\r\n".repeat(line_count);
        fixture.write("plain.rs", &source);
        fixture.write("bom.rs", format!("\u{feff}{source}"));
        let outputs = ["plain.rs", "bom.rs"].map(|file| {
            let result = fixture.run("check", &[file, "--format", "json"]);
            assert_eq!(result.status.code(), Some(expected));
            assert!(result.stderr.is_empty());
            let parsed: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
            parsed
                .into_iter()
                .map(|item| item["cause"].clone())
                .collect::<Vec<_>>()
        });
        assert_eq!(outputs[0], outputs[1]);
    }
}

#[test]
fn utf8_validation_survives_a_multibyte_character_split_across_reads() {
    let fixture = Fixture::new("utf8-boundary");
    let prefix = " ".repeat(8191);
    fixture.write("valid.rs", format!("{prefix}界\n{}", "x\n".repeat(400)));
    let result = fixture.run("check", &["valid.rs", "--format", "json"]);
    assert_eq!(result.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(data[0]["cause"], "401 lines exceed the 400-line threshold.");

    let mut truncated = vec![b' '; 10000];
    truncated.push(0xe7);
    fixture.write("truncated.rs", truncated);
    let result = fixture.run("check", &["valid.rs", "truncated.rs", "--format", "json"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("byte offset 10000"));
}

#[test]
fn exemption_requires_visible_reason_text() {
    let fixture = Fixture::new("reason-text");
    fixture.write("generated.rs", "x\n".repeat(501));

    for reason in ["\u{200b}", "\u{2800}", "\u{3164}", " — "] {
        let result = fixture.run(
            "check",
            &["generated.rs", "--exempt", "LENGTH", "--reason", reason],
        );
        assert_eq!(result.status.code(), Some(2), "{reason:?}");
        assert!(result.stdout.is_empty());
    }

    let reason = "生成表按业务域保持完整";
    let result = fixture.run(
        "check",
        &[
            "generated.rs",
            "--format",
            "json",
            "--exempt",
            "LENGTH",
            "--reason",
            reason,
        ],
    );
    assert_eq!(result.status.code(), Some(0));
    let data: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(data[0]["exemption_reason"], reason);
}
