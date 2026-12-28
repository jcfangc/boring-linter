use std::fs;
use std::path::PathBuf;

pub mod cli;

use cli::Fixture;
use serde_json::Value;

const A_REVIEW_RS: &str = "a-review.rs";
const A_SPACE_RS: &str = "a space.rs";
const CASE_CONFIG_ORDER_AND_OUTPUT_FORMATS: &str = "config-order-and-output-formats";
const CASE_ENCODING: &str = "encoding";
const CASE_LINK_FEEDBACK_AFTER_SUMMARY: &str = "link-feedback-after-summary";
const CASE_NEWLINE_PATH: &str = "newline-path";
const CASE_PRESERVE_CI_REPORT_ORDER: &str = "preserve-ci-report-order";
const CASE_REJECT_NON_UTF8_PATH: &str = "reject-non-utf8-path";
const CASE_REJECT_PARTIAL_CI_RESULTS: &str = "reject-partial-ci-results";
const CASE_REJECT_UNKNOWN_CONFIG_FIELD: &str = "reject-unknown-config-field";
const CASE_SINGLE_CHECK_WITH_CONCURRENT_RULE_RESULTS: &str =
    "single-check-with-concurrent-rule-results";
const CFG_CHECK_JSON: &str = "cfg/check.json";
const CFG_MIDDLE_RS: &str = "cfg/middle.rs";
const CLEAN_RS: &str = "clean.rs";
const ESCAPED_BACKSLASH: &str = "\\\\";
const FORGED_DIAGNOSTIC_PATH: &str = "real.rs\nforged.rs:1: review NESTING_DEPTH.rs";
const UTF16_BE_PY: &str = "utf16-be.py";
const UTF16_LE_RS: &str = "utf16-le.rs";
const UTF8_RS: &str = "utf8.rs";
const WINDOWS_COMMENT: &str = "// comment\r\n";
const Z_INVALID_RS: &str = "z-invalid.rs";
const Z_RS: &str = "z.rs";

const NESTED: &str = "fn run() { if a { if b { if c {} } } }\n";

#[test]
fn config_order_and_output_formats() {
    let fixture = Fixture::from_project(CASE_CONFIG_ORDER_AND_OUTPUT_FORMATS);
    let args = [cli::CONFIG_FLAG, CFG_CHECK_JSON];
    let human = fixture.run_nesting_check(&args);
    let json = fixture.run_nesting_check(&[&args[..], cli::JSON_OUTPUT].concat());
    assert_eq!(human.status.code(), Some(1));
    assert_eq!(json.status.code(), Some(1));
    let data: Vec<Value> = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(data.len(), 2);
    assert!(data[0]["path"].as_str().unwrap().ends_with("a.rs"));
    assert!(data[1]["path"].as_str().unwrap().ends_with("z.rs"));
    let human = String::from_utf8(human.stdout).unwrap();
    assert_eq!(human.lines().count(), data.len() + 3);
    assert!(human.lines().last().unwrap().ends_with("/issues/new"));
    const WINDOWS_SEPARATOR: char = '\\';
    let mut lines = human.lines();
    // Human diagnostics must preserve JSON order and escape each source path.
    for item in data {
        // Consume one diagnostic line per item and leave the footer untouched.
        let line = lines.next().unwrap();
        let escaped_path = item[cli::PATH_KEY]
            .as_str()
            .unwrap()
            .replace(WINDOWS_SEPARATOR, ESCAPED_BACKSLASH);
        assert!(line.contains(&escaped_path));
        // The text renderer must retain all four user-facing fields.
        for field in [
            cli::SEVERITY_KEY,
            cli::RULE_KEY,
            cli::CAUSE_KEY,
            cli::REMEDY_KEY,
        ] {
            // Check the value itself so a label alone cannot satisfy the contract.
            assert!(line.contains(item[field].as_str().unwrap()));
        }
    }
} // boring:reason[51] The line cursor must retain progress until the final JSON item has been compared.

#[test]
fn invalid_input_has_execution_exit_code() {
    let fixture = Fixture::from_project(CASE_REJECT_UNKNOWN_CONFIG_FIELD);
    const INVALID_ARGS: &[&[&str]] = &[
        &["--config", "invalid.json"],
        &["sample.rs", "--exempt", "LENGTH"],
        &["sample.rs", "--reason", "Standalone"],
        &["sample.rs", "--exempt", "LENGTH", "--reason", "  "],
    ];
    // Configuration and command-line errors share one failure contract.
    for args in INVALID_ARGS {
        // Reject malformed inputs before emitting any report.
        let output = fixture.run_nesting_check(args);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn ci_merges_config_and_cli_inputs_in_stable_order() {
    let fixture = Fixture::from_project(CASE_PRESERVE_CI_REPORT_ORDER);

    // Mix config-relative and CLI paths in deliberately unsorted order.
    let args = [
        Z_RS,
        cli::CONFIG_FLAG,
        CFG_CHECK_JSON,
        CFG_MIDDLE_RS,
        A_SPACE_RS,
        cli::FORMAT_FLAG,
        cli::JSON,
    ];
    let first = fixture.run_nesting_check(&args);
    let second = fixture.run_nesting_check(&args);
    assert_eq!(first.status.code(), Some(1));
    assert_eq!(second.status.code(), Some(1));
    assert!(first.stderr.is_empty());
    assert_eq!(first.stdout, second.stdout);
    let data: Vec<Value> = serde_json::from_slice(&first.stdout).unwrap();
    // boring:reason[24] Keep the three actual paths together so a failed ordering assertion displays the full diff.
    let paths: Vec<PathBuf> = data
        .iter()
        .map(|item| PathBuf::from(item[cli::PATH_KEY].as_str().unwrap()))
        .collect();
    assert_eq!(
        paths,
        [
            PathBuf::from("a space.rs"),
            PathBuf::from("cfg").join("middle.rs"),
            PathBuf::from("z.rs")
        ]
    );
    // No file in the merged selection has a recorded exemption.
    for item in data {
        // Both severity and reason must agree with the unreviewed state.
        assert_eq!(item["severity"], "review");
        assert!(item["exemption_reason"].is_null());
    }
}

#[test]
fn ci_can_distinguish_clean_json_from_an_execution_failure() {
    let fixture = Fixture::from_project(CASE_REJECT_PARTIAL_CI_RESULTS);
    fixture.create(Z_INVALID_RS, [cli::INVALID_UTF8]);

    // Selecting just the clean file must produce a valid empty JSON array.
    let clean = fixture.run_nesting_check(&[CLEAN_RS, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(clean.status.code(), Some(0));
    assert!(clean.stderr.is_empty());
    assert_eq!(
        serde_json::from_slice::<Value>(&clean.stdout).unwrap(),
        serde_json::json!([])
    );

    // A later decode failure must invalidate earlier findings in the same batch.
    let failed =
        fixture.run_nesting_check(&[A_REVIEW_RS, Z_INVALID_RS, cli::FORMAT_FLAG, cli::JSON]);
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
    let fixture = Fixture::empty(CASE_NEWLINE_PATH);
    let name = FORGED_DIAGNOSTIC_PATH;
    fixture.create(name, NESTED);

    // JSON must preserve the original filename for machine consumers.
    let json = fixture.run_nesting_check(&[name, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(json.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(data[0]["path"], name);

    // Escape embedded newlines to prevent an extra apparent terminal diagnostic.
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
    let fixture = Fixture::from_project(CASE_LINK_FEEDBACK_AFTER_SUMMARY);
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
    let json = fixture.run_nesting_check(cli::JSON_OUTPUT);
    assert_eq!(json.stdout, b"[]\n");
}

#[cfg(unix)]
#[test]
fn non_utf8_paths_fail_before_any_diagnostic_is_written() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    // Create the invalid name using raw Unix bytes outside the UTF-8 fixture API.
    let fixture = Fixture::from_project(CASE_REJECT_NON_UTF8_PATH);
    const INVALID_PATH: &[u8] = b"z\xff.rs";
    let raw = OsStr::from_bytes(INVALID_PATH);
    std::io::Write::write_all(
        &mut fs::File::create_new(fixture.path().join(raw)).unwrap(),
        NESTED.as_bytes(),
    )
    .unwrap();

    // Both renderers must fail before publishing partial results.
    for format in [cli::HUMAN, cli::JSON] {
        // Git discovery must preserve the raw name until the path check rejects it.
        let output = fixture.run_nesting_check(&[cli::FORMAT_FLAG, format]);
        assert_eq!(output.status.code(), Some(2), "{format}");
        assert!(output.stdout.is_empty(), "{format}: {:?}", output.stdout);
        assert!(String::from_utf8_lossy(&output.stderr).contains("UTF-8"));
    }
}

#[test]
fn unsupported_source_encoding_is_not_miscounted() {
    let fixture = Fixture::empty(CASE_ENCODING);
    let content = WINDOWS_COMMENT.repeat(cli::UTF16_COMMENT_REPETITIONS);
    fixture.create(UTF8_RS, &content);
    // Include the BOM in the same byte stream as the encoded fixture.
    const BOM: u16 = 0xfeff;
    let units = std::iter::once(BOM).chain(content.encode_utf16());
    fixture.create(
        UTF16_LE_RS,
        // boring:reason[24] The fixture writer takes a contiguous buffer for one fixed-size little-endian input.
        units.clone().flat_map(u16::to_le_bytes).collect::<Vec<_>>(),
    );
    fixture.create(
        UTF16_BE_PY,
        // boring:reason[24] Write the big-endian counterpart from the same units after releasing the little-endian buffer.
        units.flat_map(u16::to_be_bytes).collect::<Vec<_>>(),
    );
    assert_eq!(
        fixture.run_nesting_check(&["utf8.rs"]).status.code(),
        Some(0)
    );

    // Check both byte orders across the two language readers.
    for file in [UTF16_LE_RS, UTF16_BE_PY] {
        // Encoding failures must have identical exit semantics in both formats.
        for format in [cli::HUMAN, cli::JSON] {
            // A decoding error belongs on stderr regardless of report format.
            let result = fixture.run_nesting_check(&[file, cli::FORMAT_FLAG, format]);
            assert_eq!(result.status.code(), Some(2), "{file}, {format}");
            assert!(result.stdout.is_empty());
            assert!(String::from_utf8_lossy(&result.stderr).contains("UTF-8"));
        }
    }
}

#[test]
fn default_check_runs_applicable_rules_together_and_summarizes_in_order() {
    let fixture = Fixture::from_project(CASE_SINGLE_CHECK_WITH_CONCURRENT_RULE_RESULTS);
    let json = fixture.run(cli::CHECK, cli::JSON_OUTPUT);
    assert_eq!(json.status.code(), Some(1), "{json:?}");
    let findings: Vec<Value> = serde_json::from_slice(&json.stdout).unwrap();
    const SOURCE_RULES: [u64; 3] = [22, 24, 26];
    // Verify each selected source rule independently.
    for rule in SOURCE_RULES {
        // Each rule must contribute a finding even when another rule has already warned.
        assert!(
            findings
                .iter()
                .any(|finding| finding["rule_number"] == rule)
        );
    }
    assert!(!findings.iter().any(|finding| finding["rule_number"] == 6));

    // The text summary must include both passing and warning rules.
    let human = fixture.run(cli::CHECK, &[]);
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
