mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn checks_nested_block_candidates_and_ignores_comments_in_literals() {
    let fixture = Fixture::new("intent-boundaries");
    fixture.write(
        "example.rs",
        concat!(
            "\u{feff}fn work(flag: bool) -> i32 {\r\n",
            "    // 准备输入并计算结果。\r\n",
            "    let marker = r\"// misleading comment\";\r\n",
            "    if flag {\r\n",
            "        return 1;\r\n",
            "    }\r\n",
            "    let n = marker.len(); // 描述上一条语句\r\n",
            "\r\n",
            "    return n as i32;\r\n",
            "}\r\n",
        ),
    );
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
    let fixture = Fixture::new("intent-covered");
    fixture.write(
        "script.rs",
        concat!(
            "#!/usr/bin/env rust-script\n",
            "fn main() {\n",
            "    /* Explain state setup. */\n",
            "    let a = 1;\n\n",
            "    // Compute capacity from the normalized input.\n",
            "    let b = a + 2;\n",
            "    loop {\n",
            "        // Stop after the first result is ready.\n",
            "        break;\n",
            "    }\n",
            "}\n",
        ),
    );
    let result = fixture.run("check-intent-comments", &["script.rs", "--format", "json"]);
    assert_eq!(result.status.code(), Some(0), "{:?}", result.stderr);
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn invalid_rust_produces_an_execution_error_without_partial_results() {
    let fixture = Fixture::new("intent-syntax-error");
    fixture.write("a.rs", "fn documented_later() { prepare(); }");
    fixture.write("z.rs", "fn broken(");
    let result = fixture.run("check-intent-comments", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("z.rs"));
}

#[test]
fn reports_indentation_changes_but_ignores_blank_lines_inside_literals() {
    let fixture = Fixture::new("intent-layout");
    fixture.write(
        "layout.rs",
        concat!(
            "fn f() {\n",
            "    // Prepare the text for output.\n",
            "    let text = r\"{\n\n}\";\n",
            "    show(text);\n",
            "        finish();\n",
            "}\n",
        ),
    );
    let result = fixture.run("check-intent-comments", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1));
    let diagnostics: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0]["line"], 7);
}

#[test]
fn users_can_select_any_combination_of_boundary_signals() {
    let fixture = Fixture::new("intent-signal-options");
    fixture.write(
        "options.rs",
        "fn f() {\n    prepare();\n\n    calculate();\n        finish();\n}\n",
    );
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
    let fixture = Fixture::new("intent-depth");
    fixture.write(
        "depth.rs",
        concat!(
            "fn f() {\n",
            "    if enabled() {\n",
            "        prepare();\n",
            "        loop {\n",
            "            break;\n",
            "        }\n",
            "    }\n",
            "    finish();\n",
            "      finalize();\n",
            "}\n",
        ),
    );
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
    let fixture = Fixture::new("intent-declarations");
    fixture.write(
        "declarations.rs",
        concat!(
            "const OUTSIDE: i32 = 1;\n",
            "fn f() {\n",
            "    print(\"let const static\");\n",
            "    let data = 1;\n",
            "    // Explain why the maximum is fixed.\n",
            "    const MAX: i32 = 3;\n",
            "    static DEFAULT: i32 = 2;\n",
            "}\n",
        ),
    );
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
    let fixture = Fixture::new("intent-rust-types");
    fixture.write(
        "types.rs",
        concat!(
            "//! The module comment applies to the module.\n",
            "struct Record;\n",
            "\n",
            "/// Represents a committed or pending transaction.\n",
            "enum State { Pending, Committed }\n",
            "\n",
            "mod nested {\n",
            "    pub trait Load {}\n",
            "}\n",
            "\n",
            "fn local() {\n",
            "    let _ordinary = 1;\n",
            "    struct Local;\n",
            "}\n",
            "/// Public API needed for adapters.\n",
            "pub struct PublicApi;\n",
        ),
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
    assert_eq!(lines, [2, 8, 13]);
}

#[test]
fn python_class_keywords_accept_comments_and_docstrings() {
    let fixture = Fixture::new("intent-python-keywords");
    fixture.write(
        "types.py",
        concat!(
            "# coding: utf-8\r\n",
            "class Record:\r\n",
            "    pass\r\n\r\n",
            "class State(Enum):\r\n",
            "    \"\"\"Describe which transaction states can be stored.\"\"\"\r\n\r\n",
            "# Explain why this abstract interface exists.\r\n",
            "@runtime_checkable\r\n",
            "class Handler(Protocol):\r\n",
            "    pass\r\n\r\n",
            "struct = \"class inside a string\"\r\n",
            "def helper():\r\n",
            "    pass\r\n",
            "classé = 123\r\n",
        ),
    );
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
    let fixture = Fixture::new("intent-python-layout");
    fixture.write(
        "layout.py",
        concat!(
            "def run():\n",
            "    if ready:\n",
            "        # Explain the format for the first request.\n",
            "        text = \"\"\"begin\n\nend\"\"\"\n",
            "        send(text)\n\n",
            "        finish()\n",
            "    else:\n",
            "        recover()\n",
        ),
    );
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
    let fixture = Fixture::new("intent-language-keywords");
    fixture.write("example.rs", "struct Data;\nfn f() {\n    return;\n}\n");
    fixture.write(
        "example.py",
        "class Data:\n    def f(self):\n        return\n",
    );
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
    let fixture = Fixture::new("intent-python-docstring-scope");
    fixture.write(
        "example.py",
        concat!(
            "def regular():\n",
            "    \"Explain the public behavior.\"\n",
            "    if ready:\n",
            "        \"A string in this suite is an expression.\"\n",
            "        run()\n",
            "async def asynchronous():\n",
            "    \"Explain the asynchronous behavior.\"\n",
            "def needs_docs():\n",
            "    pass\n",
        ),
    );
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
    let fixture = Fixture::new("intent-python-soft-keyword-syntax");
    fixture.write(
        "example.py",
        concat!(
            "match = handler\n",
            "type = handler\n",
            "type Payload = str\n",
            "match captured:\n",
            "    case _:\n",
            "        pass\n",
        ),
    );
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
    let fixture = Fixture::new("intent-rust-trailing-block-comment");
    fixture.write(
        "example.rs",
        concat!(
            "fn run() {\n",
            "    prepare(); /* comment on prepare\n",
            "    // Still inside the trailing comment. /* nested */\n",
            "    */\n\n",
            "    persist();\n",
            "    cleanup(); /* comment on cleanup\n",
            "    */\n\n",
            "    // Retry only once to maintain the ordering guarantee.\n",
            "    retry();\n",
            "    next(); /* An empty line inside this comment is not a boundary.\n\n",
            "    */\n",
            "    finish();\n",
            "}\n",
        ),
    );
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
    let fixture = Fixture::new("intent-rust-inner-attribute-comment");
    fixture.write("example.rs", "fn f() {\n    #![allow(unused)]\n    // Keep the original copy for comparisons.\n    let data = 1;\n}\n");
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
    let fixture = Fixture::new("intent-python-directive-comment");
    fixture.write("example.py", "#!/usr/bin/env python3\n# coding: utf-8\nclass First:\n    pass\n\n# NOQA: F401   \nclass Second:\n    pass\n\n# Preserve coding: UTF-8 for compatibility with archived inputs.\nclass Third:\n    pass\n\n# type: ignore   \nclass Fourth:\n    pass\n");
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
    let fixture = Fixture::new("require-intent-text-beyond-bare-placeholder");
    fixture.write(
        "sample.rs",
        "// TODO:\nstruct First;\n/// FIXME / TBD\nstruct Second;\n/* TODO: Preserve the initial inputs for retries. */\nstruct Kept;\n",
    );
    fixture.write(
        "sample.py",
        "# TBD\nclass First: pass\nclass Second:\n    \"\"\"XXX TODO\"\"\"\nclass Kept:\n    \"\"\"Freeze the input before retrying.\"\"\"\n",
    );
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
