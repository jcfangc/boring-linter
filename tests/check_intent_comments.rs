mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn checks_nested_block_candidates_and_ignores_comments_in_literals() {
    let fixture = Fixture::from_project("intent-boundaries");
    fixture.use_crlf("example.rs");
    fixture.write("ignored.txt", [0xff]);

    let result = fixture.run("check-intent-comments", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let data: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(data.len(), 2);
    for (finding, line) in data.iter().zip([5, 9]) {
        assert_eq!(finding["rule"], "RUST_INTENT_COMMENT");
        assert_eq!(finding["line"], line);
        assert_eq!(finding["path"], "example.rs");
        assert_eq!(finding["severity"], "review");
    }
}

#[test]
fn accepts_intent_comments_at_brace_and_blank_line_boundaries() {
    let fixture = Fixture::from_project("intent-covered");
    let result = fixture.run("check-intent-comments", &["script.rs", "--format", "json"]);
    assert_eq!(result.status.code(), Some(0), "{:?}", result.stderr);
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn invalid_rust_produces_an_execution_error_without_partial_results() {
    let fixture = Fixture::from_project("intent-syntax-error");
    fixture.write("z.rs", "fn broken(");
    let result = fixture.run("check-intent-comments", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("z.rs"));
}

#[test]
fn reports_indentation_changes_but_ignores_blank_lines_inside_literals() {
    let fixture = Fixture::from_project("intent-layout");
    let result = fixture.run("check-intent-comments", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1));
    let diagnostics: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0]["line"], 7);
}

#[test]
fn users_can_select_any_combination_of_boundary_signals() {
    let fixture = Fixture::from_project("intent-signal-options");
    for (signals, expected) in [
        ("brace", &[2][..]),
        ("blank-line", &[4][..]),
        ("indentation", &[5][..]),
        ("blank-line,brace", &[2, 4][..]),
    ] {
        let result = fixture.run(
            "check-intent-comments",
            &[
                "--boundary",
                signals,
                "--brace-depth",
                "1",
                "--format",
                "json",
            ],
        );
        assert_eq!(result.status.code(), Some(1));
        let diagnostics: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        let lines: Vec<u64> = diagnostics
            .iter()
            .map(|item| item["line"].as_u64().unwrap())
            .collect();
        assert_eq!(lines, expected);
    }
}

#[test]
fn brace_and_indentation_thresholds_can_be_set_independently() {
    let fixture = Fixture::from_project("intent-depth");
    for (signal, option, value, expected) in [
        ("brace", "--brace-depth", "3", &[5][..]),
        ("brace", "--brace-depth", "2", &[3, 5][..]),
        ("indentation", "--indent-width", "2", &[9][..]),
        ("indentation", "--indent-width", "4", &[][..]),
    ] {
        let result = fixture.run(
            "check-intent-comments",
            &["--boundary", signal, option, value, "--format", "json"],
        );
        assert_eq!(
            result.status.code(),
            Some(i32::from(!expected.is_empty())),
            "{signal} {value}"
        );
        let diagnostics: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        let lines: Vec<u64> = diagnostics
            .iter()
            .map(|item| item["line"].as_u64().unwrap())
            .collect();
        assert_eq!(lines, expected);
    }
    for option in ["--brace-depth", "--indent-depth", "--indent-width"] {
        let result = fixture.run("check-intent-comments", &[option, "0", "--format", "json"]);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
    }
}

#[test]
fn custom_keywords_replace_the_defaults_and_match_real_declarations() {
    let fixture = Fixture::from_project("intent-declarations");
    let result = fixture.run(
        "check-intent-comments",
        &[
            "--boundary",
            "keyword",
            "--rust-comment-keyword",
            "const,static",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(1));
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let lines: Vec<u64> = findings
        .iter()
        .map(|item| item["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [1, 7]);
    let default = fixture.run("check-intent-comments", &["--format", "json"]);
    assert_eq!(default.status.code(), Some(0));
}

#[test]
fn rust_type_declarations_accept_their_own_documentation() {
    let fixture = Fixture::from_project("intent-rust-types");
    let result = fixture.run(
        "check-intent-comments",
        &["--boundary", "keyword", "--format", "json"],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let lines: Vec<u64> = findings
        .iter()
        .map(|item| item["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [2, 8, 13]);
}

#[test]
fn python_class_keywords_accept_comments_and_docstrings() {
    let fixture = Fixture::from_project("intent-python-keywords");
    fixture.use_crlf("types.py");
    for (keywords, expected) in [(None, 2), (Some("def,struct"), 14)] {
        let mut args = vec!["--boundary", "keyword", "--format", "json"];
        if let Some(keywords) = keywords {
            args.extend(["--python-comment-keyword", keywords]);
        }
        let result = fixture.run("check-intent-comments", &args);
        assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
        let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0]["rule"], "PYTHON_INTENT_COMMENT");
        assert_eq!(findings[0]["line"], expected);
    }
}

#[test]
fn python_layout_hints_use_suites_and_actual_statement_gaps() {
    let fixture = Fixture::from_project("intent-python-layout");
    let result = fixture.run("check-intent-comments", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let lines: Vec<u64> = findings
        .iter()
        .map(|item| item["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [9, 11]);
    let braces = fixture.run(
        "check-intent-comments",
        &["--boundary", "brace", "--format", "json"],
    );
    assert_eq!(braces.status.code(), Some(0));
}

#[test]
fn overriding_rust_keywords_leaves_python_defaults_in_effect() {
    let fixture = Fixture::from_project("intent-language-keywords");
    let result = fixture.run(
        "check-intent-comments",
        &[
            "--boundary",
            "keyword",
            "--rust-comment-keyword",
            "return",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(1));
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let positions: Vec<_> = findings
        .iter()
        .map(|item| {
            (
                item["path"].as_str().unwrap(),
                item["line"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(positions, [("example.py", 1), ("example.rs", 3)]);
}

#[test]
fn python_only_credits_docstrings_in_documentable_scopes() {
    let fixture = Fixture::from_project("intent-python-docstring-scope");
    let result = fixture.run(
        "check-intent-comments",
        &["--python-comment-keyword", "def,async", "--format", "json"],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let lines: Vec<u64> = findings
        .iter()
        .map(|item| item["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [4, 8]);
}

#[test]
fn python_configured_soft_keywords_need_their_statement_syntax() {
    let fixture = Fixture::from_project("intent-python-soft-keyword-syntax");
    let result = fixture.run(
        "check-intent-comments",
        &[
            "--boundary",
            "keyword",
            "--python-comment-keyword",
            "match,type",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let lines: Vec<u64> = findings
        .iter()
        .map(|item| item["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [3, 4]);
}

#[test]
fn rust_trailing_block_comment_does_not_claim_the_next_statement() {
    let fixture = Fixture::from_project("intent-rust-trailing-block-comment");
    let result = fixture.run(
        "check-intent-comments",
        &["--boundary", "blank-line", "--format", "json"],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0]["line"], 6);
}

#[test]
fn rust_function_inner_attribute_preserves_comment_on_first_statement() {
    let fixture = Fixture::from_project("intent-rust-inner-attribute-comment");
    let result = fixture.run(
        "check-intent-comments",
        &[
            "--boundary",
            "brace",
            "--brace-depth",
            "1",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(0), "{:?}", result.stderr);
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn python_tool_directives_are_not_intent_comments() {
    let fixture = Fixture::from_project("intent-python-directive-comment");
    let source = fixture.read("example.py");
    fixture.write(
        "example.py",
        source
            .replace("F401\n", "F401   \n")
            .replace("ignore\n", "ignore   \n"),
    );
    let result = fixture.run(
        "check-intent-comments",
        &["--boundary", "keyword", "--format", "json"],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let lines: Vec<u64> = findings
        .iter()
        .map(|item| item["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [3, 7, 15]);
}

#[test]
fn bare_placeholder_comments_and_docs_do_not_satisfy_declaration_boundaries() {
    let fixture = Fixture::from_project("require-intent-text-beyond-bare-placeholder");
    let output = fixture.run(
        "check-intent-comments",
        &["--boundary", "keyword", "--format", "json"],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let locations: Vec<_> = findings
        .iter()
        .map(|finding| {
            (
                finding["path"].as_str().unwrap(),
                finding["line"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        locations,
        [
            ("sample.py", 2),
            ("sample.py", 3),
            ("sample.rs", 2),
            ("sample.rs", 3)
        ]
    );
}
