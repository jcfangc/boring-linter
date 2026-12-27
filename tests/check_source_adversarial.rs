pub mod cli;

use cli::{Fixture, command};
use serde_json::Value;

const CARGO_HOME: &str = "CARGO_HOME";
const CARGO_NET_OFFLINE: &str = "CARGO_NET_OFFLINE";
const CASE_PYTHON_DIRECT_TUPLE_CONSTRUCTOR: &str = "python-direct-tuple-constructor";
const CASE_PYTHON_IMPORTS_SHADOWED_BY_PATTERN_AND_EXCEPTION: &str =
    "python-imports-shadowed-by-pattern-and-exception";
const CASE_RUST_ALIASED_ERROR_AND_PARENTHESIZED_OWNER: &str =
    "rust-aliased-error-and-parenthesized-owner";
const CASE_RUST_ANONYMOUS_CONSTANT_LITERAL: &str = "rust-anonymous-constant-literal";
const CASE_RUST_LOCAL_FUNCTION_INSIDE_TRAIT_METHOD: &str =
    "rust-local-function-inside-trait-method";
const CASE_RUST_LOOP_WITH_LET_ELSE: &str = "rust-loop-with-let-else";
const CASE_RUST_MUTABLE_SCOPE_IN_CLOSURE_ARGUMENT: &str = "rust-mutable-scope-in-closure-argument";
const CASE_RUST_STANDARD_MATERIALIZATION_THROUGH_WRAPPERS: &str =
    "rust-standard-materialization-through-wrappers";
const RULES_27_46_47_48: &str = "27,46,47,48";
const TRUE_TEXT: &str = "true";

fn review_lines(fixture: &Fixture, rule: &str) -> Vec<u64> {
    let result = fixture.run(
        cli::CHECK,
        &[cli::RULE_FLAG, rule, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    // boring:reason[24] Return owned line numbers after the decoded JSON drops so callers can compare ordered findings.
    findings
        .iter()
        .map(|row| {
            // Verify rule identity before dropping the other diagnostic fields.
            assert_eq!(row["rule_number"].to_string(), rule);
            row[cli::LINE_KEY].as_u64().unwrap()
        })
        .collect()
}

#[test]
fn anonymous_constants_do_not_name_rust_literals() {
    let project = Fixture::from_project(CASE_RUST_ANONYMOUS_CONSTANT_LITERAL);
    assert_eq!(review_lines(&project, "22"), [2, 4]);
}

#[test]
fn python_pattern_and_exception_bindings_replace_imports() {
    let project = Fixture::from_project(CASE_PYTHON_IMPORTS_SHADOWED_BY_PATTERN_AND_EXCEPTION);
    assert_eq!(review_lines(&project, "23"), [8, 14]);
}

#[test]
fn standard_constructors_survive_qualification_and_expression_wrappers() {
    let project = Fixture::from_project(CASE_RUST_STANDARD_MATERIALIZATION_THROUGH_WRAPPERS);
    assert_eq!(
        review_lines(&project, "24"),
        [7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17]
    );
}

#[test]
fn loop_let_else_is_a_branch_but_a_local_function_has_its_own_scope() {
    let project = Fixture::from_project(CASE_RUST_LOOP_WITH_LET_ELSE);
    assert_eq!(review_lines(&project, "25"), [3]);
}

#[test]
fn python_explicit_builtin_paths_keep_their_constructor_checks() {
    let project = Fixture::from_project(CASE_PYTHON_DIRECT_TUPLE_CONSTRUCTOR);
    assert_eq!(review_lines(&project, "24"), [4, 5, 6, 7, 10]);
    assert_eq!(review_lines(&project, "26"), [4, 10, 15]);
}

#[test]
fn nested_functions_in_trait_implementations_own_their_signature() {
    let project = Fixture::from_project(CASE_RUST_LOCAL_FUNCTION_INSIDE_TRAIT_METHOD);
    assert_eq!(review_lines(&project, "50"), [1, 5]);
}

#[test]
fn mutable_closure_scope_accepts_a_reason_after_call_delimiters() {
    let project = Fixture::from_project(CASE_RUST_MUTABLE_SCOPE_IN_CLOSURE_ARGUMENT);
    assert_eq!(review_lines(&project, "51"), [11]);
}

#[test]
#[ignore = "requires rust-analyzer and rust-src"]
fn aliases_and_parenthesized_impl_targets_retain_their_resolved_owner() {
    let project = Fixture::from_project(CASE_RUST_ALIASED_ERROR_AND_PARENTHESIZED_OWNER);
    // A fresh offline Cargo home reproduces the incomplete std re-export graph on CI.
    let cargo_home = tempfile::tempdir().unwrap();
    let result = command()
        .current_dir(project.path())
        .env(CARGO_HOME, cargo_home.path())
        .env(CARGO_NET_OFFLINE, TRUE_TEXT)
        .args([
            cli::CHECK,
            cli::RULE_FLAG,
            RULES_27_46_47_48,
            cli::FORMAT_FLAG,
            cli::JSON,
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let sites = Fixture::sites(&findings);
    assert_eq!(
        sites,
        [
            cli::site(47, 5),
            cli::site(48, 5),
            cli::site(46, 10),
            cli::site(27, 14)
        ],
        "{findings:?}"
    );
}

const REASON_BOUNDARIES: &str = "reasons-stop-at-invalid-or-misaligned-comments";
#[test]
fn only_uninterrupted_aligned_reason_blocks_apply_in_both_languages() {
    let project = Fixture::from_project(REASON_BOUNDARIES);
    assert_eq!(review_lines(&project, "24"), [4, 7, 11, 4, 7, 11]);
}
