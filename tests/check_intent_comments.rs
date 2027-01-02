// boring:reason[110] The position matrix shares one oracle for Rust and Python comment attachment. Keep corresponding counterexamples together.
pub mod cli;

use cli::Fixture;
use serde_json::Value;

const BARE_IGNORE: &str = "ignore\n";
const BARE_LINT_CODE: &str = "F401\n";
const BLANK_LINE: &str = "blank-line";
const BLANK_LINE_BRACE: &str = "blank-line,brace";
const BRACE: &str = "brace";
const CASE_INTENT_BOUNDARIES: &str = "intent-boundaries";
const CASE_INTENT_COVERED: &str = "intent-covered";
const CASE_INTENT_DECLARATIONS: &str = "intent-declarations";
const CASE_INTENT_DEPTH: &str = "intent-depth";
const CASE_INTENT_LANGUAGE_KEYWORDS: &str = "intent-language-keywords";
const CASE_INTENT_LAYOUT: &str = "intent-layout";
const CASE_INTENT_PYTHON_DIRECTIVE_COMMENT: &str = "intent-python-directive-comment";
const CASE_INTENT_PYTHON_DOCSTRING_SCOPE: &str = "intent-python-docstring-scope";
const CASE_INTENT_PYTHON_KEYWORDS: &str = "intent-python-keywords";
const CASE_INTENT_PYTHON_LAYOUT: &str = "intent-python-layout";
const CASE_INTENT_PYTHON_SOFT_KEYWORD_SYNTAX: &str = "intent-python-soft-keyword-syntax";
const CASE_INTENT_RUST_INNER_ATTRIBUTE_COMMENT: &str = "intent-rust-inner-attribute-comment";
const CASE_INTENT_RUST_TRAILING_BLOCK_COMMENT: &str = "intent-rust-trailing-block-comment";
const CASE_INTENT_RUST_TYPES: &str = "intent-rust-types";
const CASE_INTENT_SIGNAL_OPTIONS: &str = "intent-signal-options";
const CASE_INTENT_SYNTAX_ERROR: &str = "intent-syntax-error";
const CASE_REQUIRE_INTENT_TEXT_BEYOND_BARE_PLACEHOLDER: &str =
    "require-intent-text-beyond-bare-placeholder";
const CONST_STATIC: &str = "const,static";
const DEF_ASYNC: &str = "def,async";
const DEF_STRUCT: &str = "def,struct";
const DEPTH_THREE: &str = "3";
const ENABLED: &str = "1";
const EXAMPLE_PY: &str = "example.py";
const EXAMPLE_RS: &str = "example.rs";
const IGNORED_TXT: &str = "ignored.txt";
const INDENTATION: &str = "indentation";
const INVALID_RUST: &str = "fn broken(";
const KEYWORD: &str = "keyword";
const LIMIT_FOUR: &str = "4";
const LIMIT_TWO: &str = "2";
const MATCH_TYPE: &str = "match,type";
const PADDED_IGNORE: &str = "ignore   \n";
const PADDED_LINT_CODE: &str = "F401   \n";
const RETURN: &str = "return";
const SCRIPT_RS: &str = "script.rs";
const TYPES_PY: &str = "types.py";
const ZERO_DIGIT: &str = "0";
const Z_RS: &str = "z.rs";

// Each enabled signal selects a specific subset of source lines.
struct BoundaryCase {
    signals: &'static str,
    expected: &'static [u64],
}
const BOUNDARY_CASES: &[BoundaryCase] = &[
    BoundaryCase {
        signals: BRACE,
        expected: &[2],
    },
    BoundaryCase {
        signals: BLANK_LINE,
        expected: &[4],
    },
    BoundaryCase {
        signals: INDENTATION,
        expected: &[5],
    },
    BoundaryCase {
        signals: BLANK_LINE_BRACE,
        expected: &[2, 4],
    },
];

// Tie each depth or width threshold to its own command-line option.
struct ThresholdCase {
    signal: &'static str,
    option: &'static str,
    value: &'static str,
    expected: &'static [u64],
}
const THRESHOLD_CASES: &[ThresholdCase] = &[
    ThresholdCase {
        signal: BRACE,
        option: cli::BRACE_DEPTH_FLAG,
        value: DEPTH_THREE,
        expected: &[5],
    },
    ThresholdCase {
        signal: BRACE,
        option: cli::BRACE_DEPTH_FLAG,
        value: LIMIT_TWO,
        expected: &[3, 5],
    },
    ThresholdCase {
        signal: INDENTATION,
        option: cli::INDENT_WIDTH_FLAG,
        value: LIMIT_TWO,
        expected: &[9],
    },
    ThresholdCase {
        signal: INDENTATION,
        option: cli::INDENT_WIDTH_FLAG,
        value: LIMIT_FOUR,
        expected: &[],
    },
];

// Keep Python keyword overrides independent of the Rust declaration list.
struct KeywordCase {
    args: &'static [&'static str],
    expected: u64,
}
const KEYWORD_CASES: &[KeywordCase] = &[
    KeywordCase {
        args: &[cli::BOUNDARY_FLAG, KEYWORD, cli::FORMAT_FLAG, cli::JSON],
        expected: 2,
    },
    KeywordCase {
        args: &[
            cli::BOUNDARY_FLAG,
            KEYWORD,
            cli::FORMAT_FLAG,
            cli::JSON,
            cli::PYTHON_COMMENT_KEYWORD_FLAG,
            DEF_STRUCT,
        ],
        expected: 14,
    },
];

fn assert_locations(rows: &[Value], expected: &[cli::Location<'_>]) {
    let actual = rows.iter().map(|row| {
        // Match the file too when Python and Rust share the same line number.
        cli::location(
            row[cli::PATH_KEY].as_str().unwrap(),
            row[cli::LINE_KEY].as_u64().unwrap(),
        )
    });
    assert!(
        actual.eq(expected.iter().copied()),
        "expected {expected:?}, received {rows:?}"
    );
}

#[test]
fn checks_nested_block_candidates_and_ignores_comments_in_literals() {
    let fixture = Fixture::from_project(CASE_INTENT_BOUNDARIES);
    fixture.use_crlf(EXAMPLE_RS);
    fixture.create(IGNORED_TXT, [cli::INVALID_UTF8]);

    // Use the default configuration to check the original missing-comment locations.
    let result = fixture.run(cli::CHECK_INTENT_COMMENTS, cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let data: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(data.len(), 2);
    const MISSING_INTENT: &[u64] = &[5, 9];
    assert!(
        data.iter()
            .map(|row| row[cli::LINE_KEY].as_u64().unwrap())
            .eq(MISSING_INTENT.iter().copied())
    );
    // Both missing comments must be attributed to the same Rust source.
    for finding in data {
        // Check the language label and severity as well as the source line.
        assert_eq!(finding["rule"], "RUST_INTENT_COMMENT");
        assert_eq!(finding["path"], "example.rs");
        assert_eq!(finding["severity"], "review");
    }
}

#[test]
fn accepts_intent_comments_at_brace_and_blank_line_boundaries() {
    let fixture = Fixture::from_project(CASE_INTENT_COVERED);
    let result = fixture.run(
        cli::CHECK_INTENT_COMMENTS,
        &[SCRIPT_RS, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(result.status.code(), Some(0), "{:?}", result.stderr);
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn invalid_rust_produces_an_execution_error_without_partial_results() {
    let fixture = Fixture::from_project(CASE_INTENT_SYNTAX_ERROR);
    fixture.create(Z_RS, INVALID_RUST);
    let result = fixture.run(cli::CHECK_INTENT_COMMENTS, cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("z.rs"));
}

#[test]
fn reports_indentation_changes_but_ignores_blank_lines_inside_literals() {
    let fixture = Fixture::from_project(CASE_INTENT_LAYOUT);
    let result = fixture.run(cli::CHECK_INTENT_COMMENTS, cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(1));
    let diagnostics: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0]["line"], 7);
}

#[test]
fn users_can_select_any_combination_of_boundary_signals() {
    let fixture = Fixture::from_project(CASE_INTENT_SIGNAL_OPTIONS);
    // Each enabled boundary should contribute exactly its own lines.
    for &BoundaryCase { signals, expected } in BOUNDARY_CASES {
        // Pass only the requested signals so default boundaries cannot contribute findings.
        let result = fixture.run(
            cli::CHECK_INTENT_COMMENTS,
            &[
                cli::BOUNDARY_FLAG,
                signals,
                cli::BRACE_DEPTH_FLAG,
                ENABLED,
                cli::FORMAT_FLAG,
                cli::JSON,
            ],
        );
        assert_eq!(result.status.code(), Some(1));
        let diagnostics: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        cli::assert_lines(&diagnostics, expected);
    }
}

#[test]
fn brace_and_indentation_thresholds_can_be_set_independently() {
    let fixture = Fixture::from_project(CASE_INTENT_DEPTH);
    // Check both sides of each configured threshold.
    for &ThresholdCase {
        signal,
        option,
        value,
        expected,
    } in THRESHOLD_CASES
    {
        // Override just the threshold being tested to isolate the boundary change.
        let result = fixture.run(
            cli::CHECK_INTENT_COMMENTS,
            &[
                cli::BOUNDARY_FLAG,
                signal,
                option,
                value,
                cli::FORMAT_FLAG,
                cli::JSON,
            ],
        );
        assert_eq!(
            result.status.code(),
            Some(i32::from(!expected.is_empty())),
            "{signal} {value}"
        );
        let diagnostics: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        cli::assert_lines(&diagnostics, expected);
    }
    // None of the depth or width options accepts a zero threshold.
    for option in [
        cli::BRACE_DEPTH_FLAG,
        cli::INDENT_DEPTH_FLAG,
        cli::INDENT_WIDTH_FLAG,
    ] {
        // Invalid thresholds must fail before producing JSON.
        let result = fixture.run(
            cli::CHECK_INTENT_COMMENTS,
            &[option, ZERO_DIGIT, cli::FORMAT_FLAG, cli::JSON],
        );
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
    }
}

#[test]
fn custom_keywords_replace_the_defaults_and_match_real_declarations() {
    let fixture = Fixture::from_project(CASE_INTENT_DECLARATIONS);
    let result = fixture.run(
        cli::CHECK_INTENT_COMMENTS,
        &[
            cli::BOUNDARY_FLAG,
            KEYWORD,
            cli::RUST_COMMENT_KEYWORD_FLAG,
            CONST_STATIC,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert_eq!(result.status.code(), Some(1));
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    const CUSTOM_DECLARATIONS: &[u64] = &[1, 7];
    cli::assert_lines(&findings, CUSTOM_DECLARATIONS);
    let default = fixture.run(cli::CHECK_INTENT_COMMENTS, cli::JSON_OUTPUT);
    assert_eq!(default.status.code(), Some(0));
}

#[test]
fn rust_type_declarations_accept_their_own_documentation() {
    let fixture = Fixture::from_project(CASE_INTENT_RUST_TYPES);
    let result = fixture.run(
        cli::CHECK_INTENT_COMMENTS,
        &[cli::BOUNDARY_FLAG, KEYWORD, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    const UNDOCUMENTED_TYPES: &[u64] = &[2, 8, 13];
    cli::assert_lines(&findings, UNDOCUMENTED_TYPES);
}

#[test]
fn python_class_keywords_accept_comments_and_docstrings() {
    let fixture = Fixture::from_project(CASE_INTENT_PYTHON_KEYWORDS);
    fixture.use_crlf(TYPES_PY);
    // Compare the default declaration keywords with an explicit replacement.
    for &KeywordCase { args, expected } in KEYWORD_CASES {
        // Use the same fixture to isolate the keyword override.
        let result = fixture.run(cli::CHECK_INTENT_COMMENTS, args);
        assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
        let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0]["rule"], "PYTHON_INTENT_COMMENT");
        assert_eq!(findings[0]["line"], expected);
    }
}

#[test]
fn python_layout_hints_use_suites_and_actual_statement_gaps() {
    let fixture = Fixture::from_project(CASE_INTENT_PYTHON_LAYOUT);
    let result = fixture.run(cli::CHECK_INTENT_COMMENTS, cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    const SUITE_GAPS: &[u64] = &[9, 11];
    cli::assert_lines(&findings, SUITE_GAPS);
    let braces = fixture.run(
        cli::CHECK_INTENT_COMMENTS,
        &[cli::BOUNDARY_FLAG, BRACE, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(braces.status.code(), Some(0));
}

#[test]
fn overriding_rust_keywords_leaves_python_defaults_in_effect() {
    let fixture = Fixture::from_project(CASE_INTENT_LANGUAGE_KEYWORDS);
    let result = fixture.run(
        cli::CHECK_INTENT_COMMENTS,
        &[
            cli::BOUNDARY_FLAG,
            KEYWORD,
            cli::RUST_COMMENT_KEYWORD_FLAG,
            RETURN,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert_eq!(result.status.code(), Some(1));
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    const MISSING_COMMENTS: &[cli::Location<'static>] = &[
        cli::location("example.py", 1),
        cli::location("example.rs", 3),
    ];
    assert_locations(&findings, MISSING_COMMENTS);
}

#[test]
fn python_only_credits_docstrings_in_documentable_scopes() {
    let fixture = Fixture::from_project(CASE_INTENT_PYTHON_DOCSTRING_SCOPE);
    let result = fixture.run(
        cli::CHECK_INTENT_COMMENTS,
        &[
            cli::PYTHON_COMMENT_KEYWORD_FLAG,
            DEF_ASYNC,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    const NON_DOCSTRING_LINES: &[u64] = &[4, 8];
    cli::assert_lines(&findings, NON_DOCSTRING_LINES);
}

#[test]
fn python_configured_soft_keywords_need_their_statement_syntax() {
    let fixture = Fixture::from_project(CASE_INTENT_PYTHON_SOFT_KEYWORD_SYNTAX);
    let result = fixture.run(
        cli::CHECK_INTENT_COMMENTS,
        &[
            cli::BOUNDARY_FLAG,
            KEYWORD,
            cli::PYTHON_COMMENT_KEYWORD_FLAG,
            MATCH_TYPE,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    const SOFT_KEYWORD_STATEMENTS: &[u64] = &[3, 4];
    cli::assert_lines(&findings, SOFT_KEYWORD_STATEMENTS);
}

#[test]
fn rust_trailing_block_comment_does_not_claim_the_next_statement() {
    let fixture = Fixture::from_project(CASE_INTENT_RUST_TRAILING_BLOCK_COMMENT);
    let result = fixture.run(
        cli::CHECK_INTENT_COMMENTS,
        &[cli::BOUNDARY_FLAG, BLANK_LINE, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0]["line"], 6);
}

#[test]
fn rust_function_inner_attribute_preserves_comment_on_first_statement() {
    let fixture = Fixture::from_project(CASE_INTENT_RUST_INNER_ATTRIBUTE_COMMENT);
    let result = fixture.run(
        cli::CHECK_INTENT_COMMENTS,
        &[
            cli::BOUNDARY_FLAG,
            BRACE,
            cli::BRACE_DEPTH_FLAG,
            ENABLED,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert_eq!(result.status.code(), Some(0), "{:?}", result.stderr);
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn python_tool_directives_are_not_intent_comments() {
    let fixture = Fixture::from_project(CASE_INTENT_PYTHON_DIRECTIVE_COMMENT);
    let source = fixture.read(EXAMPLE_PY);
    fixture.revise(
        EXAMPLE_PY,
        source
            .replace(BARE_LINT_CODE, PADDED_LINT_CODE)
            .replace(BARE_IGNORE, PADDED_IGNORE),
    );
    let result = fixture.run(
        cli::CHECK_INTENT_COMMENTS,
        &[cli::BOUNDARY_FLAG, KEYWORD, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    const DIRECTIVE_ONLY_LINES: &[u64] = &[3, 7, 15];
    cli::assert_lines(&findings, DIRECTIVE_ONLY_LINES);
}

#[test]
fn bare_placeholder_comments_and_docs_do_not_satisfy_declaration_boundaries() {
    let fixture = Fixture::from_project(CASE_REQUIRE_INTENT_TEXT_BEYOND_BARE_PLACEHOLDER);
    let output = fixture.run(
        cli::CHECK_INTENT_COMMENTS,
        &[cli::BOUNDARY_FLAG, KEYWORD, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    const MISSING_COMMENTS: &[cli::Location<'static>] = &[
        cli::location("sample.py", 2),
        cli::location("sample.py", 3),
        cli::location("sample.rs", 2),
        cli::location("sample.rs", 3),
    ];
    assert_locations(&findings, MISSING_COMMENTS);
}

#[test]
fn commented_inner_attribute_keeps_the_first_declaration_visible() {
    const CASE: &str = "inner-attribute-is-not-a-shebang";
    const EXPECTED: &[u64] = &[1];
    let fixture = Fixture::from_project(CASE);
    let result = fixture.run(
        cli::CHECK_INTENT_COMMENTS,
        &[cli::BOUNDARY_FLAG, KEYWORD, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    cli::assert_lines(&rows, EXPECTED);
}

#[test]
fn python_comments_must_precede_the_whole_decorator() {
    const CASE: &str = "intent-python-multiline-decorators";
    let fixture = Fixture::from_project(CASE);
    fixture.use_crlf(TYPES_PY);
    let output = fixture.run(cli::CHECK_INTENT_COMMENTS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    const UNDOCUMENTED: &[u64] = &[12];
    cli::assert_lines(&findings, UNDOCUMENTED);
}
