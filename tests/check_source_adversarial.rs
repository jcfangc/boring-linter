mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::{Fixture, cli};

fn review_lines(fixture: &Fixture, rule: &str) -> Vec<u64> {
    let result = fixture.run("check", &["--rule", rule, "--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    findings
        .iter()
        .map(|row| {
            assert_eq!(row["rule_number"].to_string(), rule);
            row["line"].as_u64().unwrap()
        })
        .collect()
}

#[test]
fn anonymous_constants_do_not_name_rust_literals() {
    let project = Fixture::from_project("rust-anonymous-constant-literal");
    assert_eq!(review_lines(&project, "22"), [2, 4]);
}

#[test]
fn python_pattern_and_exception_bindings_replace_imports() {
    let project = Fixture::from_project("python-imports-shadowed-by-pattern-and-exception");
    assert_eq!(review_lines(&project, "23"), [8, 14]);
}

#[test]
fn standard_constructors_survive_qualification_and_expression_wrappers() {
    let project = Fixture::from_project("rust-standard-materialization-through-wrappers");
    assert_eq!(
        review_lines(&project, "24"),
        [7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17]
    );
}

#[test]
fn loop_let_else_is_a_branch_but_a_local_function_has_its_own_scope() {
    let project = Fixture::from_project("rust-loop-with-let-else");
    assert_eq!(review_lines(&project, "25"), [3]);
}

#[test]
fn python_explicit_builtin_paths_keep_their_constructor_checks() {
    let project = Fixture::from_project("python-direct-tuple-constructor");
    assert_eq!(review_lines(&project, "24"), [4, 5, 6, 7, 10]);
    assert_eq!(review_lines(&project, "26"), [4, 10]);
}

#[test]
fn nested_functions_in_trait_implementations_own_their_signature() {
    let project = Fixture::from_project("rust-local-function-inside-trait-method");
    assert_eq!(review_lines(&project, "50"), [1, 5]);
}

#[test]
fn mutable_closure_scope_accepts_a_reason_after_call_delimiters() {
    let project = Fixture::from_project("rust-mutable-scope-in-closure-argument");
    assert_eq!(review_lines(&project, "51"), [11]);
}

#[test]
#[ignore = "requires rust-analyzer and rust-src"]
fn aliases_and_parenthesized_impl_targets_retain_their_resolved_owner() {
    let project = Fixture::from_project("rust-aliased-error-and-parenthesized-owner");
    // A fresh offline Cargo home reproduces the incomplete std re-export graph on CI.
    let cargo_home = tempfile::tempdir().unwrap();
    let result = cli()
        .current_dir(project.path())
        .env("CARGO_HOME", cargo_home.path())
        .env("CARGO_NET_OFFLINE", "true")
        .args(["check", "--rule", "27,46,47,48", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let sites: Vec<_> = findings
        .iter()
        .map(|row| {
            (
                row["line"].as_u64().unwrap(),
                row["rule_number"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        sites,
        [(5, 47), (5, 48), (10, 46), (14, 27)],
        "{findings:?}"
    );
}
